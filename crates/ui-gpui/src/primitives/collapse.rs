//! `Collapse`:展开到量出的确切高度。只在自身开合时播放,内容高度变化时直接跟上。
//! 减少动态效果时高度一步到位,只淡入淡出。收起并播完后不渲染内容。

use gpui_kit::base::MotionReveal;
use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window,
    div,
};

use super::motion::{Reveal, Tier};

/// `id` 在同一层级里唯一。首次就以 `open` 渲染时直接展开,不播动画。
pub fn collapse(id: impl Into<ElementId>, open: bool, child: impl IntoElement) -> Collapse {
    Collapse {
        id: id.into(),
        open,
        tier: Tier::Moderate,
        detach: false,
        child: child.into_any_element(),
    }
}

#[derive(IntoElement)]
pub struct Collapse {
    id: ElementId,
    open: bool,
    tier: Tier,
    detach: bool,
    child: AnyElement,
}

impl Collapse {
    /// 按移动内容的大小选档,默认 `Moderate`。
    pub fn tier(mut self, tier: Tier) -> Self {
        self.tier = tier;
        self
    }

    /// 收起并播完后脱离布局,父级的 `gap` 不再给它留位置。用负外边距抵 `gap` 不行:
    /// taffy 量父级的自动高度时不会减掉它。
    pub(crate) fn detach_when_hidden(mut self) -> Self {
        self.detach = true;
        self
    }
}

impl RenderOnce for Collapse {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (open, tier) = (self.open, self.tier);
        let state_id = ElementId::NamedChild(self.id.clone().into(), "zx-collapse".into());
        let state = window.use_keyed_state(state_id, cx, |_, cx| Reveal::new(open, tier, cx));
        let (value, hidden) = state.update(cx, |reveal, cx| {
            let value = reveal.tick(open, window, cx).clamp(0.0, 1.0);
            (value, reveal.is_hidden())
        });
        if hidden {
            return if self.detach { div().absolute() } else { div() };
        }
        let height = if cx.reduce_motion() { 1.0 } else { value };
        div()
            .w_full()
            .opacity(value)
            .child(MotionReveal::new(self.id, height, self.child))
    }
}
