//! `Drag`:拖动时 1:1 跟手,松手后带着速度滑行、停靠或回到边界。
//!
//! [`Drag`] 由视图持有,[`drag_area`] 每帧把内容画在它的偏移处。偏移以内容自己的布局位置为原点。
//!
//! ```ignore
//! drag_area(&self.drag, thumb)
//!     .axis(DragAxis::X)
//!     .bounds_x(px(0.)..=px(200.))
//!     .snap_x([px(0.), px(100.), px(200.)])
//!     .on_release(|target, _, _| println!("停在 {:?}", target.x))
//! ```

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::RangeInclusive;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, RenderOnce, Subscription, TouchDragEvent, TouchPhase, Window,
    deferred, point, px,
};
use web_time::Instant;

use super::motion::{SpringValue, Tier};

#[cfg(test)]
mod tests;

/// 越过这段距离才算拖动。
const START_MOUSE: f32 = 4.0;
const START_TOUCH: f32 = 8.0;
/// 用松手前这段时间内的位置估算速度。
const SAMPLE_WINDOW: Duration = Duration::from_millis(100);
/// 松手前停住超过这段时间,速度算 0。
const PAUSE: Duration = Duration::from_millis(40);
const MAX_SPEED: f32 = 8000.0;
/// 滑行时速度每毫秒乘以它。
const DECELERATION: f32 = 0.998;
/// 越界阻力系数。
const RESISTANCE: f32 = 0.55;
/// 滑行只剩这么多像素时直接停住。
const GLIDE_REST: f32 = 0.25;

/// 允许拖动的方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragAxis {
    X,
    Y,
    #[default]
    Both,
}

impl DragAxis {
    fn allows(self, axis: usize) -> bool {
        match self {
            Self::X => axis == 0,
            Self::Y => axis == 1,
            Self::Both => true,
        }
    }

    fn distance(self, delta: [f32; 2]) -> f32 {
        match self {
            Self::X => delta[0].abs(),
            Self::Y => delta[1].abs(),
            Self::Both => delta[0].hypot(delta[1]),
        }
    }
}

/// 拖动中的一次移动。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragMove {
    /// 当前偏移,已计入越界阻力。
    pub offset: Point<Pixels>,
    /// 指针相对上一次事件走了多少。换位判断用它的方向,不能用偏移之差:换位本身会改变偏移。
    pub movement: Point<Pixels>,
}

/// 惯性滑行的时间常数(秒):速度按 `e^(-t/τ)` 衰减。
fn glide_time() -> f32 {
    -0.001 / DECELERATION.ln()
}

fn array(point: Point<Pixels>) -> [f32; 2] {
    [point.x.as_f32(), point.y.as_f32()]
}

fn pixels([x, y]: [f32; 2]) -> Point<Pixels> {
    point(px(x), px(y))
}

/// 一个方向上允许的偏移与停靠点。
#[derive(Clone, Debug, Default)]
struct Limits {
    bounds: Option<(f32, f32)>,
    snap: Vec<f32>,
}

impl Limits {
    fn clamp(&self, value: f32) -> f32 {
        match self.bounds {
            Some((min, max)) => value.max(min).min(max),
            None => value,
        }
    }

    fn length(&self, own: f32) -> f32 {
        match self.bounds {
            Some((min, max)) if max > min => max - min,
            _ => own.max(1.0),
        }
    }

    /// 指针要求的偏移 → 画出的偏移。
    fn resist(&self, raw: f32, own: f32) -> f32 {
        let edge = self.clamp(raw);
        let over = raw - edge;
        let length = self.length(own);
        edge + over.signum() * (1.0 - 1.0 / (RESISTANCE * over.abs() / length + 1.0)) * length
    }

    /// [`Self::resist`] 的反函数:在越界处重新抓住时,从画出的位置接着拖。
    fn unresist(&self, shown: f32, own: f32) -> f32 {
        let edge = self.clamp(shown);
        let over = shown - edge;
        let length = self.length(own);
        // 阻力曲线永远到不了 `length`,弹簧的越界却可能超过它。
        let ratio = (over.abs() / length).min(0.99);
        edge + over.signum() * ratio / (1.0 - ratio) * length / RESISTANCE
    }

    /// 画出的位置相对指针的速度比。
    fn resist_rate(&self, raw: f32, own: f32) -> f32 {
        let over = (raw - self.clamp(raw)).abs();
        if over == 0.0 {
            return 1.0;
        }
        RESISTANCE / (RESISTANCE * over / self.length(own) + 1.0).powi(2)
    }

    /// 松手后由弹簧带去的目标;`None` 表示自然滑行。
    fn target(&self, position: f32, velocity: f32) -> Option<f32> {
        let landing = position + velocity * glide_time();
        let nearest = self
            .snap
            .iter()
            .copied()
            .min_by(|a, b| (a - landing).abs().total_cmp(&(b - landing).abs()));
        if let Some(snap) = nearest {
            return Some(self.clamp(snap));
        }
        let clamped = self.clamp(landing);
        (clamped != landing || velocity == 0.0).then_some(clamped)
    }
}

/// 自然滑行:位置是时间的函数,与帧率无关。
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f32,
    velocity: f32,
    started: Instant,
}

impl Glide {
    fn end(&self) -> f32 {
        self.from + self.velocity * glide_time()
    }

    fn position(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f32();
        self.end() - self.velocity * glide_time() * (-elapsed / glide_time()).exp()
    }
}

/// 一个方向上的偏移。
#[derive(Clone, Copy, Debug)]
struct Track {
    value: SpringValue,
    glide: Option<Glide>,
}

impl Track {
    fn position(&self) -> f32 {
        self.value.value()
    }

    /// 不再受干扰时会停在哪里。
    fn rest(&self) -> f32 {
        self.glide.map_or(self.value.target(), |glide| glide.end())
    }

    fn is_resting(&self) -> bool {
        self.glide.is_none() && self.value.is_resting()
    }

    fn advance(&mut self, now: Instant, cx: &App) {
        if let Some(glide) = self.glide {
            let position = glide.position(now);
            if (glide.end() - position).abs() <= GLIDE_REST {
                self.stop_at(glide.end());
            } else {
                self.value.snap(position);
            }
        } else {
            self.value.advance(cx);
        }
    }

    fn stop_at(&mut self, position: f32) {
        self.glide = None;
        self.value.snap(position);
    }

    fn spring_to(&mut self, target: f32, velocity: f32, cx: &App) {
        self.stop_at(self.position());
        self.value.set_velocity(velocity, cx);
        self.value.set_target(target, cx);
    }

    fn release(&mut self, limits: &Limits, velocity: f32, now: Instant, cx: &App) {
        match limits.target(self.position(), velocity) {
            Some(target) => self.spring_to(target, velocity, cx),
            None => {
                let glide = Glide {
                    from: self.position(),
                    velocity,
                    started: now,
                };
                if cx.reduce_motion() {
                    self.stop_at(glide.end());
                } else {
                    self.glide = Some(glide);
                }
            }
        }
    }
}

/// 一次按下,越过开始距离后成为拖动。
struct Grab {
    touch: bool,
    /// 按下时的指针、偏移(去掉阻力)和内容的布局位置。
    pointer: [f32; 2],
    raw: [f32; 2],
    origin: [f32; 2],
    /// 取消时回到这里。
    rest: [f32; 2],
    last: [f32; 2],
    samples: VecDeque<(Instant, [f32; 2])>,
    /// 按下时物体还在动。
    caught: bool,
    dragging: Option<Dragging>,
}

struct Dragging {
    /// 拖动期间拦截 `Escape`。
    _escape: Subscription,
    /// 点进未激活的窗口时,拖动可能先于窗口激活开始,这时不能当成失去焦点。
    window_was_active: bool,
}

impl Grab {
    fn sample(&mut self, now: Instant, pointer: [f32; 2]) {
        self.last = pointer;
        self.samples.push_back((now, pointer));
        while let Some((at, _)) = self.samples.front()
            && now.saturating_duration_since(*at) > SAMPLE_WINDOW
        {
            self.samples.pop_front();
        }
    }

    /// 对取样做加权直线拟合,越新的权重越大。
    fn velocity(&self, now: Instant) -> [f32; 2] {
        let Some((newest, _)) = self.samples.back() else {
            return [0.0; 2];
        };
        if now.saturating_duration_since(*newest) > PAUSE {
            return [0.0; 2];
        }
        let window = SAMPLE_WINDOW.as_secs_f32();
        let weighted = self.samples.iter().filter_map(|(at, position)| {
            let age = now.saturating_duration_since(*at).as_secs_f32();
            (age <= window).then(|| (1.0 - 0.75 * age / window, -age, position))
        });
        let (mut weight, mut time, mut center) = (0.0, 0.0, [0.0; 2]);
        for (w, t, position) in weighted.clone() {
            weight += w;
            time += w * t;
            center[0] += w * position[0];
            center[1] += w * position[1];
        }
        if weight == 0.0 {
            return [0.0; 2];
        }
        let (time, center) = (time / weight, center.map(|c| c / weight));
        let (mut spread, mut slope) = (0.0, [0.0; 2]);
        for (w, t, position) in weighted {
            spread += w * (t - time).powi(2);
            slope[0] += w * (t - time) * (position[0] - center[0]);
            slope[1] += w * (t - time) * (position[1] - center[1]);
        }
        if spread < 1e-9 {
            return [0.0; 2];
        }
        slope.map(|s| (s / spread).clamp(-MAX_SPEED, MAX_SPEED))
    }
}

struct State {
    tracks: [Track; 2],
    axis: DragAxis,
    limits: [Limits; 2],
    /// 内容最近一次的布局位置与尺寸。
    origin: [f32; 2],
    size: [f32; 2],
    grab: Option<Grab>,
}

impl State {
    fn offset(&self) -> [f32; 2] {
        [self.tracks[0].position(), self.tracks[1].position()]
    }

    fn is_dragging(&self) -> bool {
        self.grab.as_ref().is_some_and(|grab| grab.dragging.is_some())
    }

    fn is_resting(&self) -> bool {
        self.tracks.iter().all(Track::is_resting)
    }

    fn advance(&mut self, cx: &App) {
        let now = cx.background_executor().now();
        for track in &mut self.tracks {
            track.advance(now, cx);
        }
    }

    fn press(&mut self, pointer: [f32; 2], touch: bool, cx: &App) {
        self.advance(cx);
        let caught = !self.is_resting();
        let rest = [self.tracks[0].rest(), self.tracks[1].rest()];
        let mut raw = self.offset();
        for axis in 0..2 {
            // 按住就停下,不等越过开始距离。
            self.tracks[axis].stop_at(raw[axis]);
            raw[axis] = self.limits[axis].unresist(raw[axis], self.size[axis]);
        }
        let mut grab = Grab {
            touch,
            pointer,
            raw,
            origin: self.origin,
            rest,
            last: pointer,
            samples: VecDeque::new(),
            caught,
            dragging: None,
        };
        grab.sample(cx.background_executor().now(), pointer);
        self.grab = Some(grab);
    }

    /// 指针要求的偏移。内容的布局位置在拖动中变了(换位、滚动)就补回来,抓取点仍在指针下。
    fn requested(&self, grab: &Grab, axis: usize) -> f32 {
        grab.raw[axis] + grab.last[axis] - grab.pointer[axis] + grab.origin[axis]
            - self.origin[axis]
    }

    fn follow(&mut self) {
        let Some(grab) = &self.grab else { return };
        if grab.dragging.is_none() {
            return;
        }
        for axis in 0..2 {
            if self.axis.allows(axis) {
                let raw = self.requested(grab, axis);
                let shown = self.limits[axis].resist(raw, self.size[axis]);
                self.tracks[axis].stop_at(shown);
            }
        }
    }

    /// 画出的位置此刻的速度。没越过开始距离时物体没有动,速度为 0。
    fn velocity(&self, grab: &Grab, now: Instant) -> [f32; 2] {
        if grab.dragging.is_none() {
            return [0.0; 2];
        }
        let mut velocity = grab.velocity(now);
        for axis in 0..2 {
            velocity[axis] *= if self.axis.allows(axis) {
                let raw = self.requested(grab, axis);
                self.limits[axis].resist_rate(raw, self.size[axis])
            } else {
                0.0
            };
        }
        velocity
    }

    /// 结束按住,返回最终会停在哪里;只是点了一下静止的物体时返回 `None`。
    fn release(&mut self, cx: &App) -> Option<[f32; 2]> {
        let grab = self.grab.take()?;
        if grab.dragging.is_none() && !grab.caught {
            return None;
        }
        let now = cx.background_executor().now();
        let velocity = self.velocity(&grab, now);
        for axis in 0..2 {
            self.tracks[axis].release(&self.limits[axis], velocity[axis], now, cx);
        }
        Some([self.tracks[0].rest(), self.tracks[1].rest()])
    }

    fn cancel(&mut self, cx: &App) -> bool {
        let Some(grab) = self.grab.take() else {
            return false;
        };
        let velocity = self.velocity(&grab, cx.background_executor().now());
        for axis in 0..2 {
            self.tracks[axis].spring_to(grab.rest[axis], velocity[axis], cx);
        }
        grab.dragging.is_some()
    }
}

/// 一个可拖动物体的状态。克隆后仍指向同一份。
#[derive(Clone)]
pub struct Drag(Rc<RefCell<State>>);

impl Drag {
    /// `tier` 是松手后停靠的速度档:一般用 `Moderate`,对话框、抽屉等大面积表面用 `Slow`。
    pub fn new(tier: Tier, cx: &App) -> Self {
        let track = Track {
            value: SpringValue::pixels(0.0, tier, cx),
            glide: None,
        };
        Self(Rc::new(RefCell::new(State {
            tracks: [track; 2],
            axis: DragAxis::default(),
            limits: Default::default(),
            origin: [0.0; 2],
            size: [0.0; 2],
            grab: None,
        })))
    }

    /// 最近一帧画出的偏移。
    pub fn offset(&self) -> Point<Pixels> {
        pixels(self.0.borrow().offset())
    }

    /// 正在被拖动。按下但没越过开始距离时为 `false`。
    pub fn is_active(&self) -> bool {
        self.0.borrow().is_dragging()
    }

    /// 没有被按住,也没有在滑行或停靠途中。
    pub fn is_resting(&self) -> bool {
        let state = self.0.borrow();
        state.grab.is_none() && state.is_resting()
    }

    /// 由弹簧移到 `offset`,供键盘等途径使用。正被按住时不生效。调用后需要通知视图重绘。
    pub fn move_to(&self, offset: Point<Pixels>, cx: &App) {
        let mut state = self.0.borrow_mut();
        if state.grab.is_some() {
            return;
        }
        state.advance(cx);
        for (track, target) in state.tracks.iter_mut().zip(array(offset)) {
            let velocity = track.value.velocity();
            track.spring_to(target, velocity, cx);
        }
    }

    /// 直接到位,不播动画。正被按住时不生效。
    pub fn jump_to(&self, offset: Point<Pixels>) {
        let mut state = self.0.borrow_mut();
        if state.grab.is_some() {
            return;
        }
        for (track, target) in state.tracks.iter_mut().zip(array(offset)) {
            track.stop_at(target);
        }
    }
}

type OffsetHandler = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;
type MoveHandler = Rc<dyn Fn(DragMove, &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Default)]
struct Handlers {
    on_move: Option<MoveHandler>,
    on_release: Option<OffsetHandler>,
    on_cancel: Option<Handler>,
    on_tap: Option<Handler>,
}

/// 把 `child` 画在 `drag` 的偏移处,并接收拖动。
pub fn drag_area(drag: &Drag, child: impl IntoElement) -> DragArea {
    DragArea {
        drag: drag.clone(),
        child: child.into_any_element(),
        axis: DragAxis::default(),
        limits: Default::default(),
        disabled: false,
        raised: false,
        handlers: Handlers::default(),
    }
}

#[derive(IntoElement)]
pub struct DragArea {
    drag: Drag,
    child: AnyElement,
    axis: DragAxis,
    limits: [Limits; 2],
    disabled: bool,
    raised: bool,
    handlers: Handlers,
}

impl DragArea {
    pub fn axis(mut self, axis: DragAxis) -> Self {
        self.axis = axis;
        self
    }

    /// 水平方向允许的偏移;拖出去有阻力,松手后回到边界。
    pub fn bounds_x(mut self, range: RangeInclusive<Pixels>) -> Self {
        self.limits[0].bounds = Some((range.start().as_f32(), range.end().as_f32()));
        self
    }

    pub fn bounds_y(mut self, range: RangeInclusive<Pixels>) -> Self {
        self.limits[1].bounds = Some((range.start().as_f32(), range.end().as_f32()));
        self
    }

    /// 水平方向的停靠点(偏移)。
    pub fn snap_x(mut self, offsets: impl IntoIterator<Item = Pixels>) -> Self {
        self.limits[0].snap = offsets.into_iter().map(|offset| offset.as_f32()).collect();
        self
    }

    pub fn snap_y(mut self, offsets: impl IntoIterator<Item = Pixels>) -> Self {
        self.limits[1].snap = offsets.into_iter().map(|offset| offset.as_f32()).collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 拖动和停靠途中画在兄弟元素之上。拖动排序时要开,否则会被后面的项盖住。
    pub fn raised(mut self, raised: bool) -> Self {
        self.raised = raised;
        self
    }

    pub fn on_move(mut self, f: impl Fn(DragMove, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.on_move = Some(Rc::new(f));
        self
    }

    /// 松手时调用,参数是最终会停在的偏移。
    pub fn on_release(
        mut self,
        f: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_release = Some(Rc::new(f));
        self
    }

    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.handlers.on_cancel = Some(Rc::new(f));
        self
    }

    /// 没越过开始距离就松手。触屏上要用它而不是子元素的 `on_click`:
    /// gpui 在手指按下时就把这次触摸判给拖动,不再合成点击。
    pub fn on_tap(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.handlers.on_tap = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DragArea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let raised = self.raised && !self.drag.is_resting();
        {
            let mut state = self.drag.0.borrow_mut();
            state.axis = self.axis;
            state.limits = self.limits;
        }
        let surface = DragSurface {
            drag: self.drag,
            child: self.child,
            disabled: self.disabled,
            handlers: self.handlers,
        };
        if raised {
            deferred(surface).into_any_element()
        } else {
            surface.into_any_element()
        }
    }
}

struct DragSurface {
    drag: Drag,
    child: AnyElement,
    disabled: bool,
    handlers: Handlers,
}

impl Element for DragSurface {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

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
    ) -> Hitbox {
        let (offset, canceled) = {
            let mut state = self.drag.0.borrow_mut();
            state.origin = array(bounds.origin);
            state.size = [bounds.size.width.as_f32(), bounds.size.height.as_f32()];

            let active = window.is_window_active();
            let blurred = match state.grab.as_mut().and_then(|grab| grab.dragging.as_mut()) {
                Some(dragging) => {
                    let blurred = dragging.window_was_active && !active;
                    dragging.window_was_active |= active;
                    blurred
                }
                None => false,
            };
            state.follow();
            let canceled = (blurred || self.disabled) && state.cancel(cx);
            state.advance(cx);
            if !state.is_resting() {
                window.request_animation_frame();
            }
            (pixels(state.offset()), canceled)
        };
        if canceled && let Some(on_cancel) = self.handlers.on_cancel.clone() {
            window.defer(cx, move |window, cx| on_cancel(window, cx));
        }
        window.with_element_offset(offset, |window| {
            let shown = Bounds::new(bounds.origin + offset, bounds.size);
            let hitbox = window.insert_hitbox(shown, HitboxBehavior::Normal);
            self.child.prepaint(window, cx);
            hitbox
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.disabled {
            self.child.paint(window, cx);
            return;
        }
        let session = Session {
            drag: self.drag.clone(),
            handlers: self.handlers.clone(),
            view: window.current_view(),
        };
        // 冒泡时后注册的先收到。按下与移动要让嵌套在里面的拖动先处理,所以在子元素之前注册;
        // 松手要赶在子元素的点击之前拦下,所以在之后注册。
        session.listen_start(hitbox, window);
        self.child.paint(window, cx);
        session.listen_end(window);
    }
}

/// 事件监听里要用到的东西。调用使用者的回调前必须放开对状态的借用。
#[derive(Clone)]
struct Session {
    drag: Drag,
    handlers: Handlers,
    view: gpui_kit::EntityId,
}

impl Session {
    fn listen_start(&self, hitbox: &Hitbox, window: &mut Window) {
        let session = self.clone();
        let target = hitbox.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase.bubble() && event.button == MouseButton::Left && target.is_hovered(window) {
                session.press(event.position, false, cx);
            }
        });

        let session = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if !phase.bubble() || !session.holds(false) {
                return;
            }
            if event.pressed_button == Some(MouseButton::Left) {
                session.moved(event.position, window, cx);
            } else {
                // 松手发生在窗口收不到事件的地方。
                session.cancel(window, cx);
            }
        });

        let session = self.clone();
        let target = hitbox.clone();
        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            if event.phase == TouchPhase::Started {
                if !window.default_prevented() && target.is_hovered(window) {
                    window.prevent_default();
                    session.press(event.start_position, true, cx);
                }
                return;
            }
            if !session.holds(true) {
                return;
            }
            match event.phase {
                TouchPhase::Started => {}
                TouchPhase::Moved => session.moved(event.position, window, cx),
                TouchPhase::Ended => session.released(event.position, window, cx),
                TouchPhase::Cancelled => session.cancel(window, cx),
            }
        });
    }

    fn listen_end(&self, window: &mut Window) {
        let session = self.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase.bubble() && event.button == MouseButton::Left && session.holds(false) {
                session.released(event.position, window, cx);
            }
        });
    }

    fn holds(&self, touch: bool) -> bool {
        let state = self.drag.0.borrow();
        state.grab.as_ref().is_some_and(|grab| grab.touch == touch)
    }

    fn press(&self, position: Point<Pixels>, touch: bool, cx: &mut App) {
        self.drag.0.borrow_mut().press(array(position), touch, cx);
        cx.notify(self.view);
    }

    fn moved(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let pointer = array(position);
        let starts = {
            let mut state = self.drag.0.borrow_mut();
            let axis = state.axis;
            let Some(grab) = &mut state.grab else { return };
            let threshold = if grab.touch { START_TOUCH } else { START_MOUSE };
            let delta = [pointer[0] - grab.pointer[0], pointer[1] - grab.pointer[1]];
            if grab.dragging.is_none() && axis.distance(delta) < threshold {
                grab.sample(cx.background_executor().now(), pointer);
                return;
            }
            grab.dragging.is_none()
        };
        if starts {
            let session = self.clone();
            let escape = cx.intercept_keystrokes(move |event, window, cx| {
                if event.keystroke.key == "escape" && session.drag.is_active() {
                    session.cancel(window, cx);
                    cx.stop_propagation();
                }
            });
            if let Some(grab) = &mut self.drag.0.borrow_mut().grab {
                grab.dragging = Some(Dragging {
                    _escape: escape,
                    window_was_active: window.is_window_active(),
                });
            }
        }
        let change = {
            let mut state = self.drag.0.borrow_mut();
            let Some(grab) = &mut state.grab else { return };
            let from = if starts { grab.pointer } else { grab.last };
            grab.sample(cx.background_executor().now(), pointer);
            state.follow();
            DragMove {
                offset: pixels(state.offset()),
                movement: pixels([pointer[0] - from[0], pointer[1] - from[1]]),
            }
        };
        cx.stop_propagation();
        cx.notify(self.view);
        if let Some(on_move) = &self.handlers.on_move {
            on_move(change, window, cx);
        }
    }

    fn released(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let target = {
            let mut state = self.drag.0.borrow_mut();
            let pointer = array(position);
            if let Some(grab) = &mut state.grab
                && grab.last != pointer
            {
                grab.sample(cx.background_executor().now(), pointer);
            }
            state.follow();
            state.release(cx)
        };
        cx.notify(self.view);
        if let Some(target) = target {
            cx.stop_propagation();
            if let Some(on_release) = &self.handlers.on_release {
                on_release(pixels(target), window, cx);
            }
        } else if let Some(on_tap) = &self.handlers.on_tap {
            on_tap(window, cx);
        }
    }

    fn cancel(&self, window: &mut Window, cx: &mut App) {
        let canceled = self.drag.0.borrow_mut().cancel(cx);
        cx.notify(self.view);
        if canceled && let Some(on_cancel) = &self.handlers.on_cancel {
            on_cancel(window, cx);
        }
    }
}
