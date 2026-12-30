//! MessageScroller:对话区的滚动位置。只管滚动,不存消息。手感记录见
//! `components/input-message/craft.md` 的 M1–M7。

use std::cell::Cell;
use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::element::{Scroll, request_animation_frame, scroll};
use nsh_core::prelude::*;
use nsh_core::{LiveRegion, TouchEvent, TouchPhase, TransformKind};

use crate::button::ring;
use crate::chat_message::ScrollerReady;
use crate::field::faded;
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{PresenceMotion, Tier, color_transition, presence, press, travel};
use crate::theme::{Size, box_shadows, color, palette, reduced_motion, scope_size};

/// 距末尾不超过这么多视为在末尾。
const AT_END: f32 = 24.0;
const PEEK: f64 = 16.0;
/// 键盘上下键一次滚的距离。
const LINE: f32 = 40.0;
/// 按钮离底边的距离。
const BUTTON_BOTTOM: f32 = 12.0;
const BUTTON_SCALE: f32 = 0.9;

#[derive(Clone, Copy, Default)]
struct Metrics {
    offset: f32,
    /// 滚动内容总高,含垫高块。
    total: f32,
    view: f32,
    /// 内容列底边。
    content: f32,
}

#[derive(Clone, Copy)]
struct Scroller {
    cx: Scope<MessageScrollerEvent>,
    viewport: ElementRef,
    auto_scroll: Prop<bool>,
    peek: Prop<f64>,
    metrics: Stored<Metrics>,
    /// 锚点行的下方垫高。
    spacer: Signal<f32>,
    /// 锚点行的序号和它在内容列里的顶部。
    anchor: Stored<Option<(u32, f32)>>,
    following: Stored<bool>,
    gliding: Stored<bool>,
    at_end: Signal<bool>,
    button: Signal<Option<Prop<Option<SharedString>>>>,
    items: Stored<u32>,
}

impl Scroller {
    fn metrics(self) -> Metrics {
        self.metrics.with(|metrics| *metrics)
    }

    fn measure(self, change: impl FnOnce(&mut Metrics)) {
        self.metrics.with(change);
    }

    fn max(self) -> f32 {
        let metrics = self.metrics();
        (metrics.total - metrics.view).max(0.0)
    }

    fn near(self) -> bool {
        self.max() - self.metrics().offset <= AT_END
    }

    fn gliding(self) -> bool {
        self.gliding.with(|gliding| *gliding)
    }

    fn report(self) {
        let next = (self.gliding() && self.following.with(|following| *following)) || self.near();
        if self.at_end.get_untracked() != next {
            self.at_end.set(next);
            self.cx.emit(MessageScrollerEvent::AtEndChange(next));
        }
    }

    /// 锚点行下方垫高,让它能滑到顶部;回复长高时垫高缩小,归零后回到普通跟随。
    fn fit(self) {
        let Some((_, top)) = self.anchor.with(|anchor| *anchor) else {
            if self.spacer.get_untracked() != 0.0 {
                self.spacer.set(0.0);
            }
            return;
        };
        let metrics = self.metrics();
        let peek = self.peek.get_untracked() as f32;
        let height = (top - peek + metrics.view - metrics.content).max(0.0);
        if self.spacer.get_untracked() != height {
            self.spacer.set(height);
        }
        if height == 0.0 {
            self.anchor.with(|anchor| *anchor = None);
        }
    }

    fn settle(self) {
        self.fit();
        if self.gliding() {
            self.viewport.scroll_to_end(true);
        } else if self.following.with(|following| *following) && self.auto_scroll.get_untracked() {
            self.viewport.scroll_to_end(false);
        }
        self.report();
    }

    fn scroll_to_end(self) {
        self.following.with(|following| *following = true);
        let glide = !reduced_motion() && self.max() - self.metrics().offset > 1.0;
        self.gliding.with(|gliding| *gliding = glide);
        self.viewport.scroll_to_end(glide);
        self.report();
    }

    fn scrolled(self, event: &ScrollEvent) {
        self.measure(|metrics| {
            metrics.offset = event.offset.y.0;
            metrics.total = event.content_size.height.0;
            metrics.view = event.size.height.0;
        });
        if self.gliding() {
            if self.max() - self.metrics().offset <= 1.0 {
                self.gliding.with(|gliding| *gliding = false);
            }
        } else {
            let near = self.near();
            self.following.with(|following| *following = near);
        }
        self.report();
    }

    /// 滑动中有任何输入:原地停下,按当前位置决定是否仍跟随。
    fn interrupt(self) {
        if !self.gliding() {
            return;
        }
        self.gliding.with(|gliding| *gliding = false);
        self.viewport
            .scroll_to(point(px(0.0), px(self.metrics().offset)), false);
        let near = self.near();
        self.following.with(|following| *following = near);
        self.report();
    }

    fn key(self, key: &str) {
        let by = |y: f32| {
            self.interrupt();
            self.viewport.scroll_by(point(px(0.0), px(y)));
        };
        let page = (self.metrics().view - LINE).max(LINE);
        match key {
            "ArrowUp" => by(-LINE),
            "ArrowDown" => by(LINE),
            "PageUp" => by(-page),
            "PageDown" | " " => by(page),
            "Home" => by(-self.max()),
            "End" => by(self.max()),
            _ => {}
        }
    }
}

/// The props of [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerProps {
    /// Keep the end in view while the reader is there.
    #[prop(default = true)]
    pub auto_scroll: Prop<bool>,
    /// Pixels of the previous message left visible above an anchored row.
    #[prop(default = PEEK)]
    pub peek: Prop<f64>,
    /// Accessible name of the scrolling region.
    pub label: Prop<Option<SharedString>>,
    /// A content column and optionally the back-to-end button.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerEvent {
    /// Whether the view is within 24px of the end.
    #[args(at_end)]
    AtEndChange(bool),
}

/// The ref methods of a [`MessageScroller`].
pub struct MessageScrollerApi {
    scroller: Scroller,
}

#[methods]
impl MessageScrollerApi {
    /// Glides to the end and follows it again.
    pub fn scroll_to_end(&self) {
        self.scroller.scroll_to_end();
    }
}

/// A transcript viewport that keeps the newest message in view.
#[component(methods = MessageScrollerApi)]
pub fn MessageScroller(
    props: MessageScrollerProps,
    cx: Scope<MessageScrollerEvent>,
) -> impl IntoElement {
    let MessageScrollerProps {
        auto_scroll,
        peek,
        label,
        children,
    } = props;
    let scroller = Scroller {
        cx,
        viewport: element_ref(),
        auto_scroll,
        peek,
        metrics: stored(Metrics::default()),
        spacer: signal(0.0),
        anchor: stored(None),
        following: stored(true),
        gliding: stored(false),
        at_end: signal(true),
        button: signal(None),
        items: stored(0),
    };
    cx.methods(MessageScrollerApi { scroller });
    provide_context(scroller);
    let root = element_ref();

    let viewport: Scroll = scroll()
        .element_ref(&scroller.viewport)
        .flex_1()
        .min_h(px(0.0))
        .on_scroll(move |event: &ScrollEvent| scroller.scrolled(event))
        .on_layout(move |bounds: &Bounds<Points>| {
            scroller.measure(|metrics| metrics.view = bounds.size.height.0);
            scroller.settle();
        })
        .on_wheel(move |_: &WheelEvent| scroller.interrupt())
        .on_touch(move |event: &TouchEvent| {
            if event.phase == TouchPhase::Start {
                scroller.interrupt();
            }
        });
    // 内容和垫高块包在一层里,量它就是滚动内容的总高
    let viewport = viewport.child(
        view()
            .flex_shrink_0()
            .on_layout(move |bounds: &Bounds<Points>| {
                scroller.measure(|metrics| metrics.total = bounds.size.height.0);
                scroller.settle();
            })
            .child(children)
            .child(
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .h(move || -> Length { px(scroller.spacer.get()).into() }),
            ),
    );

    view()
        .element_ref(&root)
        .relative()
        .min_h(px(0.0))
        .role(AccessibilityRole::Region)
        .label(move || label.get().unwrap_or_else(|| "Conversation".into()))
        .focusable(true)
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(-1.0))
        })
        .capture_keys(KeyCapture::keys(super::queue::keystrokes(&[
            "up", "down", "pageup", "pagedown", "home", "end", "space",
        ])))
        .on_key_down(move |event: &KeyEvent| scroller.key(&event.key))
        .child(viewport)
        .child(to_end(scroller, root))
}

/// 回到末尾的按钮,只在不在末尾时挂载。
fn to_end(scroller: Scroller, root: ElementRef) -> impl IntoElement {
    let size = scope_size(|| None);
    let away = computed(move || !scroller.at_end.get() && scroller.button.get().is_some());
    let button = move || {
        let compact = move || size() == Size::Compact;
        let side = move || -> Length { px(if compact() { 28.0 } else { 36.0 }).into() };
        let scale = animated_value(if reduced_motion() { 1.0 } else { BUTTON_SCALE });
        effect(move || {
            travel(
                &scale,
                if away.get() { 1.0 } else { BUTTON_SCALE },
                Tier::Moderate,
            );
        });
        let pressing = press();
        let hovered = signal(false);
        let node = element_ref();
        let focused = Rc::new(Cell::new(false));
        node.on_focus_in({
            let focused = focused.clone();
            move || focused.set(true)
        });
        node.on_focus_out({
            let focused = focused.clone();
            move || focused.set(false)
        });
        let ink = move || -> AdaptiveColor {
            let p = palette();
            rgba(if hovered.get() || pressing.pressed() {
                p.foreground
            } else {
                p.muted_foreground
            })
            .into()
        };
        color_transition(base_button())
            .element_ref(&node)
            .bind_transform(TransformKind::Scale, &scale)
            .relative()
            .items_center()
            .justify_center()
            .w(side)
            .h(side)
            .rounded_full()
            .border_1()
            .border_color(color(|p| p.border))
            .bg(color(|p| p.background))
            .shadow(box_shadows(palette().shadow(2)))
            .text_color(ink)
            .cursor(Cursor::Pointer)
            .pointer_events(PointerEvents::Auto)
            .focus_visible(ring)
            .accessibility_label(move || {
                scroller
                    .button
                    .get()
                    .and_then(|label| label.get())
                    .unwrap_or_else(|| "Scroll to latest".into())
            })
            .on_press_down(move || pressing.down())
            .on_press_up(move || pressing.release())
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .on_press(move || {
                // 按钮到末尾后会消失,键盘焦点留在滚动区
                if focused.get() {
                    root.focus();
                }
                scroller.scroll_to_end();
            })
            .child(
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .rounded_full()
                    .bg(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if pressing.pressed() {
                            p.active
                        } else if hovered.get() {
                            p.hover
                        } else {
                            faded(p.hover, 0.0)
                        })
                        .into()
                    }),
            )
            .child(dynamic(move || {
                glyph_with(
                    Glyph::ArrowDown,
                    Some(if compact() { 14.0 } else { 16.0 }),
                    Some(1.5),
                )
            }))
    };
    view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(BUTTON_BOTTOM))
        .items_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(presence(
            move || away.get(),
            PresenceMotion {
                x: 0.0,
                y: 4.0,
                tier: Tier::Moderate,
            },
            button,
        ))
}

/// The props of [`MessageScrollerContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerContentProps {
    /// Marks the log busy while a reply streams so it is read once complete.
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Transcript rows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The column of transcript rows.
#[component]
pub fn MessageScrollerContent(props: MessageScrollerContentProps) -> impl IntoElement {
    let MessageScrollerContentProps { busy, children } = props;
    let scroller = use_context::<Scroller>();
    // 晚一帧:首次挂载就在里面的行据此认定自己是历史
    let ready = signal(false);
    spawn(async move {
        next_frame().await;
        ready.set(true);
    });
    provide_context(ScrollerReady(ready));
    view()
        .flex_shrink_0()
        .accessibility_live_region(|| LiveRegion::Polite)
        .accessibility_state(move || AccessibilityState {
            busy: busy.get(),
            ..AccessibilityState::default()
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            if let Some(scroller) = scroller {
                scroller.measure(|metrics| {
                    metrics.content = bounds.origin.y.0 + bounds.size.height.0;
                });
                scroller.settle();
            }
        })
        .child(children)
}

/// The props of [`MessageScrollerItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerItemProps {
    /// Marks a turn start; a newly added one glides to the top.
    #[prop(default)]
    pub anchor: Prop<bool>,
    /// Row content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row of the transcript.
#[component]
pub fn MessageScrollerItem(props: MessageScrollerItemProps) -> impl IntoElement {
    let MessageScrollerItemProps { anchor, children } = props;
    let scroller = use_context::<Scroller>();
    let fresh = anchor.get_untracked()
        && use_context::<ScrollerReady>().is_some_and(|ready| ready.0.get_untracked());
    let id = scroller.map(|scroller| {
        scroller.items.with(|items| {
            *items += 1;
            *items
        })
    });
    if fresh && let Some(scroller) = scroller {
        // 布局回来之前就不能直接跳到末尾
        scroller.following.with(|following| *following = true);
        scroller.gliding.with(|gliding| *gliding = !reduced_motion());
        cleanup(move || {
            let mine = scroller
                .anchor
                .try_with(|anchor| anchor.is_some_and(|(owner, _)| Some(owner) == id));
            if mine == Some(true) {
                scroller.anchor.with(|anchor| *anchor = None);
                scroller.fit();
            }
        });
    }
    let placed = Cell::new(false);
    view()
        .flex_shrink_0()
        .on_layout(move |bounds: &Bounds<Points>| {
            let (Some(scroller), Some(id)) = (scroller, id) else {
                return;
            };
            if !fresh {
                return;
            }
            let top = bounds.origin.y.0;
            if !placed.replace(true) {
                scroller.anchor.with(|anchor| *anchor = Some((id, top)));
                scroller.fit();
                request_animation_frame(move |_| scroller.scroll_to_end());
            } else if scroller
                .anchor
                .with(|anchor| anchor.is_some_and(|(owner, _)| owner == id))
            {
                scroller.anchor.with(|anchor| *anchor = Some((id, top)));
                scroller.fit();
            }
        })
        .child(children)
}

/// The props of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerButtonProps {
    /// Accessible name. The button exists only while away from the end.
    pub label: Prop<Option<SharedString>>,
}

/// Asks the scroller for its back-to-end button.
#[component]
pub fn MessageScrollerButton(props: MessageScrollerButtonProps) -> impl IntoElement {
    // 按钮画在滚动区之外,由滚动器画;这里只登记名称
    if let Some(scroller) = use_context::<Scroller>() {
        scroller.button.set(Some(props.label));
        cleanup(move || {
            if scroller.button.try_get().is_some() {
                scroller.button.set(None);
            }
        });
    }
    view().absolute()
}
