//! `Presence`:弹层、toast、对话框的进退场。从触发点方向进入(弹簧),缓出退场;
//! 退场中重新打开从当前状态继续;退场播完 `mounted` 才变 `false`。

use gpui_kit::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement as _, Pixels, Point, Styled as _, Window, div, point, px,
};

use super::motion::{Reveal, Tier};

/// 触发点所在的方向:内容从这一侧移入,退场时退回这一侧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// 进退场位移,只有三个取值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    /// 文字,4px。
    Text,
    /// 弹层,8px。
    Popup,
    /// 大块内容,16px。
    Block,
}

impl Shift {
    pub const fn distance(self) -> f32 {
        match self {
            Self::Text => 4.0,
            Self::Popup => 8.0,
            Self::Block => 16.0,
        }
    }
}

/// 一帧的进退场状态。
#[derive(Clone, Copy, Debug)]
pub struct PresenceSample {
    /// 为 `false` 时不要渲染内容。
    pub mounted: bool,
    pub exiting: bool,
    /// 0 收起,1 展开;带回弹的档位进场时可能略大于 1。
    pub progress: f32,
}

impl PresenceSample {
    pub fn opacity(&self) -> f32 {
        self.progress.clamp(0.0, 1.0)
    }

    /// 当前相对最终位置的偏移;减少动态效果时为零。
    pub fn offset(&self, from: Side, shift: Shift, cx: &App) -> Point<Pixels> {
        if cx.reduce_motion() {
            return Point::default();
        }
        let d = px(shift.distance() * (1.0 - self.progress));
        match from {
            Side::Top => point(px(0.), -d),
            Side::Bottom => point(px(0.), d),
            Side::Left => point(-d, px(0.)),
            Side::Right => point(d, px(0.)),
        }
    }

    /// 给内容套上淡入淡出和位移。
    pub fn wrap(&self, child: impl IntoElement, from: Side, shift: Shift, cx: &App) -> Div {
        div()
            .opacity(self.opacity())
            .child(translate(child, self.offset(from, shift, cx)))
    }
}

/// 渲染时调用。首次以 `open` 渲染也会播进场。
pub fn presence(
    id: impl Into<ElementId>,
    open: bool,
    tier: Tier,
    window: &mut Window,
    cx: &mut App,
) -> PresenceSample {
    let state = window.use_keyed_state(id, cx, |_, cx| Reveal::new(false, tier, cx));
    state.update(cx, |reveal, cx| {
        let progress = reveal.tick(open, window, cx);
        PresenceSample {
            mounted: !reveal.is_hidden(),
            exiting: !open,
            progress,
        }
    })
}

/// 只在绘制与命中上平移子元素,不影响布局。
pub fn translate(child: impl IntoElement, offset: Point<Pixels>) -> Translate {
    Translate {
        child: child.into_any_element(),
        offset,
    }
}

pub struct Translate {
    child: AnyElement,
    offset: Point<Pixels>,
}

impl Element for Translate {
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
        window.with_element_offset(self.offset, |window| self.child.prepaint(window, cx));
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
