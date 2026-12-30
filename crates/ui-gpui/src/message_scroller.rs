//! `MessageScroller`:对话区的滚动位置。只管滚动,不存消息。手感记录见
//! `components/input-message/craft.md` 的 M1–M7。
//!
//! ```ignore
//! MessageScroller::new("chat")
//!     .child(
//!         MessageScrollerContent::new()
//!             .item(MessageScrollerItem::new("1").anchor(true).child(ChatMessage::new("1", ChatFrom::User).text("Hi"))),
//!     )
//!     .child(MessageScrollerButton::new())
//! ```

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, KeyDownEvent, MouseButton, Pixels, Role,
    ScrollHandle, SharedString, StyleRefinement, Window, canvas, div, point, px,
};

use crate::chat_message::entrance_scope;
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{SpringValue, Tier, presence, press, translate, wheel_area};
use crate::theme::{ActiveZx as _, ZxSize, box_shadows, color, focus_ring, resolve_size};

/// 距末尾不超过这么多视为在末尾。
const AT_END: f32 = 24.0;

/// 从外面让对话区回到末尾。
#[derive(Clone, Default)]
pub struct MessageScrollerHandle(Rc<Cell<bool>>);

impl MessageScrollerHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scroll_to_end(&self, window: &mut Window) {
        self.0.set(true);
        window.refresh();
    }
}

/// 对话里的一行。`key` 标识这一行,新出现的 `anchor` 行会滑到顶部。
pub struct MessageScrollerItem {
    key: ElementId,
    anchor: bool,
    children: Vec<AnyElement>,
}

impl MessageScrollerItem {
    pub fn new(key: impl Into<ElementId>) -> Self {
        Self {
            key: key.into(),
            anchor: false,
            children: Vec::new(),
        }
    }

    /// 用户消息这类要滑到顶部的行。
    pub fn anchor(mut self, anchor: bool) -> Self {
        self.anchor = anchor;
        self
    }
}

impl ParentElement for MessageScrollerItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

enum Row {
    Item(MessageScrollerItem),
    Other(AnyElement),
}

/// 内容列。间距、内边距用样式方法给。
#[derive(Default)]
pub struct MessageScrollerContent {
    rows: Vec<Row>,
    style: StyleRefinement,
}

impl MessageScrollerContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// 一行消息。
    pub fn item(mut self, item: MessageScrollerItem) -> Self {
        self.rows.push(Row::Item(item));
        self
    }
}

impl ParentElement for MessageScrollerContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements.into_iter().map(Row::Other));
    }
}

impl Styled for MessageScrollerContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 回到末尾的按钮,只在不在末尾时存在。
pub struct MessageScrollerButton {
    label: SharedString,
}

impl MessageScrollerButton {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            label: "Scroll to latest".into(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

pub enum MessageScrollerPart {
    Content(MessageScrollerContent),
    Button(MessageScrollerButton),
}

impl From<MessageScrollerContent> for MessageScrollerPart {
    fn from(part: MessageScrollerContent) -> Self {
        Self::Content(part)
    }
}

impl From<MessageScrollerButton> for MessageScrollerPart {
    fn from(part: MessageScrollerButton) -> Self {
        Self::Button(part)
    }
}

type AtEndHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// 对话区。高度由使用者给(如 `flex_1()`)。
#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    label: SharedString,
    auto_scroll: bool,
    peek: Pixels,
    handle: Option<MessageScrollerHandle>,
    on_at_end_change: Option<AtEndHandler>,
    content: MessageScrollerContent,
    button: Option<MessageScrollerButton>,
    style: StyleRefinement,
}

impl MessageScroller {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Conversation".into(),
            auto_scroll: true,
            peek: px(16.),
            handle: None,
            on_at_end_change: None,
            content: MessageScrollerContent::new(),
            button: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 默认开:在末尾时跟随内容增长。
    pub fn auto_scroll(mut self, auto: bool) -> Self {
        self.auto_scroll = auto;
        self
    }

    /// 锚点行上方露出的上一条消息,默认 16。
    pub fn peek(mut self, peek: Pixels) -> Self {
        self.peek = peek;
        self
    }

    pub fn handle(mut self, handle: &MessageScrollerHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    pub fn on_at_end_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_at_end_change = Some(Rc::new(handler));
        self
    }

    pub fn child(mut self, part: impl Into<MessageScrollerPart>) -> Self {
        match part.into() {
            MessageScrollerPart::Content(content) => self.content = content,
            MessageScrollerPart::Button(button) => self.button = Some(button),
        }
        self
    }
}

impl Styled for MessageScroller {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 绘制中量到的位置,相对内容列顶部。
#[derive(Default)]
struct Measured {
    content_top: f32,
    content_height: f32,
    tops: HashMap<ElementId, f32>,
}

struct ScrollState {
    scroll: ScrollHandle,
    focus: FocusHandle,
    measured: Rc<RefCell<Measured>>,
    following: bool,
    at_end: bool,
    /// 上一帧在场的行;`None` 表示还没画过。
    keys: Option<HashSet<ElementId>>,
    /// 首次挂载时就在的行:历史,不进场。
    history: HashSet<ElementId>,
    anchor: Option<ElementId>,
    spacer: f32,
    /// 正在滑向末尾。
    glide: Option<SpringValue>,
    /// 组件自己最后一次写的滚动位置;对不上说明是读者滚的。
    written: f32,
}

impl ScrollState {
    fn offset(&self) -> f32 {
        f32::from(-self.scroll.offset().y)
    }

    fn near(&self) -> bool {
        f32::from(self.scroll.max_offset().y) - self.offset() <= AT_END
    }

    /// 读者动了:原地停下,按当前位置决定是否仍跟随。
    fn interrupt(&mut self) {
        if self.glide.take().is_some() {
            self.following = self.near();
        }
    }

    fn scroll_to_end(&mut self, cx: &App) {
        self.following = true;
        self.glide = Some(SpringValue::pixels(self.offset(), Tier::Slow, cx));
    }

    /// 内容画完之后:算垫高、推进滑动。返回是否要再画一帧。
    fn settle(&mut self, viewport: f32, peek: f32, cx: &App) -> bool {
        let measured = self.measured.borrow();
        let mut again = false;
        let spacer = self
            .anchor
            .as_ref()
            .and_then(|key| measured.tops.get(key))
            .map_or(0.0, |top| {
                (top - peek + viewport - measured.content_height).max(0.0)
            });
        if spacer == 0.0 {
            self.anchor = None;
        }
        if (spacer - self.spacer).abs() > 0.5 {
            self.spacer = spacer;
            again = true;
        }
        let end = (measured.content_height + self.spacer - viewport).max(0.0);
        drop(measured);
        if let Some(glide) = &mut self.glide {
            glide.set_target(end, cx);
            let position = glide.advance(cx).min(end);
            let resting = glide.is_resting() && !again;
            self.scroll.set_offset(point(px(0.), px(-position)));
            self.written = position;
            if resting {
                self.glide = None;
            }
            again = true;
        } else {
            self.written = self.offset();
        }
        again
    }
}

impl RenderOnce for MessageScroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| scroller(self, window, cx))
    }
}

fn scroller(
    scroller: MessageScroller,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let MessageScroller {
        id,
        label,
        auto_scroll,
        peek,
        handle,
        on_at_end_change,
        content,
        button,
        style,
    } = scroller;
    let state = window.use_keyed_state("zx-scroller", cx, |_, cx| {
        let scroll = ScrollHandle::new();
        // 首帧绘制前直接停在末尾。
        scroll.scroll_to_bottom();
        ScrollState {
            scroll,
            focus: cx.focus_handle().tab_stop(true),
            measured: Rc::default(),
            following: true,
            at_end: true,
            keys: None,
            history: HashSet::new(),
            anchor: None,
            spacer: 0.0,
            glide: None,
            written: 0.0,
        }
    });

    let items = || {
        content.rows.iter().filter_map(|row| match row {
            Row::Item(item) => Some(item),
            Row::Other(_) => None,
        })
    };
    let requested = handle.is_some_and(|handle| handle.0.take());
    let (scroll, focus, measured, spacer, at_end, changed) = state.update(cx, |state, cx| {
        match &state.keys {
            None => state.history = items().map(|item| item.key.clone()).collect(),
            Some(known) => {
                let added = items()
                    .filter(|item| item.anchor && !known.contains(&item.key))
                    .last()
                    .map(|item| item.key.clone());
                if (state.offset() - state.written).abs() >= 1.0 {
                    state.glide = None;
                    state.following = state.near();
                }
                if let Some(key) = added {
                    state.anchor = Some(key);
                    state.scroll_to_end(cx);
                }
            }
        }
        state.keys = Some(items().map(|item| item.key.clone()).collect());
        if requested {
            state.scroll_to_end(cx);
        }
        if state.following && state.glide.is_none() && auto_scroll {
            state.scroll.scroll_to_bottom();
        }
        let at_end = (state.glide.is_some() && state.following)
            || (state.following && auto_scroll)
            || state.near();
        let changed = at_end != state.at_end;
        state.at_end = at_end;
        state.measured.borrow_mut().tops.clear();
        (
            state.scroll.clone(),
            state.focus.clone(),
            state.measured.clone(),
            state.spacer,
            at_end,
            changed,
        )
    });
    if changed && let Some(handler) = on_at_end_change {
        window.defer(cx, move |window, cx| handler(at_end, window, cx));
    }
    let history = state.read(cx).history.clone();

    let top = measured.clone();
    let mut column = div()
        .id("zx-scroller-content")
        .test_support()
        .role(Role::Log)
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .child(
            canvas(
                move |bounds, _, _| {
                    let mut measured = top.borrow_mut();
                    measured.content_top = f32::from(bounds.top());
                    measured.content_height = f32::from(bounds.size.height);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    column.style().refine(&content.style);
    for row in content.rows {
        column = column.child(match row {
            Row::Other(element) => element,
            Row::Item(item) => {
                let measured = measured.clone();
                let key = item.key.clone();
                let entrance = !history.contains(&item.key);
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w_full()
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                let mut measured = measured.borrow_mut();
                                let top = f32::from(bounds.top()) - measured.content_top;
                                measured.tops.insert(key, top);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .children(
                        item.children
                            .into_iter()
                            .map(|child| entrance_scope(entrance, child)),
                    )
                    .into_any_element()
            }
        });
    }

    let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
    let focus_color = color(cx.zx().colors().focus_ring);
    let after = state.clone();
    let peek = f32::from(peek);
    let interrupt = |state: &Entity<ScrollState>| {
        let state = state.clone();
        move |cx: &mut App| state.update(cx, |state, _| state.interrupt())
    };
    let (wheel, down, keys) = (interrupt(&state), interrupt(&state), interrupt(&state));
    let scroll_keys = scroll.clone();
    let viewport = div()
        .id("zx-scroller-viewport")
        .test_support()
        .debug_selector(|| "zx-scroller-viewport".into())
        .role(Role::Region)
        .aria_label(label)
        .track_focus(&focus)
        .track_scroll(&scroll)
        .overflow_y_scroll()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .on_scroll(move |_, _, cx| wheel(cx))
        .on_mouse_down(MouseButton::Left, move |_, _, cx| down(cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            if matches!(
                key,
                "up" | "down" | "pageup" | "pagedown" | "home" | "end" | "space"
            ) {
                keys(cx);
                let max = scroll_keys.max_offset().y;
                let page = scroll_keys.bounds().size.height - px(40.);
                let mut offset = scroll_keys.offset();
                offset.y = match key {
                    "up" => offset.y + px(40.),
                    "down" => offset.y - px(40.),
                    "pageup" => offset.y + page,
                    "home" => px(0.),
                    "end" => -max,
                    _ => offset.y - page,
                }
                .clamp(-max, px(0.));
                scroll_keys.set_offset(offset);
                cx.stop_propagation();
                window.refresh();
            }
        })
        .child(column)
        .child(div().flex_none().h(px(spacer)));

    let button = button.and_then(|button| to_end(button, at_end, &state, &focus, window, cx));

    let mut root = div()
        .id(id)
        .test_support()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .child(viewport)
        // 排在视口之后:预绘制时内容的位置已经量好。
        .child(
            canvas(
                move |bounds, window, cx| {
                    let again = after.update(cx, |state, cx| {
                        state.settle(f32::from(bounds.size.height), peek, cx)
                    });
                    if again {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(wheel_area(&scroll))
        .children(ringed.then(|| {
            div()
                .absolute()
                .inset_0()
                .border_1()
                .border_color(focus_color)
        }))
        .children(button);
    root.style().refine(&style);
    root
}

fn to_end(
    button: MessageScrollerButton,
    at_end: bool,
    state: &Entity<ScrollState>,
    viewport: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let sample = presence("zx-scroller-to-end", !at_end, Tier::Moderate, window, cx);
    if !sample.mounted {
        return None;
    }
    let zx = resolve_size(None, cx);
    let (side, icon) = match zx {
        ZxSize::Default => (36.0, 16.0),
        ZxSize::Compact => (28.0, 14.0),
    };
    let colors = cx.zx().colors();
    let (border, background, muted, foreground, hover) = (
        color(colors.border),
        color(colors.background),
        color(colors.muted_foreground),
        color(colors.foreground),
        color(colors.hover),
    );
    let shadow = box_shadows(colors.shadow(2));
    let focus = window
        .use_keyed_state("zx-scroller-button", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let focused = focus.is_focused(window);
    let ringed = focused && window.last_input_was_keyboard();
    let ring = ringed.then(|| focus_ring(cx).rounded_full());
    let offset = if cx.reduce_motion() {
        0.0
    } else {
        4.0 * (1.0 - sample.progress)
    };
    let state = state.clone();
    let viewport = viewport.clone();
    let label = button.label;
    let body = press("zx-scroller-press", move |pressed| {
        BaseButton::new("zx-scroller-to-end-button")
            .track_focus(&focus)
            .accessibility_label(label)
            .debug_selector(|| "zx-scroller-to-end".into())
            .relative()
            .size(px(side))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(muted)
            .hover(move |button| button.text_color(foreground))
            .on_click(move |_, window, cx| {
                // 按钮到末尾后会消失,键盘焦点留在滚动区。
                if focused && window.last_input_was_keyboard() {
                    viewport.focus(window, cx);
                }
                state.update(cx, |state, cx| {
                    state.scroll_to_end(cx);
                    cx.notify();
                });
                window.refresh();
            })
            .child(
                div()
                    .absolute()
                    .top(pressed.inset)
                    .bottom(pressed.inset)
                    .left(pressed.inset)
                    .right(pressed.inset)
                    .rounded_full()
                    .border_1()
                    .border_color(border)
                    .bg(background)
                    .shadow(shadow)
                    .hover(move |surface| surface.bg(hover)),
            )
            .child(
                div()
                    .relative()
                    .child(glyph(Glyph::ArrowDown).stroke_width(1.5).size(px(icon))),
            )
            .children(ring)
    });
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(12.))
            .flex()
            .justify_center()
            .opacity(sample.opacity())
            .child(translate(body, point(px(0.), px(offset)))),
    )
}
