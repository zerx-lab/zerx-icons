//! `Tabs` / `TabsList` / `TabsItem` / `TabsPanel`:选中药丸滑向当前项,淡一些的药丸跟随指针。
//! 手感记录见 `components/tabs/craft.md`;roving focus、手动激活与语义来自 `gpui_kit::base::Tabs` / `Tab`。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::{Tab as BaseTab, Tabs as BaseTabs};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FocusHandle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, Refineable as _, RenderOnce, Role, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    canvas, div,
    linear_color_stop, linear_gradient, point, px,
};

use crate::glyphs::{STROKE_WIDTH, stroke_scope};
use crate::primitives::{
    Group, Highlight, Indicator, TextExt as _, TextRole, Tier, Weight, ease, spring_px, timed,
    wheel_area,
};
use crate::selection::{child_id, focus_ring_layer, measure, text_width, weighted_text};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size, scoped, surface_level};
use crate::tokens::{Curve, EASE_EXIT, Timing};

/// 选中或悬停时图标的描边。
const STROKE_ACTIVE: f32 = 2.0;
/// 悬停药丸整层的不透明度。
const HOVER_OPACITY: f32 = 0.4;
/// 溢出时的渐隐宽度,也是键盘聚焦项与边缘的最小距离。
const FADE: f32 = 32.0;
/// 列表四周留给焦点环的空间。
const RING_ROOM: f32 = 4.0;

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// 一个标签。
pub struct TabsItem {
    value: SharedString,
    label: Option<SharedString>,
    icon: Option<AnyElement>,
    /// 代替标签文字的内容(原地改名)。
    editor: Option<AnyElement>,
    /// 点已选中的标签。
    on_press_selected: Option<Press>,
    /// 给标签外框再挂事件(拖动换序、组合键)。
    decorate: Option<Decorate>,
}

type Press = Rc<dyn Fn(&mut Window, &mut App)>;
type Decorate = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

impl TabsItem {
    /// `value` 把标签关联到同值的 [`TabsPanel`]。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            icon: None,
            editor: None,
            on_press_selected: None,
            decorate: None,
        }
    }

    pub(crate) fn editor(mut self, editor: impl IntoElement) -> Self {
        self.editor = Some(editor.into_any_element());
        self
    }

    pub(crate) fn on_press_selected(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press_selected = Some(Rc::new(handler));
        self
    }

    pub(crate) fn decorate(
        mut self,
        decorate: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static,
    ) -> Self {
        self.decorate = Some(Box::new(decorate));
        self
    }

    /// 标签文字;收起时仍是可访问名称。不传时用 `value`。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 文字前的图标。[`crate::glyph`] 画的图标随悬停和选中加粗。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

/// 标签列表。
#[derive(Default)]
pub struct TabsList {
    aria_label: Option<SharedString>,
    items: Vec<TabsItem>,
}

impl TabsList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn child(mut self, item: TabsItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = TabsItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// 某个标签的内容,只在它选中时渲染。
pub struct TabsPanel {
    value: SharedString,
    children: Vec<AnyElement>,
}

impl TabsPanel {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for TabsPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// [`Tabs`] 的子部件。
pub enum TabsPart {
    List(TabsList),
    Panel(TabsPanel),
}

impl From<TabsList> for TabsPart {
    fn from(list: TabsList) -> Self {
        Self::List(list)
    }
}

impl From<TabsPanel> for TabsPart {
    fn from(panel: TabsPanel) -> Self {
        Self::Panel(panel)
    }
}

/// 标签页。子部件按加入顺序纵向排列,间距用 `gap` 设。
///
/// ```ignore
/// Tabs::new("views")
///     .default_value("overview")
///     .gap(px(16.))
///     .child(TabsList::new().child(TabsItem::new("overview").label("Overview")))
///     .child(TabsPanel::new("overview").child("…"))
/// ```
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    active_label: bool,
    size: Option<ZxSize>,
    style: StyleRefinement,
    parts: Vec<TabsPart>,
    on_value_change: Option<ChangeHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            active_label: false,
            size: None,
            style: StyleRefinement::default(),
            parts: Vec::new(),
            on_value_change: None,
        }
    }

    /// 受控的选中项。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 非受控时的初始选中项;不传则是第一个。
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// 只有选中项显示文字,其余带图标的只显示图标。
    pub fn active_label(mut self, active_label: bool) -> Self {
        self.active_label = active_label;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 点击、Enter 或 Space 选中标签时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn child(mut self, part: impl Into<TabsPart>) -> Self {
        self.parts.push(part.into());
        self
    }

    pub fn children(mut self, parts: impl IntoIterator<Item = impl Into<TabsPart>>) -> Self {
        self.parts.extend(parts.into_iter().map(Into::into));
        self
    }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone)]
struct Slot {
    /// 包住标签的句柄,只用来判断焦点在哪个标签上。
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

#[derive(Default)]
struct State {
    value: Option<SharedString>,
    slots: HashMap<SharedString, Slot>,
    /// 上一帧键盘焦点所在的标签。
    lit: Option<usize>,
    scroll: ScrollHandle,
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            default_value,
            active_label,
            size,
            style,
            parts,
            on_value_change,
        } = self;
        let labels: Vec<(SharedString, SharedString)> = parts
            .iter()
            .filter_map(|part| match part {
                TabsPart::List(list) => Some(&list.items),
                TabsPart::Panel(_) => None,
            })
            .flatten()
            .map(|item| {
                let label = item.label.clone().unwrap_or_else(|| item.value.clone());
                (item.value.clone(), label)
            })
            .collect();
        let state = window.use_keyed_state(child_id(&id, "zx-tabs"), cx, |_, _| State {
            value: default_value,
            ..State::default()
        });
        let current = value
            .clone()
            .or_else(|| state.read(cx).value.clone())
            .or_else(|| labels.first().map(|(value, _)| value.clone()));

        let values: Rc<[SharedString]> = labels.iter().map(|(value, _)| value.clone()).collect();
        let select: Select = Rc::new({
            let (state, values, current) = (state.clone(), values, current.clone());
            let controlled = value.is_some();
            move |index, window, cx| {
                let Some(next) = values.get(index) else {
                    return;
                };
                let now = if controlled {
                    current.clone()
                } else {
                    state.read(cx).value.clone().or_else(|| current.clone())
                };
                if now.as_ref() == Some(next) {
                    return;
                }
                if !controlled {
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
        let mut root = div().flex().flex_col().min_w_0().max_w_full();
        root.style().refine(&style);
        let children: Vec<AnyElement> = parts
            .into_iter()
            .filter_map(|part| match part {
                TabsPart::List(list) => Some(list_element(
                    &id,
                    list,
                    &state,
                    current.as_ref(),
                    active_label,
                    select.clone(),
                    zx,
                    window,
                    cx,
                )),
                TabsPart::Panel(panel) => {
                    if current.as_ref() != Some(&panel.value) {
                        return None;
                    }
                    let label = labels
                        .iter()
                        .find(|(value, _)| *value == panel.value)
                        .map(|(_, label)| label.clone());
                    Some(
                        div()
                            .id(child_id(&id, format!("panel-{}", panel.value)))
                            .role(Role::TabPanel)
                            .when_some(label, |this, label| this.aria_label(label))
                            .debug_selector(|| "zx-tabs-panel".into())
                            .children(panel.children)
                            .into_any_element(),
                    )
                }
            })
            .collect();
        scoped(root.children(children)).size(zx)
    }
}

#[allow(clippy::too_many_arguments)]
fn list_element(
    id: &ElementId,
    list: TabsList,
    state: &Entity<State>,
    current: Option<&SharedString>,
    active_label: bool,
    select: Select,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let TabsList { aria_label, items } = list;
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
    let group = Group::new(child_id(id, "zx-group"), window, cx);
    let scroll = state.read(cx).scroll.clone();

    let focused = slots
        .iter()
        .position(|slot| slot.focus.contains_focused(window, cx));
    // 编辑中的标签焦点在里面的输入框上,不画焦点环。
    let lit = focused
        .filter(|&index| window.last_input_was_keyboard() && items[index].editor.is_none());
    let previous = state.read(cx).lit;
    if previous != lit {
        state.update(cx, |state, _| state.lit = lit);
        // 选中项不画悬停药丸;焦点离开而指针还在列表里时保留高亮。
        let target = lit.filter(|&index| current != Some(&items[index].value));
        if lit.is_some() || !scroll.bounds().contains(&window.mouse_position()) {
            group.set_active(target, cx);
        }
        if let Some(index) = lit {
            reveal(&scroll, slots[index].bounds.get());
        }
    }

    let sizes = size.sizes();
    let palette = cx.zx().colors();
    let active = color(palette.active);
    let surface = color(palette.surface(surface_level()));
    let count = items.len();
    let tabs: Vec<_> = items
        .into_iter()
        .zip(&slots)
        .enumerate()
        .map(|(index, (item, slot))| {
            let selected = current == Some(&item.value);
            let lit = group.active(cx) == Some(index) || focused == Some(index);
            let tab = tab_element(
                id,
                item,
                slot,
                (index, count),
                (selected, lit),
                active_label,
                select.clone(),
                size,
                window,
                cx,
            );
            group.item(index, tab).selected(selected)
        })
        .collect();

    let ring = lit.map(|index| (index, slots[index].bounds.clone()));
    let container = group
        .container()
        .highlight(
            Highlight::new()
                .color(active.opacity(HOVER_OPACITY))
                .stop_at_selected(),
        )
        .indicator(Indicator::fill().color(active))
        .on_gap_click(move |index, window, cx| select(index, window, cx))
        .relative()
        .flex()
        .when(gpui_kit::base::LayoutDirection::global(cx).is_rtl(), |list| {
            list.flex_row_reverse()
        })
        .items_center()
        .gap(px(2.))
        .children(tabs)
        .child(focus_ring_layer(child_id(id, "zx-ring"), ring, window, cx));

    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .min_w_0()
        .max_w_full()
        .h(px(sizes.control))
        .child(
            div()
                .id(child_id(id, "zx-scroll"))
                .debug_selector(|| "zx-tabs-list".into())
                .flex()
                .flex_shrink_0()
                .m(px(-RING_ROOM))
                .p(px(RING_ROOM))
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .child(
                    BaseTabs::new(child_id(id, "zx-list"))
                        .when_some(aria_label, |this, label| this.aria_label(label))
                        .flex_shrink_0()
                        .child(container),
                ),
        )
        .child(fades(&scroll, surface))
        .child(wheel_area(&scroll))
        .into_any_element()
}

/// 键盘聚焦的标签滚到渐隐区之外。
fn reveal(scroll: &ScrollHandle, item: Bounds<Pixels>) {
    let max = scroll.max_offset().x;
    if max <= px(0.) || item.size.width <= px(0.) {
        return;
    }
    let view = scroll.bounds();
    let room = px(FADE + RING_ROOM);
    let mut offset = scroll.offset();
    if item.left() < view.left() + room {
        offset.x += view.left() + room - item.left();
    } else if item.right() > view.right() - room {
        offset.x -= item.right() - (view.right() - room);
    }
    offset.x = offset.x.clamp(-max, px(0.));
    scroll.set_offset(offset);
}

/// 还有内容可滚的一边淡到所在表面的底色。
fn fades(scroll: &ScrollHandle, surface: Hsla) -> impl IntoElement {
    let scroll = scroll.clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let max = scroll.max_offset().x;
            if max <= px(0.) {
                return;
            }
            let view = scroll.bounds();
            let scrolled = -scroll.offset().x;
            let mut fade = |left: Pixels, angle: f32| {
                let area = Bounds::new(
                    point(left, view.top()),
                    gpui_kit::size(px(FADE), view.size.height),
                );
                let gradient = linear_gradient(
                    angle,
                    linear_color_stop(surface.opacity(0.), 0.),
                    linear_color_stop(surface, 1.),
                );
                window.paint_quad(gpui_kit::fill(area, gradient));
            };
            if scrolled > px(0.) {
                fade(view.left(), 270.);
            }
            if scrolled < max {
                fade(view.right() - px(FADE), 90.);
            }
        },
    )
    .absolute()
    .size_0()
}

#[allow(clippy::too_many_arguments)]
fn tab_element(
    root: &ElementId,
    item: TabsItem,
    slot: &Slot,
    (index, count): (usize, usize),
    (selected, lit): (bool, bool),
    active_label: bool,
    select: Select,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let TabsItem {
        value,
        label,
        icon,
        editor,
        on_press_selected,
        decorate,
    } = item;
    let label = label.unwrap_or_else(|| value.clone());
    let id = child_id(root, format!("tab-{value}"));
    let sizes = size.sizes();
    let body = sizes.body;
    let palette = cx.zx().colors();
    let ink = color(if selected || lit {
        palette.foreground
    } else {
        palette.muted_foreground
    });
    let ink = ease(child_id(&id, "zx-ink"), ink, Tier::Fast, window, cx);
    let collapsible = active_label && icon.is_some();

    let icon = icon.map(|icon| {
        let stroke = if selected || lit {
            STROKE_ACTIVE
        } else {
            STROKE_WIDTH
        };
        let stroke = ease(child_id(&id, "zx-stroke"), stroke, Tier::Fast, window, cx);
        div()
            .flex_none()
            .size(px(sizes.icon))
            .child(stroke_scope(stroke, icon))
    });

    let text = if let Some(editor) = editor {
        Some(div().child(editor))
    } else if collapsible {
        // 目标宽度是量出来的,不对自动宽度插值。
        let width = text_width(&label, body.size, Weight::Semibold, window).ceil();
        let margin = match size {
            ZxSize::Default => 8.0,
            ZxSize::Compact => 6.0,
        };
        let (width, margin) = if selected {
            (width, margin)
        } else {
            (0.0, 0.0)
        };
        let width = spring_px(child_id(&id, "zx-width"), px(width), Tier::Fast, window, cx);
        let margin = spring_px(child_id(&id, "zx-margin"), px(margin), Tier::Fast, window, cx);
        let opacity = timed(
            child_id(&id, "zx-opacity"),
            if selected { 1.0 } else { 0.0 },
            Timing {
                duration: Tier::Fast.token().exit,
                curve: Curve::Bezier(EASE_EXIT),
            },
            window,
            cx,
        );
        (selected || width > px(0.)).then(|| {
            div()
                .debug_selector({
                    let value = value.clone();
                    move || format!("zx-tabs-label-{value}")
                })
                .overflow_hidden()
                .whitespace_nowrap()
                .w(width.max(px(0.)))
                .ml(margin.max(px(0.)))
                .opacity(opacity)
                .child(weighted_text(label.clone(), selected))
        })
    } else {
        Some(
            div()
                .whitespace_nowrap()
                .child(weighted_text(label.clone(), selected)),
        )
    };

    let tab = BaseTab::new(id)
        .selected(selected)
        .accessibility_label(label)
        .set_position(index + 1, count)
        .on_click(move |_, window, cx| match &on_press_selected {
            Some(press) if selected => press(window, cx),
            _ => select(index, window, cx),
        })
        .h(px(sizes.control))
        .px(px(sizes.pad_control))
        // 收展模式下间距全部由文字的左外边距提供。
        .when(!active_label, |this| this.gap(px(sizes.gap)))
        .cursor_pointer()
        .zx_text(TextRole::Body, size)
        .text_color(ink)
        .children(icon)
        .children(text);

    let frame = div()
        .id(child_id(root, format!("frame-{value}")))
        .debug_selector(move || format!("zx-tab-{value}"))
        .relative()
        .flex_none()
        .track_focus(&slot.focus)
        .child(measure(slot.bounds.clone()))
        .child(tab);
    match decorate {
        Some(decorate) => decorate(frame).into_any_element(),
        None => frame.into_any_element(),
    }
}
