//! 动效基础:三个速度档、可打断的弹簧值、"弹簧进场 + 缓出退场"的显隐值。
//!
//! 时间一律取框架时钟(`cx.background_executor().now()`),测试里用 `advance_clock` 就能逐帧推进。

use std::f32::consts::TAU;
use std::time::Duration;

use gpui_kit::base::animation::cubic_bezier;
use gpui_kit::base::motion::{self, Easing, Interpolate, ReducedMotion, Transition, TransitionId};
use gpui_kit::{App, ElementId, Pixels, SpringConfig, SpringState, Window};
use web_time::Instant;

use crate::tokens::{Curve, EASE_EXIT, Spring, Timing};

/// 速度档:按移动物体的大小选。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    /// 悬停、按压、焦点环、淡入淡出、勾选、菜单打开。
    #[default]
    Fast,
    /// 选中指示器、开关滑块、要准确停位的面板。
    Moderate,
    /// 对话框等大面积表面。
    Slow,
}

impl Tier {
    pub const fn token(self) -> &'static Spring {
        match self {
            Self::Fast => &Spring::FAST,
            Self::Moderate => &Spring::MODERATE,
            Self::Slow => &Spring::SLOW,
        }
    }

    fn config(self) -> SpringConfig {
        let token = self.token();
        SpringConfig::new(token.stiffness, token.damping, 1.0)
    }

    /// gpui-base 用「无阻尼周期 + 阻尼比」描述弹簧,由刚度与阻尼(质量 1)换算。
    fn base_spring(self) -> motion::Spring {
        let token = self.token();
        let frequency = token.stiffness.sqrt();
        motion::Spring::new(Duration::from_secs_f32(TAU / frequency))
            .with_damping(token.damping / (2.0 * frequency))
    }
}

fn exit_easing() -> Easing {
    let [x1, y1, x2, y2] = EASE_EXIT;
    Easing::CubicBezier { x1, y1, x2, y2 }
}

fn now(cx: &App) -> Instant {
    cx.background_executor().now()
}

/// 归一化(0..1)数值的停稳容差。
const UNIT_EPSILON: f32 = 0.001;
/// 像素数值的停稳容差。
const PIXEL_EPSILON: f32 = 0.1;

/// 由使用者持有的弹簧值:改目标时保留当前位置和速度。
///
/// 放进实体或 `use_keyed_state`,渲染时调 [`Self::tick`]。开启减少动态效果时直接到位。
#[derive(Clone, Copy, Debug)]
pub struct SpringValue {
    state: SpringState,
    target: f32,
    at: Instant,
    tier: Tier,
    epsilon: f32,
}

impl SpringValue {
    /// 归一化数值(进度、不透明度)。
    pub fn new(value: f32, tier: Tier, cx: &App) -> Self {
        Self {
            state: SpringState {
                position: value,
                velocity: 0.0,
            },
            target: value,
            at: now(cx),
            tier,
            epsilon: UNIT_EPSILON,
        }
    }

    /// 以像素为单位的数值,容差更粗,少请求看不出变化的帧。
    pub fn pixels(value: f32, tier: Tier, cx: &App) -> Self {
        Self {
            epsilon: PIXEL_EPSILON,
            ..Self::new(value, tier, cx)
        }
    }

    pub fn value(&self) -> f32 {
        self.state.position
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// 单位每秒。
    pub fn velocity(&self) -> f32 {
        self.state.velocity
    }

    pub fn is_resting(&self) -> bool {
        self.state.position == self.target && self.state.velocity == 0.0
    }

    fn step(&mut self, now: Instant) -> f32 {
        if !self.is_resting() {
            let config = self.tier.config();
            let elapsed = now.saturating_duration_since(self.at).as_secs_f32();
            self.state = config.step(self.state, self.target, elapsed);
            if config.is_settled(self.state, self.target, self.epsilon) {
                self.snap(self.target);
            }
        }
        self.at = now;
        self.state.position
    }

    /// 推进到当前时刻并返回位置。
    pub fn advance(&mut self, cx: &App) -> f32 {
        if cx.reduce_motion() {
            self.snap(self.target);
        }
        self.step(now(cx))
    }

    pub fn set_target(&mut self, target: f32, cx: &App) {
        self.advance(cx);
        self.target = target;
        if cx.reduce_motion() {
            self.snap(target);
        }
    }

    /// 拖动松手时交给弹簧的速度;拖动中用 [`Self::snap`] 1:1 跟手。
    pub fn set_velocity(&mut self, velocity: f32, cx: &App) {
        self.advance(cx);
        if !cx.reduce_motion() {
            self.state.velocity = velocity;
        }
    }

    /// 直接到位,速度清零。
    pub fn snap(&mut self, value: f32) {
        self.state = SpringState {
            position: value,
            velocity: 0.0,
        };
        self.target = value;
    }

    /// 位置与目标一起平移:布局变化引起的位移直接到位,正在进行的运动不受影响。
    pub fn shift(&mut self, delta: f32) {
        self.state.position += delta;
        self.target += delta;
    }

    /// 渲染时调用:目标变了就转向,推进到当前帧,没停稳就请求下一帧。
    pub fn tick(&mut self, target: f32, window: &mut Window, cx: &App) -> f32 {
        if target != self.target {
            self.set_target(target, cx);
        }
        let value = self.advance(cx);
        if !self.is_resting() {
            window.request_animation_frame();
        }
        value
    }
}

/// 显隐值(0..1):进场走弹簧,退场按固定时长缓出;任何时刻反向都从当前值继续。
/// 减少动态效果时照常淡入淡出,位移部分由调用处去掉。
#[derive(Clone, Copy, Debug)]
pub struct Reveal {
    open: bool,
    spring: SpringValue,
    /// 退场起点与开始时间。
    exit: Option<(f32, Instant)>,
}

impl Reveal {
    /// 直接处于 `open` 状态,不播动画。
    pub fn new(open: bool, tier: Tier, cx: &App) -> Self {
        Self {
            open,
            spring: SpringValue::new(if open { 1.0 } else { 0.0 }, tier, cx),
            exit: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// 当前值;带回弹的档位进场时可能略大于 1。
    pub fn value(&self) -> f32 {
        self.spring.value()
    }

    pub fn is_resting(&self) -> bool {
        if self.open {
            self.spring.is_resting()
        } else {
            self.exit.is_none()
        }
    }

    /// 退场已经播完,可以卸载。
    pub fn is_hidden(&self) -> bool {
        !self.open && self.exit.is_none()
    }

    pub fn set(&mut self, open: bool, cx: &App) {
        if open == self.open {
            return;
        }
        self.advance(cx);
        self.open = open;
        let value = self.value();
        if open {
            self.exit = None;
            self.spring.snap(value);
            self.spring.target = 1.0;
            // 收起期间弹簧没有推进过,时钟从现在起算。
            self.spring.at = now(cx);
        } else {
            self.exit = Some((value, now(cx)));
        }
    }

    pub fn advance(&mut self, cx: &App) -> f32 {
        let now = now(cx);
        if self.open {
            return self.spring.step(now);
        }
        if let Some((from, started)) = self.exit {
            let duration = self.spring.tier.token().exit;
            let progress = now.saturating_duration_since(started).as_secs_f32()
                / duration.as_secs_f32();
            if progress >= 1.0 {
                self.exit = None;
                self.spring.snap(0.0);
            } else {
                let [x1, y1, x2, y2] = EASE_EXIT;
                let eased = cubic_bezier(x1, y1, x2, y2)(progress);
                self.spring.snap(from * (1.0 - eased));
            }
        }
        self.value()
    }

    /// 渲染时调用:跟上开合状态,推进到当前帧,没停稳就请求下一帧。
    pub fn tick(&mut self, open: bool, window: &mut Window, cx: &App) -> f32 {
        self.set(open, cx);
        let value = self.advance(cx);
        if !self.is_resting() {
            window.request_animation_frame();
        }
        value
    }
}

/// 按 `id` 保存状态的弹簧(归一化数值),渲染时调用。首次取值直接到位。
pub fn spring(
    id: impl Into<ElementId>,
    target: f32,
    tier: Tier,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let id = TransitionId::from(id.into());
    motion::spring(id, target, tier.base_spring(), window, cx)
}

/// [`spring`] 的像素版。
pub fn spring_px(
    id: impl Into<ElementId>,
    target: Pixels,
    tier: Tier,
    window: &mut Window,
    cx: &mut App,
) -> Pixels {
    let id = TransitionId::from(id.into());
    let policy = tier.base_spring().with_epsilon(PIXEL_EPSILON);
    motion::spring(id, target, policy, window, cx)
}

/// 由使用者持有、走「参照专用时长」的数值;需要中途瞬移或读当前值时用它,其余情况用 [`timed`]。
#[derive(Clone, Copy)]
pub(crate) struct Tween {
    target: f32,
    /// 贝塞尔曲线的起点。
    from: f32,
    state: SpringState,
    /// 贝塞尔:本段开始时间;弹簧:上次推进时间。
    at: Instant,
    /// 本段的时长与曲线;改目标时换成新的,之前那段仍按自己的走完到当前时刻。
    duration: Duration,
    curve: Curve,
}

impl Tween {
    pub(crate) fn new(value: f32, cx: &App) -> Self {
        Self {
            target: value,
            from: value,
            state: SpringState {
                position: value,
                velocity: 0.0,
            },
            at: now(cx),
            duration: Duration::ZERO,
            curve: Curve::Bezier([0.0, 0.0, 1.0, 1.0]),
        }
    }

    /// 直接到位。
    pub(crate) fn snap(&mut self, value: f32) {
        self.target = value;
        self.from = value;
        self.state = SpringState {
            position: value,
            velocity: 0.0,
        };
    }

    /// 换目标:从当前值继续;目标没变时保持原来那一段。
    pub(crate) fn set(&mut self, target: f32, timing: Timing, cx: &App) {
        self.retarget(target, timing, now(cx));
    }

    /// 推进到当前时刻并返回数值。
    pub(crate) fn step(&mut self, cx: &App) -> f32 {
        self.advance(now(cx));
        self.state.position
    }

    pub(crate) fn value(&self) -> f32 {
        self.state.position
    }

    pub(crate) fn is_resting(&self) -> bool {
        self.state.position == self.target && self.state.velocity == 0.0
    }

    fn retarget(&mut self, target: f32, timing: Timing, now: Instant) {
        self.advance(now);
        if self.target != target {
            self.target = target;
            self.from = self.state.position;
            self.at = now;
            self.duration = timing.duration;
            self.curve = timing.curve;
        }
    }

    fn advance(&mut self, now: Instant) {
        if self.state.position == self.target && self.state.velocity == 0.0 {
            self.at = now;
            return;
        }
        match self.curve {
            Curve::Bezier([x1, y1, x2, y2]) => {
                let progress = now.saturating_duration_since(self.at).as_secs_f32()
                    / self.duration.as_secs_f32();
                self.state.velocity = 0.0;
                self.state.position = if progress >= 1.0 {
                    self.target
                } else {
                    self.from + (self.target - self.from) * cubic_bezier(x1, y1, x2, y2)(progress)
                };
            }
            Curve::Spring {
                stiffness, damping, ..
            } => {
                let config = SpringConfig::new(stiffness, damping, 1.0);
                let elapsed = now.saturating_duration_since(self.at).as_secs_f32();
                self.state = config.step(self.state, self.target, elapsed);
                if config.is_settled(self.state, self.target, UNIT_EPSILON) {
                    self.state = SpringState {
                        position: self.target,
                        velocity: 0.0,
                    };
                }
                self.at = now;
            }
        }
    }
}

/// 按 `id` 保存状态、走「参照专用时长」的数值过渡,渲染时调用。首次取值直接到位;
/// 中途改目标时从当前值继续,`timing` 随每次改目标生效。
///
/// 不读减少动态效果设置:这个值驱动位移或缩放时,由调用处在减少动态效果时直接用目标值。
pub fn timed(
    id: impl Into<ElementId>,
    target: f32,
    timing: Timing,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let state = window.use_keyed_state(id.into(), cx, |_, cx| Tween {
        target,
        from: target,
        state: SpringState {
            position: target,
            velocity: 0.0,
        },
        at: now(cx),
        duration: timing.duration,
        curve: timing.curve,
    });
    let (value, moving) = state.update(cx, |tween, cx| {
        tween.retarget(target, timing, now(cx));
        (tween.value(), !tween.is_resting())
    });
    if moving {
        window.request_animation_frame();
    }
    value
}

/// 颜色、不透明度这类不涉及位移的过渡:按档位时长缓出,减少动态效果时照常播放。
pub fn ease<T>(
    id: impl Into<ElementId>,
    target: T,
    tier: Tier,
    window: &mut Window,
    cx: &mut App,
) -> T
where
    T: Interpolate + PartialEq + 'static,
{
    let policy = Transition::new(tier.token().duration)
        .easing(exit_easing())
        .reduced_motion(ReducedMotion::Continue);
    motion::transition(TransitionId::from(id.into()), target, policy, window, cx)
}
