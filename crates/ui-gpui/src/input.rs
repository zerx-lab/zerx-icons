//! `Input`:单行文本框。编辑、输入法、选区、剪贴板和撤销都是 `gpui_kit::base` 的输入框。
//! 手感记录见 `components/input/craft.md`。
//!
//! ```ignore
//! Input::new("email")
//!     .input_type(InputType::Email)
//!     .placeholder("you@company.com")
//!     .on_value_change(|value, _, _| {})
//! ```
//!
//! 文件后半部分是几个文本类组件共用的状态、颜色与步进算法。

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::input::{
    InputAccessibility, InputBase, InputBaseState, InputEditorStyle, InputEvent, InputMode,
    InputModeKind, InputState, MoveDown, MoveUp,
};
use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, ElementId, Entity, Focusable as _, Hsla, MouseButton, PathPromptOptions,
    Role, SharedString, StyleRefinement, Subscription, Window, div, px,
};

use crate::field::field_control;
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};

/// 触屏上可编辑文字用的字号,免得系统聚焦时缩放页面。
pub(crate) const TOUCH_FONT: f32 = 16.0;

/// 输入框类型。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Text,
    Email,
    Password,
    Number,
    File,
}

impl InputType {
    const fn key(self) -> &'static str {
        match self {
            Self::Text => "zx-input-text",
            Self::Email => "zx-input-email",
            Self::Password => "zx-input-password",
            Self::Number => "zx-input-number",
            Self::File => "zx-input-file",
        }
    }

    const fn role(self) -> Role {
        match self {
            Self::Email => Role::EmailInput,
            Self::Password => Role::PasswordInput,
            Self::Number => Role::NumberInput,
            Self::Text | Self::File => Role::TextInput,
        }
    }
}

type FilesHandler = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// 单行文本框。值由组件自己保存;[`Self::value`] 变成受控。
///
/// `id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。默认宽 100%。
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    input_type: InputType,
    size: Option<ZxSize>,
    style: StyleRefinement,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: SharedString,
    label: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    min: Option<f64>,
    max: Option<f64>,
    /// `None` 即 `step="any"`。
    step: Option<f64>,
    multiple: bool,
    on_value_change: Option<TextHandler>,
    on_submit: Option<TextHandler>,
    on_files_change: Option<FilesHandler>,
}

impl Input {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            input_type: InputType::default(),
            size: None,
            style: StyleRefinement::default(),
            value: None,
            default_value: SharedString::default(),
            placeholder: SharedString::default(),
            label: None,
            invalid: false,
            disabled: false,
            read_only: false,
            min: None,
            max: None,
            step: Some(1.0),
            multiple: false,
            on_value_change: None,
            on_submit: None,
            on_files_change: None,
        }
    }

    pub fn input_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// 可访问名称。没有 `FieldLabel` 指向它时要给。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 能聚焦、选中和复制,不能改。
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// `number` 的下限,同时是步进网格的原点。
    pub fn min(mut self, min: impl Into<Option<f64>>) -> Self {
        self.min = min.into();
        self
    }

    pub fn max(mut self, max: impl Into<Option<f64>>) -> Self {
        self.max = max.into();
        self
    }

    /// `number` 的步长,默认 1;`None` 同原生 `step="any"`:走 1 且不对齐网格。
    pub fn step(mut self, step: impl Into<Option<f64>>) -> Self {
        self.step = step.into();
        self
    }

    /// `file` 是否可选多个。
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// 每次编辑(含步进按钮)调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 在框里按 `Enter` 时调用。
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// `file` 选好文件后调用。
    pub fn on_files_change(
        mut self,
        handler: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_files_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| match self.input_type {
            InputType::File => file_input(self, window, cx),
            _ => text_input(self, window, cx).into_any_element(),
        })
    }
}

fn text_input(input: Input, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let kind = input.input_type;
    let number = kind == InputType::Number;
    let initial = input
        .value
        .clone()
        .unwrap_or_else(|| input.default_value.clone());
    let holder = use_text::<InputMode>(kind.key(), window, cx, move |window, cx| {
        let state = InputState::new(window, cx)
            .default_value(initial)
            .masked(kind == InputType::Password);
        if number {
            state.validate(|text, _| partial_number(text))
        } else {
            state
        }
    });
    let state = holder.read(cx).state.clone();
    let focus = state.focus_handle(cx);
    let disabled = input.disabled;
    let weak = state.downgrade();
    let link = field_control(
        &input.id,
        &focus,
        false,
        move |window, cx| {
            if !disabled {
                let _ = weak.update(cx, |state, cx| state.focus(window, cx));
            }
        },
        window,
        cx,
    );
    let label = input.label.or(link.label);
    sync_text(
        &holder,
        TextSync {
            value: input.value,
            placeholder: input.placeholder.clone(),
            disabled,
            read_only: input.read_only,
            accessibility: InputAccessibility::new(Some(kind.role()))
                .with_label(label)
                .with_placeholder(
                    (!input.placeholder.is_empty()).then_some(input.placeholder),
                )
                .with_value_exposed(kind != InputType::Password),
            on_change: input.on_value_change,
            on_submit: input.on_submit,
            on_blur: None,
        },
        window,
        cx,
    );

    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = holder.read(cx).hovered && !disabled && !touch;
    let (border, fill) = field_colors(hovered, focused, input.invalid, window, cx);
    let zx = resolve_size(input.size, cx);
    let sizes = zx.sizes();
    let pad = pad_x(zx);
    let pad_end = match (number, zx) {
        (false, _) => pad,
        (true, ZxSize::Default) => 68.,
        (true, ZxSize::Compact) => 54.,
    };
    let radius = cx.zx().radii().control;
    let foreground = color(cx.zx().colors().foreground);

    let stepper = number.then(|| {
        let initial = holder.read(cx).initial.clone();
        let range = StepRange {
            min: input.min,
            max: input.max,
            step: input.step,
            base: parse_finite(&initial),
        };
        let weak = state.downgrade();
        let locked = disabled || input.read_only;
        Rc::new(move |direction: f64, window: &mut Window, cx: &mut App| {
            if locked {
                return;
            }
            let _ = weak.update(cx, |state, cx| {
                if let Some(next) = step_input(&state.value(), range, direction) {
                    state.replace_all(next, window, cx);
                }
            });
        })
    });

    let hover_holder = holder.clone();
    let focus_state = state.downgrade();
    let mut frame = InputBase::new(input.id)
        .semantic_owner(state.entity_id())
        .focused(focused)
        .disabled(disabled)
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .h(px(sizes.control))
        // 边框占 1px,内边距从外沿算。
        .pl(px(pad - 1.))
        .pr(px(pad_end - 1.))
        .border_1()
        .border_color(border)
        .bg(fill)
        .rounded(px(radius))
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .text_color(foreground)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when(disabled, |frame| frame.opacity(0.5).map(keep_unfocused))
        .when(!disabled, |frame| {
            frame
                .on_hover(move |over, _, cx| set_hovered(&hover_holder, *over, cx))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    let _ = focus_state.update(cx, |state, cx| state.focus(window, cx));
                    window.prevent_default();
                })
        })
        .when_some(link.description, |frame, description| {
            frame.role(Role::Group).aria_description(description)
        })
        // 编辑器直接挂在外框下:外框按这个层级把语义交给它。
        .child(state.clone());

    if let Some(step) = stepper {
        let locked = disabled || input.read_only;
        let (side, inset) = match zx {
            ZxSize::Default => (28., 4.),
            ZxSize::Compact => (24., 2.),
        };
        let up = step.clone();
        let down = step.clone();
        frame = frame
            .capture_action(move |_: &MoveUp, window, cx| {
                cx.stop_propagation();
                up(1., window, cx);
            })
            .capture_action(move |_: &MoveDown, window, cx| {
                cx.stop_propagation();
                down(-1., window, cx);
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(inset - 1.))
                    .flex()
                    .items_center()
                    .children(
                        [(-1., "Decrease", Glyph::Minus), (1., "Increase", Glyph::Plus)].map(
                            |(direction, name, icon)| {
                                let step = step.clone();
                                step_button(
                                    name,
                                    icon,
                                    side,
                                    (radius - inset).max(0.),
                                    locked,
                                    move |window, cx| step(direction, window, cx),
                                    window,
                                    cx,
                                )
                            },
                        ),
                    ),
            );
    }
    frame.style().refine(&input.style);
    frame
}

/// `number` 的加减按钮:点一次走一步,不抢焦点,不进 Tab 顺序。
#[allow(clippy::too_many_arguments)]
fn step_button<F: Fn(&mut Window, &mut App) + 'static>(
    name: &'static str,
    icon: Glyph,
    side: f32,
    radius: f32,
    locked: bool,
    on_click: F,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<F> {
    let hovered = window.use_keyed_state((name, 0usize), cx, |_, _| false);
    let over = *hovered.read(cx) && !locked && !window.last_input_was_touch();
    let colors = cx.zx().colors();
    let (text, fill) = if over {
        (color(colors.foreground), color(colors.hover))
    } else {
        (
            color(colors.muted_foreground),
            color_alpha(colors.hover, 0.),
        )
    };
    let text = ease((name, 1usize), text, Tier::Fast, window, cx);
    let fill = ease((name, 2usize), fill, Tier::Fast, window, cx);
    div()
        .id(name)
        .test_support()
        .debug_selector(move || format!("zx-input-step-{name}"))
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(px(radius))
        .bg(fill)
        .text_color(text)
        .child(glyph(icon))
        .when(!locked, |button| {
            button
                .on_hover(move |over, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = *over;
                        cx.notify();
                    })
                })
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| on_click(window, cx))
        })
}

struct FileState {
    hovered: bool,
    names: Vec<SharedString>,
}

fn file_input(input: Input, window: &mut Window, cx: &mut App) -> gpui_kit::AnyElement {
    let state = window.use_keyed_state("zx-input-file", cx, |_, _| FileState {
        hovered: false,
        names: Vec::new(),
    });
    let focus = window
        .use_keyed_state("zx-input-file-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let disabled = input.disabled;
    let pick = {
        let state = state.downgrade();
        let multiple = input.multiple;
        let handler = input.on_files_change;
        Rc::new(move |window: &mut Window, cx: &mut App| {
            if disabled {
                return;
            }
            let paths = cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple,
                prompt: None,
            });
            let state = state.clone();
            let handler = handler.clone();
            window
                .spawn(cx, async move |cx| {
                    // 取消、平台不支持(web)时保持原样。
                    let Ok(Ok(Some(paths))) = paths.await else {
                        return;
                    };
                    let _ = cx.update(|window, cx| {
                        let _ = state.update(cx, |state, cx| {
                            state.names = paths
                                .iter()
                                .filter_map(|path| path.file_name())
                                .map(|name| name.to_string_lossy().into_owned().into())
                                .collect();
                            cx.notify();
                        });
                        if let Some(handler) = handler {
                            handler(&paths, window, cx);
                        }
                    });
                })
                .detach();
        })
    };
    let activate = pick.clone();
    let link = field_control(
        &input.id,
        &focus,
        false,
        move |window, cx| activate(window, cx),
        window,
        cx,
    );
    let label = input.label.or(link.label);
    let names = &state.read(cx).names;
    let picked = !names.is_empty();
    let shown: SharedString = match names.as_slice() {
        [] => "No file chosen".into(),
        [name] => name.clone(),
        many => format!("{} files", many.len()).into(),
    };
    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = state.read(cx).hovered && !disabled && !touch;
    let (border, fill) = field_colors(hovered, focused, input.invalid, window, cx);
    let zx = resolve_size(input.size, cx);
    let sizes = zx.sizes();
    let pad = pad_x(zx);
    let start = match zx {
        ZxSize::Default => 36.,
        ZxSize::Compact => 28.,
    };
    let radius = cx.zx().radii().control;
    let colors = cx.zx().colors();
    let foreground = color(colors.foreground);
    let muted = color(colors.muted_foreground);
    let icon_color = ease(
        "zx-input-file-icon",
        if picked { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );

    let mut frame = BaseButton::new(input.id)
        .track_focus(&focus)
        .disabled(disabled)
        .when_some(label, |frame, label| frame.aria_label(label))
        .when_some(link.description, |frame, description| {
            frame.aria_description(description)
        })
        .debug_selector(|| "zx-input-file".into())
        .relative()
        .flex()
        .items_center()
        .w_full()
        .min_w_0()
        .h(px(sizes.control))
        .pl(px(start - 1.))
        .pr(px(pad - 1.))
        .border_1()
        .border_color(border)
        .bg(fill)
        .rounded(px(radius))
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when(disabled, |frame| frame.opacity(0.5))
        .child(
            div()
                .debug_selector(|| "zx-input-file-icon".into())
                .absolute()
                .left(px(pad - 1.))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .text_color(icon_color)
                .child(glyph(Glyph::File).size(px(sizes.icon))),
        )
        .child(
            div()
                .flex_shrink_0()
                .mr(px(8.))
                .cursor_pointer()
                .text_color(foreground)
                .child("Choose File"),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(if picked { foreground } else { muted })
                .child(shown),
        );
    if !disabled {
        frame = frame
            .on_hover(move |over, _, cx| {
                state.update(cx, |state, cx| {
                    state.hovered = *over;
                    cx.notify();
                })
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                pick(window, cx);
            });
    }
    frame.style().refine(&input.style);
    frame.into_any_element()
}

// ------------------------------------------------------------------------------------------------
// 文本类组件共用

/// 左右内边距。
pub(crate) const fn pad_x(size: ZxSize) -> f32 {
    match size {
        ZxSize::Default => 12.,
        ZxSize::Compact => 10.,
    }
}

pub(crate) type TextHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// 跨帧保留的文本状态与回调。
pub(crate) struct TextHolder<M: InputModeKind> {
    pub state: Entity<InputBaseState<M>>,
    /// 建立时的值,`number` 的步进基点。
    pub initial: SharedString,
    pub hovered: bool,
    on_change: Option<TextHandler>,
    on_submit: Option<TextHandler>,
    on_blur: Option<TextHandler>,
    _subscription: Subscription,
}

pub(crate) fn use_text<M: InputModeKind>(
    key: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<InputBaseState<M>>) -> InputBaseState<M>,
) -> Entity<TextHolder<M>> {
    window.use_keyed_state(key.into(), cx, |window, cx| {
        let state = cx.new(|cx| build(window, cx));
        let subscription = cx.subscribe_in(
            &state,
            window,
            |holder: &mut TextHolder<M>, state, event: &InputEvent, window, cx| {
                let handler = match event {
                    InputEvent::Change => holder.on_change.clone(),
                    InputEvent::PressEnter { .. } => holder.on_submit.clone(),
                    InputEvent::Blur => holder.on_blur.clone(),
                    InputEvent::Focus => None,
                };
                if let Some(handler) = handler {
                    let value = state.read(cx).value();
                    handler(&value, window, cx);
                }
                // 重绘:焦点换边框颜色;受控值被父级拒绝时要退回去。
                cx.notify();
            },
        );
        TextHolder {
            initial: state.read(cx).value(),
            state,
            hovered: false,
            on_change: None,
            on_submit: None,
            on_blur: None,
            _subscription: subscription,
        }
    })
}

pub(crate) struct TextSync {
    pub value: Option<SharedString>,
    pub placeholder: SharedString,
    pub disabled: bool,
    pub read_only: bool,
    pub accessibility: InputAccessibility,
    pub on_change: Option<TextHandler>,
    pub on_submit: Option<TextHandler>,
    pub on_blur: Option<TextHandler>,
}

/// 把本帧的属性写进状态。
pub(crate) fn sync_text<M: InputModeKind>(
    holder: &Entity<TextHolder<M>>,
    sync: TextSync,
    window: &mut Window,
    cx: &mut App,
) {
    let style = editor_style(cx);
    let state = holder.update(cx, |holder, _| {
        holder.on_change = sync.on_change;
        holder.on_submit = sync.on_submit;
        holder.on_blur = sync.on_blur;
        holder.state.clone()
    });
    state.update(cx, |state, cx| {
        state.set_editor_style(style);
        state.set_accessibility(sync.accessibility);
        state.set_disabled(sync.disabled, cx);
        state.set_readonly(sync.read_only, cx);
        if *state.presentation().placeholder() != sync.placeholder {
            state.set_placeholder(sync.placeholder, window, cx);
        }
        // 组字中途换值会打断输入法。
        if let Some(value) = sync.value
            && !state.is_composing()
            && *state.text() != value.as_ref()
        {
            state.set_value(value, window, cx);
        }
    });
}

/// 编辑器挂着焦点句柄,框架按下即聚焦,不看禁用。在捕获阶段拦掉,禁用的框点不进去。
pub(crate) fn keep_unfocused(frame: InputBase) -> InputBase {
    frame.capture_any_mouse_down(|_, window, _| window.prevent_default())
}

pub(crate) fn set_hovered<M: InputModeKind>(
    holder: &Entity<TextHolder<M>>,
    hovered: bool,
    cx: &mut App,
) {
    holder.update(cx, |holder, cx| {
        holder.hovered = hovered;
        cx.notify();
    });
}

/// 选区底色是强调色,浅色 25%、深色 40%;其余跟随主题。
pub(crate) fn editor_style(cx: &App) -> InputEditorStyle {
    let theme = cx.zx();
    InputEditorStyle {
        selection: color_alpha(theme.accent(), if theme.is_dark() { 0.4 } else { 0.25 }),
        ..Default::default()
    }
}

/// 文本框的(边框色, 底色)。聚焦盖过 `invalid` 和悬停。在组件自己的 id 作用域里调用。
pub(crate) fn field_colors(
    hovered: bool,
    focused: bool,
    invalid: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, Hsla) {
    let colors = cx.zx().colors();
    let border = if focused {
        color_alpha(colors.foreground, 0.4)
    } else if invalid {
        color_alpha(colors.destructive, 0.5)
    } else {
        color(colors.border)
    };
    let fill = if hovered && !focused {
        color(colors.hover)
    } else {
        color_alpha(colors.hover, 0.)
    };
    (
        ease("zx-text-border", border, Tier::Fast, window, cx),
        ease("zx-text-fill", fill, Tier::Fast, window, cx),
    )
}

// ------------------------------------------------------------------------------------------------
// 步进

/// `x` 的小数位数;`0.1 + 0.2` 这类浮点尾巴按误差处理。
pub(crate) fn decimals_of(x: f64) -> usize {
    (0..15)
        .find(|&places| (x - round_to(x, places)).abs() <= x.abs() * 1e-12)
        .unwrap_or(15)
}

pub(crate) fn round_to(x: f64, places: usize) -> f64 {
    let rounded: f64 = format!("{x:.places$}").parse().unwrap_or(x);
    // 去掉 `-0`。
    rounded + 0.0
}

/// 沿 `base + n * amount` 的网格朝 `direction`(±1)走一格;不在网格上时先对齐到那个方向的下一格。
pub(crate) fn step_on_grid(from: f64, direction: f64, amount: f64, base: f64) -> f64 {
    let k = (from - base) / amount;
    let n = if direction > 0. {
        (k + 1e-9).floor() + 1.
    } else {
        (k - 1e-9).ceil() - 1.
    };
    round_to(base + n * amount, decimals_of(amount).max(decimals_of(base)))
}

#[derive(Clone, Copy)]
struct StepRange {
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    base: Option<f64>,
}

fn parse_finite(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|value: &f64| value.is_finite())
}

/// 语义同原生 `stepUp()` / `stepDown()`;不该变时返回 `None`。
fn step_input(value: &str, range: StepRange, direction: f64) -> Option<String> {
    let StepRange {
        min,
        max,
        step,
        base,
    } = range;
    if let (Some(min), Some(max)) = (min, max)
        && min > max
    {
        return None;
    }
    let amount = step.filter(|step| *step > 0.).unwrap_or(1.);
    let origin = min.or(base).unwrap_or(0.);
    let current = parse_finite(value);
    let from = current.unwrap_or(0.);
    let mut next = match step {
        None => round_to(from + direction, decimals_of(from)),
        Some(_) => step_on_grid(from, direction, amount, origin),
    };
    if let Some(min) = min
        && next < min
    {
        next = min;
    }
    if let Some(max) = max
        && next > max
    {
        next = match step {
            None => max,
            Some(_) => round_to(
                origin + ((max - origin) / amount + 1e-9).floor() * amount,
                decimals_of(amount),
            ),
        };
    }
    // 与原生一致:超出范围的值不会被反方向拉回来。
    if current.is_some_and(|current| {
        if direction > 0. {
            next < current
        } else {
            next > current
        }
    }) {
        return None;
    }
    let text = next.to_string();
    (text != value).then_some(text)
}

/// 打字途中允许的数字写法,同原生 `number` 输入框能敲出的字符。
fn partial_number(text: &str) -> bool {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (text, None),
    };
    let digits = mantissa.strip_prefix(['-', '+']).unwrap_or(mantissa);
    let mut dots = 0;
    if !digits.chars().all(|c| {
        dots += usize::from(c == '.');
        c.is_ascii_digit() || (c == '.' && dots == 1)
    }) {
        return false;
    }
    exponent.is_none_or(|exponent| {
        digits.chars().any(|c| c.is_ascii_digit())
            && exponent
                .strip_prefix(['-', '+'])
                .unwrap_or(exponent)
                .chars()
                .all(|c| c.is_ascii_digit())
    })
}
