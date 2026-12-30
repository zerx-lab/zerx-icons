//! 一组选项:记录每项的位置,画 [`Highlight`]、[`Indicator`]、[`Merge`],处理指针与键盘。
//!
//! 位置在 prepaint 里登记、paint 里使用,当帧就是准的:量好之前不显示,布局引起的位移直接到位。

use std::borrow::Cow;
use std::rc::Rc;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, Corners, Div, Element, ElementId, Entity,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    MouseMoveEvent, ParentElement, Pixels, Point, RenderOnce, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, fill, point, px, size,
};

use super::highlight::{Highlight, Item, hover_target, item_at, seam};
use super::indicator::{Indicator, IndicatorShape};
use super::merge::{Merge, MergeState};
use super::motion::{Reveal, SpringValue, Tier};
use crate::theme::{ActiveZx as _, color};

/// 相对容器原点的矩形。
#[derive(Clone, Copy)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(crate) fn relative(bounds: Bounds<Pixels>, origin: Point<Pixels>) -> Self {
        Self {
            x: f32::from(bounds.origin.x - origin.x),
            y: f32::from(bounds.origin.y - origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        }
    }

    pub(crate) fn bounds(self, origin: Point<Pixels>) -> Bounds<Pixels> {
        Bounds::new(
            origin + point(px(self.x), px(self.y)),
            size(px(self.width), px(self.height)),
        )
    }
}

/// 跟着某一项走的矩形:换项时滑过去,从无到有时原地淡入。自己画高亮的组件(日历)直接用它。
pub(crate) struct Follower {
    key: Option<usize>,
    axes: [SpringValue; 4],
    reveal: Reveal,
    /// 消失时淡出用的档位。
    exit: Tier,
    seen: bool,
}

impl Follower {
    pub(crate) fn new(tier: Tier, exit: Tier, cx: &App) -> Self {
        Self {
            key: None,
            axes: [SpringValue::pixels(0.0, tier, cx); 4],
            reveal: Reveal::new(false, Tier::Fast, cx),
            exit,
            seen: false,
        }
    }

    /// 项的集合或顺序变了:位置直接到位,不从旧行滑过去。
    fn jump(&mut self, next: Option<(usize, Rect)>, cx: &App) {
        let visible = !self.reveal.is_hidden();
        match next {
            Some((key, rect)) => {
                let target = [rect.x, rect.y, rect.width, rect.height];
                for (axis, target) in self.axes.iter_mut().zip(target) {
                    axis.snap(target);
                }
                self.key = Some(key);
                self.reveal = Reveal::new(visible, Tier::Fast, cx);
                self.reveal.set(true, cx);
            }
            None => {
                self.key = None;
                self.reveal = Reveal::new(false, Tier::Fast, cx);
            }
        }
    }

    /// 当前没有跟着任何一项。
    pub(crate) fn is_idle(&self) -> bool {
        self.key.is_none()
    }

    /// 不带动画地摆在 `rect` 上并完全可见,之后换项从这里滑出。
    pub(crate) fn seat(&mut self, key: usize, rect: Rect, cx: &App) {
        for (axis, target) in self
            .axes
            .iter_mut()
            .zip([rect.x, rect.y, rect.width, rect.height])
        {
            axis.snap(target);
        }
        self.key = Some(key);
        self.reveal = Reveal::new(true, Tier::Fast, cx);
        self.seen = true;
    }

    /// `next` 是(项、位置、能否从上一项滑过来)。返回要画的矩形与不透明度,以及是否还在运动。
    pub(crate) fn follow(
        &mut self,
        next: Option<(usize, Rect, bool)>,
        show_first_instantly: bool,
        cx: &App,
    ) -> (Option<(Rect, f32)>, bool) {
        match next {
            None => {
                self.key = None;
                if self.reveal.is_open() && self.reveal.is_resting() && self.exit != Tier::Fast {
                    self.reveal = Reveal::new(true, self.exit, cx);
                }
                self.reveal.set(false, cx);
            }
            Some((key, rect, slide)) => {
                let target = [rect.x, rect.y, rect.width, rect.height];
                match self.key {
                    // 同一项的位置变了只能是布局变化。
                    Some(current) if current == key => {
                        for (axis, target) in self.axes.iter_mut().zip(target) {
                            axis.shift(target - axis.target());
                        }
                    }
                    Some(_) if slide => {
                        for (axis, target) in self.axes.iter_mut().zip(target) {
                            axis.set_target(target, cx);
                        }
                    }
                    _ => {
                        let same_place = !self.reveal.is_hidden()
                            && self.axes.iter().zip(target).all(|(a, t)| a.target() == t);
                        if !same_place {
                            for (axis, target) in self.axes.iter_mut().zip(target) {
                                axis.snap(target);
                            }
                            let instant = show_first_instantly && !self.seen;
                            self.reveal = Reveal::new(instant, Tier::Fast, cx);
                        }
                        self.reveal.set(true, cx);
                    }
                }
                self.key = Some(key);
            }
        }
        self.seen = true;

        let mut moving = false;
        let [x, y, width, height] = self.axes.each_mut().map(|axis| {
            let value = axis.advance(cx);
            moving |= !axis.is_resting();
            value
        });
        let opacity = self.reveal.advance(cx).clamp(0.0, 1.0);
        moving |= !self.reveal.is_resting();
        let visible = !self.reveal.is_hidden();
        (
            visible.then_some((
                Rect {
                    x,
                    y,
                    width,
                    height,
                },
                opacity,
            )),
            moving,
        )
    }
}

struct GroupState {
    /// 本帧 prepaint 时登记的项。
    items: Vec<Item>,
    /// 选中项(按 `index` 排序),每帧复用。
    selected: Vec<(usize, Rect)>,
    active: Option<usize>,
    by_keyboard: bool,
    pointer: Option<Point<Pixels>>,
    /// 锁定期间指针不改变高亮(子菜单安全区、菜单退场)。
    locked: bool,
    /// 下一帧高亮与背景直接到位。
    jump: bool,
    over_selected: bool,
    keep_on_leave: bool,
    highlight: Follower,
    indicator: Follower,
    merge: MergeState,
    /// 本帧画出的高亮(窗口坐标与不透明度),给要在别处跟着画的组件(表格的固定列、行线)。
    painted_highlight: Option<(Bounds<Pixels>, f32)>,
    /// 本帧画出的合并背景块。
    painted_merge: Vec<(Bounds<Pixels>, f32)>,
}

impl GroupState {
    fn pointer_moved(&mut self, position: Point<Pixels>) -> bool {
        // 键盘操作后,指针没动就不接管高亮。
        if self.locked || (self.by_keyboard && self.pointer == Some(position)) {
            return false;
        }
        self.pointer = Some(position);
        let next = hover_target(&self.items, self.active, position, self.over_selected);
        let changed = next != self.active || self.by_keyboard;
        self.active = next;
        self.by_keyboard = false;
        changed
    }

    fn pointer_left(&mut self) -> bool {
        if self.locked || self.by_keyboard {
            return false;
        }
        self.pointer = None;
        !self.keep_on_leave && self.active.take().is_some()
    }
}

/// 一组选项的状态句柄。渲染时用 [`Group::new`] 取得,同一 `id` 跨帧是同一份状态。
#[derive(Clone)]
pub struct Group(Entity<GroupState>);

impl Group {
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        Self(window.use_keyed_state(id, cx, |_, cx| GroupState {
            items: Vec::new(),
            selected: Vec::new(),
            active: None,
            by_keyboard: false,
            pointer: None,
            locked: false,
            jump: false,
            over_selected: false,
            keep_on_leave: false,
            highlight: Follower::new(Tier::Fast, Tier::Fast, cx),
            indicator: Follower::new(Tier::Moderate, Tier::Moderate, cx),
            merge: MergeState::default(),
            painted_highlight: None,
            painted_merge: Vec::new(),
        }))
    }

    /// 本帧画出的高亮矩形(窗口坐标)与不透明度;在容器的子元素绘制时读到的就是当帧值。
    pub(crate) fn painted_highlight(&self, cx: &App) -> Option<(Bounds<Pixels>, f32)> {
        self.0.read(cx).painted_highlight
    }

    /// 本帧画出的合并背景块与不透明度。
    pub(crate) fn painted_merge(&self, cx: &App) -> Vec<(Bounds<Pixels>, f32)> {
        self.0.read(cx).painted_merge.clone()
    }

    /// 当前亮着的项:指针悬停或键盘移到的那一项。
    pub fn active(&self, cx: &App) -> Option<usize> {
        self.0.read(cx).active
    }

    /// 键盘或焦点移动高亮。之后指针真正移动前,高亮不会被滚动带走。
    pub fn set_active(&self, index: Option<usize>, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            if state.active != index || state.by_keyboard != index.is_some() {
                state.active = index;
                state.by_keyboard = index.is_some();
                cx.notify();
            }
        });
    }

    /// 锁定后指针移动、移出都不改变高亮;[`Self::set_active`] 仍然有效。
    pub fn set_locked(&self, locked: bool, cx: &mut App) {
        self.0.update(cx, |state, _| state.locked = locked);
    }

    /// 项的集合或顺序刚改变:下一帧高亮与背景直接到位。
    pub fn jump(&self, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            state.jump = true;
            cx.notify();
        });
    }

    /// 包住各项的容器,像 `div()` 一样设样式、加子元素。高亮等画在容器自身背景之上、子元素之下,
    /// 所以背景色设在外层;要滚动时把滚动容器套在外面。
    pub fn container(&self) -> GroupContainer {
        GroupContainer {
            state: self.0.clone(),
            base: div(),
            layers: Layers::default(),
            on_gap_click: None,
        }
    }

    /// 包住一项,记录它的位置。不产生额外的布局节点。`index` 决定相邻关系。
    pub fn item(&self, index: usize, child: impl IntoElement) -> GroupItem {
        GroupItem {
            state: self.0.clone(),
            index,
            selected: false,
            disabled: false,
            child: child.into_any_element(),
        }
    }
}

#[derive(Default)]
struct Layers {
    highlight: Option<Highlight>,
    indicator: Option<Indicator>,
    merge: Option<Merge>,
}

type GapClick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GroupContainer {
    state: Entity<GroupState>,
    base: Div,
    layers: Layers,
    on_gap_click: Option<GapClick>,
}

impl GroupContainer {
    pub fn highlight(mut self, highlight: Highlight) -> Self {
        self.layers.highlight = Some(highlight);
        self
    }

    pub fn indicator(mut self, indicator: Indicator) -> Self {
        self.layers.indicator = Some(indicator);
        self
    }

    pub fn merge(mut self, merge: Merge) -> Self {
        self.layers.merge = Some(merge);
        self
    }

    /// 点在亮着的项旁边的缝里时调用,组件在这里执行与点击该项相同的动作。
    pub fn on_gap_click(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_gap_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for GroupContainer {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GroupContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl RenderOnce for GroupContainer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let state = self.state;
        let child = self
            .base
            .id(("zx-group", state.entity_id()))
            .on_mouse_move({
                let state = state.clone();
                move |event: &MouseMoveEvent, _, cx| {
                    state.update(cx, |state, cx| {
                        if state.pointer_moved(event.position) {
                            cx.notify();
                        }
                    });
                }
            })
            .on_hover({
                let state = state.clone();
                move |hovered: &bool, _, cx| {
                    if !*hovered {
                        state.update(cx, |state, cx| {
                            if state.pointer_left() {
                                cx.notify();
                            }
                        });
                    }
                }
            })
            .when_some(self.on_gap_click, |this, handler| {
                let state = state.clone();
                this.on_click(move |event, window, cx| {
                    let Some(position) = event.mouse_position() else {
                        return;
                    };
                    let data = state.read(cx);
                    if item_at(&data.items, position).is_some() {
                        return;
                    }
                    if let Some(index) = seam(&data.items, data.active, position) {
                        handler(index, window, cx);
                    }
                })
            })
            .into_any_element();
        GroupSurface {
            state,
            layers: self.layers,
            child,
        }
    }
}

struct GroupSurface {
    state: Entity<GroupState>,
    layers: Layers,
    child: AnyElement,
}

impl Element for GroupSurface {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.state.update(cx, |state, _| state.items.clear());
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let layers = &self.layers;
        self.state.update(cx, |state, cx| {
            paint_layers(state, layers, bounds.origin, window, cx);
        });
        self.child.paint(window, cx);
    }
}

fn paint_layers(
    state: &mut GroupState,
    layers: &Layers,
    origin: Point<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let theme = cx.zx();
    let (colors, radii) = (theme.colors(), theme.radii());
    let (hover, selected) = (color(colors.hover), color(colors.selected));
    let mut moving = false;

    // 亮着的项被移除或禁用了。
    if let Some(active) = state.active
        && !state
            .items
            .iter()
            .any(|item| item.index == active && !item.disabled)
    {
        state.active = None;
        state.by_keyboard = false;
    }
    state.over_selected = layers.highlight.is_some_and(|h| h.over_selected);
    state.keep_on_leave = layers.highlight.is_some_and(|h| h.keep_on_leave);
    let jump = std::mem::take(&mut state.jump);
    if layers.highlight.is_some_and(|h| h.follow_scroll)
        && !state.locked
        && !state.by_keyboard
        && state.pointer.is_some()
    {
        let next = hover_target(
            &state.items,
            state.active,
            window.mouse_position(),
            state.over_selected,
        );
        moving |= next != state.active;
        state.active = next;
    }

    state.painted_merge.clear();
    state.painted_highlight = None;
    if let Some(style) = layers.merge {
        let radius = style.radius.map_or(radii.merged, f32::from);
        if jump {
            state.merge = MergeState::default();
        }
        state.merge.instant = style.instant;
        state.merge.fast = style.fast;
        state.selected.clear();
        state.selected.extend(
            state
                .items
                .iter()
                .filter(|item| item.selected)
                .map(|item| (item.index, Rect::relative(item.bounds, origin))),
        );
        state.selected.sort_unstable_by_key(|(index, _)| *index);
        let items = &state.items;
        let row = |index: usize| {
            items
                .iter()
                .find(|item| item.index == index)
                .map(|item| Rect::relative(item.bounds, origin))
        };
        moving |= state.merge.update(&state.selected, row, radius, cx);
        let fill_color = style.color.unwrap_or(selected);
        for run in &state.merge.runs {
            let opacity = run.reveal.value().clamp(0.0, 1.0);
            for block in [Some(&run.upper), run.lower.as_ref()].into_iter().flatten() {
                let rect = Rect {
                    x: run.x,
                    y: block.top.value(),
                    width: run.width,
                    height: block.bottom.value() - block.top.value(),
                };
                let top = px(block.radius_top.value().max(0.0));
                let bottom = px(block.radius_bottom.value().max(0.0));
                let corners = Corners {
                    top_left: top,
                    top_right: top,
                    bottom_right: bottom,
                    bottom_left: bottom,
                };
                paint_rect(window, rect.bounds(origin), corners, fill_color, opacity, &[]);
                state.painted_merge.push((rect.bounds(origin), opacity));
            }
        }
    }

    if let Some(style) = &layers.indicator {
        let gone = state
            .items
            .iter()
            .all(|item| !item.selected);
        if style.instant && (gone || state.indicator.key.is_none()) {
            state.indicator = Follower::new(Tier::Moderate, Tier::Moderate, cx);
        }
        let next = state.items.iter().find(|item| item.selected).map(|item| {
            let mut rect = Rect::relative(item.bounds, origin);
            if let IndicatorShape::Underline(thickness) = style.shape {
                let thickness = f32::from(thickness);
                rect.y += rect.height - thickness;
                rect.height = thickness;
            }
            (item.index, rect, true)
        });
        if jump {
            state.indicator.jump(next.map(|(key, rect, _)| (key, rect)), cx);
        }
        let (draw, running) = state.indicator.follow(next, true, cx);
        moving |= running;
        if let Some((rect, opacity)) = draw {
            let radius = style.radius.unwrap_or(px(radii.item));
            paint_rect(
                window,
                rect.bounds(origin),
                Corners::all(radius),
                style.color.unwrap_or(selected),
                opacity,
                &style.shadows,
            );
        }
    }

    if let Some(style) = layers.highlight {
        let previous = state.highlight.key;
        let was_selected = previous.is_none_or(|key| {
            state
                .items
                .iter()
                .find(|item| item.index == key)
                .is_none_or(|item| item.selected)
        });
        let next = state
            .active
            .and_then(|active| state.items.iter().find(|item| item.index == active))
            // 指针下的项被点成选中后,高亮原地淡出。
            .filter(|item| state.by_keyboard || state.over_selected || !item.selected)
            .map(|item| {
                let crosses = style.stop_at_selected
                    && previous.is_some_and(|previous| {
                        let (low, high) = (previous.min(item.index), previous.max(item.index));
                        state.items.iter().any(|other| {
                            other.selected && other.index > low && other.index < high
                        })
                    });
                let slide =
                    style.glide_selected || (!was_selected && !item.selected && !crosses);
                (item.index, Rect::relative(item.bounds, origin), slide)
            });
        if jump {
            state.highlight.jump(next.map(|(key, rect, _)| (key, rect)), cx);
        }
        let (draw, running) = state.highlight.follow(next, false, cx);
        moving |= running;
        if let Some((rect, opacity)) = draw {
            let radius = style.radius.unwrap_or(px(radii.item));
            paint_rect(
                window,
                rect.bounds(origin),
                Corners::all(radius),
                style.color.unwrap_or(hover),
                opacity,
                &[],
            );
            state.painted_highlight = Some((rect.bounds(origin), opacity));
        }
    }

    if moving {
        window.request_animation_frame();
    }
}

fn paint_rect(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    color: Hsla,
    opacity: f32,
    shadows: &[BoxShadow],
) {
    if opacity <= 0.0 {
        return;
    }
    let shadows = if opacity < 1.0 {
        Cow::Owned(
            shadows
                .iter()
                .map(|shadow| BoxShadow {
                    color: shadow.color.opacity(opacity),
                    ..shadow.clone()
                })
                .collect(),
        )
    } else {
        Cow::Borrowed(shadows)
    };
    window.paint_drop_shadows(bounds, corners, &shadows);
    window.paint_quad(fill(bounds, color.opacity(opacity)).corner_radii(corners));
    window.paint_inset_shadows(bounds, corners, &shadows);
}

/// [`Group::item`] 的返回值。
pub struct GroupItem {
    state: Entity<GroupState>,
    index: usize,
    selected: bool,
    disabled: bool,
    child: AnyElement,
}

impl GroupItem {
    /// 选中项不参与悬停,是指示器与合并背景的目标。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 禁用或不可点击的项不会亮。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Element for GroupItem {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let item = Item {
            index: self.index,
            bounds,
            selected: self.selected,
            disabled: self.disabled,
        };
        self.state.update(cx, |state, _| state.items.push(item));
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
