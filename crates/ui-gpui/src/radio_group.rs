//! `RadioGroup` / `RadioItem`:单选行,选中底色从旧行滑到新行。
//! 手感记录见 `components/radio-group/craft.md`;roving tabindex、方向键与语义来自
//! `gpui_kit::base::RadioGroup` / `Radio`。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::{Radio as BaseRadio, RadioGroup as BaseRadioGroup};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::primitives::{Group, Highlight, Indicator, TextExt as _, TextRole, Tier, ease, timed};
use crate::selection::{child_id, focus_ring_layer, measure, trimmed_padding, weighted_text};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};
use crate::tokens::{Curve, Spring, Timing};

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// 组里的一行。
pub struct RadioItem {
    value: SharedString,
    label: Option<SharedString>,
}

impl RadioItem {
    /// 选中这一行时组的取值,组内唯一。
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

/// 单选组。
///
/// ```ignore
/// RadioGroup::new("digest")
///     .aria_label("Digest frequency")
///     .default_value("daily")
///     .child(RadioItem::new("daily").label("Daily"))
/// ```
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    size: Option<ZxSize>,
    aria_label: Option<SharedString>,
    items: Vec<RadioItem>,
    on_value_change: Option<ChangeHandler>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            size: None,
            aria_label: None,
            items: Vec::new(),
            on_value_change: None,
        }
    }

    /// 受控的选中项。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 非受控时初始选中的项;不传则没有选中项。
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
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

    pub fn child(mut self, item: RadioItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = RadioItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 点击或键盘改变选中项时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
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
    value: Option<SharedString>,
    slots: HashMap<SharedString, Slot>,
    lit: Option<usize>,
}

impl RenderOnce for RadioGroup {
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
        let state = window.use_keyed_state(child_id(&id, "zx-radio-group"), cx, |_, _| State {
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

        let focused = slots.iter().position(|slot| slot.focus.is_focused(window));
        let keyboard = window.last_input_was_keyboard();
        let lit = focused.filter(|_| keyboard);
        if state.read(cx).lit != lit {
            state.update(cx, |state, _| state.lit = lit);
            group.set_active(lit, cx);
        }

        let current = value.clone().or_else(|| state.read(cx).value.clone());
        let values: Rc<[SharedString]> = items.iter().map(|item| item.value.clone()).collect();
        let select: Select = Rc::new({
            let (state, values) = (state.clone(), values.clone());
            move |index, window, cx| {
                let Some(next) = values.get(index) else {
                    return;
                };
                let now = value.clone().or_else(|| state.read(cx).value.clone());
                if now.as_ref() == Some(next) {
                    return;
                }
                if value.is_none() {
                    state.update(cx, |state, cx| {
                        state.value = Some(next.clone());
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_value_change {
                    handler(next.clone(), window, cx);
                }
            }
        });

        let zx = resolve_size(size, cx);
        let active = color(cx.zx().colors().active);
        let count = items.len();
        let rows: Vec<_> = items
            .into_iter()
            .zip(&slots)
            .enumerate()
            .map(|(index, (item, slot))| {
                let checked = current.as_ref() == Some(&item.value);
                let lit = group.active(cx) == Some(index) || focused == Some(index);
                let row = row(
                    child_id(&id, item.value.clone()),
                    item,
                    slot,
                    (index, count),
                    checked,
                    lit,
                    select.clone(),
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
            .indicator(Indicator::fill().color(active).instant())
            .highlight(Highlight::new().over_selected().glide_selected())
            .on_gap_click({
                let select = select.clone();
                move |index, window, cx| select(index, window, cx)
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

        BaseRadioGroup::new(child_id(&id, "zx-radios"))
            .when_some(aria_label, |this, label| this.aria_label(label))
            .w(px(288.))
            .max_w_full()
            // base 只处理方向键;Home / End 到首末项并选中。
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() || slots.is_empty() {
                    return;
                }
                let next = match event.keystroke.key.as_str() {
                    "home" => 0,
                    "end" => slots.len() - 1,
                    _ => return,
                };
                window.focus(&slots[next].focus, cx);
                window.prevent_default();
                cx.stop_propagation();
                select(next, window, cx);
            })
            .child(container)
    }
}

/// 圆点画出了多少:出现走 `fast` 弹簧,离开更快,视线跟着新选中的那一项走。
fn dot_progress(id: ElementId, shown: bool, window: &mut Window, cx: &mut App) -> f32 {
    let timing = if shown {
        let spring = Spring::FAST;
        Timing {
            duration: spring.duration,
            curve: Curve::Spring {
                bounce: spring.bounce,
                stiffness: spring.stiffness,
                damping: spring.damping,
            },
        }
    } else {
        Timing::RETRACT
    };
    timed(id, if shown { 1.0 } else { 0.0 }, timing, window, cx)
}

#[allow(clippy::too_many_arguments)]
fn row(
    id: ElementId,
    item: RadioItem,
    slot: &Slot,
    (index, count): (usize, usize),
    checked: bool,
    lit: bool,
    select: Select,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sizes = size.sizes();
    let (side, dot) = match size {
        ZxSize::Default => (16.0, 8.0),
        ZxSize::Compact => (14.0, 7.0),
    };
    let palette = cx.zx().colors();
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
    let progress = dot_progress(child_id(&id, "zx-dot"), checked, window, cx).max(0.0);
    let scale = if cx.reduce_motion() {
        1.0
    } else {
        0.3 + 0.7 * progress
    };
    let diameter = dot * scale;
    let body = sizes.body;
    let label = item.label.unwrap_or(item.value);

    let selector = format!("zx-radio-{label}");
    BaseRadio::new(id)
        .debug_selector(move || selector)
        .checked(checked)
        .track_focus(&slot.focus)
        .accessibility_label(label.clone())
        .set_position(index + 1, count)
        .on_change(move |_, _, window, cx| select(index, window, cx))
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
                        .rounded_full(),
                )
                .when(progress > 0.0, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px((side - diameter) / 2.0))
                            .left(px((side - diameter) / 2.0))
                            .size(px(diameter))
                            .rounded_full()
                            .bg(foreground)
                            .opacity(progress.min(1.0)),
                    )
                }),
        )
        .child(
            weighted_text(label, checked)
                .zx_text(TextRole::Body, size)
                .text_color(ink),
        )
        .into_any_element()
}
