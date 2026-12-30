//! `ChatMessage`:对话中的一条消息。用户消息是气泡,助手回复是纯文本。
//! 手感记录见 `components/chat-message/craft.md`。
//!
//! ```ignore
//! ChatMessage::new("m1", ChatFrom::User).text("What makes a design feel good?")
//! ```
//!
//! gpui 的 div 不能缩放,进场只有淡入和上移;也没有 `text-wrap: pretty`,气泡按常规断行。

use std::cell::Cell;
use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::animation::Lerp as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, Entity, Global, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, Role, SharedString, Window, div, point, px,
    relative,
};
use web_time::Instant;

use crate::file_thumbnail::{Attachment, FileThumbnail};
use crate::primitives::{Reveal, SpringValue, TextExt as _, TextRole, Tier, Weight, ease, translate};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};

/// 进场上移距离。
const RISE: f32 = 8.0;
/// 排队卡片交出的矩形只在这段时间里有效。
const MORPH_WINDOW: Duration = Duration::from_millis(450);

/// 消息来自谁。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatFrom {
    #[default]
    User,
    Assistant,
}

/// 出队的排队卡片在这里交出矩形,随后挂载的同文用户气泡从那里长出来。
struct MorphOffer {
    text: SharedString,
    bounds: Bounds<Pixels>,
    at: Instant,
}

#[derive(Default)]
struct Morphs(Option<MorphOffer>);

impl Global for Morphs {}

pub(crate) fn offer_morph(text: SharedString, bounds: Bounds<Pixels>, cx: &mut App) {
    let at = cx.background_executor().now();
    cx.default_global::<Morphs>().0 = Some(MorphOffer { text, bounds, at });
}

fn take_morph(text: &str, cx: &mut App) -> Option<Bounds<Pixels>> {
    let now = cx.background_executor().now();
    let offer = &mut cx.default_global::<Morphs>().0;
    if offer
        .as_ref()
        .is_some_and(|offer| offer.text == text && now.duration_since(offer.at) <= MORPH_WINDOW)
    {
        return offer.take().map(|offer| offer.bounds);
    }
    None
}

thread_local! {
    static ENTRANCE: Cell<Option<bool>> = const { Cell::new(None) };
}

/// 子树里没指定 `animate_entrance` 的消息按 `entrance` 决定是否进场(对话区里的历史行不进场)。
pub(crate) fn entrance_scope(entrance: bool, child: impl IntoElement) -> EntranceScope {
    EntranceScope {
        entrance,
        child: child.into_any_element(),
    }
}

pub(crate) struct EntranceScope {
    entrance: bool,
    child: AnyElement,
}

impl Element for EntranceScope {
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
        let previous = ENTRANCE.replace(Some(self.entrance));
        let layout = self.child.request_layout(window, cx);
        ENTRANCE.set(previous);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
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

/// 一条消息。`id` 在对话里唯一;进场状态按它记。
#[derive(IntoElement)]
pub struct ChatMessage {
    id: ElementId,
    from: ChatFrom,
    text: Option<SharedString>,
    files: Vec<Attachment>,
    thumbnail_size: Pixels,
    time: Option<SharedString>,
    actions: Vec<AnyElement>,
    animate_entrance: Option<bool>,
    size: Option<ZxSize>,
    children: Vec<AnyElement>,
}

impl ChatMessage {
    pub fn new(id: impl Into<ElementId>, from: ChatFrom) -> Self {
        Self {
            id: id.into(),
            from,
            text: None,
            files: Vec::new(),
            thumbnail_size: px(64.),
            time: None,
            actions: Vec::new(),
            animate_entrance: None,
            size: None,
            children: Vec::new(),
        }
    }

    /// 正文。空串不渲染正文。富内容用 `child`。
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.text = (!text.is_empty()).then_some(text);
        self
    }

    pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
        self.files = files.into_iter().collect();
        self
    }

    /// 附件缩略图边长,默认 64。
    pub fn thumbnail_size(mut self, size: Pixels) -> Self {
        self.thumbnail_size = size;
        self
    }

    /// 时间,由使用者格式化;助手回复忽略。
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        let time = time.into();
        self.time = (!time.is_empty()).then_some(time);
        self
    }

    /// 元信息行里的一个操作按钮。
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// 默认进场;历史消息传 `false`。放在 `MessageScrollerContent` 里时不传就自动判断。
    pub fn animate_entrance(mut self, animate: bool) -> Self {
        self.animate_entrance = Some(animate);
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl ParentElement for ChatMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

enum Entrance {
    /// 进场方式下一帧才定:排队卡片要先在这一帧交出矩形。
    Pending,
    Fade(Reveal),
    Morph {
        from: Bounds<Pixels>,
        progress: SpringValue,
    },
    Done,
}

struct MessageState {
    entrance: Entrance,
    hovered: bool,
    /// 气泡落定后的位置,变形的终点。
    bubble: Option<Bounds<Pixels>>,
}

impl RenderOnce for ChatMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| chat_message(self, window, cx))
    }
}

fn chat_message(
    message: ChatMessage,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let ChatMessage {
        id,
        from,
        text,
        files,
        thumbnail_size,
        time,
        actions,
        animate_entrance,
        size,
        children,
    } = message;
    let user = from == ChatFrom::User;
    let animate = animate_entrance.or(ENTRANCE.get()).unwrap_or(true);
    let state = window.use_keyed_state("zx-chat-message", cx, |_, _| MessageState {
        entrance: if animate {
            Entrance::Pending
        } else {
            Entrance::Done
        },
        hovered: false,
        bubble: None,
    });
    let spoken = text.clone().filter(|_| user);
    let (opacity, rise, morph) = state.update(cx, |state, cx| {
        let waited = state.bubble.is_some() || spoken.is_none();
        match &mut state.entrance {
            Entrance::Pending if waited => {
                let offered = spoken.as_deref().and_then(|text| take_morph(text, cx));
                state.entrance = match (offered, state.bubble) {
                    (Some(from), Some(_)) if !cx.reduce_motion() => {
                        let mut progress = SpringValue::new(0.0, Tier::Moderate, cx);
                        progress.set_target(1.0, cx);
                        Entrance::Morph { from, progress }
                    }
                    _ => {
                        let mut reveal = Reveal::new(false, Tier::Moderate, cx);
                        reveal.set(true, cx);
                        Entrance::Fade(reveal)
                    }
                };
                window.request_animation_frame();
            }
            Entrance::Pending => window.request_animation_frame(),
            _ => {}
        }
        match &mut state.entrance {
            Entrance::Pending => (0.0, RISE, None),
            Entrance::Fade(reveal) => {
                let progress = reveal.tick(true, window, cx);
                let done = reveal.is_resting();
                if done {
                    state.entrance = Entrance::Done;
                }
                let rise = if cx.reduce_motion() {
                    0.0
                } else {
                    RISE * (1.0 - progress)
                };
                (progress.clamp(0.0, 1.0), rise, None)
            }
            Entrance::Morph { from, progress } => {
                let value = progress.tick(1.0, window, cx);
                let morph = (*from, value);
                if progress.is_resting() {
                    state.entrance = Entrance::Done;
                    (1.0, 0.0, None)
                } else {
                    (1.0, 0.0, Some(morph))
                }
            }
            Entrance::Done => (1.0, 0.0, None),
        }
    });

    let zx = resolve_size(size, cx);
    let actions_focus = window
        .use_keyed_state("zx-chat-actions", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let has_meta = !actions.is_empty() || (user && time.is_some());
    let shown = state.read(cx).hovered
        || window.last_input_was_touch()
        || actions_focus.contains_focused(window, cx);
    let meta_opacity = has_meta.then(|| {
        ease(
            "zx-chat-meta",
            if shown { 1.0_f32 } else { 0.0 },
            Tier::Moderate,
            window,
            cx,
        )
    });

    let colors = cx.zx().colors();
    let foreground = color(colors.foreground);
    let muted = color(colors.muted_foreground);
    let bubble_fill = color(colors.tint).opacity(0.55);
    let radius = cx.zx().radii().item;
    let (pad_x, pad_y) = match zx {
        ZxSize::Default => (14.0, 8.0),
        ZxSize::Compact => (12.0, 6.0),
    };
    let selector = id.to_string();
    let named = move |part: &str| format!("zx-chat-{selector}-{part}");

    let attachments = (!files.is_empty()).then(|| {
        let thumb_radius = px(cx.zx().radii().item);
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .when(user, |row| row.justify_end())
            .children(files.into_iter().enumerate().map(|(index, file)| {
                FileThumbnail::new(("zx-chat-file", index), file)
                    .size(thumbnail_size)
                    .radius(thumb_radius)
            }))
    });

    let body = (text.is_some() || !children.is_empty()).then(|| {
        let name = named("body");
        let bubble = div()
            .debug_selector(move || name)
            .max_w_full()
            .py(px(pad_y))
            .zx_text(TextRole::Subtitle, zx)
            .zx_weight(Weight::Normal)
            .text_color(foreground)
            .when(user, |body| {
                body.px(px(pad_x)).rounded(px(radius)).bg(bubble_fill)
            })
            .children(text.clone())
            .children(children);
        if user {
            morph_bubble(state.clone(), morph, bubble)
        } else {
            bubble.into_any_element()
        }
    });

    let meta = meta_opacity.map(|opacity| {
        let name = named("meta");
        div()
            .debug_selector(move || name)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(4.))
            .zx_text(TextRole::Caption, zx)
            .text_color(muted)
            .opacity(opacity)
            .children(time.filter(|_| user))
            .children((!actions.is_empty()).then(|| {
                div()
                    .track_focus(&actions_focus)
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .children(actions)
            }))
    });

    let hover_state = state.clone();
    let name = named("root");
    let label = text.unwrap_or_default();
    let column = div()
        .id("zx-chat-column")
        .debug_selector(move || name)
        .flex()
        .flex_col()
        .gap(px(6.))
        .min_w_0()
        .max_w(relative(0.8))
        .when(user, |column| column.items_end())
        .when(!user, |column| column.items_start())
        .opacity(opacity)
        .on_hover(move |over, _, cx| {
            hover_state.update(cx, |state, cx| {
                state.hovered = *over;
                cx.notify();
            })
        })
        .children(attachments)
        .children(body)
        .children(meta);

    div()
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(label)
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .when(user, |row| row.items_end())
        .when(!user, |row| row.items_start())
        .child(translate(column, point(px(0.), px(rise))))
}

/// 用户气泡:记下落定位置;变形时从 `morph` 的矩形插值过来。
fn morph_bubble(
    state: Entity<MessageState>,
    morph: Option<(Bounds<Pixels>, f32)>,
    bubble: gpui_kit::Div,
) -> AnyElement {
    MorphBubble {
        state,
        target: morph,
        child: Some(bubble),
        built: None,
    }
    .into_any_element()
}

struct MorphBubble {
    state: Entity<MessageState>,
    target: Option<(Bounds<Pixels>, f32)>,
    child: Option<gpui_kit::Div>,
    built: Option<AnyElement>,
}

impl Element for MorphBubble {
    type RequestLayoutState = Point<Pixels>;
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
    ) -> (LayoutId, Point<Pixels>) {
        let mut bubble = self.child.take().expect("只布局一次");
        let mut offset = Point::default();
        if let Some((from, progress)) = self.target
            && let Some(to) = self.state.read(cx).bubble
        {
            let width = from.size.width.lerp(&to.size.width, progress);
            let height = from.size.height.lerp(&to.size.height, progress);
            let origin = from.origin.lerp(&to.origin, progress);
            // 气泡靠行尾:布局位置是落定位置的右缘减当前宽度。
            offset = origin - point(to.right() - width, to.top());
            bubble = bubble.w(width).h(height).overflow_hidden();
        }
        let mut built = bubble.into_any_element();
        let layout = built.request_layout(window, cx);
        self.built = Some(built);
        (layout, offset)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        offset: &mut Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.target.is_none() {
            // 没变形时的位置就是终点;滚动后跟着更新。
            self.state.update(cx, |state, _| state.bubble = Some(bounds));
        }
        if let Some(child) = &mut self.built {
            window.with_element_offset(*offset, |window| child.prepaint(window, cx));
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Point<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.built {
            child.paint(window, cx);
        }
    }
}
