//! `Tooltip`:悬停或键盘聚焦时出现在控件旁的简短说明,行为见 `components/tooltip/craft.md`。
//!
//! ```ignore
//! TooltipGroup::new("tools")
//!     .flex()
//!     .child(Tooltip::new("copy").content("Copy").child(copy_button))
//!     .child(Tooltip::new("cut").content("Cut").shortcut("mod+x").child(cut_button))
//! ```
//!
//! 实现分两层:每个 `Tooltip` 包住触发器,只决定"要不要气泡";气泡由 [`BubbleHost`] 画。
//! 单独的 `Tooltip` 自带一个 host,`TooltipGroup` 里的成员共用组的那一个。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{LayoutDirection, Placement, Positioner, StyledExt as _, TOP_PRIORITY};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Axis, Bounds, Context, DispatchPhase, Div, Element, ElementId,
    Empty, Entity, EntityId, FocusHandle, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, LayoutId, MouseDownEvent, MouseExitEvent, MouseMoveEvent, Pixels, Point,
    Role, SharedString, Size, StyleRefinement, Subscription, Task, WeakEntity, Window, div, point,
    px, size,
};
use web_time::Instant;

use crate::dialog::provide;
use crate::primitives::{
    PresenceSample, Reveal, Shift, Side, SpringValue, TextExt as _, TextRole, Tier, Weight,
};
use crate::theme::{ActiveZx as _, ZxSize, color};
use crate::{KbdGroup, KbdKeys, KbdTone};

/// 悬停多久后打开。
const OPEN_DELAY: Duration = Duration::from_millis(200);
/// 一个气泡关闭后,这段时间内邻居不用等。
const SKIP_DELAY: Duration = Duration::from_millis(300);
/// 组内气泡在成员关闭后先留这么久,指针跨过按钮间的缝时不闪。
const HOLD: Duration = Duration::from_millis(150);
/// 退场没有帧推进时(后台页面),到点补一次重绘好卸载。
const EXIT_FALLBACK: Duration = Duration::from_millis(100);
/// 气泡与触发器的默认间距。
const SIDE_OFFSET: f32 = 8.0;
/// 气泡与视口边缘至少留的距离。
const VIEWPORT_MARGIN: f32 = 5.0;

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// 气泡里的内容。
#[derive(Clone)]
pub enum TooltipContent {
    Text(SharedString),
    /// 富内容。气泡每帧重建,组内换成员时旧内容还要再画一会儿,所以给的是构造函数。
    Element(Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>),
}

impl TooltipContent {
    pub fn element<E: IntoElement>(build: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self::Element(Rc::new(move |window: &mut Window, cx: &mut App| {
            build(window, cx).into_any_element()
        }))
    }
}

impl From<&'static str> for TooltipContent {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for TooltipContent {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for TooltipContent {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

// ------------------------------------------------------------------------------------------------
// 上下文与时序

/// 同一个 provider 或分组里的成员共享的时序。
#[derive(Default)]
struct DelayState {
    members: Vec<WeakEntity<TooltipState>>,
    closed_at: Option<Instant>,
}

impl DelayState {
    fn skips(&self, own: EntityId, skip: Duration, cx: &App) -> bool {
        let neighbor_open = self
            .members
            .iter()
            .filter_map(WeakEntity::upgrade)
            .any(|member| member.entity_id() != own && member.read(cx).shown);
        neighbor_open
            || self.closed_at.is_some_and(|closed| {
                cx.background_executor()
                    .now()
                    .saturating_duration_since(closed)
                    < skip
            })
    }
}

#[derive(Clone)]
struct TooltipScope {
    open_delay: Option<Duration>,
    skip_delay: Option<Duration>,
    delays: Entity<DelayState>,
    group: Option<(Entity<BubbleState>, Frame)>,
}

thread_local! {
    static SCOPES: RefCell<Vec<TooltipScope>> = const { RefCell::new(Vec::new()) };
}

fn current_scope() -> Option<TooltipScope> {
    SCOPES.with_borrow(|stack| stack.last().cloned())
}

// ------------------------------------------------------------------------------------------------
// 触发器一侧的状态

struct TooltipState {
    /// 包住触发器,用来判断焦点是否在它里面。
    focus: FocusHandle,
    pointer_inside: bool,
    pointer: Point<Pixels>,
    /// 按下或 Escape 之后,指针离开前不再打开。
    suppressed: bool,
    /// 悬停要求打开(已过延迟)。
    hover: bool,
    /// 键盘焦点要求打开。
    keyboard: bool,
    focused: bool,
    wanted: bool,
    shown: bool,
    delay: Option<Task<()>>,
    _keys: Subscription,
}

impl TooltipState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weak = cx.weak_entity();
        let own_window = window.window_handle();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != own_window {
                return;
            }
            let key = event.keystroke.key.as_str();
            weak.update(cx, |state, cx| {
                let active = state.shown || state.delay.is_some();
                let pressed = matches!(key, "enter" | "space") && state.focused;
                if active && (key == "escape" || pressed) {
                    state.dismiss();
                    cx.notify();
                }
            })
            .ok();
        });
        Self {
            focus: cx.focus_handle(),
            pointer_inside: false,
            pointer: Point::default(),
            suppressed: false,
            hover: false,
            keyboard: false,
            focused: false,
            wanted: false,
            shown: false,
            delay: None,
            _keys: keys,
        }
    }

    fn dismiss(&mut self) {
        self.delay = None;
        self.hover = false;
        self.keyboard = false;
        self.suppressed = self.pointer_inside;
    }
}

/// 指针进出触发器(或可悬停的气泡)。
fn pointer_moved(
    state: &Entity<TooltipState>,
    inside: bool,
    position: Point<Pixels>,
    timing: &Timing,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).pointer_inside == inside {
        if inside && timing.follow && state.read(cx).pointer != position {
            state.update(cx, |state, cx| {
                state.pointer = position;
                cx.notify();
            });
        }
        return;
    }
    let skips = inside
        && timing.scope.as_ref().is_some_and(|(delays, skip)| {
            delays.read(cx).skips(state.entity_id(), *skip, cx)
        });
    let delay = if skips {
        Duration::ZERO
    } else {
        timing.open_delay
    };
    let weak = state.downgrade();
    state.update(cx, |state, cx| {
        state.pointer_inside = inside;
        state.pointer = position;
        state.delay = None;
        if !inside {
            state.suppressed = false;
            if state.hover {
                state.hover = false;
                cx.notify();
            }
        } else if !state.suppressed && !state.hover {
            if delay.is_zero() {
                state.hover = true;
                cx.notify();
            } else {
                state.delay = Some(window.spawn(cx, async move |cx| {
                    cx.background_executor().timer(delay).await;
                    weak.update(cx, |state, cx| {
                        state.delay = None;
                        state.hover = true;
                        cx.notify();
                    })
                    .ok();
                }));
            }
        }
    });
}

#[derive(Clone)]
struct Timing {
    open_delay: Duration,
    /// 有 provider 或分组时:它的时序状态和免延迟窗口。
    scope: Option<(Entity<DelayState>, Duration)>,
    follow: bool,
}

// ------------------------------------------------------------------------------------------------
// Tooltip

/// 包住唯一的触发元素。
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    content: TooltipContent,
    shortcut: Option<KbdKeys>,
    side: Side,
    side_offset: Pixels,
    delay_duration: Option<Duration>,
    follow_cursor: Option<Axis>,
    hoverable: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    trigger: Option<AnyElement>,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            content: TooltipContent::Text(SharedString::default()),
            shortcut: None,
            side: Side::Top,
            side_offset: px(SIDE_OFFSET),
            delay_duration: None,
            follow_cursor: None,
            hoverable: true,
            open: None,
            on_open_change: None,
            trigger: None,
        }
    }

    pub fn content(mut self, content: impl Into<TooltipContent>) -> Self {
        self.content = content.into();
        self
    }

    /// 标签后的键帽,写法同 [`KbdGroup`];空字符串等于没有。
    pub fn shortcut(mut self, keys: impl Into<KbdKeys>) -> Self {
        let keys = keys.into();
        let empty = match &keys {
            KbdKeys::Shortcut(shortcut) => shortcut.is_empty(),
            KbdKeys::Caps(caps) => caps.iter().all(|cap| cap.is_empty()),
        };
        self.shortcut = (!empty).then_some(keys);
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// 优先于 provider 或分组的设置。
    pub fn delay_duration(mut self, delay: Duration) -> Self {
        self.delay_duration = Some(delay);
        self
    }

    /// 沿一个轴跟随指针:`Axis::Horizontal` 是 x。
    pub fn follow_cursor(mut self, axis: Axis) -> Self {
        self.follow_cursor = Some(axis);
        self
    }

    /// 指针能否移到气泡上并保持打开。分组里的气泡总是不接收指针。
    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    /// 强制打开或关闭。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// 报告悬停与焦点想要的状态,即使 `open` 被强制指定。
    pub fn on_open_change(
        mut self,
        on_open_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(on_open_change));
        self
    }

    /// 触发元素。
    pub fn child(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(trigger) = self.trigger else {
            return Empty.into_any_element();
        };
        let scope = current_scope();
        let state = window.use_keyed_state(self.id.clone(), cx, TooltipState::new);
        let group = scope.as_ref().and_then(|scope| scope.group.clone());
        let grouped = group.is_some();
        let (bubble, frame) = group.unwrap_or_else(|| {
            let bubble = window.use_keyed_state((self.id.clone(), "bubble"), cx, |_, cx| {
                BubbleState::new(cx)
            });
            (bubble, Frame::default())
        });

        let focus = state.read(cx).focus.clone();
        let focused = focus.contains_focused(window, cx);
        // 指针点击带来的焦点不打开。
        let keyboard = window.last_input_was_keyboard();
        let (wanted, changed) = state.update(cx, |state, _| {
            if state.focused != focused {
                state.focused = focused;
                if focused {
                    state.keyboard = keyboard;
                } else {
                    state.delay = None;
                    state.keyboard = false;
                    state.hover = false;
                }
            }
            let wanted = state.hover || state.keyboard;
            let changed = state.wanted != wanted;
            state.wanted = wanted;
            (wanted, changed)
        });
        if changed && let Some(on_open_change) = self.on_open_change {
            window.defer(cx, move |window, cx| on_open_change(wanted, window, cx));
        }

        let open = self.open.unwrap_or(wanted);
        if state.read(cx).shown != open {
            state.update(cx, |state, _| state.shown = open);
            let member = state.entity_id();
            let hold = if grouped { HOLD } else { Duration::ZERO };
            bubble.update(cx, |bubble, cx| {
                if open {
                    bubble.show(member, cx);
                } else {
                    bubble.hide(member, hold, cx);
                }
            });
            if let Some(scope) = &scope
                && self.open.is_none()
            {
                let weak = state.downgrade();
                let now = cx.background_executor().now();
                scope.delays.update(cx, |delays, _| {
                    delays
                        .members
                        .retain(|other| other.upgrade().is_some() && *other != weak);
                    if open {
                        delays.members.push(weak);
                    } else {
                        delays.closed_at = Some(now);
                    }
                });
            }
        }

        let timing = Timing {
            open_delay: self
                .delay_duration
                .or(scope.as_ref().and_then(|scope| scope.open_delay))
                .unwrap_or(OPEN_DELAY),
            scope: scope.map(|scope| {
                (
                    scope.delays,
                    scope.skip_delay.unwrap_or(SKIP_DELAY),
                )
            }),
            follow: self.follow_cursor.is_some(),
        };
        // 分组气泡不接收指针,否则下排的气泡会挡住上排按钮。
        let hit = (self.hoverable && !grouped).then(HitCell::default);
        let trigger = TriggerElement {
            child: trigger,
            candidate: Some(Candidate {
                member: state.entity_id(),
                shown: Shown {
                    content: self.content,
                    shortcut: self.shortcut,
                },
                trigger: Bounds::default(),
                side: self.side,
                offset: self.side_offset,
                follow: self.follow_cursor,
                pointer: None,
                hit: hit.clone(),
            }),
            state,
            focus,
            timing,
            frame: frame.clone(),
            hit,
        };
        if grouped {
            trigger.into_any_element()
        } else {
            BubbleHost {
                child: trigger.into_any_element(),
                bubble,
                frame,
                glide: false,
            }
            .into_any_element()
        }
    }
}

/// 气泡的 hitbox,气泡预绘制时写入,触发器绘制时读取。
type HitCell = Rc<RefCell<Option<Hitbox>>>;

/// 不产生布局节点:在子元素的位置上记下锚点、焦点节点和指针监听。
struct TriggerElement {
    child: AnyElement,
    candidate: Option<Candidate>,
    state: Entity<TooltipState>,
    focus: FocusHandle,
    timing: Timing,
    frame: Frame,
    hit: Option<HitCell>,
}

impl Element for TriggerElement {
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
        window.set_focus_handle(&self.focus, cx);
        self.child.prepaint(window, cx);
        if let Some(mut candidate) = self.candidate.take() {
            let state = self.state.read(cx);
            candidate.trigger = bounds;
            candidate.pointer = state.pointer_inside.then_some(state.pointer);
            self.frame.borrow_mut().push(candidate);
        }
        // 插在子元素之后,子元素挡指针时悬停照样认得出来。
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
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
        window.on_mouse_event({
            let (state, hitbox, hit, timing) = (
                self.state.clone(),
                hitbox.clone(),
                self.hit.clone(),
                self.timing.clone(),
            );
            move |event: &MouseMoveEvent, phase, window, cx| {
                // 触屏没有悬停,点按和长按都不打开。
                if phase != DispatchPhase::Capture || window.last_input_was_touch() {
                    return;
                }
                let inside = hitbox.is_hovered(window)
                    || hit.as_ref().is_some_and(|hit| {
                        hit.borrow()
                            .as_ref()
                            .is_some_and(|hit| hit.is_hovered(window))
                    });
                pointer_moved(&state, inside, event.position, &timing, window, cx);
            }
        });
        window.on_mouse_event({
            let (state, timing) = (self.state.clone(), self.timing.clone());
            move |event: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    pointer_moved(&state, false, event.position, &timing, window, cx);
                }
            }
        });
        window.on_mouse_event({
            let (state, hitbox) = (self.state.clone(), hitbox.clone());
            move |_: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && hitbox.is_hovered(window) {
                    state.update(cx, |state, cx| {
                        state.pointer_inside = true;
                        state.dismiss();
                        cx.notify();
                    });
                }
            }
        });
        self.child.paint(window, cx);
    }
}

// ------------------------------------------------------------------------------------------------
// 气泡

#[derive(Clone)]
struct Shown {
    content: TooltipContent,
    shortcut: Option<KbdKeys>,
}

/// 成员在这一帧交给 host 的全部信息。
struct Candidate {
    member: EntityId,
    shown: Shown,
    trigger: Bounds<Pixels>,
    side: Side,
    offset: Pixels,
    follow: Option<Axis>,
    pointer: Option<Point<Pixels>>,
    hit: Option<HitCell>,
}

type Frame = Rc<RefCell<Vec<Candidate>>>;

/// 上一帧画出的气泡。
struct Painted {
    member: EntityId,
    shown: Shown,
    side: Side,
    /// 目标矩形(左、上、右、下)。
    target: [f32; 4],
}

/// 正在淡出的旧气泡:另一侧的成员接手,或保持期已过后别的成员打开。
struct Leaving {
    shown: Shown,
    rect: Bounds<Pixels>,
    side: Side,
    reveal: Reveal,
}

/// 组内翻面后,后续成员跟随同一侧,直到滚动或改窗口尺寸。
struct SideLock {
    side: Side,
    origin: Point<Pixels>,
    viewport: Size<Pixels>,
}

struct BubbleState {
    /// 要求打开的成员,最后一个在显示。
    requests: Vec<EntityId>,
    active: Option<EntityId>,
    open: bool,
    reveal: Reveal,
    hold: Option<Task<()>>,
    fallback: Option<Task<()>>,
    painted: Option<Painted>,
    /// 背景四边的弹簧,组内换成员时滑过去。
    edges: Option<[SpringValue; 4]>,
    label: Reveal,
    old_label: Option<(Shown, Reveal)>,
    leaving: Option<Leaving>,
    lock: Option<SideLock>,
}

impl BubbleState {
    fn new(cx: &App) -> Self {
        Self {
            requests: Vec::new(),
            active: None,
            open: false,
            reveal: Reveal::new(false, Tier::Fast, cx),
            hold: None,
            fallback: None,
            painted: None,
            edges: None,
            label: Reveal::new(true, Tier::Fast, cx),
            old_label: None,
            leaving: None,
            lock: None,
        }
    }

    /// 当前画出的背景矩形。
    fn rect(&self) -> Option<Bounds<Pixels>> {
        self.edges.map(|edges| {
            let [left, top, right, bottom] = edges.map(|edge| px(edge.value()));
            Bounds::from_corners(point(left, top), point(right, bottom))
        })
    }

    /// 把当前气泡交给 `leaving` 原地淡出,下一个从头进场。
    fn retire(&mut self, cx: &App) {
        if let (Some(painted), Some(rect)) = (self.painted.take(), self.rect()) {
            let mut reveal = self.reveal;
            reveal.set(false, cx);
            self.leaving = Some(Leaving {
                shown: painted.shown,
                rect,
                side: painted.side,
                reveal,
            });
        }
        self.reveal = Reveal::new(false, Tier::Fast, cx);
        self.label = Reveal::new(true, Tier::Fast, cx);
        self.old_label = None;
        self.edges = None;
    }

    fn show(&mut self, member: EntityId, cx: &mut Context<Self>) {
        // 保持期过后打开的邻居自己进场,不接手正在淡出的那个。
        if !self.open && self.active.is_some_and(|active| active != member) {
            self.retire(cx);
        }
        self.requests.retain(|other| *other != member);
        self.requests.push(member);
        self.active = Some(member);
        self.open = true;
        self.hold = None;
        self.fallback = None;
    }

    fn hide(&mut self, member: EntityId, hold: Duration, cx: &mut Context<Self>) {
        self.requests.retain(|other| *other != member);
        if let Some(&other) = self.requests.last() {
            self.active = Some(other);
        } else if !self.open {
        } else if hold.is_zero() {
            self.close(cx);
        } else {
            self.hold = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(hold).await;
                this.update(cx, |this, cx| {
                    this.close(cx);
                    cx.notify();
                })
                .ok();
            }));
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.hold = None;
        let exit = Tier::Fast.token().exit + EXIT_FALLBACK;
        self.fallback = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(exit).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        }));
    }
}

/// 子元素画完后,按它收集到的锚点画气泡。气泡用 `defer_draw` 画在最外层。
struct BubbleHost {
    child: AnyElement,
    bubble: Entity<BubbleState>,
    frame: Frame,
    /// 分组:换成员时背景滑动,气泡不接收指针。
    glide: bool,
}

impl Element for BubbleHost {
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
        self.frame.borrow_mut().clear();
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
    ) {
        self.child.prepaint(window, cx);
        let candidates = std::mem::take(&mut *self.frame.borrow_mut());
        let (open, progress, active) = self.bubble.update(cx, |bubble, cx| {
            // 成员从树里消失时收回它的请求。
            bubble
                .requests
                .retain(|member| candidates.iter().any(|c| c.member == *member));
            if let Some(&member) = bubble.requests.last() {
                bubble.active = Some(member);
            } else if bubble.open && bubble.hold.is_none() {
                bubble.close(cx);
            }
            let open = bubble.open;
            let progress = bubble.reveal.tick(open, window, cx).clamp(0.0, 1.0);
            if bubble.reveal.is_hidden() {
                bubble.active = None;
                bubble.painted = None;
                bubble.edges = None;
                bubble.old_label = None;
            }
            (open, progress, bubble.active)
        });
        draw_leaving(&self.bubble, window, cx);

        let Some(candidate) = active.and_then(|member| {
            candidates
                .into_iter()
                .find(|candidate| candidate.member == member)
        }) else {
            return;
        };

        let viewport = window.viewport_size();
        let locked = self.bubble.update(cx, |bubble, _| {
            if bubble
                .lock
                .as_ref()
                .is_some_and(|lock| lock.origin != bounds.origin || lock.viewport != viewport)
            {
                bubble.lock = None;
            }
            bubble.lock.as_ref().map(|lock| lock.side)
        });
        let preferred = locked.unwrap_or(candidate.side);

        let mut anchor = candidate.trigger;
        if let (Some(axis), Some(pointer)) = (candidate.follow, candidate.pointer) {
            let center = anchor.center();
            match axis {
                Axis::Horizontal => anchor.origin.x += pointer.x - center.x,
                Axis::Vertical => anchor.origin.y += pointer.y - center.y,
            }
        }

        let resolved = Rc::new(Cell::new(preferred));
        let body = BubbleBody {
            state: self.bubble.clone(),
            member: candidate.member,
            shown: candidate.shown,
            side: resolved.clone(),
            preferred,
            trigger: candidate.trigger,
            origin: bounds.origin,
            open,
            progress,
            glide: self.glide,
            hit: candidate.hit,
            content: None,
        };
        let mut positioner = Positioner::side(anchor)
            .placement(placement(preferred))
            .offset(candidate.offset)
            .margin(px(VIEWPORT_MARGIN))
            .on_position(move |position| {
                if let Some(side) = position.placement {
                    resolved.set(side_of(side));
                }
            })
            .child(body)
            .into_any_element();
        positioner.layout_as_root(max_content(), window, cx);
        window.defer_draw(positioner, Point::default(), TOP_PRIORITY, None);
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

fn max_content() -> Size<AvailableSpace> {
    size(AvailableSpace::MaxContent, AvailableSpace::MaxContent)
}

fn placement(side: Side) -> Placement {
    match side {
        Side::Top => Placement::Top,
        Side::Bottom => Placement::Bottom,
        Side::Left => Placement::Left,
        Side::Right => Placement::Right,
    }
}

fn side_of(placement: Placement) -> Side {
    match placement {
        Placement::Top => Side::Top,
        Placement::Bottom => Side::Bottom,
        Placement::Left => Side::Left,
        Placement::Right => Side::Right,
    }
}

/// 进退场时气泡朝触发器方向偏移 4px;减少动态效果时为零。
fn slide(side: Side, progress: f32, cx: &App) -> Point<Pixels> {
    let trigger_at = match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    };
    PresenceSample {
        mounted: true,
        exiting: false,
        progress,
    }
    .offset(trigger_at, Shift::Text, cx)
}

/// 气泡里的一份标签(内容加键帽),不带底色。单行总高 16 + 上下各 4 = 24。
fn label(shown: &Shown, opacity: f32, window: &mut Window, cx: &mut App) -> Div {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let ink = color(cx.zx().colors().background);
    let content = match &shown.content {
        TooltipContent::Text(text) => text.clone().into_any_element(),
        TooltipContent::Element(build) => build(window, cx),
    };
    div()
        .flex()
        .items_center()
        .when(rtl, |this| this.flex_row_reverse())
        .flex_none()
        .gap(px(8.))
        .px(px(8.))
        .py(px(4.))
        // 字号在 compact 区域里不变。
        .zx_text(TextRole::Caption, ZxSize::Default)
        .zx_weight(Weight::Normal)
        .text_color(ink)
        .whitespace_nowrap()
        .opacity(opacity)
        .child(content)
        .children(shown.shortcut.clone().map(|keys| {
            // 键帽比行高高 2px,用负外边距保住 24 的气泡高度。
            div().my(px(-5.)).child(
                KbdGroup::new(keys)
                    .tone(KbdTone::Inverted)
                    .aria_hidden(true),
            )
        }))
}

fn background(opacity: f32, cx: &App) -> Div {
    let theme = cx.zx();
    div()
        .bg(color(theme.colors().foreground))
        .rounded(px(theme.radii().item))
        .opacity(opacity)
}

fn draw_leaving(state: &Entity<BubbleState>, window: &mut Window, cx: &mut App) {
    let leaving = state.update(cx, |state, cx| {
        let leaving = state.leaving.as_mut()?;
        let progress = leaving.reveal.tick(false, window, cx).clamp(0.0, 1.0);
        if leaving.reveal.is_hidden() {
            state.leaving = None;
            return None;
        }
        Some((leaving.shown.clone(), leaving.rect, leaving.side, progress))
    });
    let Some((shown, rect, side, progress)) = leaving else {
        return;
    };
    let label = label(&shown, 1.0, window, cx);
    let mut element = background(progress, cx)
        .w(rect.size.width)
        .h(rect.size.height)
        .flex()
        .items_center()
        .justify_center()
        .child(label)
        .into_any_element();
    element.layout_as_root(max_content(), window, cx);
    let origin = rect.origin + slide(side, progress, cx);
    window.defer_draw(element, origin, TOP_PRIORITY, None);
}

/// 定位好的当前气泡:背景跟着弹簧走,标签居中在背景上。
struct BubbleBody {
    state: Entity<BubbleState>,
    member: EntityId,
    shown: Shown,
    /// 定位器在本元素预绘制前写入实际所在侧。
    side: Rc<Cell<Side>>,
    preferred: Side,
    trigger: Bounds<Pixels>,
    origin: Point<Pixels>,
    open: bool,
    progress: f32,
    glide: bool,
    hit: Option<HitCell>,
    content: Option<AnyElement>,
}

/// 预绘制时拼出的几层,按此顺序绘制。
#[derive(Default)]
struct BubbleLayers {
    background: Option<AnyElement>,
    old_label: Option<AnyElement>,
    label: Option<AnyElement>,
}

impl Element for BubbleBody {
    type RequestLayoutState = ();
    type PrepaintState = BubbleLayers;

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
        // 标签的不透明度在预绘制时才定,这里先按它的自然尺寸占位。
        let mut content = label(&self.shown, 1.0, window, cx).into_any_element();
        let layout = content.request_layout(window, cx);
        self.content = Some(content);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> BubbleLayers {
        let side = self.side.get();
        let target = [
            f32::from(bounds.left()),
            f32::from(bounds.top()),
            f32::from(bounds.right()),
            f32::from(bounds.bottom()),
        ];
        let (member, glide, preferred, origin) =
            (self.member, self.glide, self.preferred, self.origin);
        let viewport = window.viewport_size();
        let shown = self.shown.clone();
        let (rect, progress, label_opacity, old, restarted) =
            self.state.update(cx, |state, cx| {
                let switched = state
                    .painted
                    .as_ref()
                    .is_some_and(|painted| painted.member != member);
                let mut progress = self.progress;
                // 两侧不一致时不跨着按钮滑:旧的原地淡出,新的重新进场。
                let restarted = switched
                    && state
                        .painted
                        .as_ref()
                        .is_some_and(|painted| painted.side != side);
                if restarted {
                    state.retire(cx);
                    progress = state.reveal.tick(true, window, cx);
                } else if switched && let Some(painted) = state.painted.take() {
                    let mut fading = Reveal::new(true, Tier::Fast, cx);
                    fading.set(false, cx);
                    state.old_label = Some((painted.shown.clone(), fading));
                    state.label = Reveal::new(false, Tier::Fast, cx);
                    state.painted = Some(painted);
                }
                if glide && side != preferred {
                    state.lock = Some(SideLock {
                        side,
                        origin,
                        viewport,
                    });
                }

                let previous = state.painted.as_ref().map(|painted| painted.target);
                match (&mut state.edges, previous) {
                    (Some(edges), Some(previous)) if glide => {
                        for ((edge, to), from) in edges.iter_mut().zip(target).zip(previous) {
                            if switched {
                                edge.set_target(to, cx);
                            } else {
                                // 布局变化引起的位移直接到位,进行中的滑动不受影响。
                                edge.shift(to - from);
                            }
                            edge.advance(cx);
                            if !edge.is_resting() {
                                window.request_animation_frame();
                            }
                        }
                    }
                    _ => {
                        state.edges =
                            Some(target.map(|value| SpringValue::pixels(value, Tier::Fast, cx)));
                    }
                }
                state.painted = Some(Painted {
                    member,
                    shown,
                    side,
                    target,
                });

                let label = state.label.tick(true, window, cx).clamp(0.0, 1.0);
                let old = state.old_label.as_mut().and_then(|(shown, fading)| {
                    let opacity = fading.tick(false, window, cx).clamp(0.0, 1.0);
                    (!fading.is_hidden()).then(|| (shown.clone(), opacity))
                });
                if old.is_none() {
                    state.old_label = None;
                }
                (
                    state.rect().unwrap_or(bounds),
                    progress.clamp(0.0, 1.0),
                    label,
                    old,
                    restarted,
                )
            });

        // 重新进场的第一帧不画:进度是 0,而请求布局时的内容还是满不透明。
        if restarted {
            self.content = None;
            return BubbleLayers::default();
        }

        let slide = slide(side, progress, cx);
        let rect = Bounds::new(rect.origin + slide, rect.size);
        let mut layers = BubbleLayers::default();

        let mut plate = background(progress, cx)
            .debug_selector(|| "zx-tooltip-bubble".into())
            .w(rect.size.width)
            .h(rect.size.height)
            .into_any_element();
        plate.layout_as_root(max_content(), window, cx);
        plate.prepaint_at(rect.origin, window, cx);
        layers.background = Some(plate);

        if let Some((shown, opacity)) = old {
            let mut element = label(&shown, opacity * progress, window, cx).into_any_element();
            let extent = element.layout_as_root(max_content(), window, cx);
            let half = point(extent.width / 2.0, extent.height / 2.0);
            element.prepaint_at(rect.center() - half, window, cx);
            layers.old_label = Some(element);
        }

        // 请求布局时还不知道不透明度和所在侧,这里按最终值重建标签。
        let id = ("zx-tooltip", member);
        let described = match &self.shown.content {
            TooltipContent::Text(text) => Some(text.clone()),
            TooltipContent::Element(_) => None,
        };
        let mut content = div()
            .id(id)
            .debug_selector(|| "zx-tooltip".into())
            .role(Role::Tooltip)
            .when_some(described, |this, text| this.aria_label(text))
            .child(label(&self.shown, label_opacity * progress, window, cx))
            .into_any_element();
        content.layout_as_root(max_content(), window, cx);
        let shift = rect.center() - bounds.center();
        content.prepaint_at(bounds.origin + shift, window, cx);
        layers.label = Some(content);
        self.content = None;

        // 可悬停的气泡连同与触发器之间的缝一起接住指针,跨过去时不会关。
        if self.open
            && let Some(hit) = &self.hit
        {
            let area = bridge(rect, self.trigger, side);
            *hit.borrow_mut() =
                Some(window.insert_hitbox(area, HitboxBehavior::BlockMouseExceptScroll));
        }
        layers
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        layers: &mut BubbleLayers,
        window: &mut Window,
        cx: &mut App,
    ) {
        for layer in [
            &mut layers.background,
            &mut layers.old_label,
            &mut layers.label,
        ]
        .into_iter()
        .flatten()
        {
            layer.paint(window, cx);
        }
    }
}

/// 气泡加上它到触发器之间的缝。
fn bridge(bubble: Bounds<Pixels>, trigger: Bounds<Pixels>, side: Side) -> Bounds<Pixels> {
    let (mut top_left, mut bottom_right) = (bubble.origin, bubble.bottom_right());
    match side {
        Side::Top => bottom_right.y = bottom_right.y.max(trigger.top()),
        Side::Bottom => top_left.y = top_left.y.min(trigger.bottom()),
        Side::Left => bottom_right.x = bottom_right.x.max(trigger.left()),
        Side::Right => top_left.x = top_left.x.min(trigger.right()),
    }
    Bounds::from_corners(top_left, bottom_right)
}

// ------------------------------------------------------------------------------------------------
// Provider 与分组

/// 应用级的分组时序:里面的 tooltip 共享延迟与免延迟窗口。
#[derive(IntoElement)]
pub struct TooltipProvider {
    id: ElementId,
    delay_duration: Option<Duration>,
    skip_delay_duration: Option<Duration>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// 一组共用一个气泡的 tooltip。自身是一个容器,用样式排成行、列或网格。
#[derive(IntoElement)]
pub struct TooltipGroup {
    id: ElementId,
    delay_duration: Option<Duration>,
    skip_delay_duration: Option<Duration>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

macro_rules! timing_container {
    ($name:ident) => {
        impl $name {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    id: id.into(),
                    delay_duration: None,
                    skip_delay_duration: None,
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }

            /// 悬停多久后打开,默认 200ms。
            pub fn delay_duration(mut self, delay: Duration) -> Self {
                self.delay_duration = Some(delay);
                self
            }

            /// 一个关闭后多久内打开下一个不用等,默认 300ms。
            pub fn skip_delay_duration(mut self, delay: Duration) -> Self {
                self.skip_delay_duration = Some(delay);
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}

timing_container!(TooltipProvider);
timing_container!(TooltipGroup);

impl RenderOnce for TooltipProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let delays = window.use_keyed_state(self.id, cx, |_, _| DelayState::default());
        let scope = TooltipScope {
            open_delay: self.delay_duration,
            skip_delay: self.skip_delay_duration,
            delays,
            group: None,
        };
        let root = div()
            .flex()
            .flex_col()
            .refine_style(&self.style)
            .children(self.children);
        provide(&SCOPES, scope, root)
    }
}

impl RenderOnce for TooltipGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let outer = current_scope();
        let delays = window.use_keyed_state((self.id.clone(), "delays"), cx, |_, _| {
            DelayState::default()
        });
        let bubble =
            window.use_keyed_state((self.id, "bubble"), cx, |_, cx| BubbleState::new(cx));
        let frame = Frame::default();
        let scope = TooltipScope {
            open_delay: self
                .delay_duration
                .or(outer.as_ref().and_then(|outer| outer.open_delay)),
            skip_delay: self
                .skip_delay_duration
                .or(outer.as_ref().and_then(|outer| outer.skip_delay)),
            delays,
            group: Some((bubble.clone(), frame.clone())),
        };
        let root = div().refine_style(&self.style).children(self.children);
        provide(
            &SCOPES,
            scope,
            BubbleHost {
                child: root.into_any_element(),
                bubble,
                frame,
                glide: true,
            },
        )
    }
}
