//! `CheckboxGroup` / `CheckboxItem`:一组复选行,相邻的选中项合并成一整块底色。
//! 手感记录见 `components/checkbox-group/craft.md`;每行的语义与焦点来自 `gpui_kit::base::Checkbox`。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::Checkbox as BaseCheckbox;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::checkbox::{check_mark, draw_progress};
use crate::primitives::{Group, Highlight, Merge, TextExt as _, TextRole, Tier, ease};
use crate::selection::{child_id, focus_ring_layer, measure, trimmed_padding, weighted_text};
use crate::theme::{ActiveZx as _, Radius, ZxSize, color, color_alpha, resolve_size};

type ChangeHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// 组里的一行。
pub struct CheckboxItem {
    value: SharedString,
    label: Option<SharedString>,
}

impl CheckboxItem {
    /// `value` 在组的取值里标识这一项,须唯一。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
        }
    }

    /// 行文字,也是可访问名称。不传时用 `value`。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// 复选行组。
///
/// ```ignore
/// CheckboxGroup::new("channels")
///     .aria_label("Notification channels")
///     .default_value(["email"])
///     .child(CheckboxItem::new("email").label("Email"))
/// ```
#[derive(IntoElement)]
pub struct CheckboxGroup {
    id: ElementId,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    size: Option<ZxSize>,
    aria_label: Option<SharedString>,
    items: Vec<CheckboxItem>,
    on_value_change: Option<ChangeHandler>,
}

impl CheckboxGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Vec::new(),
            size: None,
            aria_label: None,
            items: Vec::new(),
            on_value_change: None,
        }
    }

    /// 受控的已选项。
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// 非受控时初始选中的项。
    pub fn default_value(
        mut self,
        value: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn child(mut self, item: CheckboxItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = CheckboxItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 每次切换后调用,参数按行的顺序排列。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone)]
struct Slot {
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

struct State {
    value: Vec<SharedString>,
    slots: HashMap<SharedString, Slot>,
    /// 上一帧键盘焦点点亮的行。
    lit: Option<usize>,
}

impl RenderOnce for CheckboxGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            default_value,
            size,
            aria_label,
            items,
            on_value_change,
        } = self;
        let state = window.use_keyed_state(child_id(&id, "zx-checkbox-group"), cx, |_, _| State {
            value: default_value,
            slots: HashMap::new(),
            lit: None,
        });
        let slots: Vec<Slot> = state.update(cx, |state, cx| {
            items
                .iter()
                .map(|item| {
                    state
                        .slots
                        .entry(item.value.clone())
                        .or_insert_with(|| Slot {
                            focus: cx.focus_handle(),
                            bounds: Rc::default(),
                        })
                        .clone()
                })
                .collect()
        });
        let group = Group::new(child_id(&id, "zx-group"), window, cx);

        // 焦点与悬停高亮是同一个:键盘焦点移到哪,高亮就在哪。
        let focused = slots.iter().position(|slot| slot.focus.is_focused(window));
        let keyboard = window.last_input_was_keyboard();
        let lit = focused.filter(|_| keyboard);
        if state.read(cx).lit != lit {
            state.update(cx, |state, _| state.lit = lit);
            group.set_active(lit, cx);
        }

        let current = value.clone().unwrap_or_else(|| state.read(cx).value.clone());
        let values: Rc<[SharedString]> = items.iter().map(|item| item.value.clone()).collect();
        let toggle: Toggle = Rc::new({
            let (state, values) = (state.clone(), values.clone());
            move |index, window, cx| {
                toggle_value(
                    &state,
                    &values,
                    value.as_deref(),
                    index,
                    on_value_change.as_ref(),
                    window,
                    cx,
                )
            }
        });

        let zx = resolve_size(size, cx);
        let active = color(cx.zx().colors().active);
        let rows: Vec<_> = items
            .into_iter()
            .zip(&slots)
            .enumerate()
            .map(|(index, (item, slot))| {
                let checked = current.contains(&item.value);
                let lit = group.active(cx) == Some(index) || focused == Some(index);
                let row = row(
                    child_id(&id, item.value.clone()),
                    item,
                    slot,
                    checked,
                    lit,
                    index,
                    toggle.clone(),
                    zx,
                    window,
                    cx,
                );
                group.item(index, row).selected(checked)
            })
            .collect();

        let ring = focused
            .filter(|_| keyboard)
            .map(|index| (index, slots[index].bounds.clone()));
        let container = group
            .container()
            .highlight(Highlight::new().over_selected().glide_selected())
            .merge(Merge::new().color(active).instant())
            .on_gap_click({
                let toggle = toggle.clone();
                move |index, window, cx| toggle(index, window, cx)
            })
            .relative()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(rows)
            .child(focus_ring_layer(
                child_id(&id, "zx-ring"),
                ring,
                window,
                cx,
            ));

        div()
            .id(id)
            .role(Role::Group)
            .when_some(aria_label, |this, label| this.aria_label(label))
            .w(px(288.))
            .max_w_full()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let count = slots.len();
                let Some(current) = slots.iter().position(|slot| slot.focus.is_focused(window))
                else {
                    return;
                };
                let next = match event.keystroke.key.as_str() {
                    "down" => (current + 1) % count,
                    "up" => (current + count - 1) % count,
                    "home" => 0,
                    "end" => count - 1,
                    _ => return,
                };
                window.focus(&slots[next].focus, cx);
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(container)
    }
}

fn toggle_value(
    state: &Entity<State>,
    values: &[SharedString],
    controlled: Option<&[SharedString]>,
    index: usize,
    handler: Option<&ChangeHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(target) = values.get(index) else {
        return;
    };
    let current = controlled.unwrap_or_else(|| &state.read(cx).value);
    let next: Vec<SharedString> = values
        .iter()
        .filter(|value| current.contains(value) != (*value == target))
        .cloned()
        .collect();
    if controlled.is_none() {
        state.update(cx, |state, cx| {
            state.value = next.clone();
            cx.notify();
        });
    }
    if let Some(handler) = handler {
        handler(next, window, cx);
    }
}

#[allow(clippy::too_many_arguments)]
fn row(
    id: ElementId,
    item: CheckboxItem,
    slot: &Slot,
    checked: bool,
    lit: bool,
    index: usize,
    toggle: Toggle,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sizes = size.sizes();
    let (side, mark, radius) = match size {
        ZxSize::Default => (16.0, 18.0, 5.0),
        ZxSize::Compact => (14.0, 16.0, 4.0),
    };
    let theme = cx.zx();
    let radius = if theme.radius() == Radius::Sharp {
        0.0
    } else {
        radius
    };
    let palette = theme.colors();
    let foreground = color(palette.foreground);
    let border = if checked {
        color_alpha(palette.foreground, 0.0)
    } else if lit {
        color_alpha(palette.foreground, 0.4)
    } else {
        color(palette.border)
    };
    let ink = if checked || lit {
        foreground
    } else {
        color(palette.muted_foreground)
    };
    let border = ease(child_id(&id, "zx-border"), border, Tier::Fast, window, cx);
    let ink = ease(child_id(&id, "zx-ink"), ink, Tier::Fast, window, cx);
    let progress = draw_progress(child_id(&id, "zx-check"), checked, window, cx);
    let body = sizes.body;
    let label = item.label.unwrap_or(item.value);

    let selector = format!("zx-check-{label}");
    BaseCheckbox::new(id)
        .debug_selector(move || selector)
        .checked(checked)
        .track_focus(&slot.focus)
        .accessibility_label(label.clone())
        .relative()
        .flex()
        .when(gpui_kit::base::LayoutDirection::global(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        })
        .items_center()
        .gap(px(sizes.gap))
        .min_h(px(sizes.control))
        .px(px(sizes.pad_control))
        .py(px(trimmed_padding(
            match size {
                ZxSize::Default => 12.0,
                ZxSize::Compact => 8.0,
            },
            body.size,
            body.line_height,
        )))
        .cursor_pointer()
        .on_click({
            let toggle = toggle.clone();
            move |event, window, cx| {
                // 键盘在按下时切换,这里只认指针。
                if !matches!(event, ClickEvent::Keyboard(_)) {
                    toggle(index, window, cx);
                }
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            if (key == "space" || key == "enter") && !event.keystroke.modifiers.modified() {
                window.prevent_default();
                cx.stop_propagation();
                if !event.is_held {
                    toggle(index, window, cx);
                }
            }
        })
        .child(measure(slot.bounds.clone()))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .size(px(side))
                .child(
                    div()
                        .absolute()
                        .inset(px(0.))
                        .border(px(1.5))
                        .border_color(border)
                        .rounded(px(radius)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px((side - mark) / 2.0))
                        .left(px((side - mark) / 2.0))
                        .child(check_mark(
                            progress,
                            false,
                            cx.reduce_motion(),
                            foreground,
                            mark,
                        )),
                ),
        )
        .child(
            weighted_text(label, checked)
                .zx_text(TextRole::Body, size)
                .text_color(ink),
        )
        .into_any_element()
}
