//! 高度按量出的布局像素过渡的区域,InputMessage、ThinkingSteps 与 AskUserQuestions 共用。
//!
//! 与 `Collapse` 原语的不同:收起后子树仍然建立(里面的状态不丢),只是不预绘制也不绘制;
//! 默认内容高度变化时也走弹簧;首次就展开时直接到位。

use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement as _, Pixels, RenderOnce, Style,
    Styled as _, Window, div, px, relative,
};

use crate::primitives::{Reveal, SpringValue, Tier};

/// `id` 在同一层级里唯一。
pub(crate) fn region(id: impl Into<ElementId>, open: bool, child: impl IntoElement) -> Region {
    Region {
        id: id.into(),
        open,
        tier: Tier::Moderate,
        follow: false,
        appear: false,
        fade: true,
        child: child.into_any_element(),
    }
}

#[derive(IntoElement)]
pub(crate) struct Region {
    id: ElementId,
    open: bool,
    tier: Tier,
    follow: bool,
    appear: bool,
    fade: bool,
    child: AnyElement,
}

impl Region {
    pub fn tier(mut self, tier: Tier) -> Self {
        self.tier = tier;
        self
    }

    /// 只在开合时过渡,内容自己变高时直接跟上。
    pub fn follow(mut self) -> Self {
        self.follow = true;
        self
    }

    /// 第一次被画到时从 0 长出来(只一次);隐含 [`Self::follow`]。
    pub fn appear(mut self) -> Self {
        self.appear = true;
        self.follow = true;
        self
    }

    /// 只收高度,不淡入淡出。
    pub fn solid(mut self) -> Self {
        self.fade = false;
        self
    }
}

struct RegionState {
    reveal: Reveal,
    height: SpringValue,
    measured: Option<f32>,
    /// `appear` 的区域被画到过了。
    started: bool,
}

impl RenderOnce for Region {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            tier,
            follow,
            appear,
            fade,
            child,
        } = self;
        let state = window.use_keyed_state(id, cx, |_, cx| RegionState {
            reveal: Reveal::new(open && !appear, tier, cx),
            height: SpringValue::pixels(0.0, tier, cx),
            measured: None,
            started: !appear,
        });
        let (height, opacity) = state.update(cx, |state, cx| {
            let progress = if state.started {
                state.reveal.tick(open, window, cx).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let shown = if cx.reduce_motion() {
                if open && state.started { 1.0 } else { 0.0 }
            } else {
                progress
            };
            // `None` 即按内容自然高度。
            let height = if follow {
                match state.measured {
                    _ if open && shown >= 1.0 => None,
                    Some(measured) => Some(measured * shown),
                    None if open && state.started => None,
                    None => Some(0.0),
                }
            } else {
                match state.measured {
                    Some(measured) => {
                        let target = if open { measured } else { 0.0 };
                        Some(state.height.tick(target, window, cx).max(0.0))
                    }
                    None if open => None,
                    None => Some(0.0),
                }
            };
            (height, if fade { progress } else { 1.0 })
        });
        // `appear` 的内容淡入由调用处按自己的节奏做。
        let opacity = if appear { 1.0 } else { opacity };
        RegionBody {
            state,
            open,
            follow,
            height,
            child: div()
                .w_full()
                .opacity(opacity)
                .child(child)
                .into_any_element(),
        }
    }
}

struct RegionBody {
    state: Entity<RegionState>,
    open: bool,
    follow: bool,
    height: Option<f32>,
    child: AnyElement,
}

impl Element for RegionBody {
    type RequestLayoutState = LayoutId;
    /// 内容是否画出来,以及是否需要裁剪。
    type PrepaintState = Option<bool>;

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
    ) -> (LayoutId, LayoutId) {
        let child = self.child.request_layout(window, cx);
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.flex_shrink = 0.0;
        if let Some(height) = self.height {
            style.size.height = px(height).into();
        }
        (window.request_layout(style, [child], cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<bool> {
        let measured = f32::from(window.layout_bounds(*child).size.height);
        let (open, follow) = (self.open, self.follow);
        let stale = self.state.update(cx, |state, cx| {
            let mut stale = false;
            if state.measured != Some(measured) {
                // 第一次量到时直接到位,之后才过渡。
                if state.measured.is_none() && !follow {
                    state.height.snap(if open { measured } else { 0.0 });
                } else {
                    stale = true;
                }
                state.measured = Some(measured);
            }
            if !state.started && open {
                state.started = true;
                state.reveal.set(true, cx);
                stale = true;
            }
            stale
        });
        if stale {
            window.request_animation_frame();
        }
        let shown = f32::from(bounds.size.height);
        if shown <= 0.0 && (self.height.is_some()) {
            return None;
        }
        let clipped = shown + 0.5 < measured;
        if clipped {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.child.prepaint(window, cx);
            });
        } else {
            self.child.prepaint(window, cx);
        }
        Some(clipped)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut LayoutId,
        painted: &mut Option<bool>,
        window: &mut Window,
        cx: &mut App,
    ) {
        match *painted {
            None => {}
            Some(true) => {
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    self.child.paint(window, cx);
                });
            }
            Some(false) => self.child.paint(window, cx),
        }
    }
}
