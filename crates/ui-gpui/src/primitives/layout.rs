//! `Layout`:条目增删或重排时,其余项滑到新位置(`moderate`)。
//!
//! [`Layout`] 由视图持有;[`layout_group`] 包住容器,[`layout_item`] 包住每一项。
//! 只有 `order` 变了才播放,窗口缩放、滚动和条目自身变高都直接到位。
//!
//! ```ignore
//! layout_group(&self.layout, &self.ids, div().flex().flex_col().children(
//!     self.ids.iter().map(|id| layout_item(&self.layout, *id, div().child(row(id)))),
//! ))
//! ```

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Axis, Bounds, ContentMask, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, Size, Styled, Window, point, px,
};

use super::motion::{Reveal, SpringValue, Tier};

#[cfg(test)]
mod tests;

/// 一项的位置,相对 [`layout_group`] 的左上角。
struct Item {
    /// 画出的位置;目标始终等于 `slot`。
    drawn: [SpringValue; 2],
    slot: Point<Pixels>,
    size: Size<Pixels>,
    /// 量到过位置。
    placed: bool,
    fade: Reveal,
    reported_left: bool,
    frame: u64,
}

impl Item {
    fn new(fades_in: bool, cx: &App) -> Self {
        Self {
            drawn: [SpringValue::pixels(0.0, Tier::Moderate, cx); 2],
            slot: Point::default(),
            size: Size::default(),
            placed: false,
            fade: Reveal::new(!fades_in, Tier::Fast, cx),
            reported_left: false,
            frame: 0,
        }
    }

    /// 布局给出新位置。`slides` 为 `false` 时直接到位,正在进行的移动不受影响。
    fn place(&mut self, slot: Point<Pixels>, slides: bool, cx: &App) {
        let next = [slot.x.as_f32(), slot.y.as_f32()];
        let last = [self.slot.x.as_f32(), self.slot.y.as_f32()];
        for axis in 0..2 {
            if !self.placed {
                self.drawn[axis].snap(next[axis]);
            } else if slides {
                self.drawn[axis].set_target(next[axis], cx);
            } else {
                self.drawn[axis].shift(next[axis] - last[axis]);
            }
        }
        self.slot = slot;
        self.placed = true;
    }

    fn advance(&mut self, window: &Window, cx: &App) -> Point<Pixels> {
        let position = self.drawn.each_mut().map(|value| px(value.advance(cx)));
        if self.drawn.iter().any(|value| !value.is_resting()) {
            window.request_animation_frame();
        }
        point(position[0], position[1])
    }
}

#[derive(Default)]
struct State {
    order: Option<u64>,
    viewport: Size<Pixels>,
    /// 这一帧的位置变化来自条目增删或重排。
    changed: bool,
    origin: Point<Pixels>,
    frame: u64,
    items: HashMap<ElementId, Item>,
}

/// 一组条目的位置记录。克隆后仍指向同一份。
#[derive(Clone, Default)]
pub struct Layout(Rc<RefCell<State>>);

impl Layout {
    pub fn new() -> Self {
        Self::default()
    }

    /// 条目最近一次的布局位置,相对组的左上角,不含动画。
    pub fn slot(&self, key: impl Into<ElementId>) -> Option<Bounds<Pixels>> {
        let state = self.0.borrow();
        let item = state.items.get(&key.into())?;
        item.placed.then(|| Bounds::new(item.slot, item.size))
    }

    /// 拖动排序:`order` 中第 `index` 项偏移 `offset`、正朝 `movement` 的方向移动时应该换到第几位。
    ///
    /// 上一次换位还没画出来时位置是旧的,这时返回原位,避免同一帧里连换两次。
    pub fn reorder<K: Clone + Into<ElementId>>(
        &self,
        order: &[K],
        index: usize,
        axis: Axis,
        offset: Pixels,
        movement: Pixels,
    ) -> usize {
        let ranges: Option<Vec<_>> = order
            .iter()
            .map(|key| {
                let slot = self.slot(key.clone())?;
                Some(match axis {
                    Axis::Horizontal => (slot.left(), slot.right()),
                    Axis::Vertical => (slot.top(), slot.bottom()),
                })
            })
            .collect();
        match ranges {
            Some(ranges) if ranges.is_sorted_by(|a, b| a.0 < b.0) => {
                reorder_index(&ranges, index, offset, movement)
            }
            _ => index,
        }
    }
}

/// 被拖的项前缘越过相邻项的中线时换位,只看 `movement` 的方向。`ranges` 是各项沿主轴的起止。
pub fn reorder_index(
    ranges: &[(Pixels, Pixels)],
    index: usize,
    offset: Pixels,
    movement: Pixels,
) -> usize {
    let Some(&(start, end)) = ranges.get(index) else {
        return index;
    };
    let middle = |&(start, end): &(Pixels, Pixels)| start + (end - start) / 2.0;
    if movement > px(0.0) {
        let passed = ranges[index + 1..]
            .iter()
            .take_while(|range| end + offset > middle(range))
            .count();
        index + passed
    } else if movement < px(0.0) {
        let passed = ranges[..index]
            .iter()
            .rev()
            .take_while(|range| start + offset < middle(range))
            .count();
        index - passed
    } else {
        index
    }
}

/// 包住容器。`order` 是条目 key 的有序列表;虚拟列表可以传一个随数据增删、重排递增的版本号。
pub fn layout_group(
    layout: &Layout,
    order: &(impl Hash + ?Sized),
    container: impl IntoElement,
) -> LayoutGroup {
    let mut hasher = DefaultHasher::new();
    order.hash(&mut hasher);
    LayoutGroup {
        layout: layout.clone(),
        order: hasher.finish(),
        container: container.into_any_element(),
    }
}

pub struct LayoutGroup {
    layout: Layout,
    order: u64,
    container: AnyElement,
}

impl Element for LayoutGroup {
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
        {
            let mut state = self.layout.0.borrow_mut();
            let viewport = window.viewport_size();
            state.changed = state.order.is_some_and(|order| order != self.order)
                && state.viewport == viewport;
            state.order = Some(self.order);
            state.viewport = viewport;
            state.frame += 1;
        }
        (self.container.request_layout(window, cx), ())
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
        self.layout.0.borrow_mut().origin = bounds.origin;
        self.container.prepaint(window, cx);
        let mut state = self.layout.0.borrow_mut();
        let frame = state.frame;
        state.items.retain(|_, item| item.frame == frame);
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
        self.container.paint(window, cx);
    }
}

type Handler = Box<dyn FnOnce(&mut Window, &mut App)>;

/// 包住一项。必须在同一个 [`layout_group`] 里,且与它在同一个视图中渲染。
pub fn layout_item<E: Styled + IntoElement + 'static>(
    layout: &Layout,
    key: impl Into<ElementId>,
    child: E,
) -> LayoutItem<E> {
    LayoutItem {
        layout: layout.clone(),
        key: key.into(),
        child: Some(child),
        held: false,
        leaving: false,
        on_left: None,
    }
}

pub struct LayoutItem<E> {
    layout: Layout,
    key: ElementId,
    child: Option<E>,
    held: bool,
    leaving: bool,
    on_left: Option<Handler>,
}

impl<E> LayoutItem<E> {
    /// 正被 [`super::drag::Drag`] 拖着:换位时不滑动,由拖动保持在指针下。
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// 已从数据里移除,但还要淡出:不占位置,停在原处,不接收鼠标和触摸。
    /// `order` 里不应再有它。淡出结束时调用 [`Self::on_left`],之后不再渲染它。
    pub fn leaving(mut self, leaving: bool) -> Self {
        self.leaving = leaving;
        self
    }

    pub fn on_left(mut self, f: impl FnOnce(&mut Window, &mut App) + 'static) -> Self {
        self.on_left = Some(Box::new(f));
        self
    }
}

impl<E: Styled + IntoElement + 'static> Element for LayoutItem<E> {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let mut child = self.child.take().expect("每个元素只布局一次");
        let left = {
            let mut state = self.layout.0.borrow_mut();
            let (frame, changed) = (state.frame, state.changed);
            let item = state
                .items
                .entry(self.key.clone())
                .or_insert_with(|| Item::new(changed || self.leaving, cx));
            item.frame = frame;
            let opacity = item.fade.tick(!self.leaving, window, cx).clamp(0.0, 1.0);
            if opacity < 1.0 {
                let own = child.style().opacity.unwrap_or(1.0);
                child = child.opacity(own * opacity);
            }
            if self.leaving {
                child = child.absolute().w(item.size.width).h(item.size.height);
            }
            let left = self.leaving && item.fade.is_hidden() && !item.reported_left;
            item.reported_left = self.leaving && (left || item.reported_left);
            left
        };
        if left && let Some(on_left) = self.on_left.take() {
            window.defer(cx, on_left);
        }
        let mut child = child.into_any_element();
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = {
            let mut state = self.layout.0.borrow_mut();
            let (origin, changed) = (state.origin, state.changed);
            let slot = bounds.origin - origin;
            let Some(item) = state.items.get_mut(&self.key) else {
                return;
            };
            if self.leaving {
                // 停在移除那一刻画出的位置。
                let drawn = item.drawn.map(|value| value.value());
                for (value, position) in item.drawn.iter_mut().zip(drawn) {
                    value.snap(position);
                }
                point(px(drawn[0]), px(drawn[1])) - slot
            } else {
                item.place(slot, changed && !self.held, cx);
                item.size = bounds.size;
                item.advance(window, cx) - slot
            }
        };
        window.with_element_offset(offset, |window| {
            if self.leaving {
                // gpui 按裁剪区登记命中区域,裁成空就收不到鼠标和触摸;绘制时用的是外层的裁剪区。
                let mask = ContentMask {
                    bounds: Bounds::default(),
                };
                window.with_content_mask(Some(mask), |window| child.prepaint(window, cx));
            } else {
                child.prepaint(window, cx);
            }
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}
