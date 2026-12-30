//! `Swap`:图标或文字切换。新内容淡入的同时旧内容淡出,两者叠在同一格里,中途换回从当前状态继续。

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window,
    div, point, px,
};

use super::motion::{Reveal, Tier};
use super::presence::{Shift, translate};

/// `render` 按值构建内容;新旧两份同时存在,所以传值而不是传元素。
pub fn swap<K: Clone + PartialEq + 'static, E: IntoElement + 'static>(
    id: impl Into<ElementId>,
    value: K,
    render: impl Fn(&K) -> E + 'static,
) -> Swap<K> {
    Swap {
        id: id.into(),
        value,
        render: Rc::new(move |value: &K| render(value).into_any_element()),
        reserve: Vec::new(),
        shift: None,
    }
}

#[derive(IntoElement)]
pub struct Swap<K: Clone + PartialEq + 'static> {
    id: ElementId,
    value: K,
    render: Rc<dyn Fn(&K) -> AnyElement>,
    reserve: Vec<K>,
    shift: Option<Shift>,
}

impl<K: Clone + PartialEq + 'static> Swap<K> {
    /// 列出所有可能的值,容器按其中最大的占位,切换时尺寸不变。尺寸相同的图标不需要。
    pub fn reserve(mut self, values: impl IntoIterator<Item = K>) -> Self {
        self.reserve = values.into_iter().collect();
        self
    }

    /// 文字切换时带纵向位移:旧的向上离开,新的从下方进来。
    pub fn shift(mut self, shift: Shift) -> Self {
        self.shift = Some(shift);
        self
    }
}

struct SwapState<K> {
    current: K,
    previous: Option<K>,
    enter: Reveal,
    leave: Reveal,
}

impl<K: Clone + PartialEq + 'static> RenderOnce for Swap<K> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            render,
            reserve,
            shift,
        } = self;
        let state = window.use_keyed_state(id, cx, |_, cx| SwapState {
            current: value.clone(),
            previous: None,
            enter: Reveal::new(true, Tier::Fast, cx),
            leave: Reveal::new(false, Tier::Fast, cx),
        });
        let (current, previous, enter, leave) = state.update(cx, |state, cx| {
            if state.current != value {
                let back = state.previous.as_ref() == Some(&value);
                state.previous = Some(std::mem::replace(&mut state.current, value));
                if back {
                    std::mem::swap(&mut state.enter, &mut state.leave);
                } else {
                    state.leave = state.enter;
                    state.enter = Reveal::new(false, Tier::Fast, cx);
                }
                state.enter.set(true, cx);
                state.leave.set(false, cx);
            }
            let enter = state.enter.tick(true, window, cx);
            let leave = state.leave.tick(false, window, cx);
            if state.leave.is_hidden() {
                state.previous = None;
            }
            (
                state.current.clone(),
                state.previous.clone(),
                enter.clamp(0.0, 1.0),
                leave.clamp(0.0, 1.0),
            )
        });

        let distance = match shift {
            Some(shift) if !cx.reduce_motion() => shift.distance(),
            _ => 0.0,
        };
        let cell = || {
            div()
                .col_start(1)
                .row_start(1)
                .flex()
                .items_center()
                .justify_center()
        };
        let layer = |value: &K, opacity: f32, y: f32| {
            cell()
                .opacity(opacity)
                .child(translate(render(value), point(px(0.), px(y))))
        };

        div()
            .grid()
            .grid_cols(1)
            .children(
                reserve
                    .iter()
                    .map(|value| cell().invisible().child(render(value))),
            )
            .children(previous.map(|value| layer(&value, leave, -distance * (1.0 - leave))))
            .child(layer(&current, enter, distance * (1.0 - enter)))
    }
}
