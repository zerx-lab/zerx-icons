//! `Drag`:1:1 跟手、取松手速度、推算落点、停靠。行为见 `docs/component-design.md`。
//!
//! 用 touch responder 实现,没用原生的 `pan_values`:原生 pan 的起动距离固定 6pt、
//! 速度规则因平台而异、开始后无法取消,对不上行为要求。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::element::desktop::current_window;
use nsh_core::element::{
    AnimatedValue, AnimationEnd, ClaimRequest, ResponderEvent, Spring, TouchClaim, next_frame,
    watch_measure,
};
use nsh_core::input::{VELOCITY_WINDOW, VelocityTracker};
use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};
use nsh_core::{PanActivation, PointerType, TouchEvent, TouchPhase};

use crate::theme::reduced_motion;
use crate::tokens;

/// 开始拖动的距离:鼠标。
const MOUSE_DISTANCE: f32 = 4.0;
/// 开始拖动的距离:触屏和触控笔。
const TOUCH_DISTANCE: f32 = 8.0;
/// 松手前停住超过这么久,速度记为 0。
const PAUSE_MS: f64 = 40.0;
/// 速度上限(pt/s)。
const MAX_VELOCITY: f32 = 8000.0;
/// 滑行时速度每毫秒乘的系数。
const DECELERATION: f32 = 0.998;
/// 越界阻力系数。
const RUBBER_BAND: f32 = 0.55;
// 速度取样窗口 100ms 由 `VelocityTracker` 提供
const _: () = assert!(VELOCITY_WINDOW == 100.0);

/// 能拖动的方向。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DragAxis {
    X,
    Y,
    #[default]
    Both,
}

impl DragAxis {
    fn has_x(self) -> bool {
        self != Self::Y
    }

    fn has_y(self) -> bool {
        self != Self::X
    }
}

/// 停靠和让位用的弹簧档:大面积表面用 `Slow`。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpringSpeed {
    #[default]
    Moderate,
    Slow,
}

impl SpringSpeed {
    pub(super) fn token(self) -> tokens::Spring {
        match self {
            Self::Moderate => tokens::Spring::MODERATE,
            Self::Slow => tokens::Spring::SLOW,
        }
    }
}

/// token 换成 NSH 的弹簧;`velocity` 为 `None` 时沿用当前速度。
pub(super) fn spring_of(token: tokens::Spring, velocity: Option<f32>) -> Spring {
    Spring {
        stiffness: token.stiffness,
        damping: token.damping,
        mass: 1.0,
        velocity,
        frame_rate: None,
    }
}

/// 相对布局位置的偏移。
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct DragOffset {
    pub x: f32,
    pub y: f32,
}

/// 一次移动:当前偏移,以及指针自上次回调起走过的距离(换位补偿不影响它)。
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct DragMove {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
}

/// 一个方向上偏移的范围。
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct DragRange {
    pub min: f32,
    pub max: f32,
}

/// 各方向的范围,没给的方向不限。
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct DragBounds {
    pub x: Option<DragRange>,
    pub y: Option<DragRange>,
}

/// 各方向的停靠点,空表示没有。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DragSnap {
    #[prop(default)]
    pub x: Vec<f32>,
    #[prop(default)]
    pub y: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DragChange {
    /// 拖动中指针移动了。
    #[args(value)]
    Move(DragMove),
    /// 松手,参数是将要停到的偏移。
    #[args(value)]
    Release(DragOffset),
    /// `Escape`、系统收回指针或窗口失焦:回到原位。
    Cancel,
}

#[derive(Clone, PartialEq, Props)]
pub struct DragProps {
    #[prop(default)]
    pub axis: Prop<DragAxis>,
    pub bounds: Prop<Option<DragBounds>>,
    pub snap: Prop<Option<DragSnap>>,
    #[prop(default)]
    pub spring: Prop<SpringSpeed>,
    pub children: Prop<Children>,
}

/// 当前(或最近一次)被拖的手指,`Layout` 据此认出哪一项在被拖。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Grabbed {
    pub(super) touch: Option<u32>,
    pub(super) seq: u64,
}

/// `Drag` 的 ref 方法。
pub struct DragApi {
    offset: Signal<DragOffset>,
    active: Signal<bool>,
    x: AnimatedValue,
    y: AnimatedValue,
}

#[methods]
impl DragApi {
    /// 拖动中是指针所在的偏移,松手或取消后是停靠目标。
    pub fn offset(&self) -> DragOffset {
        self.offset.get()
    }

    /// 是否正在拖动。
    pub fn active(&self) -> bool {
        self.active.get()
    }
}

impl DragApi {
    /// 实际画出的偏移,可绑定到别的视图,或用 `value().await` 读取。
    pub fn translate(&self) -> (AnimatedValue, AnimatedValue) {
        (self.x, self.y)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Pressed,
    Dragging,
    /// 已取消,等手指抬起。
    Cancelled,
}

/// 从按下到抬起。
struct Press {
    touch: u32,
    down: Point<Points>,
    page: Point<Points>,
    /// 上次 `on_move` 时的指针位置。
    reported: Point<Points>,
    threshold: f32,
    /// 抓住时的偏移(去掉越界阻力)。抓住运动中的物体时要等原生端把值读回来。
    base: Option<DragOffset>,
    /// 取消时回到的位置。
    origin: DragOffset,
    /// 拖动中布局位置变化(换位、滚动)的补偿。
    shift: DragOffset,
    tracker: VelocityTracker,
    /// 最后一个速度样本及其时间。
    sample: DragOffset,
    moved_at: f64,
    /// 同一时刻的引擎时钟,给没有事件时间戳的取消(`Escape`、失焦)用。
    moved_clock: Instant,
    phase: Phase,
    /// 按下时打断了一段进行中的停靠。
    interrupted: bool,
    /// 值还没读回来就松手了。
    released: Option<f64>,
}

struct Dragger {
    props: DragProps,
    cx: Scope<DragChange>,
    owner: Owner,
    root: ElementRef,
    x: AnimatedValue,
    y: AnimatedValue,
    offset: Signal<DragOffset>,
    active: Signal<bool>,
    grabbed: Signal<Grabbed>,
    press: RefCell<Option<Press>>,
    /// 停靠动画的目标,动画结束后清空。
    flight: Cell<Option<DragOffset>>,
    generation: Cell<u64>,
    /// 布局给出的尺寸和窗口内位置。
    size: Cell<(f32, f32)>,
    page: Cell<Option<Point<Points>>>,
}

impl Dragger {
    /// 加上越界阻力和换位补偿后的偏移,不含补偿的部分用于测速。
    fn position(&self, press: &Press, base: DragOffset) -> DragOffset {
        let axis = self.props.axis.get_untracked();
        let bounds = self.props.bounds.get_untracked().unwrap_or_default();
        let size = self.size.get();
        DragOffset {
            x: if axis.has_x() {
                resist(base.x + (press.page.x.0 - press.down.x.0), bounds.x, size.0)
            } else {
                base.x
            },
            y: if axis.has_y() {
                resist(base.y + (press.page.y.0 - press.down.y.0), bounds.y, size.1)
            } else {
                base.y
            },
        }
    }

    fn unresisted(&self, offset: DragOffset) -> DragOffset {
        let bounds = self.props.bounds.get_untracked().unwrap_or_default();
        let size = self.size.get();
        DragOffset {
            x: unresist(offset.x, bounds.x, size.0),
            y: unresist(offset.y, bounds.y, size.1),
        }
    }

    fn touch(self: &Rc<Self>, event: &TouchEvent) {
        let Some(point) = event.points.iter().find(|p| p.changed) else {
            return;
        };
        if event.phase == TouchPhase::Start {
            self.down(point.id, point.page, point.pointer_type, event.timestamp);
            return;
        }
        let ours = self.press.borrow().as_ref().map(|p| p.touch);
        let Some(point) = event
            .points
            .iter()
            .find(|p| p.changed && Some(p.id) == ours)
        else {
            return;
        };
        match event.phase {
            TouchPhase::Start => {}
            TouchPhase::Move => {
                self.track(point.page, event.timestamp);
                self.follow();
            }
            TouchPhase::End => {
                self.track(point.page, event.timestamp);
                self.follow();
                self.up(event.timestamp);
            }
            TouchPhase::Cancel => {
                self.cancel();
                let press = self.press.borrow_mut().take();
                if let Some(press) = press
                    && press.phase == Phase::Pressed
                    && press.interrupted
                {
                    // 指针被系统拿走(比如外层开始滚动):接着走完
                    self.fly(press.origin, (0.0, 0.0));
                }
            }
        }
    }

    fn down(self: &Rc<Self>, touch: u32, page: Point<Points>, pointer: PointerType, time: f64) {
        if self.press.borrow().is_some() {
            return;
        }
        let flight = self.flight.take();
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        let current = self.offset.get_untracked();
        let base = flight.is_none().then(|| self.unresisted(current));
        let mut tracker = VelocityTracker::default();
        if flight.is_none() {
            tracker.add(time, point_of(current));
        }
        *self.press.borrow_mut() = Some(Press {
            touch,
            down: page,
            page,
            reported: page,
            threshold: if pointer == PointerType::Mouse {
                MOUSE_DISTANCE
            } else {
                TOUCH_DISTANCE
            },
            base,
            origin: flight.unwrap_or(current),
            shift: DragOffset::default(),
            tracker,
            sample: current,
            moved_at: time,
            moved_clock: now(),
            phase: Phase::Pressed,
            interrupted: flight.is_some(),
            released: None,
        });
        if flight.is_some() {
            // 停在当前画出的位置,再从原生端读回来
            self.x.stop();
            self.y.stop();
            let this = self.clone();
            self.owner.run(|| {
                spawn(async move {
                    // 读值要和下一帧一起等:web 上弹簧停下后只剩读值的回答时
                    // 没有东西再唤醒引擎,抓住的位置要到下一次指针事件才读回来。
                    let (x, y) = (this.x.value(), this.y.value());
                    next_frame().await;
                    let (x, y) = (x.await, y.await);
                    this.caught(generation, DragOffset { x, y });
                })
            });
        }
    }

    /// 读回了抓住时的位置。
    fn caught(self: &Rc<Self>, generation: u64, at: DragOffset) {
        if self.generation.get() != generation {
            return;
        }
        let released = {
            let mut press = self.press.borrow_mut();
            let Some(press) = press.as_mut() else {
                return;
            };
            press.base = Some(self.unresisted(at));
            press.sample = at;
            press.released
        };
        self.offset.set(at);
        self.follow();
        if let Some(time) = released {
            self.release(time);
        }
    }

    /// 记下指针位置和物体的速度样本。
    fn track(&self, page: Point<Points>, time: f64) {
        let mut press = self.press.borrow_mut();
        let Some(press) = press.as_mut() else {
            return;
        };
        press.page = page;
        if let Some(base) = press.base {
            let at = self.position(press, base);
            if at != press.sample {
                press.sample = at;
                press.moved_at = time;
                press.moved_clock = now();
                press.tracker.add(time, point_of(at));
            }
        }
    }

    /// 是否越过了开始距离。
    fn wants(&self, page: Point<Points>) -> bool {
        let press = self.press.borrow();
        let Some(press) = press.as_ref().filter(|p| p.phase == Phase::Pressed) else {
            return false;
        };
        let (dx, dy) = (page.x.0 - press.down.x.0, page.y.0 - press.down.y.0);
        let distance = match self.props.axis.get_untracked() {
            DragAxis::X => dx.abs(),
            DragAxis::Y => dy.abs(),
            DragAxis::Both => dx.hypot(dy),
        };
        distance >= press.threshold
    }

    fn grant(&self) {
        let touch = {
            let mut press = self.press.borrow_mut();
            let Some(press) = press.as_mut().filter(|p| p.phase == Phase::Pressed) else {
                return;
            };
            press.phase = Phase::Dragging;
            press.touch
        };
        self.grabbed.update(|g| {
            g.touch = Some(touch);
            g.seq += 1;
        });
        self.active.set(true);
        self.follow();
    }

    /// 拖动中让物体跟到指针处;指针动过时回调 `on_move`。
    fn follow(&self) {
        let (at, moved) = {
            let mut press = self.press.borrow_mut();
            let Some(press) = press.as_mut().filter(|p| p.phase == Phase::Dragging) else {
                return;
            };
            let Some(base) = press.base else {
                return;
            };
            let at = self.position(press, base);
            let axis = self.props.axis.get_untracked();
            let moved = (
                if axis.has_x() {
                    press.page.x.0 - press.reported.x.0
                } else {
                    0.0
                },
                if axis.has_y() {
                    press.page.y.0 - press.reported.y.0
                } else {
                    0.0
                },
            );
            press.reported = press.page;
            let at = DragOffset {
                x: at.x + press.shift.x,
                y: at.y + press.shift.y,
            };
            (at, moved)
        };
        self.x.set(at.x);
        self.y.set(at.y);
        self.offset.set(at);
        if moved != (0.0, 0.0) {
            self.cx.emit(DragChange::Move(DragMove {
                x: at.x,
                y: at.y,
                dx: moved.0,
                dy: moved.1,
            }));
        }
    }

    fn up(self: &Rc<Self>, time: f64) {
        let (releases, tapped, waiting) = {
            let press = self.press.borrow();
            let Some(press) = press.as_ref() else {
                return;
            };
            // 按停了运动中的物体再原地松手,按零速度的松手算
            let tapped = press.phase == Phase::Pressed && press.interrupted;
            (
                press.phase == Phase::Dragging || tapped,
                tapped,
                press.base.is_none(),
            )
        };
        if tapped {
            // 这一下是用来停住它的,里面的控件不算点击
            self.root.cancel_press();
        }
        if !releases {
            self.press.borrow_mut().take();
        } else if waiting {
            if let Some(press) = self.press.borrow_mut().as_mut() {
                press.released = Some(time);
            }
        } else {
            self.release(time);
        }
    }

    fn release(self: &Rc<Self>, time: f64) {
        let Some(press) = self.press.borrow_mut().take() else {
            return;
        };
        let ((vx, vy), from) = if press.phase == Phase::Pressed {
            ((0.0, 0.0), self.offset.get_untracked())
        } else {
            (
                velocity(&press, time - press.moved_at),
                DragOffset {
                    x: press.sample.x + press.shift.x,
                    y: press.sample.y + press.shift.y,
                },
            )
        };
        let axis = self.props.axis.get_untracked();
        let bounds = self.props.bounds.get_untracked().unwrap_or_default();
        let snap = self.props.snap.get_untracked().unwrap_or_default();
        let token = self.props.spring.get_untracked().token();
        let reduced = reduced_motion();
        let settle = |value: AnimatedValue, from, velocity, range, snaps: &[f32]| {
            let (to, glide) = landing(from, velocity, range, snaps);
            let end = if reduced {
                value.set(to);
                None
            } else if glide {
                Some(value.decay(Some(velocity), DECELERATION))
            } else {
                Some(value.spring(to, spring_of(token, Some(velocity))))
            };
            (to, end)
        };
        let (x, end_x) = if axis.has_x() {
            settle(self.x, from.x, vx, bounds.x, &snap.x)
        } else {
            (from.x, None)
        };
        let (y, end_y) = if axis.has_y() {
            settle(self.y, from.y, vy, bounds.y, &snap.y)
        } else {
            (from.y, None)
        };
        let target = DragOffset { x, y };
        self.land(target, [end_x, end_y]);
        self.offset.set(target);
        self.let_go();
        self.cx.emit(DragChange::Release(target));
    }

    /// 带着 `velocity` 用弹簧回到 `to`。
    fn fly(self: &Rc<Self>, to: DragOffset, velocity: (f32, f32)) {
        if reduced_motion() {
            self.x.set(to.x);
            self.y.set(to.y);
            self.land(to, [None, None]);
        } else {
            let token = self.props.spring.get_untracked().token();
            let ends = [
                Some(self.x.spring(to.x, spring_of(token, Some(velocity.0)))),
                Some(self.y.spring(to.y, spring_of(token, Some(velocity.1)))),
            ];
            self.land(to, ends);
        }
        self.offset.set(to);
    }

    /// 记住飞行目标,动画结束后清掉。
    fn land(self: &Rc<Self>, target: DragOffset, ends: [Option<AnimationEnd>; 2]) {
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        if ends.iter().all(Option::is_none) {
            self.flight.set(None);
            return;
        }
        self.flight.set(Some(target));
        let this = self.clone();
        self.owner.run(|| {
            spawn(async move {
                for end in ends.into_iter().flatten() {
                    end.await;
                }
                if this.generation.get() == generation {
                    this.flight.set(None);
                }
            })
        });
    }

    fn cancel(self: &Rc<Self>) {
        let (origin, velocity) = {
            let mut press = self.press.borrow_mut();
            let Some(press) = press.as_mut().filter(|p| p.phase == Phase::Dragging) else {
                return;
            };
            press.phase = Phase::Cancelled;
            let idle = now().saturating_duration_since(press.moved_clock);
            (press.origin, velocity(press, idle.as_secs_f64() * 1000.0))
        };
        self.fly(origin, velocity);
        self.let_go();
        self.cx.emit(DragChange::Cancel);
    }

    fn let_go(&self) {
        self.grabbed.update(|g| g.touch = None);
        self.active.set(false);
    }

    /// 布局位置或尺寸变了(滚动也算,transform 不算)。
    fn measured(&self, page: Point<Points>, width: f32, height: f32) {
        self.size.set((width, height));
        let Some(previous) = self.page.replace(Some(page)) else {
            return;
        };
        if previous == page {
            return;
        }
        {
            let mut press = self.press.borrow_mut();
            let Some(press) = press.as_mut().filter(|p| p.phase == Phase::Dragging) else {
                return;
            };
            let axis = self.props.axis.get_untracked();
            if axis.has_x() {
                press.shift.x -= page.x.0 - previous.x.0;
            }
            if axis.has_y() {
                press.shift.y -= page.y.0 - previous.y.0;
            }
        }
        self.follow();
    }
}

/// 物体现在的速度;停住超过 `PAUSE_MS` 记为 0。
fn velocity(press: &Press, idle_ms: f64) -> (f32, f32) {
    if idle_ms > PAUSE_MS {
        return (0.0, 0.0);
    }
    let (x, y) = press.tracker.velocity();
    (
        x.clamp(-MAX_VELOCITY, MAX_VELOCITY),
        y.clamp(-MAX_VELOCITY, MAX_VELOCITY),
    )
}

fn point_of(offset: DragOffset) -> Point<Points> {
    Point {
        x: px(offset.x),
        y: px(offset.y),
    }
}

/// 越界阻力里的长度 `d`:范围长度,范围为 0 或无限时取物体自身长度。
fn reach(range: DragRange, length: f32) -> f32 {
    let span = range.max - range.min;
    if span > 0.0 && span.is_finite() {
        span
    } else {
        length
    }
}

fn resist(raw: f32, range: Option<DragRange>, length: f32) -> f32 {
    let Some(range) = range else {
        return raw;
    };
    let d = reach(range, length);
    let shown = |over: f32| {
        if d > 0.0 {
            (1.0 - 1.0 / (RUBBER_BAND * over / d + 1.0)) * d
        } else {
            0.0
        }
    };
    if raw > range.max {
        range.max + shown(raw - range.max)
    } else if raw < range.min {
        range.min - shown(range.min - raw)
    } else {
        raw
    }
}

/// `resist` 的反函数:抓住越界中的物体时不跳动。
fn unresist(shown: f32, range: Option<DragRange>, length: f32) -> f32 {
    let Some(range) = range else {
        return shown;
    };
    let d = reach(range, length);
    let raw = |seen: f32| {
        // 阻力后的越界量不会达到 d
        let seen = seen.min(d * 0.999);
        if d > 0.0 {
            d * seen / (RUBBER_BAND * (d - seen))
        } else {
            0.0
        }
    };
    if shown > range.max {
        range.max + raw(shown - range.max)
    } else if shown < range.min {
        range.min - raw(range.min - shown)
    } else {
        shown
    }
}

/// 松手后停到哪里;`true` 表示自然滑行过去。
fn landing(from: f32, velocity: f32, range: Option<DragRange>, snaps: &[f32]) -> (f32, bool) {
    let projected = from + velocity / (1000.0 * (1.0 - DECELERATION));
    if let Some(nearest) = snaps
        .iter()
        .copied()
        .min_by(|a, b| (a - projected).abs().total_cmp(&(b - projected).abs()))
    {
        return (nearest, false);
    }
    match range {
        Some(r) if projected > r.max => (r.max, false),
        Some(r) if projected < r.min => (r.min, false),
        _ => (projected, true),
    }
}

/// 可拖动的视图,根节点跟手。
#[component(methods = DragApi)]
pub fn Drag(props: DragProps, cx: Scope<DragChange>) -> impl IntoElement {
    let children = props.children;
    let axis = props.axis.get_untracked();
    let x = animated_value(0.0);
    let y = animated_value(0.0);
    let offset = signal(DragOffset::default());
    let active = signal(false);
    let grabbed = global::<Grabbed>();
    let root = element_ref();
    cx.methods(DragApi {
        offset,
        active,
        x,
        y,
    });
    let dragger = Rc::new(Dragger {
        props,
        cx,
        owner: Owner::current(),
        root,
        x,
        y,
        offset,
        active,
        grabbed,
        press: RefCell::default(),
        flight: Cell::default(),
        generation: Cell::default(),
        size: Cell::default(),
        page: Cell::default(),
    });

    let this = dragger.clone();
    watch_measure(
        move || root.node(),
        move |m, _| this.measured(m.page, m.frame.size.width.0, m.frame.size.height.0),
    );
    // `Escape` 只在拖动时接管,不抢对话框等的按键
    let this = dragger.clone();
    effect(move || {
        if active.get() {
            let this = this.clone();
            on_key("escape", move |_| this.cancel());
        }
    });
    let this = dragger.clone();
    current_window().on_focus_change(move |focused| {
        if !focused {
            this.cancel();
        }
    });
    cleanup(move || {
        if active.get_untracked() {
            grabbed.update(|g| g.touch = None);
        }
    });

    // 让外层滚动容器等到拖动方向确定,否则触屏上 6pt 就被它抢走
    let distance = px(TOUCH_DISTANCE);
    let activation = match axis {
        DragAxis::X => PanActivation::horizontal(distance, distance),
        DragAxis::Y => PanActivation::vertical(distance, distance),
        DragAxis::Both => PanActivation::default()
            .active_offset_x(distance)
            .active_offset_y(distance),
    };
    let claim = dragger.clone();
    let touch = dragger.clone();
    let grant = dragger.clone();
    let terminate = dragger;
    view()
        .element_ref(&root)
        .bind_translate_x(&x)
        .bind_translate_y(&y)
        .pan_activation(activation)
        .claim_touches(TouchClaim::on_move().ask(move |request: &ClaimRequest| {
            if claim.wants(request.event.page) {
                request.claim();
            }
        }))
        .keep_touches(true)
        .on_touch(move |e: &TouchEvent| touch.touch(e))
        .on_responder_grant(move |_: &ResponderEvent| grant.grant())
        .on_responder_terminate(move |_: &ResponderEvent| terminate.cancel())
        .child(children)
}

#[cfg(test)]
mod tests;
