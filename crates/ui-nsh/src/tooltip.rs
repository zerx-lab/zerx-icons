//! Tooltip:控件旁的反色说明气泡,手感记录见 `components/tooltip/craft.md`。
//!
//! 悬停延迟、键盘焦点打开、按下关闭、触屏不打开、定位与翻面都交给 `nsh-base`
//! 的 `Tooltip` 所用的核心提示浮层(`overlay().hint(..)`);这里只决定开合,
//! 再加上分组时序、共用气泡的交接、跟随指针与可悬停。

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{Placement, Spawned, request_animation_frame, set_timeout};
use nsh_core::prelude::*;
use nsh_core::{LineHeight, TransformKind};

use crate::button::ButtonSlot;
use crate::kbd::{KbdTone, Keys, group_caps, keycaps, shortcut_mac};
use crate::primitives::{PresenceMotion, Tier, fade, presence_into, travel};
use crate::theme::{color, radius, reduced_motion};
use crate::tokens::{FontWeight as Weight, Sizes, TypeRole};
use crate::typography::SANS;

/// 悬停多久后打开,毫秒。
const DELAY: f32 = 200.0;
/// 一个关闭后多久内打开下一个不再等,毫秒。
const SKIP_DELAY: f32 = 300.0;
/// 组内气泡关闭后先保持这么久,指针跨过两个按钮之间的缝时不闪(craft G4)。
const GROUP_HOLD: Duration = Duration::from_millis(150);
/// 进场起点朝触发器偏的距离。
const NUDGE: f32 = 4.0;
/// 与窗口边缘的距离。
const EDGE: f32 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TooltipSide {
    #[default]
    Top,
    Right,
    Bottom,
    Left,
}

impl TooltipSide {
    fn placement(self) -> Placement {
        match self {
            TooltipSide::Top => Placement::Top,
            TooltipSide::Right => Placement::Right,
            TooltipSide::Bottom => Placement::Bottom,
            TooltipSide::Left => Placement::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum FollowCursor {
    X,
    Y,
}

/// 气泡里的内容。
#[derive(Clone, PartialEq)]
struct Label {
    content: SharedString,
    description: SharedString,
    keys: Vec<SharedString>,
    body: Option<TooltipBody>,
}

/// 气泡内容整个换成自定义视图(侧栏拖动条的两行提示)。在放置 [`Tooltip`] 的组件里提供;
/// 无障碍说明仍用 `content`。
#[derive(Clone)]
pub(crate) struct TooltipBody(Rc<dyn Fn() -> AnyElement>);

impl PartialEq for TooltipBody {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl TooltipBody {
    pub(crate) fn new(body: impl Fn() -> AnyElement + 'static) -> Self {
        Self(Rc::new(body))
    }
}

/// 组内在场(含保持期)的气泡,供下一个接手。
#[derive(Clone)]
struct Member {
    /// 触发器外层的引用,用来认出是哪一个。
    id: ElementRef,
    mounted: Signal<bool>,
    bubble: ElementRef,
    placed: Signal<Placement>,
    label: Rc<dyn Fn() -> Label>,
    /// 立即消失(`true`,被接手)或直接淡出,都不再保持。
    release: Rc<dyn Fn(bool)>,
}

#[derive(Default)]
struct Shared {
    open: u32,
    cooling: Option<Spawned<()>>,
    member: Option<Member>,
}

/// 最近一层 `TooltipProvider` / `TooltipGroup`。
#[derive(Clone)]
struct Timing {
    delay: Prop<f32>,
    skip: Prop<f32>,
    /// 有气泡开着,或刚关不久:下一个不等延迟。
    warm: Signal<bool>,
    group: bool,
    /// 整组固定在翻面后的那一侧:(要求的, 实际的)。
    side: Signal<Option<(TooltipSide, Placement)>>,
    shared: Rc<RefCell<Shared>>,
    owner: nsh_core::element::Owner,
}

impl Timing {
    fn provide(delay: Prop<f32>, skip: Prop<f32>, group: bool) {
        let side = signal(None);
        if group {
            // 窗口尺寸变化后重新按要求的一侧放
            effect(move || {
                window();
                side.set(None);
            });
        }
        provide_context(Timing {
            delay,
            skip,
            warm: signal(false),
            group,
            side,
            shared: Rc::default(),
            owner: nsh_core::element::Owner::current(),
        });
    }

    fn opened(&self) {
        let cooling = {
            let mut shared = self.shared.borrow_mut();
            shared.open += 1;
            shared.cooling.take()
        };
        if let Some(cooling) = cooling {
            cooling.cancel();
        }
        self.warm.set(true);
    }

    fn closed(&self) {
        let idle = {
            let mut shared = self.shared.borrow_mut();
            shared.open = shared.open.saturating_sub(1);
            shared.open == 0
        };
        if !idle {
            return;
        }
        let warm = self.warm;
        let wait = millis(self.skip.get_untracked());
        // 计时挂在 provider 上:关掉的那个 tooltip 卸载了也照样到点
        let cooling = self
            .owner
            .run(|| set_timeout(wait, move || warm.set(false)));
        self.shared.borrow_mut().cooling = Some(cooling);
    }
}

fn millis(ms: f32) -> Duration {
    Duration::from_secs_f32(ms.max(0.0) / 1000.0)
}

/// 最近一个由悬停或焦点打开的;同一时刻只留一个。
#[derive(Default, PartialEq)]
struct Current(Option<ElementRef>);

type Pending = Rc<RefCell<Option<Spawned<()>>>>;

fn cancel(pending: &Pending) {
    let task = pending.borrow_mut().take();
    if let Some(task) = task {
        task.cancel();
    }
}

/// The props of [`TooltipProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProviderProps {
    /// Milliseconds of hover before a tooltip inside opens.
    #[prop(default = DELAY)]
    pub delay_duration: Prop<f32>,
    /// After one closes, others opened within this many milliseconds skip the delay.
    #[prop(default = SKIP_DELAY)]
    pub skip_delay_duration: Prop<f32>,
    /// What shares the timing.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Shares tooltip timing with everything inside.
#[component]
pub fn TooltipProvider(props: TooltipProviderProps) -> impl IntoElement {
    Timing::provide(props.delay_duration, props.skip_delay_duration, false);
    props.children.into_element()
}

/// The props of [`TooltipGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipGroupProps {
    /// Delay before the first tooltip of the group opens.
    #[prop(default = DELAY)]
    pub delay_duration: Prop<f32>,
    /// After one closes, others opened within this many milliseconds skip the delay.
    #[prop(default = SKIP_DELAY)]
    pub skip_delay_duration: Prop<f32>,
    /// Triggers, each in its own `Tooltip` and all on the same side.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Tooltips that share timing and hand one bubble from trigger to trigger.
#[component]
pub fn TooltipGroup(props: TooltipGroupProps) -> impl IntoElement {
    Timing::provide(props.delay_duration, props.skip_delay_duration, true);
    props.children.into_element()
}

/// The props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// What the bubble says.
    #[prop(default)]
    pub content: Prop<SharedString>,
    /// A quieter second line; the content becomes a heading.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// Key caps after the label: a combo (`"mod+k"`) or one string per cap.
    #[prop(default)]
    pub shortcut: Prop<Keys>,
    /// Preferred side of the trigger. Flips when there is no room.
    #[prop(default)]
    pub side: Prop<TooltipSide>,
    /// Gap between trigger and bubble.
    #[prop(default = 8.0)]
    pub side_offset: Prop<f32>,
    /// Milliseconds of hover before it opens; overrides the provider or group.
    pub delay_duration: Prop<Option<f32>>,
    /// Follows the pointer along one axis.
    pub follow_cursor: Prop<Option<FollowCursor>>,
    /// The pointer can move onto the bubble and keep it open.
    #[prop(default = true)]
    pub hoverable: Prop<bool>,
    /// Forces it open or closed; unset follows hover and focus.
    pub open: Prop<Option<bool>>,
    /// The single trigger element.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TooltipEvent {
    /// Hover or focus asks for this state, even while `open` forces another.
    OpenChange(bool),
}

/// A short hint beside its trigger.
#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<TooltipEvent>) -> impl IntoElement {
    let timing = use_context::<Timing>();
    let group = timing.as_ref().is_some_and(|t| t.group);
    let wrapper = element_ref();
    let current = global::<Current>();
    let wanted = signal(false);
    let shown = computed(move || props.open.get().unwrap_or_else(|| wanted.get()));
    // 气泡是否画着:比 `shown` 多出组内的保持期
    let visible = signal(false);
    let mounted = signal(false);
    // 最近一次关闭是按下或 Escape:组内也不保持
    let instant = signal(false);
    let on_bubble = signal(false);
    let pending: Pending = Rc::default();
    let holding: Pending = Rc::default();
    let owner = nsh_core::element::Owner::current();

    let set = {
        let (pending, timing) = (pending.clone(), timing.clone());
        Rc::new(move |next: bool| {
            cancel(&pending);
            if wanted.get_untracked() == next {
                return;
            }
            wanted.set(next);
            if next {
                instant.set(false);
                current.set(Current(Some(wrapper)));
            }
            if let Some(timing) = &timing {
                if next { timing.opened() } else { timing.closed() }
            }
            cx.emit(TooltipEvent::OpenChange(next));
        })
    };
    effect({
        let set = set.clone();
        move || {
            let other = current.with(|c| c.0 != Some(wrapper));
            if other && untracked(|| wanted.get()) {
                untracked(|| set(false));
            }
        }
    });
    let dismiss = {
        let set = set.clone();
        move || {
            instant.set(true);
            set(false);
        }
    };

    let delay = {
        let timing = timing.clone();
        move || {
            props.delay_duration.get().unwrap_or_else(|| {
                timing.as_ref().map_or(DELAY, |timing| timing.delay.get())
            })
        }
    };
    let warm = {
        let timing = timing.clone();
        move || timing.as_ref().is_some_and(|timing| timing.warm.get())
    };

    let bubble = element_ref();
    let requested = move || props.side.get();
    let side_held = timing.as_ref().filter(|t| t.group).map(|t| t.side);
    let wanted_side = move || {
        let requested = requested();
        match side_held.and_then(|held| held.get()) {
            Some((from, placed)) if from == requested => placed,
            _ => requested.placement(),
        }
    };
    let placed = signal(props.side.get_untracked().placement());
    let from: Rc<RefCell<Option<Member>>> = Rc::default();
    let handoff: Rc<RefCell<Option<Handoff>>> = Rc::default();
    let mac = shortcut_mac();
    let body = use_context::<TooltipBody>();
    let label: Rc<dyn Fn() -> Label> = Rc::new(move || Label {
        content: props.content.get(),
        description: props.description.get(),
        keys: group_caps(&props.shortcut.get(), mac()),
        body: body.clone(),
    });

    let release: Rc<dyn Fn(bool)> = {
        let holding = holding.clone();
        Rc::new(move |at_once| {
            cancel(&holding);
            if at_once {
                mounted.set(false);
            }
            visible.set(false);
        })
    };
    let member = Member {
        id: wrapper,
        mounted,
        bubble,
        placed,
        label: label.clone(),
        release,
    };
    effect({
        let (timing, from, member, holding) =
            (timing.clone(), from.clone(), member.clone(), holding.clone());
        move || {
            let shown = shown.get();
            untracked(|| {
                cancel(&holding);
                let shared = timing.as_ref().filter(|t| t.group).map(|t| &t.shared);
                if shown {
                    if let Some(shared) = shared {
                        let previous = shared.borrow_mut().member.replace(member.clone());
                        if let Some(previous) = previous
                            && previous.id != member.id
                            && previous.mounted.get_untracked()
                        {
                            if !member.mounted.get_untracked()
                                && previous.placed.get_untracked() == wanted_side()
                            {
                                *from.borrow_mut() = Some(previous);
                            } else {
                                // 在另一侧:滑过去会跨过按钮,旧的淡出、新的进场
                                (previous.release)(false);
                            }
                        }
                    }
                    visible.set(true);
                } else if let Some(shared) = shared
                    && !instant.get_untracked()
                    && shared
                        .borrow()
                        .member
                        .as_ref()
                        .is_some_and(|m| m.id == member.id)
                {
                    let task = set_timeout(GROUP_HOLD, move || visible.set(false));
                    *holding.borrow_mut() = Some(task);
                } else {
                    visible.set(false);
                }
            });
        }
    });
    cleanup({
        let (pending, holding, timing) = (pending.clone(), holding.clone(), timing.clone());
        move || {
            cancel(&pending);
            cancel(&holding);
            if wanted.get_untracked()
                && let Some(timing) = &timing
            {
                timing.closed();
            }
        }
    });

    let show = {
        let (set, pending, delay, warm) =
            (set.clone(), pending.clone(), delay.clone(), warm.clone());
        move |reason: &HintReason| {
            let wait = untracked(&delay);
            // 核心对刚看过提示的指针一律免延迟;只有自己这一层还热着才算数
            if *reason == HintReason::Instant && wait > 0.0 && !untracked(&warm) {
                cancel(&pending);
                let set = set.clone();
                let task = owner.run(|| set_timeout(millis(wait), move || set(true)));
                *pending.borrow_mut() = Some(task);
            } else {
                set(true);
            }
        }
    };
    let can_hover = move || props.hoverable.get() && !group;
    let leave = {
        let (set, pending) = (set.clone(), pending.clone());
        Rc::new(move || {
            cancel(&pending);
            let set = set.clone();
            // 同一轮事件里指针可能正进到气泡上
            let task = owner.run(|| {
                set_timeout(Duration::ZERO, move || {
                    if !on_bubble.get_untracked() {
                        set(false);
                    }
                })
            });
            *pending.borrow_mut() = Some(task);
        })
    };
    let hide = {
        let (set, leave) = (set.clone(), leave.clone());
        move |reason: &HintReason| {
            if *reason == HintReason::Pointer && untracked(can_hover) {
                leave();
            } else {
                set(false);
            }
        }
    };

    // 跟随指针:直接写位置,不加缓动,也不重建内容
    let follow_x = Rc::new(animated_value(0.0));
    let follow_y = Rc::new(animated_value(0.0));
    let size = Rc::new(Cell::new((0.0_f32, 0.0_f32)));
    let follow = {
        let (x, y, size) = (follow_x.clone(), follow_y.clone(), size.clone());
        move |event: &MouseEvent| {
            let (width, height) = size.get();
            match props.follow_cursor.get_untracked() {
                Some(FollowCursor::X) => x.set(event.position.x.0 - width / 2.0),
                Some(FollowCursor::Y) => y.set(event.position.y.0 - height / 2.0),
                None => {}
            }
        }
    };

    // 按下不派给外层,经 `ButtonSlot` 挂到里面的按钮上,立即收起
    let mut slot = ButtonSlot::inherit();
    slot.on_press_down.push(Rc::new(dismiss.clone()));
    // 气泡的文字作为触发按钮的无障碍说明
    slot.description = Some(Rc::new(move || {
        let (content, description) = (props.content.get(), props.description.get());
        if description.is_empty() {
            content
        } else {
            format!("{content}, {description}").into()
        }
    }));
    slot.provide();

    let content = {
        let (from, label, leave, pending, handoff) = (
            from.clone(),
            label.clone(),
            leave.clone(),
            pending.clone(),
            handoff.clone(),
        );
        let (follow_x, follow_y) = (follow_x.clone(), follow_y.clone());
        move || {
            let previous = from.borrow().as_ref().map(|m| (m.label)());
            let state = Handoff::new(previous);
            *handoff.borrow_mut() = Some(state.clone());
            let gap = move |side: Placement| -> Points {
                if placed.get() == side {
                    px(props.side_offset.get())
                } else {
                    px(0.0)
                }
            };
            let leave = leave.clone();
            let pending = pending.clone();
            view()
                // 缝隙算在气泡的命中范围里,指针移过去时不会中途离开
                .pt(move || gap(Placement::Bottom))
                .pb(move || gap(Placement::Top))
                .pl(move || gap(Placement::Right))
                .pr(move || gap(Placement::Left))
                .pointer_events(move || {
                    if can_hover() && shown.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .on_mouse_enter(move |_: &MouseEvent| {
                    on_bubble.set(true);
                    cancel(&pending);
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    on_bubble.set(false);
                    leave();
                })
                .child(
                    view()
                        .bind_transform(TransformKind::TranslateX, &*follow_x)
                        .bind_transform(TransformKind::TranslateY, &*follow_y)
                        .child(bubble_view(bubble, label.clone(), state)),
                )
        }
    };
    let position = {
        let from = from.clone();
        move |position: &OverlayPosition| {
            placed.set(position.placement);
            let asked = requested();
            if let Some(held) = side_held
                && position.placement != asked.placement()
            {
                held.set(Some((asked, position.placement)));
            }
            let (Some(previous), Some(handoff)) = (from.borrow_mut().take(), handoff.borrow().clone())
            else {
                return;
            };
            glide(previous, bubble, handoff);
        }
    };
    let motion = {
        let side = props.side.get_untracked();
        let (x, y) = match side {
            // 减少动态效果时进退场都只淡入淡出
            _ if reduced_motion() => (0.0, 0.0),
            TooltipSide::Top => (0.0, NUDGE),
            TooltipSide::Bottom => (0.0, -NUDGE),
            TooltipSide::Left => (NUDGE, 0.0),
            TooltipSide::Right => (-NUDGE, 0.0),
        };
        PresenceMotion {
            tier: Tier::Fast,
            x,
            y,
        }
    };
    let at_once = {
        let from = from.clone();
        move || from.borrow().is_some()
    };

    view()
        .element_ref(&wrapper)
        .on_layout(move |frame: &Bounds<Points>| {
            size.set((frame.size.width.0, frame.size.height.0));
        })
        .on_mouse_move(follow)
        .on_key_down({
            let dismiss = dismiss.clone();
            move |event: &KeyEvent| {
                let key: &str = &event.key;
                if key == "Enter" || key == " " {
                    dismiss();
                }
            }
        })
        .child(props.children)
        .child(
            overlay()
                .anchor_content(&wrapper)
                .hint(move || {
                    if warm() {
                        Duration::ZERO
                    } else {
                        millis(delay())
                    }
                })
                .hint_open(move || Some(mounted.get()))
                .placement(wanted_side)
                .margin(px(EDGE))
                .pointer_events(PointerEvents::BoxNone)
                .closing(move || !shown.get())
                .on_hint_show(show)
                .on_hint_hide(hide)
                .on_cancel(dismiss)
                .on_position(position)
                .child(presence_into(mounted, move || visible.get(), motion, at_once, content)),
        )
}

/// 接手时的过渡状态:背景块四边的偏移、文字的位移与交叉淡化。
#[derive(Clone)]
struct Handoff {
    /// 背景块相对自己的 `[top, right, bottom, left]`。
    inset: Signal<[f32; 4]>,
    shape: ElementRef,
    x: Rc<AnimatedValue>,
    y: Rc<AnimatedValue>,
    /// 定位好之前藏着,旧气泡还在。
    ready: Signal<bool>,
    old: Signal<Option<Label>>,
}

impl Handoff {
    fn new(previous: Option<Label>) -> Self {
        Handoff {
            inset: signal([0.0; 4]),
            shape: element_ref(),
            x: Rc::new(animated_value(0.0)),
            y: Rc::new(animated_value(0.0)),
            ready: signal(previous.is_none()),
            old: signal(previous),
        }
    }
}

/// 从旧气泡此刻的矩形滑到自己的。
fn glide(previous: Member, bubble: ElementRef, handoff: Handoff) {
    let (from, to) = (previous.bubble.measure(), bubble.measure());
    spawn(async move {
        let (from, to) = (from.await, to.await);
        (previous.release)(true);
        handoff.ready.set(true);
        let (Some(from), Some(to)) = (from, to) else {
            return;
        };
        if reduced_motion() {
            return;
        }
        let top = from.page.y.0 - to.page.y.0;
        let left = from.page.x.0 - to.page.x.0;
        let right = to.page.x.0 + to.frame.size.width.0 - from.page.x.0 - from.frame.size.width.0;
        let bottom = to.page.y.0 + to.frame.size.height.0 - from.page.y.0 - from.frame.size.height.0;
        handoff.inset.set([top, right, bottom, left]);
        handoff.x.set((left - right) / 2.0);
        handoff.y.set((top - bottom) / 2.0);
        travel(&handoff.x, 0.0, Tier::Fast);
        travel(&handoff.y, 0.0, Tier::Fast);
        request_animation_frame(move |_| {
            handoff.shape.animate_layout(Tier::Fast.layout());
            handoff.inset.set([0.0; 4]);
        });
    });
}

const CAPTION: TypeRole = Sizes::DEFAULT.caption;

/// 气泡里的字号不随尺寸档变化。
fn caption<S: Styled>(styled: S, weight: Weight) -> S {
    let line_height: LineHeight = px(CAPTION.line_height).into();
    styled
        .font_family(SANS.family)
        .text_size(px(CAPTION.size))
        .line_height(line_height)
        .font_weight(FontWeight(weight.wght as u16))
        .font_variation_settings(SharedString::from(format!("\"opsz\" {}", weight.opsz)))
}

fn bubble_view(bubble: ElementRef, label: Rc<dyn Fn() -> Label>, handoff: Handoff) -> impl IntoElement {
    let Handoff {
        inset,
        shape,
        x,
        y,
        ready,
        old,
    } = handoff;
    let fresh = Rc::new(animated_value(if old.get_untracked().is_some() { 0.0 } else { 1.0 }));
    let stale = Rc::new(animated_value(1.0));
    effect({
        let (fresh, stale) = (fresh.clone(), stale.clone());
        move || {
            if !ready.get() || untracked(|| old.get().is_none()) {
                return;
            }
            fade(&fresh, 1.0, Tier::Fast);
            let gone = fade(&stale, 0.0, Tier::Fast);
            spawn(async move {
                if gone.await {
                    old.set(None);
                }
            });
        }
    });
    let edge = move |side: usize| -> Length { px(inset.get()[side]).into() };
    caption(view(), Weight::NORMAL)
        .element_ref(&bubble)
        .opacity(move || if ready.get() { 1.0_f32 } else { 0.0 })
        .text_color(color(|p| p.background))
        .child(
            view()
                .element_ref(&shape)
                .absolute()
                .top(move || edge(0))
                .right(move || edge(1))
                .bottom(move || edge(2))
                .left(move || edge(3))
                .rounded(radius(|r| r.item))
                .bg(color(|p| p.foreground)),
        )
        .child(
            view()
                .bind_opacity(&*fresh)
                .bind_transform(TransformKind::TranslateX, &*x)
                .bind_transform(TransformKind::TranslateY, &*y)
                .child(dynamic(move || label_view(label()))),
        )
        .child(dynamic(move || {
            let stale = stale.clone();
            old.get().map(|previous| {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .bind_opacity(&*stale)
                    .child(view().flex_shrink_0().child(label_view(previous)))
            })
        }))
}

fn label_view(label: Label) -> AnyElement {
    let padded = view().px(px(8.0)).py(px(4.0));
    if let Some(TooltipBody(body)) = label.body {
        padded.child(body()).into_element()
    } else if !label.keys.is_empty() {
        let keys = label.keys;
        padded
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(text(label.content))
            // 键帽不撑高气泡
            .child(
                view()
                    .my(px(-5.0))
                    .child(keycaps(move || keys.clone(), || KbdTone::Inverted)),
            )
            .into_element()
    } else if !label.description.is_empty() {
        padded
            .child(caption(text(label.content), Weight::SEMIBOLD))
            .child(text(label.description).text_color(color(|p| p.muted_foreground)))
            .into_element()
    } else {
        padded.child(text(label.content)).into_element()
    }
}

