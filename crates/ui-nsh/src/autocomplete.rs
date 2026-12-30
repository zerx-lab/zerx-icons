//! Autocomplete:值就是输入的文字、建议只负责填进去的文本框,手感记录见
//! `components/autocomplete/craft.md`。
//!
//! 弹层与行同 [`crate::combobox`]。菜单的开合跟着「弹层实际渲染着」走(加载中不打开空框),
//! 使用者看到的打开状态另记一份。NSH 没有原生表单,`name` 只为接口一致。

use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes, input};
use nsh_core::prelude::*;

use crate::carousel_dots::JsFn;
use crate::combobox::{
    ListItemData, ListItemFields, anchor_min, arrow_keys, asked_filter, empty_state,
    held_while_closed, input_key, keep_asked, small_button,
};
use crate::glyphs::{Glyph, glyph_sized, glyph_with, stroke_scope};
use crate::input::{DIMMED, edge};
use crate::kbd::{KbdTone, keycaps};
use crate::menu::{Kind, Menu, Placing, RowConfig, popup, row, texts};
use crate::primitives::{Tier, color_transition, fade, spinner};
use crate::theme::{Size, color, current_size, palette, radius, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 加载超过这么久才显示转圈,快的响应不闪。
const SPINNER_DELAY: Duration = Duration::from_millis(150);

pub type AutocompleteItemData = ListItemData;

/// 过滤方式:默认按标签匹配并把前缀匹配排前;`null` 原样显示 `items`;或自定义函数。
#[derive(Debug, Clone, Default, PartialEq)]
pub enum AutocompleteFilter {
    #[default]
    Match,
    AsPassed,
    Custom(JsFn<(ListItemFields, String), bool>),
}

impl JsValue for AutocompleteFilter {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "{} | null",
            JsFn::<(ListItemFields, String), bool>::ts_type(types)
        )
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(match value.kind() {
            JsKind::Undefined => AutocompleteFilter::Match,
            JsKind::Null => AutocompleteFilter::AsPassed,
            _ => AutocompleteFilter::Custom(JsFn::from_js(value)?),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        None::<bool>.to_js(host)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Rows {
    items: Vec<ListItemData>,
    /// 被 `limit` 截掉的行数。
    hidden: u32,
}

/// 以查询开头的排最前、组内保持原顺序:首行总是行内补全正在补的那一项。
fn ranked(items: Vec<ListItemData>, needle: &str) -> Vec<ListItemData> {
    let mut contains = Vec::new();
    let mut starts: Vec<ListItemData> = Vec::with_capacity(items.len());
    for item in items {
        match item.label.to_lowercase().find(needle) {
            Some(0) => starts.push(item),
            Some(_) => contains.push(item),
            None => {}
        }
    }
    starts.append(&mut contains);
    starts
}

/// 标签能补全所输文字时给出剩下的部分。
fn rest_of(label: &str, text: &str) -> Option<SharedString> {
    let mut rest = label.chars();
    for typed in text.chars() {
        if !rest.next()?.to_lowercase().eq(typed.to_lowercase()) {
            return None;
        }
    }
    let rest = rest.as_str();
    (!text.is_empty() && !rest.is_empty()).then(|| rest.to_owned().into())
}

#[derive(Clone)]
struct AutoState {
    menu: Menu,
    items: Prop<Vec<ListItemData>>,
    value: Memo<SharedString>,
    set_value: Rc<dyn Fn(SharedString)>,
    /// 使用者看到的打开状态;弹层实际在不在是 `menu` 的开合。
    open: Memo<bool>,
    set_open: Rc<dyn Fn(bool)>,
    rows: Memo<Rows>,
    empty: Memo<bool>,
    inline: Prop<bool>,
    loading: Prop<bool>,
    disabled: Prop<bool>,
    input: ElementRef,
    focused: Signal<bool>,
    /// 控件的布局宽,弹层的最小宽([`anchor_min`])。
    width: Signal<f32>,
}

impl AutoState {
    /// 采纳一条建议:填入标签、关闭、焦点回输入框。
    fn pick(&self, label: SharedString) {
        (self.set_value)(label);
        (self.set_open)(false);
        self.input.focus();
    }

    /// 行内补全能补上的部分和补完后的整个标签:键盘高亮行,否则首行。
    fn completion(&self) -> Option<(SharedString, SharedString)> {
        if !self.inline.get() || !self.menu.is_open() {
            return None;
        }
        let at = self
            .menu
            .panel()
            .and_then(|panel| panel.lit_by_keyboard())
            .unwrap_or(0);
        let value = self.value.get();
        self.rows.with(|rows| {
            let item = rows.items.get(at).filter(|item| !item.disabled)?;
            rest_of(&item.label, &value).map(|rest| (rest, item.label.clone()))
        })
    }
}

fn auto_state() -> AutoState {
    use_context::<AutoState>().expect("Autocomplete 的部件要放在 <Autocomplete> 里")
}

/// The props of [`Autocomplete`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteProps {
    /// Suggestions. A string is both value and label.
    #[prop(default)]
    pub items: Prop<Vec<ListItemData>>,
    /// Controlled field text.
    pub value: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Replaces the built-in match and ranking; null shows items as passed, for async search.
    #[prop(default)]
    pub filter: Prop<AutocompleteFilter>,
    /// Most rows to show after ranking.
    pub limit: Prop<Option<u32>>,
    /// Draws the rest of the best match after the caret; Tab takes it.
    #[prop(default = true)]
    pub inline_complete: Prop<bool>,
    /// Results are on their way; the field shows a spinner.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Disables the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited from the ancestor setting.
    pub size: Prop<Option<Size>>,
    /// An AutocompleteInput and an AutocompleteContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of an [`Autocomplete`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutocompleteEvent {
    /// The text changes: every keystroke and every suggestion taken.
    ValueChange(SharedString),
    /// The popup opens or closes.
    OpenChange(bool),
}

/// A text field that suggests as you type.
#[component]
pub fn Autocomplete(
    props: AutocompleteProps,
    cx: Scope<AutocompleteEvent>,
) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());

    let own_value = signal(props.default_value.get_untracked());
    let source = props.value;
    let value = computed(move || source.get().unwrap_or_else(|| own_value.get()));
    let set_value: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        if next == value.get_untracked() {
            return;
        }
        if source.get_untracked().is_none() {
            own_value.set(next.clone());
        }
        cx.emit(AutocompleteEvent::ValueChange(next));
    });

    let own_open = signal(props.default_open.get_untracked());
    let controlled = props.open;
    let open = computed(move || controlled.get().unwrap_or_else(|| own_open.get()));
    let set_open: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if next == open.get_untracked() {
            return;
        }
        if controlled.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(AutocompleteEvent::OpenChange(next));
    });

    let shown = signal(false);
    let report = set_open.clone();
    let menu = Menu::root(
        Kind::Combo,
        Prop::from(computed(move || Some(shown.get()))),
        false,
        props.disabled,
        move |next| report(next),
    );
    provide_context(menu.clone());

    let (items, filter, limit, loading, disabled) = (
        props.items,
        props.filter,
        props.limit,
        props.loading,
        props.disabled,
    );
    let custom = computed(move || match filter.get() {
        AutocompleteFilter::Custom(call) => call,
        _ => JsFn::default(),
    });
    let asked = asked_filter(Prop::from(custom), items, move || value.get());
    let live_rows = computed(move || {
        let query = value.get();
        let needle = query.trim();
        let mut rows = items.get();
        if !needle.is_empty() {
            match filter.get() {
                AutocompleteFilter::Match => rows = ranked(rows, &needle.to_lowercase()),
                AutocompleteFilter::AsPassed => {}
                AutocompleteFilter::Custom(_) => keep_asked(&mut rows, needle, asked),
            }
        }
        let hidden = limit.get().map_or(0, |limit| {
            let hidden = rows.len().saturating_sub(limit as usize);
            rows.truncate(limit as usize);
            hidden as u32
        });
        Rows {
            items: rows,
            hidden,
        }
    });

    // 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动
    let empty = signal(false);
    let was_empty = stored(false);
    // 事件排队、在这一批更新之后才送到应用:晚一拍结算,应用在 `onValueChange` 里置的
    // `loading` 与新文字一起生效,弹层不会先按「没有结果」画一下
    effect(move || {
        open.get();
        disabled.get();
        value.with(|_| {});
        live_rows.with(|_| {});
        loading.get();
        spawn(async move {
            let wanted = open.get_untracked() && !disabled.get_untracked();
            let typed = value.with_untracked(|value| !value.trim().is_empty());
            let count = live_rows.with_untracked(|rows| rows.items.len());
            let loading = loading.get_untracked();
            let none = count == 0 && typed;
            let is_empty = none && (!loading || was_empty.get());
            if !loading {
                was_empty.replace(none);
            }
            empty.set(is_empty);
            shown.set(wanted && (count > 0 || is_empty || (loading && shown.get_untracked())));
        });
    });

    let rows = held_while_closed(&menu, live_rows);
    let live_empty = computed(move || empty.get());
    let empty = held_while_closed(&menu, live_empty);

    let focused = signal(false);
    // 遮挡层只在输入框持有焦点时铺:受控常开的静态示例不影响页面悬停
    let shield = menu.clone();
    effect(move || shield.set_shielded(focused.get()));

    provide_context(AutoState {
        menu,
        items,
        value,
        set_value,
        open,
        set_open,
        rows,
        empty,
        inline: props.inline_complete,
        loading,
        disabled,
        input: element_ref(),
        focused,
        width: signal(0.0),
    });
    view().flex_col().child(props.children)
}

/// The props of [`AutocompleteInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteInputProps {
    /// Icon at the start; it turns into the spinner while loading.
    pub icon: Prop<Option<Slot>>,
    /// Placeholder text.
    #[prop(default = "Search…".into())]
    pub placeholder: Prop<SharedString>,
    /// Tints the border in the destructive color.
    #[prop(default)]
    pub error: Prop<bool>,
    /// Shows a button that empties the field.
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Field name, for parity with the Web version.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Accessible name of the input.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Disables the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

fn compact() -> bool {
    current_size() == Size::Compact
}

/// 超过 [`SPINNER_DELAY`] 还在加载时为真。
fn delayed(loading: Prop<bool>) -> Signal<bool> {
    let spinning = signal(false);
    let timer = stored(None::<Spawned<()>>);
    effect(move || {
        if let Some(old) = timer.replace(None) {
            old.cancel();
        }
        if loading.get() {
            timer.replace(Some(set_timeout(SPINNER_DELAY, move || {
                spinning.set(true);
            })));
        } else {
            spinning.set(false);
        }
    });
    spinning
}

/// 透明度跟着 `on` 过渡。
fn shown_when(view: View, on: impl Fn() -> bool + 'static) -> View {
    let opacity = animated_value(if untracked(&on) { 1.0 } else { 0.0 });
    let view = view.bind_opacity(&opacity);
    effect(move || {
        fade(&opacity, if on() { 1.0 } else { 0.0 }, Tier::Fast);
    });
    view
}

/// 固定边长、内容居中的一格。
fn slot_box(side: impl Fn() -> f32 + Copy + 'static) -> View {
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(move || -> Length { px(side()).into() })
        .h(move || -> Length { px(side()).into() })
}

/// The text field.
#[component]
pub fn AutocompleteInput(props: AutocompleteInputProps) -> impl IntoElement {
    let state = auto_state();
    let menu = state.menu.clone();
    let (value, focused, input_ref) = (state.value, state.focused, state.input);
    let width = state.width;
    let control = element_ref();
    menu.set_anchor(control);
    let off = {
        let root = state.disabled;
        computed(move || root.get() || props.disabled.get())
    };
    let completion = {
        let state = state.clone();
        computed(move || state.completion())
    };
    // 插入点不在末尾时 → 是移动光标
    let caret = signal(None::<Selection>);

    arrow_keys(&menu, focused, || {});
    {
        let (live, pick) = (menu.clone(), menu.clone());
        let set_open = state.set_open.clone();
        input_key(
            focused,
            "enter",
            move || live.is_open(),
            move || match pick.panel() {
                // 没有高亮:保留所输文字,关闭
                Some(panel) if panel.highlight().active().is_some() => panel.activate_lit(),
                _ => set_open(false),
            },
        );
    }
    {
        let (live, state) = (state.clone(), state.clone());
        input_key(
            focused,
            "escape",
            move || live.open.get() || !live.value.with(|value| value.is_empty()),
            move || {
                if state.open.get_untracked() {
                    (state.set_open)(false);
                } else {
                    (state.set_value)(SharedString::default());
                }
            },
        );
    }
    let accept = {
        let state = state.clone();
        move || {
            if let Some((_, label)) = completion.get_untracked() {
                state.pick(label);
            }
        }
    };
    input_key(
        focused,
        "tab",
        move || completion.with(Option::is_some),
        accept.clone(),
    );
    let at_end = computed(move || {
        let length = value.with(|value| value.encode_utf16().count()) as u32;
        caret
            .get()
            .is_none_or(|caret| caret.start == length && caret.end == length)
    });
    input_key(
        focused,
        if nsh_core::element::layout_rtl() {
            "left"
        } else {
            "right"
        },
        move || completion.with(Option::is_some) && at_end.get(),
        accept,
    );

    let typed_state = state.clone();
    let typed_menu = menu.clone();
    let pressed = state.clone();
    let blurred = state.clone();
    let busy = state.loading;
    let editor = input()
        .element_ref(&input_ref)
        .h(move || -> Length { px(if compact() { 20.0 } else { 24.0 }).into() })
        .w_full()
        .min_w(px(0.0))
        .value(move || value.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        // 禁用时各平台的原生输入框仍可编辑,靠只读挡住
        .readonly(move || off.get())
        .disabled(move || off.get())
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .label(move || props.aria_label.get())
        .role(AccessibilityRole::Combobox)
        .accessibility_state({
            let menu = menu.clone();
            move || AccessibilityState {
                expanded: Some(menu.is_open()),
                busy: busy.get(),
                invalid: props.error.get(),
                ..Default::default()
            }
        })
        .accessibility_active_descendant({
            let menu = menu.clone();
            move || {
                menu.is_open()
                    .then(|| menu.panel().and_then(|panel| panel.lit_node()))
                    .flatten()
            }
        })
        .test_id("zx-autocomplete-input")
        .on_change(move |text: &str| {
            // 受控值回写不算输入
            if *text == *typed_state.value.get_untracked() {
                return;
            }
            // 打字清掉高亮
            if let Some(panel) = typed_menu.panel() {
                panel.highlight().set(None);
            }
            (typed_state.set_value)(text.to_owned().into());
            (typed_state.set_open)(true);
        })
        .on_selection_change(move |selection: &Selection| caret.set(Some(*selection)))
        .on_press(move |_: &PressEvent| (pressed.set_open)(true))
        .on_focus(move || focused.set(true))
        .on_blur(move || {
            focused.set(false);
            let state = blurred.clone();
            spawn(async move {
                if state.focused.try_get() == Some(false) {
                    (state.set_open)(false);
                }
            });
        });
    let editor = typed(editor, TextRole::Body, Weight::NORMAL);

    // 行内补全:看不见的已输文字把剩余部分顶到光标处;文字超出框宽时整个隐藏
    let area_width = signal(0.0_f32);
    let typed_width = signal(0.0_f32);
    let ghost = when(
        move || completion.with(Option::is_some),
        move || {
            typed(view(), TextRole::Body, Weight::NORMAL)
                .absolute()
                .inset(px(0.0))
                .flex_row()
                .items_center()
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .opacity(move || {
                    if typed_width.get() > area_width.get() + 0.5 {
                        0.0_f32
                    } else {
                        1.0
                    }
                })
                .child(
                    text(move || value.get())
                        .flex_shrink_0()
                        .opacity(0.0)
                        .whitespace_nowrap()
                        .on_layout(move |bounds: &Bounds<Points>| {
                            typed_width.set(bounds.size.width.0)
                        }),
                )
                .child(
                    text(move || {
                        completion
                            .get()
                            .map_or_else(SharedString::default, |(rest, _)| rest)
                    })
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(color(|p| p.muted_foreground)),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .ml(px(6.0))
                        .relative()
                        .top(px(-1.0))
                        .child(keycaps(|| vec!["Tab".into()], || KbdTone::Default)),
                )
        },
    );
    let area = view()
        .flex_1()
        .min_w(px(0.0))
        .flex_row()
        .relative()
        .on_layout(move |bounds: &Bounds<Points>| area_width.set(bounds.size.width.0))
        .child(editor)
        .child(ghost);

    let icon_side = move || if compact() { 14.0 } else { 16.0 };
    let spinning = delayed(state.loading);
    let stroke = stroke_scope();
    effect(move || {
        fade(&stroke, if focused.get() { 2.0 } else { 1.5 }, Tier::Fast);
    });
    let tint = move || -> AdaptiveColor {
        rgba(if focused.get() {
            palette().foreground
        } else {
            palette().muted_foreground
        })
        .into()
    };
    let leading = when(
        move || props.icon.get().is_some(),
        move || {
            slot_box(icon_side)
                .relative()
                .accessibility_elements_hidden(true)
                .child(shown_when(
                    slot_box(icon_side)
                        .text_color(tint)
                        .child(props.icon.place(|slot| slot)),
                    move || !spinning.get(),
                ))
                .child(shown_when(
                    slot_box(icon_side)
                        .absolute()
                        .inset(px(0.0))
                        .text_color(color(|p| p.muted_foreground))
                        .child(when(move || spinning.get(), move || spinner(icon_side))),
                    move || spinning.get(),
                ))
        },
    );
    let trailing_spinner = when(
        move || spinning.get() && props.icon.get().is_none(),
        move || {
            slot_box(icon_side)
                .accessibility_elements_hidden(true)
                .text_color(color(|p| p.muted_foreground))
                .child(spinner(icon_side))
        },
    );

    let hinted = {
        let menu = menu.clone();
        computed(move || {
            menu.is_open()
                && menu
                    .panel()
                    .is_some_and(|panel| panel.highlight().active().is_none())
        })
    };
    let hint = shown_when(
        slot_box(move || if compact() { 14.0 } else { 16.0 })
            .accessibility_elements_hidden(true)
            .text_color(color(|p| p.muted_foreground))
            .child(glyph_sized(
                Glyph::ArrowDown,
                move || if compact() { 12.0 } else { 13.0 },
                1.5,
            )),
        move || hinted.get(),
    );

    let clearable = computed(move || !value.with(|value| value.is_empty()));
    let clear_hovered = signal(false);
    let clear_state = state.clone();
    let clear = when(
        move || props.clearable.get(),
        move || {
            let state = clear_state.clone();
            small_button(
                move || if compact() { 20.0 } else { 24.0 },
                true,
                clear_hovered,
            )
            .opacity(move || if clearable.get() { 1.0_f32 } else { 0.0 })
            .pointer_events(move || {
                if clearable.get() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .hit_slop(EdgeInsets::all(px(2.0)))
            .role(AccessibilityRole::Button)
            .label(SharedString::from("Clear"))
            // 清除按钮是一个 Tab 停靠点,没内容可清时不是
            .focusable(move || clearable.get())
            .on_press(move |_: &PressEvent| {
                (state.set_value)(SharedString::default());
                state.input.focus();
            })
            .child(glyph_with(Glyph::Close, None, Some(1.5)))
        },
    );

    let hovered = signal(false);
    let box_menu = menu.clone();
    let opener = state.clone();
    let box_view = view()
        .element_ref(&control)
        .flex_row()
        .items_center()
        .focusable(false)
        .gap(move || -> Length { px(if compact() { 4.0 } else { 8.0 }).into() })
        .h(move || -> Length { px(if compact() { 28.0 } else { 36.0 }).into() })
        // 边框算进左右内边距
        .px(move || -> Length { px(if compact() { 9.0 } else { 11.0 }).into() })
        .rounded(radius(|r| r.control))
        .border_1()
        .border_color(move || -> AdaptiveColor {
            rgba(edge(&palette(), focused.get(), props.error.get())).into()
        })
        .cursor(Cursor::Text)
        .bg(move || -> AdaptiveColor {
            rgba(if hovered.get() && !focused.get() {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_layout(move |bounds: &Bounds<Points>| {
            width.set(bounds.size.width.0);
            box_menu.remeasure();
        })
        .on_press(move |_: &PressEvent| {
            opener.input.focus();
            (opener.set_open)(true);
        })
        .child(leading)
        .child(area)
        .child(hint)
        .child(trailing_spinner)
        .child(clear);

    view()
        .flex_col()
        .min_w(move || -> Length { px(if compact() { 128.0 } else { 160.0 }).into() })
        .max_w_full()
        .opacity(move || if off.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if off.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(color_transition(typed(box_view, TextRole::Body, Weight::NORMAL)))
}

/// The props of [`AutocompleteContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteContentProps {
    /// Preferred side of the anchor. Flips when it does not fit.
    #[prop(default = Placement::Bottom)]
    pub side: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap to the anchor in px.
    pub side_offset: Prop<Option<f32>>,
    /// Minimum distance kept from the window edge in px.
    #[prop(default)]
    pub collision_padding: Prop<f32>,
    /// Flip and shift to stay in view; false pins the popup to its side.
    #[prop(default = true)]
    pub avoid_collisions: Prop<bool>,
    /// AutocompleteList, AutocompleteEmpty, AutocompleteStatus.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The popup of an autocomplete.
#[component]
pub fn AutocompleteContent(props: AutocompleteContentProps) -> impl IntoElement {
    let state = auto_state();
    popup(
        state.menu,
        Prop::from(false),
        Placing {
            side: props.side,
            align: props.align,
            offset: props.side_offset,
            margin: props.collision_padding,
            avoid_collisions: props.avoid_collisions,
            width: anchor_min(state.width),
            ..Placing::default()
        },
        props.children,
    )
}

/// The props of [`AutocompleteList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteListProps {
    /// Optional custom row per match. Without it each row shows the item's icon and label.
    pub render_item: Prop<Option<Renderer<ListItemFields>>>,
}

/// One row per match.
#[component]
pub fn AutocompleteList(props: AutocompleteListProps) -> impl IntoElement {
    let state = auto_state();
    let rows = state.rows;
    view().flex_col().gap(px(2.0)).child(dynamic(move || {
        // 一份子节点换到新弹层时实例不重建,所以行跟着面板建、跟着面板拆
        let Some(panel) = state.menu.panel() else {
            return Vec::new();
        };
        provide_context(panel);
        let Rows { items, .. } = rows.get();
        let render = props.render_item.get();
        untracked(|| {
            items
                .into_iter()
                .map(|item| match &render {
                    Some(render) => render
                        .render(item.value.clone(), ListItemFields::from(&item))
                        .into_element(),
                    None => item_row(&state, item.value, None, None, Prop::from(false))
                        .into_element(),
                })
                .collect::<Vec<_>>()
        })
    }))
}

fn item_row(
    state: &AutoState,
    value: SharedString,
    icon: Option<Prop<Option<Slot>>>,
    body: Option<AnyElement>,
    disabled: Prop<bool>,
) -> View {
    let items = state.items;
    let item = {
        let value = value.clone();
        computed(move || items.with(|items| items.iter().find(|i| i.value == value).cloned()))
    };
    let label = computed(move || item.get().map_or_else(|| value.clone(), |item| item.label));
    let query = state.value;
    let body = body.unwrap_or_else(|| {
        matched(move || label.get(), move || query.get()).into_element()
    });
    let picked = state.clone();
    row(RowConfig {
        label: Prop::from(label),
        icon: icon.unwrap_or_else(|| Prop::from(None)),
        glyph: Prop::from(computed(move || item.get().map(|i| i.icon).unwrap_or_default())),
        leading: Prop::from(None),
        disabled: Prop::from(computed(move || {
            disabled.get() || item.get().is_some_and(|item| item.disabled)
        })),
        destructive: Prop::from(false),
        checked: Prop::from(None),
        shortcut: Prop::default(),
        close_on_click: Prop::from(Some(false)),
        sub: None,
        on_select: Rc::new(move || picked.pick(label.get_untracked())),
        body: Some(body),
        // 行尾固定的按键槽:只在高亮行露出回车图标,行宽不变
        trailing: Some(Box::new(|lit| {
            shown_when(
                slot_box(move || if compact() { 14.0 } else { 16.0 })
                    .accessibility_elements_hidden(true)
                    .text_color(color(|p| p.muted_foreground))
                    .child(glyph_sized(
                        Glyph::CornerDownLeft,
                        move || if compact() { 12.0 } else { 13.0 },
                        1.5,
                    )),
                move || lit.get(),
            )
            .into_element()
        })),
    })
}

/// The props of [`AutocompleteItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteItemProps {
    /// Value of the matched item.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Icon before the content.
    pub icon: Prop<Option<Slot>>,
    /// Cannot be picked.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Row content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row, for `renderItem`.
#[component]
pub fn AutocompleteItem(props: AutocompleteItemProps) -> impl IntoElement {
    let state = auto_state();
    let custom = !props.children.get_untracked().is_empty();
    item_row(
        &state,
        props.value.get_untracked(),
        Some(props.icon),
        custom.then(|| texts(props.children).flex_1().justify_start().into_element()),
        props.disabled,
    )
}

/// 标签里命中查询的第一段:`(前, 命中, 后)`;没命中时命中段是空串。
fn split_match<'a>(text: &'a str, query: &str) -> (&'a str, &'a str, &'a str) {
    let needle = query.trim().to_lowercase();
    let found = (!needle.is_empty())
        .then(|| {
            // 按原文的字符边界找,大小写转换可能改变字节长度
            text.char_indices().find_map(|(start, _)| {
                let mut wanted = needle.chars();
                for (offset, c) in text[start..].char_indices() {
                    for lower in c.to_lowercase() {
                        if wanted.next() != Some(lower) {
                            return None;
                        }
                    }
                    if wanted.as_str().is_empty() {
                        return Some((start, start + offset + c.len_utf8()));
                    }
                }
                None
            })
        })
        .flatten();
    match found {
        Some((start, end)) => (&text[..start], &text[start..end], &text[end..]),
        None => (text, "", ""),
    }
}

fn matched(
    label: impl Fn() -> SharedString + 'static,
    query: impl Fn() -> SharedString + 'static,
) -> AnyElement {
    dynamic(move || {
        let (label, query) = (label(), query());
        let (before, hit, after) = split_match(&label, &query);
        let line = text(SharedString::from(before.to_owned()))
            .min_w(px(0.0))
            .truncate();
        if hit.is_empty() {
            return line;
        }
        let weight = Weight::SEMIBOLD;
        line.child(
            text(SharedString::from(hit.to_owned()))
                .font_weight(FontWeight(weight.wght as u16))
                .font_variation_settings(SharedString::from(format!("\"opsz\" {}", weight.opsz)))
                .text_color(color(|p| p.foreground)),
        )
        .child(text(SharedString::from(after.to_owned())))
    })
}

/// The props of [`AutocompleteMatch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteMatchProps {
    /// The label to draw.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Its first occurrence is drawn heavier.
    #[prop(default)]
    pub query: Prop<SharedString>,
}

/// A label with the typed part drawn heavier.
#[component]
pub fn AutocompleteMatch(props: AutocompleteMatchProps) -> impl IntoElement {
    view()
        .flex_row()
        .min_w(px(0.0))
        .child(matched(
            move || props.text.get(),
            move || props.query.get(),
        ))
}

/// The props of [`AutocompleteEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteEmptyProps {
    /// Shown when a non-empty query matches nothing and nothing is loading.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The message of an empty list.
#[component]
pub fn AutocompleteEmpty(props: AutocompleteEmptyProps) -> impl IntoElement {
    let state = auto_state();
    let children = props.children;
    empty_state(state.menu, state.empty, move || {
        vec![texts(children).into_element()]
    })
}

/// The props of [`AutocompleteStatus`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutocompleteStatusProps {
    /// Shown with a small spinner while loading.
    pub loading_label: Prop<Option<SharedString>>,
    /// Text for the rows cut by `limit`; "N more" by default.
    #[prop(default)]
    pub more_label: Prop<JsFn<u32, String>>,
    /// Replaces the built-in status text.
    #[prop(default)]
    pub children: Prop<Children>,
}

fn status_line(content: Vec<AnyElement>) -> View {
    typed(view(), TextRole::Caption, Weight::NORMAL)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.0))
        .pt(px(4.0))
        .pb(move || -> Length { px(if compact() { 8.0 } else { 10.0 }).into() })
        .px(move || -> Length { px(if compact() { 12.0 } else { 14.0 }).into() })
        // 状态行自带内边距,抵掉列表的 4px
        .mx(px(-4.0))
        .mb(px(-4.0))
        .text_color(color(|p| p.muted_foreground))
        .role(AccessibilityRole::Status)
        .children(content)
}

/// The line under the list: what is loading, or how many rows `limit` cut.
#[component]
pub fn AutocompleteStatus(props: AutocompleteStatusProps) -> impl IntoElement {
    let state = auto_state();
    let rows = state.rows;
    let hidden = computed(move || rows.with(|rows| rows.hidden));
    let loading = state.loading;
    let (children, loading_label, more_label) =
        (props.children, props.loading_label, props.more_label);
    view().flex_col().child(dynamic(move || {
        if !children.get().is_empty() {
            return Some(status_line(vec![texts(children).into_element()]));
        }
        if loading.get() && loading_label.get().is_some() {
            return Some(status_line(vec![
                slot_box(|| 12.0).child(spinner(|| 12.0)).into_element(),
                text(move || loading_label.get().unwrap_or_default()).into_element(),
            ]));
        }
        let count = hidden.get();
        if count == 0 {
            return None;
        }
        let label = signal(SharedString::from(format!("{count} more")));
        more_label.get().request(count, move |text| {
            label.try_set(text.into());
        });
        Some(status_line(vec![text(label).into_element()]))
    }))
}
