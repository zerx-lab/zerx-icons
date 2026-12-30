//! 单行文本框,以及本组文本框共用的外观和受控值。手感记录见 `components/input/craft.md`。
//!
//! 文字编辑(输入法、选区、剪贴板、撤销)全部是框架原生输入框的;这里只加外观、
//! 数字步进和文件选择。`type` 决定结构,只读一次。

use nsh_core::element::{
    Input as Editor, JsHost, JsIn, JsKind, JsOwned, PropError, Spawned, Style, TsTypes,
    input as editor,
    layout_rtl, on_key_with, os,
};
use nsh_core::file_dialog::{FileDialog, FileFilter};
use nsh_core::keymap::When;
use nsh_core::picker::FilePickRequest;
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityValue, AutoFill};

use crate::field::{FieldControl, faded, field_control};
use crate::glyphs::{Glyph, glyph};
use crate::primitives::color_transition;
use crate::theme::{Size, color, palette, radii, radius, scope_size, sizes};
use crate::tokens::{FontWeight as Weight, Palette};
use crate::typography::{TextRole, type_role, typed};

#[cfg(test)]
mod tests;

/// 触屏上聚焦小于 16px 的输入框会让 iOS Safari 缩放页面。
pub(crate) const TOUCH_FONT: f32 = 16.0;
/// 禁用时的不透明度。
pub(crate) const DIMMED: f32 = 0.5;

fn touch() -> bool {
    matches!(os(), Os::Ios | Os::Android)
}

/// 输入框里的文字样式:字号、占位、选区和光标颜色。触屏只放大字号,行高不变。
pub(crate) fn editor_text(editor: Editor) -> Editor {
    editor_text_as(editor, TextRole::Body)
}

/// 同 [`editor_text`],字号角色由调用方给。
pub(crate) fn editor_text_as(editor: Editor, role: TextRole) -> Editor {
    typed(editor, role, Weight::NORMAL)
        .text_size(move || -> Length {
            px(if touch() {
                TOUCH_FONT
            } else {
                type_role(role).size
            })
            .into()
        })
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .caret_color(move || Hsla::from(rgba(palette().foreground)))
        .selection_color(move || {
            let share = if crate::theme::is_dark() { 0.4 } else { 0.25 };
            Hsla::from(rgba(faded(palette().accent, share)))
        })
}

/// 1px 边框的颜色:聚焦盖过 invalid。
pub(crate) fn edge(p: &Palette, focused: bool, invalid: bool) -> u32 {
    if focused {
        faded(p.foreground, 0.4)
    } else if invalid {
        faded(p.destructive, 0.5)
    } else {
        p.border
    }
}

/// 带边框的文本框外观:悬停铺底、聚焦加深边框、禁用变淡。返回聚焦状态。
pub(crate) fn boxed<V: Styled + Interactive>(
    view: V,
    invalid: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
) -> (V, Signal<bool>) {
    let focused = signal(false);
    let hovered = signal(false);
    let styled = view
        .border_1()
        .border_color(move || -> AdaptiveColor {
            rgba(edge(&palette(), focused.get(), invalid())).into()
        })
        .bg(move || -> AdaptiveColor {
            rgba(if hovered.get() && !focused.get() {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .opacity(move || if disabled() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if disabled() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false));
    (color_transition(styled), focused)
}

/// 按 `type` 选键盘、遮盖和自动填充。
pub(crate) fn kinded(mut field: Editor, kind: &str, auto_complete: &str) -> Editor {
    let (keyboard, plain) = match kind {
        "number" => (KeyboardType::Decimal, true),
        "email" => (KeyboardType::Email, true),
        "tel" => (KeyboardType::Phone, false),
        "url" => (KeyboardType::Url, true),
        "password" => (KeyboardType::Default, true),
        _ => (KeyboardType::Default, false),
    };
    field = field.keyboard_type(keyboard).masked(kind == "password");
    if plain {
        field = field
            .auto_correct(false)
            .auto_capitalize(AutoCapitalize::None);
    }
    if let Some(fill) = AutoFill::parse(auto_complete) {
        field = field.auto_fill(fill);
    }
    field
}

/// 文本框的值。非受控时自己记着;受控时父级没接受的编辑写回原值。
#[derive(Clone, Copy)]
pub(crate) struct TextValue {
    shown: Signal<String>,
    source: Prop<Option<SharedString>>,
    correction: Stored<Option<Spawned<()>>>,
}

impl TextValue {
    pub(crate) fn new(source: Prop<Option<SharedString>>, default: SharedString) -> Self {
        let shown = signal(source.get_untracked().unwrap_or(default).to_string());
        effect(move || {
            if let Some(value) = source.get() {
                untracked(|| {
                    if shown.with_untracked(|shown| *shown != *value) {
                        shown.set(value.to_string());
                    }
                });
            }
        });
        Self {
            shown,
            source,
            correction: stored(None),
        }
    }

    pub(crate) fn with<R>(self, read: impl FnOnce(&str) -> R) -> R {
        self.shown.with_untracked(|shown| read(shown))
    }

    /// 同 [`Self::with`],但订阅内容的变化。
    pub(crate) fn watch<R>(self, read: impl FnOnce(&str) -> R) -> R {
        self.shown.with(|shown| read(shown))
    }

    /// 改写显示的内容,不当作用户编辑。
    pub(crate) fn set(self, value: String) {
        self.shown.set(value);
    }

    /// 让输入框显示这个值。
    pub(crate) fn bind(self, editor: Editor) -> Editor {
        editor.value(move || self.shown.get())
    }

    /// 内容改成了 `next`(打字或步进)。`report` 之后父级没接受就写回它的值。
    pub(crate) fn edit(self, next: &str, report: impl FnOnce(SharedString)) {
        self.shown.set(next.to_owned());
        report(SharedString::from(next.to_owned()));
        if self.source.get_untracked().is_some() {
            self.later(move || {
                if let Some(value) = self.source.get_untracked()
                    && self.with(|shown| shown != &*value)
                {
                    self.shown.set(value.to_string());
                }
            });
        }
    }

    /// 不接受输入框刚变成的 `typed`,写回原来的内容。
    pub(crate) fn reject(self, typed: &str) {
        let kept = self.shown.get_untracked();
        // 绑定只发送和上次不同的值,所以先记下输入框现在的内容,下一轮再写回
        self.shown.set(typed.to_owned());
        self.later(move || self.shown.set(kept));
    }

    fn later(self, run: impl FnOnce() + 'static) {
        if let Some(task) = self.correction.with(Option::take) {
            task.cancel();
        }
        let task = spawn(async move { run() });
        self.correction.with(|slot| *slot = Some(task));
    }
}

/// `step` 的取值:步长,或 `"any"`(按 1 步进且不对齐网格)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputStep {
    By(f64),
    Any,
}

impl Default for InputStep {
    fn default() -> Self {
        Self::By(1.0)
    }
}

impl From<f64> for InputStep {
    fn from(step: f64) -> Self {
        Self::By(step)
    }
}

impl JsValue for InputStep {
    fn ts_type(_types: &mut TsTypes) -> String {
        "number | \"any\"".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::Undefined {
            return Ok(Self::default());
        }
        if let Some(step) = value.as_number() {
            return Ok(Self::By(step));
        }
        match value.as_string() {
            Some(text) if text == "any" => Ok(Self::Any),
            _ => Err(value.expected("a number or \"any\"")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::By(step) => step.to_js(host),
            Self::Any => Ok(JsOwned::new(host, host.new_string("any")?)),
        }
    }
}

pub(crate) fn decimals(n: f64) -> usize {
    let text = format!("{n}");
    text.find('.').map_or(0, |dot| text.len() - dot - 1)
}

pub(crate) fn round_to(n: f64, places: usize) -> f64 {
    let scale = 10f64.powi(places.min(12) as i32);
    (n * scale).round() / scale
}

/// 同原生 `stepUp()` / `stepDown()`;`None` 表示这一步不改变内容。
fn stepped(
    text: &str,
    up: bool,
    min: Option<f64>,
    max: Option<f64>,
    step: InputStep,
    initial: Option<f64>,
) -> Option<String> {
    let current = text.trim().parse::<f64>().ok();
    let value = current.unwrap_or(0.0);
    let next = match step {
        InputStep::Any => {
            let next = value + if up { 1.0 } else { -1.0 };
            let next = min.map_or(next, |min| next.max(min));
            max.map_or(next, |max| next.min(max))
        }
        InputStep::By(step) => {
            let step = if step > 0.0 { step } else { 1.0 };
            let base = min.or(initial).unwrap_or(0.0);
            let at = (value - base) / step;
            let index = if up {
                (at + 1e-9).floor() + 1.0
            } else {
                (at - 1e-9).ceil() - 1.0
            };
            let mut next = base + index * step;
            if let Some(max) = max
                && next > max
            {
                next = base + ((max - base) / step + 1e-9).floor() * step;
            }
            if let Some(min) = min
                && next < min
            {
                next = base + ((min - base) / step - 1e-9).ceil() * step;
            }
            round_to(next, decimals(step).max(decimals(base)))
        }
    };
    let backwards = current.is_some_and(|value| {
        next == value || (up && next < value) || (!up && next > value)
    });
    (!backwards).then(|| next.to_string())
}

/// The props of [`Input`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    /// Any native input type. number adds minus and plus buttons; file is a file picker. Read once.
    #[prop(default)]
    pub r#type: Prop<SharedString>,
    /// The controlled value. Not used by type file.
    pub value: Prop<Option<SharedString>>,
    /// The starting value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Hint shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// 36px or 28px tall. Omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Marks the value as invalid: red border while not focused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Dims the field and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value can be focused and selected but not edited.
    #[prop(default)]
    pub read_only: Prop<bool>,
    /// Id of the input, for a FieldLabel to point at.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Accessible name when there is no visible label.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Focuses the field when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Autofill hint, as the web's autocomplete values.
    #[prop(default)]
    pub auto_complete: Prop<SharedString>,
    /// Longest text that can be typed.
    pub max_length: Prop<Option<u32>>,
    /// Lowest value for type number.
    pub min: Prop<Option<f64>>,
    /// Highest value for type number.
    pub max: Prop<Option<f64>>,
    /// Step of the number buttons.
    #[prop(default)]
    pub step: Prop<InputStep>,
    /// Accepted file extensions for type file, such as `.png,.jpg`.
    #[prop(default)]
    pub accept: Prop<SharedString>,
    /// Allows picking several files.
    #[prop(default)]
    pub multiple: Prop<bool>,
}

/// The events of an [`Input`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    /// Every edit, including a press on a number stepper.
    ValueChange(SharedString),
    /// The return key.
    Submit(SharedString),
    /// The picked files of type file: paths on desktops, names elsewhere.
    #[args(files)]
    FilesChange(Vec<SharedString>),
}

/// A single-line text field.
#[component]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let kind = props.r#type.get_untracked();
    match &*kind {
        "file" => file_input(props, cx).into_element(),
        "number" => number_input(props, cx, size).into_element(),
        kind => text_input(props, cx, kind).into_element(),
    }
}

/// 原生输入框本身和它的值;外观由调用方按结构套。
fn text_editor(
    props: InputProps,
    cx: Scope<InputEvent>,
    kind: &str,
) -> (Editor, TextValue, FieldControl, Signal<bool>) {
    let number = kind == "number";
    let node = element_ref();
    let control = field_control(
        move || props.id.get(),
        move || {
            if !props.disabled.get_untracked() {
                node.focus();
            }
        },
    );
    let value = TextValue::new(props.value, props.default_value.get_untracked());
    let inert = move || props.disabled.get();
    let locked = move || props.disabled.get() || props.read_only.get();

    let mut field = kinded(
        value.bind(editor_text(editor())),
        kind,
        &props.auto_complete.get_untracked(),
    )
        .element_ref(&node)
        .placeholder(move || props.placeholder.get().to_string())
        .auto_focus(move || props.auto_focus.get())
        .submit_behavior(SubmitBehavior::Submit)
        // 禁用时各平台的原生输入框仍可编辑,靠只读挡住
        .readonly(locked)
        .disabled(inert)
        .optional_label(move || control.name(props.aria_label.get()))
        .optional_accessibility_description(move || control.description())
        .accessibility_state(move || AccessibilityState {
            invalid: props.invalid.get(),
            ..AccessibilityState::default()
        })
        .on_change(move |text: &str| {
            let allowed = !number
                || text
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'));
            if allowed && !locked() {
                value.edit(text, |text| cx.emit(InputEvent::ValueChange(text)));
            } else {
                value.reject(text);
            }
        })
        .on_submit(move |text: &str| cx.emit(InputEvent::Submit(text.to_owned().into())));
    if let Some(length) = props.max_length.get_untracked() {
        field = field.max_length(length);
    }
    let (field, focused) = boxed(field, move || props.invalid.get(), inert);
    let field = field
        .h(move || -> Length { px(sizes(None).control).into() })
        .min_w(px(0.0))
        .rounded(radius(|r| r.control));
    (field, value, control, focused)
}

/// `responsive` 字段排成一行时宽度随内容,否则撑满。
pub(crate) fn fill_width<V: Styled>(view: V, control: FieldControl) -> V {
    view.w(move || -> Length {
        if control.auto_width() {
            Length::Auto
        } else {
            relative(1.0).into()
        }
    })
}

/// 行首、行尾内边距,从右到左的布局里对调。
pub(crate) fn inline_padding<V: Styled>(
    view: V,
    start: impl Fn() -> f32 + Copy + 'static,
    end: impl Fn() -> f32 + Copy + 'static,
) -> V {
    view.pl(move || -> Length { px(if layout_rtl() { end() } else { start() }).into() })
        .pr(move || -> Length { px(if layout_rtl() { start() } else { end() }).into() })
}

fn pad() -> f32 {
    sizes(None).pad_control
}

fn text_input(props: InputProps, cx: Scope<InputEvent>, kind: &str) -> impl IntoElement + use<> {
    let (field, _, control, _) = text_editor(props, cx, kind);
    fill_width(inline_padding(field, pad, pad), control)
}

/// 步进按钮的边长与距行尾的内缩。
pub(crate) fn step_geometry(size: Size) -> (f32, f32) {
    match size {
        Size::Default => (28.0, 4.0),
        Size::Compact => (24.0, 2.0),
    }
}

fn number_input(
    props: InputProps,
    cx: Scope<InputEvent>,
    size: impl Fn() -> Size + Copy + 'static,
) -> impl IntoElement {
    let (field, value, control, focused) = text_editor(props.clone(), cx, "number");
    let initial = value.with(|text| text.trim().parse::<f64>().ok());
    let locked = move || props.disabled.get() || props.read_only.get();
    let step = move |up: bool| {
        if locked() {
            return;
        }
        let next = value.with(|text| {
            stepped(
                text,
                up,
                props.min.get_untracked(),
                props.max.get_untracked(),
                props.step.get_untracked(),
                initial,
            )
        });
        if let Some(next) = next {
            value.edit(&next, |next| cx.emit(InputEvent::ValueChange(next)));
        }
    };
    // 输入框自己会用上下键移动光标,聚焦时抢过来步进
    effect(move || {
        if !focused.get() || locked() {
            return;
        }
        for (key, up) in [("up", true), ("down", false)] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| step(up),
            );
        }
    });
    let end = move || {
        let (side, inset) = step_geometry(size());
        inset + 2.0 * side + sizes(None).gap
    };
    let button = move |up: bool| {
        let hovered = signal(false);
        let surface = nsh_base::button()
            .focusable(false)
            .disabled(locked)
            .accessibility_label(if up { "Increase" } else { "Decrease" })
            .on_press(move || step(up))
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .items_center()
            .justify_center()
            .w(move || -> Length { px(step_geometry(size()).0).into() })
            .h(move || -> Length { px(step_geometry(size()).0).into() })
            .rounded(move || -> Length {
                px((radii().control - step_geometry(size()).1).max(0.0)).into()
            })
            .cursor(Cursor::Pointer)
            .bg(move || -> AdaptiveColor {
                rgba(if hovered.get() && !locked() {
                    palette().hover
                } else {
                    0
                })
                .into()
            })
            .text_color(move || -> AdaptiveColor {
                rgba(if hovered.get() && !locked() {
                    palette().foreground
                } else {
                    palette().muted_foreground
                })
                .into()
            })
            .child(dynamic(move || {
                glyph(if up { Glyph::Plus } else { Glyph::Minus })
            }));
        color_transition(surface)
    };
    let steps = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .flex_row()
        .items_center()
        .pointer_events(move || {
            if props.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::BoxNone
            }
        })
        .opacity(move || if props.disabled.get() { DIMMED } else { 1.0 })
        .state_inline_style(move || {
            let inset = px(step_geometry(size()).1);
            let style = nsh_core::element::StyleRefinement::default();
            Style::from(if layout_rtl() {
                style.left(inset)
            } else {
                style.right(inset)
            })
        })
        .child(button(false))
        .child(button(true));
    fill_width(view().relative(), control)
        .child(inline_padding(field, pad, end).w_full())
        .child(steps)
}

/// 路径里的文件名。
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// 打开系统的文件选择框:桌面给路径,其他平台给文件名。取消时不回调。
fn choose(multiple: bool, accept: SharedString, picked: impl FnOnce(Vec<SharedString>) + 'static) {
    spawn(async move {
        let paths: Vec<SharedString> = if matches!(os(), Os::MacOs | Os::Windows | Os::Linux) {
            let extensions: Vec<&str> = accept
                .split(',')
                .filter_map(|kind| kind.trim().strip_prefix('.'))
                .collect();
            let mut dialog = FileDialog::new();
            if !extensions.is_empty() {
                dialog = dialog.filter(FileFilter::new("Files", extensions));
            }
            let found = if multiple {
                dialog.open_files().await.unwrap_or_default()
            } else {
                dialog.open_file().await.ok().flatten().into_iter().collect()
            };
            found
                .into_iter()
                .map(|path| SharedString::from(path.to_string_lossy().into_owned()))
                .collect()
        } else {
            nsh_core::element::pick_files(FilePickRequest::new(multiple, 0))
                .await
                .into_iter()
                .map(|file| SharedString::from(file.name.to_string()))
                .collect()
        };
        if !paths.is_empty() {
            picked(paths);
        }
    });
}

fn file_input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let picked = signal(None::<SharedString>);
    let disabled = move || props.disabled.get();
    let open = move || {
        if disabled() {
            return;
        }
        choose(
            props.multiple.get_untracked(),
            props.accept.get_untracked(),
            move |paths| {
                picked.set(Some(match &*paths {
                    [path] => SharedString::from(file_name(path).to_owned()),
                    paths => SharedString::from(format!("{} files", paths.len())),
                }));
                cx.emit(InputEvent::FilesChange(paths));
            },
        );
    };
    let control = field_control(move || props.id.get(), open);
    let ink = move || -> AdaptiveColor {
        rgba(if picked.with(Option::is_some) {
            palette().foreground
        } else {
            palette().muted_foreground
        })
        .into()
    };
    let words = || typed(view(), TextRole::Body, Weight::NORMAL);
    let row = view()
        .role(AccessibilityRole::Button)
        .focusable(move || !disabled())
        .disabled(disabled)
        .optional_label(move || control.name(props.aria_label.get()))
        .optional_accessibility_description(move || control.description())
        .accessibility_value(move || {
            Some(AccessibilityValue {
                text: Some(
                    picked
                        .get()
                        .map_or("No file chosen".into(), |name| (*name).into()),
                ),
                ..AccessibilityValue::default()
            })
        })
        .on_press(move |_: &PressEvent| open())
        .flex_row()
        .items_center()
        .cursor(Cursor::Pointer)
        .w_full()
        .min_w(px(0.0))
        .h(move || -> Length { px(sizes(None).control).into() })
        .rounded(radius(|r| r.control));
    let (row, _) = boxed(row, move || props.invalid.get(), disabled);
    let start = || {
        let sizes = sizes(None);
        sizes.pad_control + sizes.icon + sizes.gap
    };
    let row = inline_padding(row, start, pad)
        .child(
            words()
                .flex_shrink_0()
                .text_color(color(|p| p.foreground))
                .child(text("Choose File")),
        )
        .child(
            color_transition(words())
                .flex_1()
                .min_w(px(0.0))
                .mx(px(8.0))
                .text_color(ink)
                .child(
                    text(move || picked.get().unwrap_or_else(|| "No file chosen".into()))
                        .truncate(),
                ),
        );
    let icon = color_transition(view())
        .absolute()
        .top(move || -> Length {
            let sizes = sizes(None);
            px((sizes.control - sizes.icon) / 2.0).into()
        })
        .state_inline_style(move || {
            let inset = px(pad());
            let style = nsh_core::element::StyleRefinement::default();
            Style::from(if layout_rtl() {
                style.right(inset)
            } else {
                style.left(inset)
            })
        })
        .pointer_events(PointerEvents::None)
        .opacity(move || if disabled() { DIMMED } else { 1.0 })
        .text_color(ink)
        .accessibility_elements_hidden(true)
        .child(dynamic(|| glyph(Glyph::File)));
    fill_width(view().relative(), control).child(row).child(icon)
}
