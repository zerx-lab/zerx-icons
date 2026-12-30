//! 动画求值:某一刻各部件的进度,以及进度对应的 SVG 属性。时长与缓动同 Web 端的 motion.css。
//!
//! 进度 0 是静止,1 是动作的极限姿态;`Draw` 反过来,0 是画完,1 是还没开始画。

mod color;
mod duotone;
mod line;
mod solid;

pub use color::ZerxColorMotion;
pub use duotone::ZerxDuotoneMotion;
pub use line::ZerxLineMotion;
pub use solid::ZerxSolidMotion;

use std::{fmt::Write, time::Duration};

use web_time::Instant;

use crate::Art;

/// 会动的图标,取自 `Zerx<风格>Motion`,交给 [`ZerxIcon::animated`](crate::ZerxIcon::animated)。
#[derive(Clone, Copy, Debug)]
pub struct MotionIcon {
    /// 静止时画的图形。`solid` 的部件互相重叠时,它是合并好的整图。
    pub(crate) still: Art,
    pub(crate) action: Action,
    /// 空则保持静止。
    pub(crate) parts: &'static [Part],
    /// 部件带 `data-zx='<序号>'` 的 SVG。
    pub(crate) svg: &'static str,
}

impl MotionIcon {
    const fn new(still: Art, action: Action, parts: &'static [Part], svg: &'static str) -> Self {
        Self { still, action, parts, svg }
    }

    pub(crate) const fn still(still: Art) -> Self {
        Self { still, action: Action::Hold, parts: &[], svg: "" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Hold,
    Nudge,
    Spin,
    Swing,
    Pop,
    Blink,
    Draw,
}

/// 一个部件的极限姿态。
#[derive(Clone, Copy, Debug)]
pub(crate) enum Part {
    Pose { translate: [f32; 2], rotate: f32, scale: f32, origin: [f32; 2] },
    Fade { opacity: f32 },
    /// 一条描边,`length` 略大于中心线总长,`order` 是第几个开始。
    Stroke { length: f32, order: usize },
}

impl Part {
    /// 第几个开始;`index` 是它在部件表里的位置。
    fn order(&self, index: usize) -> usize {
        match *self {
            Self::Stroke { order, .. } => order,
            Self::Pose { .. } | Self::Fade { .. } => index,
        }
    }
    /// 写出进度为 `value` 时的属性。
    pub(crate) fn write(&self, svg: &mut String, value: f32) {
        // 写入 String 不会失败。
        let _ = match *self {
            Self::Pose { translate: [x, y], rotate, scale, origin: [ox, oy] } => write!(
                svg,
                " transform='translate({} {}) rotate({}) scale({}) translate({} {})'",
                x * value + ox,
                y * value + oy,
                rotate * value,
                1.0 + (scale - 1.0) * value,
                -ox,
                -oy
            ),
            Self::Fade { opacity } => write!(svg, " opacity='{}'", 1.0 + (opacity - 1.0) * value),
            // 虚线一段长过整条路径,间隔再长一点:偏移到头时两端的圆头都不露出来。
            Self::Stroke { length, .. } => {
                write!(svg, " stroke-dasharray='{length} {}' stroke-dashoffset='{}'", length + 1.0, (length + 0.5) * value)
            }
        };
    }
}

type Curve = [f32; 4];
const EASE: Curve = [0.2, 0.8, 0.2, 1.0];
/// CSS 的 `ease-in-out`。
const EASE_IN_OUT: Curve = [0.42, 0.0, 0.58, 1.0];
/// 相邻部件错开的毫秒数。
const STAGGER: f32 = 60.0;

/// CSS 的 `cubic-bezier()`。`x` 随参数单调,用二分求出参数。
fn ease([x1, y1, x2, y2]: Curve, x: f32) -> f32 {
    if x <= 0.0 || x >= 1.0 {
        return x.clamp(0.0, 1.0);
    }
    let at = |a: f32, b: f32, t: f32| {
        let s = 1.0 - t;
        3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..20 {
        let middle = (low + high) / 2.0;
        if at(x1, x2, middle) < x { low = middle } else { high = middle }
    }
    at(y1, y2, (low + high) / 2.0)
}

/// 逐段套用缓动的关键帧。`frames` 是「时刻, 进度」,首尾为 0 与 1。
fn keyframes(frames: &[(f32, f32)], curve: Curve, at: f32) -> f32 {
    for pair in frames.windows(2) {
        let [(start, from), (end, to)] = [pair[0], pair[1]];
        if at < end {
            return from + (to - from) * ease(curve, (at - start) / (end - start));
        }
    }
    frames.last().map_or(0.0, |&(_, value)| value)
}

impl Action {
    /// 一遍的时长(毫秒)。
    fn duration(self) -> f32 {
        match self {
            Self::Hold => 460.0,
            Self::Nudge => 400.0,
            Self::Spin => 800.0,
            Self::Swing | Self::Blink | Self::Draw => 600.0,
            Self::Pop => 250.0,
        }
    }

    /// 播到 `at`(0 到 1)时的进度。`Hold` 从 `from` 走向 `to`,其余动作的轨迹固定。
    fn value(self, at: f32, from: f32, to: f32) -> f32 {
        const VISIT: &[(f32, f32)] = &[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)];
        const SWING: &[(f32, f32)] = &[(0.0, 0.0), (0.2, 1.0), (0.45, -0.7), (0.7, 0.4), (0.88, -0.15), (1.0, 0.0)];
        match self {
            Self::Hold => from + (to - from) * ease(EASE, at),
            Self::Nudge | Self::Pop => keyframes(VISIT, EASE, at),
            Self::Blink => keyframes(VISIT, EASE_IN_OUT, at),
            Self::Spin => ease(EASE, at),
            Self::Swing => keyframes(SWING, EASE_IN_OUT, at),
            Self::Draw => 1.0 - ease(EASE_IN_OUT, at),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// 画静止图。
    Still,
    /// 画部件,下一帧还会变。
    Moving,
    /// 画部件,停在极限姿态。
    Held,
}

/// 一个图标的播放状态。
#[derive(Debug, Default)]
pub(crate) struct Playback {
    on: bool,
    /// 这一程开始的时刻;静止时没有。
    start: Option<Instant>,
    /// `Hold` 这一程开始时各部件的进度,中途反向时从这里接着走。
    from: Vec<f32>,
    pub(crate) values: Vec<f32>,
}

impl Playback {
    /// 推进到 `now`。`on` 是悬停状态;`reduced` 时不播放,也不退回,直接复位。
    pub(crate) fn advance(&mut self, icon: &MotionIcon, on: bool, reduced: bool, now: Instant) -> Phase {
        let on = on && !reduced;
        self.values.resize(icon.parts.len(), 0.0);
        self.from.resize(icon.parts.len(), 0.0);
        let hold = icon.action == Action::Hold;
        if on != self.on {
            self.on = on;
            self.from.copy_from_slice(&self.values);
            // 其余动作播一次:离开时回到静止,再次悬停从头播。
            self.start = (on || (hold && self.start.is_some())).then_some(now);
        }
        if reduced {
            self.start = None;
        }
        let Some(start) = self.start else {
            self.values.fill(0.0);
            return Phase::Still;
        };

        let elapsed = now.saturating_duration_since(start).as_secs_f32() * 1000.0;
        let duration = icon.action.duration();
        let target = if on { 1.0 } else { 0.0 };
        for (index, ((value, from), part)) in self.values.iter_mut().zip(&self.from).zip(icon.parts).enumerate() {
            let at = ((elapsed - part.order(index) as f32 * STAGGER) / duration).clamp(0.0, 1.0);
            *value = icon.action.value(at, *from, target);
        }
        if elapsed < total(icon).as_secs_f32() * 1000.0 {
            Phase::Moving
        } else if on && hold {
            Phase::Held
        } else {
            self.start = None;
            self.values.fill(0.0);
            Phase::Still
        }
    }
}

/// 整个动作的时长,含各部件的错开。
pub(crate) fn total(icon: &MotionIcon) -> Duration {
    let last = icon.parts.iter().enumerate().map(|(index, part)| part.order(index)).max().unwrap_or(0);
    let stagger = last as f32 * STAGGER;
    Duration::from_secs_f32((icon.action.duration() + stagger) / 1000.0)
}
