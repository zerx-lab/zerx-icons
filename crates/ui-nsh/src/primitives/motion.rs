//! 三档速度。进场用弹簧(打断时保留速度),退场用不回弹的缓出曲线。

use nsh_core::LayoutTransition;
use nsh_core::element::AnimationEnd;
use nsh_core::prelude::*;

use crate::theme::reduced_motion;
use crate::tokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Fast,
    Moderate,
    Slow,
}

impl Tier {
    fn token(self) -> tokens::Spring {
        match self {
            Tier::Fast => tokens::Spring::FAST,
            Tier::Moderate => tokens::Spring::MODERATE,
            Tier::Slow => tokens::Spring::SLOW,
        }
    }

    pub(crate) fn spring(self) -> Spring {
        let token = self.token();
        Spring {
            stiffness: token.stiffness,
            damping: token.damping,
            mass: 1.0,
            velocity: None,
            frame_rate: None,
        }
    }

    pub(crate) fn layout(self) -> LayoutTransition {
        LayoutTransition::spring(self.spring())
    }
}

/// 透明度类的变化。减少动态效果时照常过渡。
pub fn fade(value: &AnimatedValue, to: f32, tier: Tier) -> AnimationEnd {
    if to > 0.0 {
        value.spring(to, tier.spring())
    } else {
        leave(value, to, tier)
    }
}

/// 按退场的缓出曲线走到 `to`,不回弹。
pub(crate) fn leave(value: &AnimatedValue, to: f32, tier: Tier) -> AnimationEnd {
    let [x1, y1, x2, y2] = tokens::EASE_EXIT;
    let ms = tier.token().exit.as_secs_f32() * 1000.0;
    value.timing(to, ms, Easing::Bezier(x1, y1, x2, y2))
}

/// 控件底色、文字色随状态(悬停、按下、保持按下)过渡。减少动态效果时照常过渡。
pub fn color_transition<S: Styled>(styled: S) -> S {
    let token = tokens::Timing::COLOR;
    let styled = styled
        .transition_colors()
        .duration(token.duration.as_secs_f32() * 1000.0);
    match token.curve {
        tokens::Curve::Bezier([x1, y1, x2, y2]) => styled.ease_bezier(x1, y1, x2, y2),
        tokens::Curve::Spring {
            stiffness, damping, ..
        } => styled.ease_spring(Spring {
            stiffness,
            damping,
            mass: 1.0,
            velocity: None,
            frame_rate: None,
        }),
    }
}

/// 时长 token 换成 `(毫秒, 缓动)`,给循环与定时长过渡用。
pub(crate) fn timed(token: tokens::Timing) -> (f32, Easing) {
    let easing = match token.curve {
        tokens::Curve::Bezier([x1, y1, x2, y2]) => Easing::Bezier(x1, y1, x2, y2),
        tokens::Curve::Spring { .. } => Easing::Linear,
    };
    (token.duration.as_secs_f32() * 1000.0, easing)
}

/// 回弹到 `to`(整叠、整块的「顶一下」)。减少动态效果时直接到位。
pub(crate) fn recoil(value: &AnimatedValue, to: f32) {
    match tokens::Timing::RECOIL.curve {
        tokens::Curve::Spring {
            stiffness, damping, ..
        } if !reduced_motion() => {
            value.spring(
                to,
                Spring {
                    stiffness,
                    damping,
                    mass: 1.0,
                    velocity: None,
                    frame_rate: None,
                },
            );
        }
        _ => value.set(to),
    }
}

/// 位移类的变化。减少动态效果时直接到位。
pub fn travel(value: &AnimatedValue, to: f32, tier: Tier) {
    if reduced_motion() {
        value.set(to);
    } else {
        value.spring(to, tier.spring());
    }
}
