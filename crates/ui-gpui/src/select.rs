//! `Select`:从一组选项里选一个的表单控件。手感记录见 `components/select/craft.md`;
//! 弹层、行、高亮与选中背景是 `menu.rs` 的。
//!
//! ```ignore
//! Select::new("fruit")
//!     .on_value_change(|value, _, _| {})
//!     .child(SelectTrigger::new().aria_label("Fruit").placeholder("Pick a fruit"))
//!     .child(SelectContent::new().child(SelectItem::new("apple", "Apple")))
//! ```

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Align, Placement, Select as BaseSelect};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, KeyDownEvent, Role, SharedString, StyleRefinement, Task,
    Window, div, px,
};

use crate::field::field_control;
use crate::glyphs::{Glyph, glyph};
use crate::input::TextHandler;
use crate::menu::{
    self, CloseReason, DragGuard, Ends, Entry, Initial, ListOptions, MenuEntry, MenuIcon,
    MenuItem, MenuState, PanelSpec, Placing, SIDE_OFFSET, Shield, TriggerOptions, Typeahead,
};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};

/// 以下是交互时限,不是动效时长:选中后弹层停这么久,让勾画完、背景滑到新行。
const CLOSE_DELAY: Duration = Duration::from_millis(300);
/// 拖选:未选行要纵向移动过这么远,或打开超过 `DRAG_GUARD`;已选行只认后者。
const DRAG_DISTANCE: f32 = 8.0;
const DRAG_GUARD: Duration = Duration::from_millis(400);
const MAX_HEIGHT: f32 = 300.0;

/// 触发器与字段外框的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectVariant {
    #[default]
    Bordered,
    Borderless,
}

/// 字段外观的触发器。用样式方法设外框宽度。
#[derive(Default)]
pub struct SelectTrigger {
    variant: SelectVariant,
    placeholder: Option<SharedString>,
    icon: Option<MenuIcon>,
    error: Option<SharedString>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl SelectTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: SelectVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 没选时的文字,默认 `Select…`。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// 前置图标;选中项自己带图标时换成它的。
    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 红色边框,下方显示这行文字。
    pub fn error(mut self, error: impl Into<Option<SharedString>>) -> Self {
        self.error = error.into();
        self
    }

    /// 可访问名称。没有 `FieldLabel` 指向它时要给。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for SelectTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 一个选项。`value` 在整个 `Select` 里唯一。
pub struct SelectItem {
    value: SharedString,
    label: SharedString,
    icon: Option<MenuIcon>,
    disabled: bool,
}

impl SelectItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// 分组标题,同时是分组的可访问名称。
pub struct SelectLabel(SharedString);

impl SelectLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

/// 分组之间的分隔线。
pub struct SelectSeparator;

/// 一组选项。
#[derive(Default)]
pub struct SelectGroup {
    label: Option<SharedString>,
    parts: Vec<SelectPart>,
}

impl SelectGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, part: impl Into<SelectPart>) -> Self {
        match part.into() {
            SelectPart::Label(label) => {
                self.label = Some(label.0.clone());
                self.parts.push(SelectPart::Label(label));
            }
            part => self.parts.push(part),
        }
        self
    }

    pub fn children(mut self, parts: impl IntoIterator<Item = impl Into<SelectPart>>) -> Self {
        for part in parts {
            self = self.child(part);
        }
        self
    }
}

/// [`SelectContent`] 与 [`SelectGroup`] 的子部件。
pub enum SelectPart {
    Item(SelectItem),
    Group(SelectGroup),
    Label(SelectLabel),
    Separator,
}

impl From<SelectItem> for SelectPart {
    fn from(item: SelectItem) -> Self {
        Self::Item(item)
    }
}

impl From<SelectGroup> for SelectPart {
    fn from(group: SelectGroup) -> Self {
        Self::Group(group)
    }
}

impl From<SelectLabel> for SelectPart {
    fn from(label: SelectLabel) -> Self {
        Self::Label(label)
    }
}

impl From<SelectSeparator> for SelectPart {
    fn from(_: SelectSeparator) -> Self {
        Self::Separator
    }
}

/// 弹层里的选项。
#[derive(Default)]
pub struct SelectContent {
    parts: Vec<SelectPart>,
}

impl SelectContent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, part: impl Into<SelectPart>) -> Self {
        self.parts.push(part.into());
        self
    }

    pub fn children(mut self, parts: impl IntoIterator<Item = impl Into<SelectPart>>) -> Self {
        self.parts.extend(parts.into_iter().map(Into::into));
        self
    }
}

/// [`Select`] 的子部件。
pub enum SelectSlot {
    Trigger(Box<SelectTrigger>),
    Content(SelectContent),
}

impl From<SelectTrigger> for SelectSlot {
    fn from(trigger: SelectTrigger) -> Self {
        Self::Trigger(Box::new(trigger))
    }
}

impl From<SelectContent> for SelectSlot {
    fn from(content: SelectContent) -> Self {
        Self::Content(content)
    }
}

/// 根。值是选项的 `value`,空串表示没选。
///
/// `id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    on_value_change: Option<TextHandler>,
    disabled: bool,
    size: Option<ZxSize>,
    trigger: Option<Box<SelectTrigger>>,
    content: SelectContent,
}

impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            on_value_change: None,
            disabled: false,
            size: None,
            trigger: None,
            content: SelectContent::default(),
        }
    }

    pub fn child(mut self, slot: impl Into<SelectSlot>) -> Self {
        match slot.into() {
            SelectSlot::Trigger(trigger) => self.trigger = Some(trigger),
            SelectSlot::Content(content) => self.content = content,
        }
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

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 固定触发器与行的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

struct State {
    value: SharedString,
    /// 选中后等着关弹层。
    closing: Option<Task<()>>,
    typeahead: Typeahead,
    hovered: bool,
}

/// 关闭态打字与触发器显示用的选项数据。
struct Choice {
    value: SharedString,
    label: SharedString,
    icon: Option<MenuIcon>,
    disabled: bool,
}

fn collect(parts: &[SelectPart], into: &mut Vec<Choice>) {
    for part in parts {
        match part {
            SelectPart::Item(item) => into.push(Choice {
                value: item.value.clone(),
                label: item.label.clone(),
                icon: item.icon.as_ref().and_then(MenuIcon::copy),
                disabled: item.disabled,
            }),
            SelectPart::Group(group) => collect(&group.parts, into),
            SelectPart::Label(_) | SelectPart::Separator => {}
        }
    }
}

/// 把选项部件换成菜单引擎的条目。
fn entries(parts: Vec<SelectPart>, current: &str, pick: &TextHandler) -> Vec<MenuEntry> {
    parts
        .into_iter()
        .map(|part| match part {
            SelectPart::Item(item) => {
                let pick = pick.clone();
                let value = item.value.clone();
                let mut row = MenuItem::new(item.value)
                    .label(item.label)
                    .checked(current == &*value)
                    .disabled(item.disabled)
                    .close_on_click(false)
                    .on_select(move |window, cx| pick(&value, window, cx));
                row.icon = item.icon;
                row.into()
            }
            SelectPart::Group(group) => MenuEntry(Entry::Section {
                label: group.label,
                entries: entries(group.parts, current, pick),
            }),
            SelectPart::Label(label) => {
                MenuEntry(Entry::Label(label.0.into_any_element()))
            }
            SelectPart::Separator => MenuEntry(Entry::Separator),
        })
        .collect()
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let Some(trigger) = self.trigger else {
            return div().into_any_element();
        };
        let default_value = self.default_value;
        let (menu, state) = window.with_id(self.id.clone(), |window| {
            let menu = window.use_keyed_state("zx-select-menu", cx, |window, cx| {
                MenuState::new(false, window, cx)
            });
            let state = window.use_keyed_state("zx-select", cx, |_, _| State {
                value: default_value,
                closing: None,
                typeahead: Typeahead::default(),
                hovered: false,
            });
            (menu, state)
        });
        let disabled = self.disabled;
        menu.update(cx, |menu, _| {
            menu.disabled = disabled;
            menu.drag_guard = Some(DragGuard {
                travel: px(DRAG_DISTANCE),
                after: DRAG_GUARD,
            });
            let state = state.downgrade();
            menu.on_open_change = Some(Rc::new(move |open, _, cx| {
                // 任何方式的关闭都取消"选中后再关"的等待。
                if !open {
                    let _ = state.update(cx, |state, _| state.closing = None);
                }
            }));
        });
        let sample = menu::reconcile(&menu, window, cx);

        let controlled = self.value.is_some();
        let current = self.value.unwrap_or_else(|| state.read(cx).value.clone());
        let mut choices = Vec::new();
        collect(&self.content.parts, &mut choices);
        let choices = Rc::new(choices);
        let picked = choices.iter().position(|choice| choice.value == current);

        // 改值:相同的值不报。
        let change: TextHandler = Rc::new({
            let state = state.downgrade();
            let current = current.clone();
            let on_value_change = self.on_value_change;
            move |value: &str, window: &mut Window, cx: &mut App| {
                if current == value {
                    return;
                }
                if !controlled {
                    let _ = state.update(cx, |state, cx| {
                        state.value = SharedString::from(value.to_owned());
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_value_change {
                    handler(value, window, cx);
                }
            }
        });
        // 弹层里选中:值当帧改变,弹层停一会儿再关;期间改选重新计时。
        let pick: TextHandler = Rc::new({
            let (menu, state, change) = (menu.clone(), state.downgrade(), change.clone());
            move |value: &str, window: &mut Window, cx: &mut App| {
                change(value, window, cx);
                let menu = menu.clone();
                let task = menu::after(CLOSE_DELAY, window, cx, move |window, cx| {
                    menu::close(&menu, CloseReason::Select, window, cx);
                });
                let _ = state.update(cx, |state, _| state.closing = Some(task));
            }
        });

        let (focus, shown) = {
            let menu = menu.read(cx);
            (menu.trigger.clone(), menu.shown)
        };
        let weak_focus = focus.clone();
        let link = field_control(
            &self.id,
            &focus,
            false,
            move |window, cx| {
                if !disabled {
                    window.focus(&weak_focus, cx);
                }
            },
            window,
            cx,
        );
        let name = trigger.label.clone().or(link.label);
        let value_label = picked.map(|index| choices[index].label.clone());
        let element = trigger_box(
            &trigger,
            value_label.clone(),
            picked
                .and_then(|index| choices[index].icon.as_ref().and_then(MenuIcon::copy)),
            focus.is_focused(window) && !disabled,
            shown,
            disabled,
            &state,
            size,
            window,
            cx,
        );
        let base = BaseSelect::new(("zx-select-trigger", menu.entity_id()))
            .key_context("ZxSelect")
            .open(shown)
            .disabled(disabled)
            .focus_handle(&focus)
            .when_some(name.clone(), |base, name| base.accessibility_label(name))
            .when_some(value_label, |base, value| base.accessibility_value(value))
            .on_open_change({
                let menu = menu.clone();
                move |open, window, cx| {
                    if open {
                        menu::open(&menu, Initial::First, false, window, cx);
                    } else {
                        menu::close(&menu, CloseReason::Escape, window, cx);
                    }
                }
            })
            .w_full()
            .child(element);
        // 打开态打字由面板接手;关闭态直接改值。
        let typing = div()
            .id(("zx-select-description", menu.entity_id()))
            .flex()
            .flex_col()
            .w_full()
            .when_some(link.description, |d, description| {
                d.role(Role::Group).aria_description(description)
            })
            .child(base);
        let typing = div()
            .w_full()
            .on_key_down({
                let (state, choices, change) = (state.clone(), choices.clone(), change.clone());
                let focus = focus.clone();
                move |event: &KeyDownEvent, window, cx| {
                    if shown || disabled || !focus.is_focused(window) {
                        return;
                    }
                    let Some(typed) = menu::typed_text(&event.keystroke) else {
                        return;
                    };
                    let now = cx.background_executor().now();
                    // 没在匹配中时空格用来打开。
                    if typed == " " && !state.read(cx).typeahead.active(now) {
                        return;
                    }
                    cx.stop_propagation();
                    window.prevent_default();
                    let target = state.update(cx, |state, _| {
                        state.typeahead.matching(
                            typed,
                            now,
                            picked,
                            choices.iter().map(|c| (&*c.label, c.disabled)),
                        )
                    });
                    if let Some(index) = target {
                        change(&choices[index].value, window, cx);
                    }
                }
            })
            .child(typing);

        let mut area = menu::trigger_area(
            &menu,
            typing.into_any_element(),
            TriggerOptions {
                open_on_hover: false,
                delay: Duration::ZERO,
                close_delay: Duration::ZERO,
            },
            cx,
        )
        .w_full()
        // 纵向排:里面那层跟着拉满,触发器的 `w_full` 才有宽可撑。
        .flex_col();
        if !sample.mounted && !shown {
            state.update(cx, |state, _| state.closing = None);
        }
        if sample.mounted {
            let anchor = menu.read(cx).trigger_bounds.get();
            area = area.children(menu::popup(
                &menu,
                anchor,
                PanelSpec {
                    entries: entries(self.content.parts, &current, &pick),
                    multiple: false,
                    list: ListOptions {
                        listbox: true,
                        plain_weight: true,
                        initial_selected: true,
                        ring: true,
                        fit: true,
                        ends: Ends::Clamp,
                        ..ListOptions::default()
                    },
                },
                Placing {
                    side: Placement::Bottom,
                    align: Align::Start,
                    side_offset: px(SIDE_OFFSET),
                    collision_padding: px(0.),
                    width: Some(anchor.size.width),
                    label: name,
                    size,
                    max_height: Some(px(MAX_HEIGHT)),
                    shield: Shield::Full,
                },
                sample,
                window,
                cx,
            ));
        }

        let destructive = color(cx.zx().colors().destructive);
        let mut root = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .max_w_full()
            .min_w(px(match size {
                ZxSize::Default => 160.,
                ZxSize::Compact => 128.,
            }))
            .child(area)
            .children(trigger.error.map(|error| {
                div()
                    .mt(px(4.))
                    .pl(px(12.))
                    .zx_text(TextRole::Caption, size)
                    .text_color(destructive)
                    .child(error)
            }));
        gpui_kit::Refineable::refine(root.style(), &trigger.style);
        root.into_any_element()
    }
}

/// 触发器的外观:前置图标、当前项、下箭头。
#[allow(clippy::too_many_arguments)]
fn trigger_box(
    trigger: &SelectTrigger,
    value: Option<SharedString>,
    picked_icon: Option<MenuIcon>,
    focused: bool,
    open: bool,
    disabled: bool,
    state: &Entity<State>,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sizes = size.sizes();
    let touch = window.last_input_was_touch();
    let hovered = state.read(cx).hovered && !disabled && !touch;
    let theme = cx.zx();
    let colors = theme.colors();
    let radius = theme.radii().control;
    let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
    let ring = focused && window.last_input_was_keyboard();
    let border = if ring {
        color(colors.focus_ring)
    } else if trigger.error.is_some() {
        color(colors.destructive).opacity(0.5)
    } else if trigger.variant == SelectVariant::Borderless {
        color_alpha(colors.border, 0.)
    } else {
        color(colors.border)
    };
    let fill = if open {
        color(colors.active)
    } else if hovered {
        color(colors.hover)
    } else {
        color_alpha(colors.hover, 0.)
    };
    let ink = if hovered { foreground } else { muted };
    let id = |name: &'static str| ElementId::NamedInteger(name.into(), state.entity_id().as_u64());
    let border = ease(id("zx-select-border"), border, Tier::Fast, window, cx);
    let fill = ease(id("zx-select-fill"), fill, Tier::Fast, window, cx);
    let ink = ease(id("zx-select-ink"), ink, Tier::Fast, window, cx);
    let stroke = ease(
        id("zx-select-stroke"),
        if hovered { 2.0_f32 } else { 1.5 },
        Tier::Fast,
        window,
        cx,
    );
    let stroke = (stroke * 8.0).round() / 8.0;
    let icon_size = px(sizes.icon);
    // 选中项带图标时换成它的。
    let icon = picked_icon
        .or_else(|| trigger.icon.as_ref().and_then(MenuIcon::copy))
        .and_then(|icon| match icon {
            MenuIcon::Art(art) => Some(
                crate::icons::ZerxIcon::new(art)
                    .stroke_width(stroke)
                    .size(icon_size)
                    .into_any_element(),
            ),
            MenuIcon::Glyph(name) => Some(
                glyph(name)
                    .stroke_width(stroke)
                    .size(icon_size)
                    .into_any_element(),
            ),
            MenuIcon::Element(element) => Some(element),
        });
    let empty = value.is_none();
    let text = value.unwrap_or_else(|| {
        trigger
            .placeholder
            .clone()
            .unwrap_or_else(|| "Select…".into())
    });
    let hover = state.downgrade();
    div()
        .id(id("zx-select-box"))
        .debug_selector(|| "zx-select-trigger".into())
        .flex()
        .when(gpui_kit::base::LayoutDirection::global(cx).is_rtl(), |d| {
            d.flex_row_reverse()
        })
        .items_center()
        .w_full()
        .h(px(sizes.control))
        // 边框占 1px,内边距从外沿算。
        .px(px(sizes.pad_control - 1.))
        .gap(px(sizes.gap))
        .border_1()
        .border_color(border)
        .bg(fill)
        .rounded(px(radius))
        .zx_text(TextRole::Body, size)
        .zx_weight(Weight::Normal)
        .text_color(foreground)
        .when(!disabled, |d| d.cursor_pointer())
        .when(disabled, |d| d.opacity(0.5))
        .on_hover(move |over, _, cx| {
            let _ = hover.update(cx, |state, cx| {
                state.hovered = *over;
                cx.notify();
            });
        })
        .children(icon.map(|icon| div().flex_none().text_color(ink).child(icon)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .when(empty, |d| d.text_color(muted))
                .child(text),
        )
        .child(
            div().flex_none().text_color(ink).child(
                glyph(Glyph::ChevronDown)
                    .stroke_width(2.)
                    .size(icon_size),
            ),
        )
        .into_any_element()
}
