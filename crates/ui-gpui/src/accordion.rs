//! `Accordion` / `AccordionGroup`:可展开的行。手感记录见 `components/accordion/craft.md`;
//! 触发行、标题与面板的语义来自 `gpui_kit::base::Accordion*`。

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui_kit::base::{
    AccordionHeader, AccordionPanel, AccordionTrigger as BaseTrigger, LayoutDirection,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement, Pixels, Refineable as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, px,
};

use crate::glyphs::{Glyph, glyph};
use crate::primitives::{
    Group, Highlight, TextExt as _, TextRole, Tier, collapse, ease, spring, timed,
};
use crate::selection::{child_id, focus_ring_layer, measure, weighted_text};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size, scoped};
use crate::tokens::{Curve, EASE_EXIT, Spring, Timing};

/// 同时能展开几项。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionType {
    #[default]
    Single,
    Multiple,
}

/// 展开项怎样着色:整行连同面板,或仅指针停在触发行时。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionHighlight {
    #[default]
    Item,
    Trigger,
}

type ChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// 触发行的文字。
pub struct AccordionTrigger(SharedString);

impl AccordionTrigger {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self(label.into())
    }
}

/// 展开后显示的内容。
#[derive(Default)]
pub struct AccordionContent(Vec<AnyElement>);

impl AccordionContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for AccordionContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

/// [`AccordionItem`] 的子部件。
pub enum AccordionPart {
    Trigger(AccordionTrigger),
    Content(AccordionContent),
}

impl From<AccordionTrigger> for AccordionPart {
    fn from(trigger: AccordionTrigger) -> Self {
        Self::Trigger(trigger)
    }
}

impl From<AccordionContent> for AccordionPart {
    fn from(content: AccordionContent) -> Self {
        Self::Content(content)
    }
}

/// 一行:一个触发行与一个内容区。
pub struct AccordionItem {
    value: SharedString,
    disabled: bool,
    highlight: AccordionHighlight,
    label: SharedString,
    content: Vec<AnyElement>,
}

impl AccordionItem {
    /// `value` 在同一个手风琴里唯一。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            highlight: AccordionHighlight::Item,
            label: SharedString::default(),
            content: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 只在独立使用时生效;分组里以组的设置为准。
    pub fn highlight(mut self, highlight: AccordionHighlight) -> Self {
        self.highlight = highlight;
        self
    }

    pub fn child(mut self, part: impl Into<AccordionPart>) -> Self {
        match part.into() {
            AccordionPart::Trigger(trigger) => self.label = trigger.0,
            AccordionPart::Content(content) => self.content = content.0,
        }
        self
    }
}

/// 可展开的行,每行各自悬停。整组共用高亮与焦点环用 [`AccordionGroup`]。
///
/// ```ignore
/// Accordion::new("faq").child(
///     AccordionItem::new("shipping")
///         .child(AccordionTrigger::new("Shipping"))
///         .child(AccordionContent::new().child("Orders leave the same day.")),
/// )
/// ```
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    grouped: bool,
    kind: AccordionType,
    collapsible: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    on_value_change: Option<ChangeHandler>,
    highlight: AccordionHighlight,
    size: Option<ZxSize>,
    style: StyleRefinement,
    items: Vec<AccordionItem>,
}

/// 整组共用一个悬停高亮与焦点环的 [`Accordion`]。
pub struct AccordionGroup;

impl AccordionGroup {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> Accordion {
        Accordion {
            grouped: true,
            ..Accordion::new(id)
        }
    }
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            grouped: false,
            kind: AccordionType::Single,
            collapsible: true,
            value: None,
            default_value: Vec::new(),
            on_value_change: None,
            highlight: AccordionHighlight::Item,
            size: None,
            style: StyleRefinement::default(),
            items: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: AccordionType) -> Self {
        self.kind = kind;
        self
    }

    /// `Single` 下能否收起已展开的项,默认能。
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// 受控的展开项。
    pub fn value<S: Into<SharedString>>(mut self, value: impl IntoIterator<Item = S>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// 非受控时初始展开的项。
    pub fn default_value<S: Into<SharedString>>(
        mut self,
        value: impl IntoIterator<Item = S>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
        self
    }

    /// 展开项改变时调用,参数是新的全部展开项(`Single` 下至多一个)。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 分组里展开项的着色方式。
    pub fn highlight(mut self, highlight: AccordionHighlight) -> Self {
        self.highlight = highlight;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn child(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for Accordion {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 点某一项之后的展开项;`None` 表示不变。
fn toggled(
    open: &[SharedString],
    value: &SharedString,
    kind: AccordionType,
    collapsible: bool,
) -> Option<Vec<SharedString>> {
    let opened = open.contains(value);
    match kind {
        AccordionType::Multiple if opened => {
            Some(open.iter().filter(|v| *v != value).cloned().collect())
        }
        AccordionType::Multiple => Some(open.iter().chain([value]).cloned().collect()),
        AccordionType::Single if !opened => Some(vec![value.clone()]),
        AccordionType::Single => collapsible.then(Vec::new),
    }
}

#[derive(Clone)]
struct Slot {
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

#[derive(Default)]
struct State {
    open: Vec<SharedString>,
    slots: HashMap<SharedString, Slot>,
    hovered: HashSet<SharedString>,
    /// 上一帧键盘焦点所在的行。
    lit: Option<usize>,
}

/// 尺寸档对应的内边距与间距。
struct Metrics {
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    pad_bottom: f32,
}

impl Metrics {
    fn of(size: ZxSize) -> Self {
        match size {
            ZxSize::Default => Self {
                pad_x: 12.0,
                pad_y: 8.0,
                gap: 8.0,
                pad_bottom: 12.0,
            },
            ZxSize::Compact => Self {
                pad_x: 10.0,
                pad_y: 4.0,
                gap: 4.0,
                pad_bottom: 10.0,
            },
        }
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            grouped,
            kind,
            collapsible,
            value,
            default_value,
            on_value_change,
            highlight,
            size,
            style,
            items,
        } = self;
        let state = window.use_keyed_state(child_id(&id, "zx-accordion"), cx, |_, _| State {
            open: default_value,
            ..State::default()
        });
        let controlled = value.is_some();
        let open: Rc<[SharedString]> = value
            .unwrap_or_else(|| state.read(cx).open.clone())
            .into();
        let zx = resolve_size(size, cx);

        let slots: Vec<Slot> = state.update(cx, |state, cx| {
            items
                .iter()
                .map(|item| {
                    let slot = state
                        .slots
                        .entry(item.value.clone())
                        .or_insert_with(|| Slot {
                            focus: cx.focus_handle(),
                            bounds: Rc::default(),
                        });
                    slot.focus = slot.focus.clone().tab_stop(!item.disabled);
                    slot.clone()
                })
                .collect()
        });

        let toggle: Toggle = Rc::new({
            let (state, open) = (state.clone(), open.clone());
            move |value, window, cx| {
                let current = if controlled {
                    open.to_vec()
                } else {
                    state.read(cx).open.clone()
                };
                let Some(next) = toggled(&current, value, kind, collapsible) else {
                    return;
                };
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.open = next.clone();
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_value_change {
                    handler(&next, window, cx);
                }
            }
        });

        // 键盘焦点所在的行:高亮与焦点环跟着走。
        let focused = slots
            .iter()
            .position(|slot| slot.focus.is_focused(window))
            .filter(|_| window.last_input_was_keyboard());
        let group = grouped.then(|| Group::new(child_id(&id, "zx-group"), window, cx));
        if let Some(group) = &group
            && state.read(cx).lit != focused
        {
            state.update(cx, |state, _| state.lit = focused);
            group.set_active(focused, cx);
        }

        let values: Rc<[SharedString]> = items.iter().map(|item| item.value.clone()).collect();
        let gap_toggle = (toggle.clone(), values);
        let keys: Rc<[(FocusHandle, bool)]> = items
            .iter()
            .zip(&slots)
            .map(|(item, slot)| (slot.focus.clone(), item.disabled))
            .collect();

        let rows: Vec<AnyElement> = items
            .into_iter()
            .zip(&slots)
            .enumerate()
            .map(|(index, (item, slot))| {
                let lit = group.as_ref().is_some_and(|g| g.active(cx) == Some(index));
                let mode = if grouped { highlight } else { item.highlight };
                let open = open.contains(&item.value);
                let row = Row {
                    index,
                    open,
                    lit,
                    keyboard: focused == Some(index),
                    mode,
                    size: zx,
                };
                item_element(&id, item, row, slot, &state, &toggle, group.as_ref(), window, cx)
            })
            .collect();

        let ring = group.is_some().then(|| {
            let target = focused.map(|index| (index, slots[index].bounds.clone()));
            focus_ring_layer(child_id(&id, "zx-ring"), target, window, cx)
        });
        let column = |column: gpui_kit::Div| column.relative().flex().flex_col().gap(px(2.));
        let body: AnyElement = match &group {
            Some(group) => {
                let (toggle, values) = gap_toggle;
                let mut container = group
                    .container()
                    .highlight(Highlight::new())
                    .on_gap_click(move |index, window, cx| toggle(&values[index], window, cx))
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(2.));
                container = container.children(rows);
                container.children(ring).into_any_element()
            }
            None => column(div()).children(rows).into_any_element(),
        };

        let rtl = LayoutDirection::global(cx).is_rtl();
        let mut root = div()
            .id(id)
            .debug_selector(|| "zx-accordion".into())
            .w(px(288.))
            .max_w_full()
            .when(rtl, |this| this.text_right())
            .on_key_down(move |event, window, cx| arrow_keys(&keys, event, window, cx));
        root.style().refine(&style);
        scoped(root.child(body)).size(zx)
    }
}

/// 方向键在触发行间移动并循环,`Home` / `End` 到首末,跳过禁用项。
fn arrow_keys(
    keys: &[(FocusHandle, bool)],
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if event.keystroke.modifiers.modified() {
        return;
    }
    let Some(at) = keys.iter().position(|(focus, _)| focus.is_focused(window)) else {
        return;
    };
    let enabled: Vec<usize> = (0..keys.len()).filter(|&i| !keys[i].1).collect();
    let next = match event.keystroke.key.as_str() {
        "down" => enabled.iter().find(|&&i| i > at).or(enabled.first()),
        "up" => enabled.iter().rev().find(|&&i| i < at).or(enabled.last()),
        "home" => enabled.first(),
        "end" => enabled.last(),
        _ => return,
    };
    if let Some(&next) = next {
        window.focus(&keys[next].0, cx);
    }
    window.prevent_default();
    cx.stop_propagation();
}

struct Row {
    index: usize,
    open: bool,
    /// 分组高亮停在这一行。
    lit: bool,
    /// 键盘焦点在这一行。
    keyboard: bool,
    mode: AccordionHighlight,
    size: ZxSize,
}

#[allow(clippy::too_many_arguments)]
fn item_element(
    root: &ElementId,
    item: AccordionItem,
    row: Row,
    slot: &Slot,
    state: &Entity<State>,
    toggle: &Toggle,
    group: Option<&Group>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let AccordionItem {
        value,
        disabled,
        label,
        content,
        ..
    } = item;
    let Row {
        index,
        open,
        lit,
        keyboard,
        mode,
        size,
    } = row;
    let id = child_id(root, format!("item-{value}"));
    let metrics = Metrics::of(size);
    let theme = cx.zx();
    let palette = theme.colors();
    let radius = theme.radii();
    let (item_radius, focus_radius) = (px(radius.item), px(radius.focus));
    let tint = color_alpha(palette.neutral, if theme.is_dark() { 0.12 } else { 0.2 });
    let (muted, foreground) = (color(palette.muted_foreground), color(palette.foreground));
    let (hover_bg, ring) = (color(palette.hover), color(palette.focus_ring));

    let hovered =
        !disabled && state.read(cx).hovered.contains(&value) && !window.last_input_was_touch();
    let standalone = group.is_none();
    let pointed = if standalone { hovered } else { lit };
    let active = open || pointed;

    // H1:展开项整块涂底;H2:只在指针停在触发行时涂触发行。
    let fade = Timing {
        duration: Spring::MODERATE.exit,
        curve: Curve::Bezier(EASE_EXIT),
    };
    let item_tint = timed(
        child_id(&id, "zx-tint"),
        if open && mode == AccordionHighlight::Item {
            1.0
        } else {
            0.0
        },
        fade,
        window,
        cx,
    );
    let row_tint = ease(
        child_id(&id, "zx-row-tint"),
        if open && mode == AccordionHighlight::Trigger && pointed {
            1.0
        } else {
            0.0
        },
        Tier::Fast,
        window,
        cx,
    );
    let ink = ease(
        child_id(&id, "zx-ink"),
        if active { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );
    let rtl = LayoutDirection::global(cx).is_rtl();
    let closed_angle = if rtl { 180.0 } else { 0.0 };
    let angle = spring(
        child_id(&id, "zx-chevron"),
        if open { 1.0 } else { 0.0 },
        Tier::Fast,
        window,
        cx,
    );
    let angle = if cx.reduce_motion() {
        if open { 1.0 } else { 0.0 }
    } else {
        angle
    };
    let angle = closed_angle + (90.0 - closed_angle) * angle;

    let selector = value.clone();
    let chevron = glyph(Glyph::ChevronRight)
        .rotate(angle)
        .stroke_width(if active { 2.0 } else { 1.5 })
        .size(px(size.sizes().icon));
    let on_change = toggle.clone();
    let target = value.clone();
    let mut trigger = BaseTrigger::new(child_id(&id, "zx-trigger"))
        .open(open)
        .disabled(disabled)
        .on_change(move |_, _, window, cx| on_change(&target, window, cx))
        .track_focus(&slot.focus)
        .aria_label(label.clone())
        .relative()
        .flex()
        .when(rtl, |this| this.flex_row_reverse())
        .items_center()
        .w_full()
        .gap(px(metrics.gap))
        .px(px(metrics.pad_x))
        .py(px(metrics.pad_y))
        .rounded(item_radius)
        .zx_text(TextRole::Body, size)
        .text_color(ink)
        .when(!disabled, |this| this.cursor_pointer());
    if standalone {
        let background = ease(
            child_id(&id, "zx-hover"),
            if hovered {
                hover_bg
            } else {
                hover_bg.opacity(0.0)
            },
            Tier::Fast,
            window,
            cx,
        );
        let state = state.clone();
        let value = value.clone();
        trigger = trigger.bg(background).on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                let changed = if *hovered {
                    state.hovered.insert(value.clone())
                } else {
                    state.hovered.remove(&value)
                };
                if changed {
                    cx.notify();
                }
            })
        });
    }
    let trigger = trigger
        .child(measure(slot.bounds.clone()))
        .when(row_tint > 0.0, |this| {
            let selector = value.clone();
            this.child(
                div()
                    .debug_selector(move || format!("zx-accordion-row-tint-{selector}"))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(item_radius)
                    .bg(tint.opacity(row_tint)),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(weighted_text(label, open)),
        )
        .child(chevron)
        .when(standalone && keyboard, |this| {
            this.child(
                div()
                    .debug_selector(|| "zx-accordion-focus".into())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .border_1()
                    .border_color(ring)
                    .rounded(focus_radius),
            )
        });
    let trigger = div()
        .debug_selector(move || format!("zx-accordion-trigger-{selector}"))
        .child(AccordionHeader::new(trigger));
    let trigger = match group {
        Some(group) => group
            .item(index, trigger)
            .disabled(disabled)
            .into_any_element(),
        None => trigger.into_any_element(),
    };

    let panel_selector = value.clone();
    let panel = AccordionPanel::new()
        .id(child_id(&id, "zx-panel"))
        .open(true)
        .child(
            div()
                .debug_selector(move || format!("zx-accordion-panel-{panel_selector}"))
                .pt(px(4.))
                .pb(px(metrics.pad_bottom))
                .px(px(metrics.pad_x))
                .zx_text(TextRole::Body, size)
                .text_color(muted)
                .children(content),
        );

    let tint_selector = value;
    div()
        .relative()
        .w_full()
        .when(disabled, |this| this.opacity(0.5))
        .when(item_tint > 0.0, |this| {
            this.child(
                div()
                    .debug_selector(move || format!("zx-accordion-tint-{tint_selector}"))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(item_radius)
                    .bg(tint.opacity(item_tint)),
            )
        })
        .child(trigger)
        .child(collapse(child_id(&id, "zx-collapse"), open, panel).tier(Tier::Fast))
        .into_any_element()
}
