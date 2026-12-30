//! `QueuedStack`:叠放的排队卡片,队首在前(贴着输入框)。手感记录见
//! `components/input-message/craft.md` 的 Q9–Q18。
//!
//! ```ignore
//! div().relative().child(QueuedStack::new("queued", queue.clone()).bottom(px(8.)))
//! ```
//!
//! 自身绝对定位在父元素底部上方 `bottom` 处。gpui 不能缩放 div,叠在后面的卡用收窄、变矮表达。

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Role, SharedString, Window, div, px,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_message::offer_morph;
use crate::file_thumbnail::{Attachment, FileThumbnail};
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{
    Reveal, Side, SpringValue, TextExt as _, TextRole, Tier, Weight, spring_px, timed,
};
use crate::selection::{child_id, measure, pointer_area, PointerPhase};
use crate::theme::{ActiveZx as _, ZxSize, box_shadows, color, focus_ring, resolve_size};
use crate::tokens::{Curve, Timing};
use crate::tooltip::{Tooltip, TooltipGroup};

/// 一条排队的消息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedMessage {
    pub id: SharedString,
    pub text: SharedString,
    pub files: Vec<Attachment>,
}

impl QueuedMessage {
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            files: Vec::new(),
        }
    }

    pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
        self.files = files.into_iter().collect();
        self
    }

    /// 队列行、卡片与无障碍名称里用的文字。
    pub(crate) fn label(&self) -> SharedString {
        if !self.text.is_empty() {
            self.text.clone()
        } else if self.files.len() == 1 {
            "1 attachment".into()
        } else {
            format!("{} attachments", self.files.len()).into()
        }
    }
}

/// 列表里在场或正在退场的一项。
pub(crate) struct Kept<T> {
    pub key: SharedString,
    pub item: T,
    pub leaving: bool,
}

/// 把 `kept` 对齐到 `current`:消失的项留在原下标附近并标记退场,退场播完由调用处删掉。
pub(crate) fn keep_exiting<T>(
    kept: &mut Vec<Kept<T>>,
    current: impl IntoIterator<Item = (SharedString, T)>,
) {
    let mut next: Vec<Kept<T>> = current
        .into_iter()
        .map(|(key, item)| Kept {
            key,
            item,
            leaving: false,
        })
        .collect();
    let present: HashSet<SharedString> = next.iter().map(|entry| entry.key.clone()).collect();
    for (index, entry) in std::mem::take(kept).into_iter().enumerate() {
        if !present.contains(&entry.key) {
            let at = index.min(next.len());
            next.insert(
                at,
                Kept {
                    leaving: true,
                    ..entry
                },
            );
        }
    }
    *kept = next;
}

/// 收起时露出的边、展开时的间距。
const PEEK: f32 = 12.0;
const GAP: f32 = 8.0;
const DRAG_SLOP: f32 = 4.0;
/// 卡片左右各留的槽宽。
const SLOT: f32 = 40.0;
/// 每深一层左右各收窄的距离(缩放 5% 的近似)。
const NARROW: f32 = 10.0;

fn card_height(size: ZxSize) -> f32 {
    match size {
        ZxSize::Default => 44.,
        ZxSize::Compact => 38.,
    }
}

/// 收起时整叠的高度,给对话区预留下内边距用。
pub fn queued_stack_height(count: usize, size: ZxSize) -> Pixels {
    px(if count == 0 {
        0.0
    } else {
        card_height(size) + (count - 1).min(2) as f32 * PEEK
    })
}

type QueueHandler = Rc<dyn Fn(&[QueuedMessage], &mut Window, &mut App)>;
type ItemHandler = Rc<dyn Fn(&QueuedMessage, &mut Window, &mut App)>;

/// 排队卡片。受控:队列由使用者持有。
#[derive(IntoElement)]
pub struct QueuedStack {
    id: ElementId,
    queue: Vec<QueuedMessage>,
    bottom: Pixels,
    morph: bool,
    size: Option<ZxSize>,
    on_queue_change: Option<QueueHandler>,
    on_edit: Option<ItemHandler>,
    on_remove: Option<ItemHandler>,
}

impl QueuedStack {
    pub fn new(id: impl Into<ElementId>, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
        Self {
            id: id.into(),
            queue: queue.into_iter().collect(),
            bottom: px(0.),
            morph: false,
            size: None,
            on_queue_change: None,
            on_edit: None,
            on_remove: None,
        }
    }

    /// 离父元素底边的距离。
    pub fn bottom(mut self, bottom: Pixels) -> Self {
        self.bottom = bottom;
        self
    }

    /// 队首出队时变成对话区里同文的用户气泡。
    pub fn morph_to_message(mut self, morph: bool) -> Self {
        self.morph = morph;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 拖动或 Alt+方向键重排。
    pub fn on_queue_change(
        mut self,
        handler: impl Fn(&[QueuedMessage], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_queue_change = Some(Rc::new(handler));
        self
    }

    pub fn on_edit(
        mut self,
        handler: impl Fn(&QueuedMessage, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    pub fn on_remove(
        mut self,
        handler: impl Fn(&QueuedMessage, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

struct Card {
    /// 底边相对叠底的偏移(向上为负)。
    y: SpringValue,
    depth: SpringValue,
    reveal: Reveal,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    focus: FocusHandle,
}

struct Drag {
    id: SharedString,
    start: f32,
    /// 越过起拖距离后的偏移。
    y: Option<f32>,
}

#[derive(Default)]
struct State {
    kept: Vec<Kept<QueuedMessage>>,
    cards: HashMap<SharedString, Card>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    hovering: bool,
    hovered: Option<SharedString>,
    pressing: bool,
    pinned: bool,
    drag: Option<Drag>,
    /// 使用者自己编辑或移除的,不做变气泡。
    taken: HashSet<SharedString>,
    head: Option<QueuedMessage>,
    count: usize,
    started: bool,
    /// 回弹的第一帧:先整叠上移,下一帧弹回。
    kick: bool,
}

struct Ctx {
    state: Entity<State>,
    queue: Vec<QueuedMessage>,
    on_queue_change: Option<QueueHandler>,
    on_edit: Option<ItemHandler>,
    on_remove: Option<ItemHandler>,
}

impl Ctx {
    fn find(&self, id: &str) -> Option<(usize, &QueuedMessage)> {
        self.queue
            .iter()
            .enumerate()
            .find(|(_, item)| item.id == id)
    }

    fn edit(&self, id: &str, window: &mut Window, cx: &mut App) {
        let (Some((_, item)), Some(handler)) = (self.find(id), &self.on_edit) else {
            return;
        };
        self.state.update(cx, |state, cx| {
            state.taken.insert(item.id.clone());
            state.pinned = false;
            state.hovering = false;
            cx.notify();
        });
        handler(item, window, cx);
    }

    fn remove(&self, id: &str, window: &mut Window, cx: &mut App) {
        let Some((index, item)) = self.find(id) else {
            return;
        };
        let neighbour = self
            .queue
            .get(index + 1)
            .or_else(|| index.checked_sub(1).and_then(|at| self.queue.get(at)));
        let target = neighbour.and_then(|neighbour| {
            let state = self.state.read(cx);
            let own = state.cards.get(&item.id)?;
            own.focus
                .contains_focused(window, cx)
                .then(|| state.cards.get(&neighbour.id).map(|card| card.focus.clone()))
                .flatten()
        });
        if let Some(target) = target {
            window.focus(&target, cx);
        }
        self.state.update(cx, |state, cx| {
            state.taken.insert(item.id.clone());
            cx.notify();
        });
        if let Some(handler) = &self.on_remove {
            handler(item, window, cx);
        }
    }

    fn move_to(&self, id: &str, to: usize, window: &mut Window, cx: &mut App) {
        let (Some((index, _)), Some(handler)) = (self.find(id), &self.on_queue_change) else {
            return;
        };
        if to >= self.queue.len() || to == index {
            return;
        }
        let mut next = self.queue.clone();
        let item = next.remove(index);
        next.insert(to, item);
        handler(&next, window, cx);
    }
}

impl RenderOnce for QueuedStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| stack(self, window, cx))
    }
}

fn stack(props: QueuedStack, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let QueuedStack {
        id,
        queue,
        bottom,
        morph,
        size,
        on_queue_change,
        on_edit,
        on_remove,
    } = props;
    let zx = resolve_size(size, cx);
    let height = card_height(zx);
    let pitch = height + GAP;
    let state = window.use_keyed_state("zx-queued-stack", cx, |_, _| State::default());
    let root_focus = window
        .use_keyed_state("zx-queued-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let total = queue.len();
    let focus_within =
        window.last_input_was_keyboard() && root_focus.contains_focused(window, cx);

    // 对齐退场列表、判定变气泡与回弹。
    let (expanded, leaving_heads) = state.update(cx, |state, cx| {
        if total == 0 {
            state.pinned = false;
            state.hovering = false;
        }
        let dragging = state.drag.as_ref().is_some_and(|drag| drag.y.is_some());
        let expanded = total > 0
            && (state.hovering || state.pressing || focus_within || state.pinned || dragging);
        if state.started && !expanded && state.count > 0 && total > state.count {
            state.kick = true;
        }
        keep_exiting(
            &mut state.kept,
            queue.iter().map(|item| (item.id.clone(), item.clone())),
        );
        let head = state.head.take().filter(|head| {
            morph
                && head.files.is_empty()
                && !state.pressing
                && !dragging
                && !state.taken.contains(&head.id)
                && !queue.iter().any(|item| item.id == head.id)
        });
        let offer = head.and_then(|head| {
            let bounds = state.cards.get(&head.id)?.bounds.get();
            // 矩形交给随后挂载的同文用户气泡,卡片本身立刻让位。
            state.kept.retain(|entry| entry.key != head.id);
            Some((head.text, bounds))
        });
        state.head = queue.first().cloned();
        for entry in state.kept.iter().filter(|entry| !entry.leaving) {
            state.taken.remove(&entry.key);
            state
                .cards
                .entry(entry.key.clone())
                .or_insert_with(|| Card {
                    y: SpringValue::pixels(0.0, Tier::Moderate, cx),
                    depth: SpringValue::new(-1.0, Tier::Moderate, cx),
                    reveal: Reveal::new(!state.started, Tier::Moderate, cx),
                    bounds: Rc::default(),
                    focus: cx.focus_handle().tab_stop(true),
                });
        }
        (expanded, offer)
    });
    if let Some((text, bounds)) = leaving_heads {
        offer_morph(text, bounds, cx);
    }

    // 推进每张卡的位置。
    let reduce = cx.reduce_motion();
    let frames = state.update(cx, |state, cx| {
        let mut frames = Vec::with_capacity(state.kept.len());
        let mut index = 0;
        let mut gone = Vec::new();
        for entry in &state.kept {
            let Some(card) = state.cards.get_mut(&entry.key) else {
                continue;
            };
            let position = index;
            if !entry.leaving {
                index += 1;
            }
            let (target_y, target_depth) = if expanded {
                (-(position as f32) * pitch, 0.0)
            } else {
                let depth = position.min(2) as f32;
                (-depth * PEEK, depth)
            };
            let dragged = state
                .drag
                .as_ref()
                .filter(|drag| drag.id == entry.key)
                .and_then(|drag| drag.y);
            // 深度 -1 表示这张卡还没摆过位置。
            if card.depth.value() < 0.0 {
                let slide = state.started && state.count > 0 && !reduce;
                card.y.snap(target_y + if slide { 14.0 } else { 0.0 });
                card.depth.snap(target_depth);
            }
            let (y, depth) = if let Some(dragged) = dragged {
                card.y.snap(dragged);
                card.depth.snap(0.0);
                (dragged, 0.0)
            } else if entry.leaving {
                (card.y.value(), card.depth.value())
            } else if reduce || !state.started {
                card.y.snap(target_y);
                card.depth.snap(target_depth);
                (target_y, target_depth)
            } else {
                (
                    card.y.tick(target_y, window, cx),
                    card.depth.tick(target_depth, window, cx),
                )
            };
            let shown = card.reveal.tick(!entry.leaving, window, cx).clamp(0.0, 1.0);
            if entry.leaving && card.reveal.is_hidden() {
                gone.push(entry.key.clone());
                continue;
            }
            let visible = expanded || position <= 2;
            frames.push(Frame {
                item: entry.item.clone(),
                index: position,
                leaving: entry.leaving,
                y,
                depth: depth.max(0.0),
                opacity: if visible { shown } else { 0.0 },
                dragged: dragged.is_some(),
                bounds: card.bounds.clone(),
                focus: card.focus.clone(),
            });
        }
        for key in gone {
            state.kept.retain(|entry| entry.key != key);
            state.cards.remove(&key);
        }
        state.count = total;
        state.started = true;
        frames
    });

    let open_height = if total == 0 {
        0.0
    } else if expanded {
        total as f32 * height + (total - 1) as f32 * GAP
    } else {
        height + (total - 1).min(2) as f32 * PEEK
    };
    let shown_height = spring_px("zx-queued-height", px(open_height), Tier::Moderate, window, cx);

    // 回弹:第一帧瞬间上移 7,之后按专用弹簧回到 0。
    let kick = state.update(cx, |state, _| std::mem::take(&mut state.kick));
    let snap = Timing {
        duration: Duration::ZERO,
        curve: Curve::Bezier([0.0, 0.0, 1.0, 1.0]),
    };
    let recoil = timed(
        "zx-queued-recoil",
        if kick { -7.0 } else { 0.0 },
        if kick { snap } else { Timing::RECOIL },
        window,
        cx,
    );
    if kick {
        window.request_animation_frame();
    }
    let recoil = if reduce { 0.0 } else { recoil };

    let ctx = Rc::new(Ctx {
        state: state.clone(),
        queue,
        on_queue_change,
        on_edit,
        on_remove,
    });
    let touch = window.last_input_was_touch();
    let muted = color(cx.zx().colors().muted_foreground);
    let (pinned, bounds, hovered) = {
        let state = state.read(cx);
        (state.pinned, state.bounds.clone(), state.hovered.clone())
    };

    let slot = (total > 0).then(|| {
        let label: SharedString = if total == 1 {
            "1 queued message".into()
        } else {
            format!("{total} queued messages").into()
        };
        let counter = timed(
            "zx-queued-counter",
            if total > 3 { 1.0 } else { 0.0 },
            Timing::PRESS_RELEASE,
            window,
            cx,
        );
        let collapse = pinned.then(|| {
            let ctx = ctx.clone();
            Tooltip::new("zx-queued-collapse-tip")
                .content("Collapse")
                .side(Side::Left)
                .child(
                    Button::new("zx-queued-collapse")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .size_9()
                        .label("Collapse queued messages")
                        .child(glyph(Glyph::ChevronDown))
                        .on_click(move |_, _, cx| {
                            ctx.state.update(cx, |state, cx| {
                                state.pinned = false;
                                state.hovering = false;
                                cx.notify();
                            })
                        }),
                )
        });
        div()
            .absolute()
            .left_0()
            .bottom_0()
            .w(px(SLOT))
            .flex()
            .flex_col()
            .items_end()
            .pr(px(4.))
            .text_color(muted)
            .children(collapse)
            .child(
                div()
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(4.))
                    .when(counter > 0.0, |row| {
                        row.child(
                            div()
                                .debug_selector(|| "zx-queued-total".into())
                                .opacity(counter)
                                .zx_text(TextRole::Micro, ZxSize::Compact)
                                .zx_weight(Weight::Semibold)
                                .child(total.to_string()),
                        )
                    })
                    .child(
                        Tooltip::new("zx-queued-indicator")
                            .content(label)
                            .side(Side::Left)
                            .child(
                                div().id("zx-queued-indicator-icon").child(
                                    glyph(Glyph::Custom(&[
                                        "M15 10l5 5-5 5",
                                        "M4 4v7a4 4 0 0 0 4 4h12",
                                    ]))
                                    .stroke_width(2.)
                                    .size(px(16.)),
                                ),
                            ),
                    ),
            )
    });

    let count = frames.iter().filter(|frame| !frame.leaving).count();
    // 后画的在上:队首最后画,拖着的卡再往上。
    let mut ordered: Vec<Frame> = frames.into_iter().rev().collect();
    ordered.sort_by_key(|frame| frame.dragged);
    let cards: Vec<AnyElement> = ordered
        .into_iter()
        .map(|frame| {
            let hovered = hovered.as_ref() == Some(&frame.item.id);
            card(frame, count, zx, recoil, hovered || touch, &ctx, window, cx)
        })
        .collect();

    let hover_state = state.clone();
    let root = div()
        .id(id)
        .test_support()
        .debug_selector(|| "zx-queued-stack".into())
        .track_focus(&root_focus.tab_stop(false))
        .absolute()
        .left_0()
        .right_0()
        .bottom(bottom)
        .h(shown_height)
        .child(measure(bounds))
        .on_hover(move |over, window, cx| {
            // 触屏点按会合成进入事件,不算悬停。
            let over = *over && !window.last_input_was_touch();
            hover_state.update(cx, |state, cx| {
                if state.hovering != over {
                    state.hovering = over;
                    cx.notify();
                }
            })
        })
        .children(cards)
        .children(slot);
    TooltipGroup::new("zx-queued-tips")
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .child(root)
}

struct Frame {
    item: QueuedMessage,
    index: usize,
    leaving: bool,
    y: f32,
    depth: f32,
    opacity: f32,
    dragged: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    focus: FocusHandle,
}

#[allow(clippy::too_many_arguments)]
fn card(
    frame: Frame,
    count: usize,
    zx: ZxSize,
    recoil: f32,
    with_actions: bool,
    ctx: &Rc<Ctx>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let height = card_height(zx);
    let pitch = height + GAP;
    let compact = zx == ZxSize::Compact;
    let theme = cx.zx();
    let colors = theme.colors();
    let fill = color(colors.background).blend(color(colors.tint).opacity(0.32));
    let (muted, foreground, plate) = (
        color(colors.muted_foreground),
        color(colors.foreground),
        color(colors.background).opacity(0.4),
    );
    let shadow = box_shadows(colors.shadow(3));
    let radius = theme.radii().item;
    let Frame {
        item,
        index,
        leaving,
        y,
        depth,
        opacity,
        dragged: _,
        bounds,
        focus,
    } = frame;
    let id = item.id.clone();
    let text = item.label();
    let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
    let focused_within = focus.contains_focused(window, cx) && window.last_input_was_keyboard();
    let touch = window.last_input_was_touch();

    let thumbs = (!item.files.is_empty()).then(|| {
        let side = if compact { 24. } else { 28. };
        let corner = (radius - if compact { 7. } else { 8. }).max(0.0);
        let more = item.files.len().saturating_sub(3);
        div()
            .flex()
            .flex_none()
            .gap(px(4.))
            .children(item.files.iter().take(3).enumerate().map(|(i, file)| {
                FileThumbnail::new(("zx-queued-thumb", i), file.clone())
                    .size(px(side))
                    .radius(px(corner))
            }))
            .when(more > 0, |row| {
                row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(side))
                        .rounded(px(corner))
                        .bg(plate)
                        .zx_text(TextRole::Micro, zx)
                        .text_color(foreground)
                        .child(format!("+{more}")),
                )
            })
    });

    let actions = ((with_actions || focused_within) && !leaving).then(|| {
        let side = px(if touch { 36. } else { 28. });
        let (edit, remove) = (ctx.clone(), ctx.clone());
        let (edit_id, remove_id) = (id.clone(), id.clone());
        div()
            .flex()
            .flex_none()
            .gap(px(4.))
            // 按钮上按下不启动拖动。
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Tooltip::new("zx-queued-edit-tip").content("Edit").child(
                    Button::new("zx-queued-edit")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconCompact)
                        .w(side)
                        .h(side)
                        .label(format!("Edit queued message: {text}"))
                        .child(glyph(Glyph::Pencil))
                        .on_click(move |_, window, cx| edit.edit(&edit_id, window, cx)),
                ),
            )
            .child(
                Tooltip::new("zx-queued-remove-tip")
                    .content("Remove")
                    .child(
                        Button::new("zx-queued-remove")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconCompact)
                            .w(side)
                            .h(side)
                            .label(format!("Remove queued message: {text}"))
                            .child(glyph(Glyph::Close))
                            .on_click(move |_, window, cx| remove.remove(&remove_id, window, cx)),
                    ),
            )
    });

    let has_files = !item.files.is_empty();
    let surface_height = height * (1.0 - 0.05 * depth);
    let inset = SLOT + NARROW * depth;
    let selector = format!("zx-queued-card-{id}");
    let hover = ctx.state.clone();
    let hover_id = id.clone();
    let keys = ctx.clone();
    let key_id = id.clone();
    let double = ctx.clone();
    let double_id = id.clone();
    let body = div()
        .id(child_id(&ElementId::from("zx-queued-card"), id.clone()))
        .test_support()
        .debug_selector(move || selector)
        .role(Role::Group)
        .aria_label(format!(
            "Queued message {} of {count}: {text}",
            index + 1
        ))
        .when(!leaving, |card| card.track_focus(&focus))
        .absolute()
        .left(px(inset))
        .right(px(inset))
        .bottom(px(-y - recoil))
        .h(px(surface_height))
        .flex()
        .items_center()
        .gap(px(if compact { 6. } else { 8. }))
        .pl(px(match (has_files, compact) {
            (false, false) => 14.,
            (false, true) => 12.,
            (true, false) => 8.,
            (true, true) => 6.,
        }))
        .pr(px(if compact { 4. } else { 6. }))
        .rounded(px(radius))
        .bg(fill)
        .shadow(shadow)
        .opacity(opacity)
        .zx_text(TextRole::Subtitle, zx)
        .zx_weight(Weight::Normal)
        .text_color(muted)
        .child(measure(bounds))
        .children(thumbs)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(text.clone()),
        )
        .children(actions)
        .children(ringed.then(|| focus_ring(cx).rounded(px(radius + 2.))))
        .on_hover(move |over, window, cx| {
            let over = *over && !window.last_input_was_touch();
            hover.update(cx, |state, cx| {
                let next = if over {
                    Some(hover_id.clone())
                } else {
                    state.hovered.clone().filter(|id| *id != hover_id)
                };
                if state.hovered != next {
                    state.hovered = next;
                    cx.notify();
                }
            })
        })
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
            if event.click_count == 2 {
                double.edit(&double_id, window, cx);
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let modifiers = event.keystroke.modifiers;
            match event.keystroke.key.as_str() {
                "enter" | "f2" if !modifiers.modified() => keys.edit(&key_id, window, cx),
                "delete" | "backspace" if !modifiers.modified() => {
                    keys.remove(&key_id, window, cx)
                }
                // 队首在下:向上就是往队尾挪。
                "up" if modifiers.alt => keys.move_to(&key_id, index + 1, window, cx),
                "down" if modifiers.alt => {
                    if let Some(to) = index.checked_sub(1) {
                        keys.move_to(&key_id, to, window, cx);
                    }
                }
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
        });

    if leaving {
        return body.into_any_element();
    }
    let drag = ctx.clone();
    let drag_id = id.clone();
    pointer_area(
        child_id(&ElementId::from("zx-queued-drag"), id),
        body,
        move |pointer, window, cx| {
            let y = f32::from(pointer.position.y);
            let touch = window.last_input_was_touch();
            match pointer.phase {
                PointerPhase::Down => drag.state.update(cx, |state, cx| {
                    state.pressing = true;
                    // 拖动只在展开时。
                    let expanded = state.hovering
                        || state.pinned
                        || state.cards.values().any(|c| c.focus.is_focused(window));
                    state.drag = expanded.then(|| Drag {
                        id: drag_id.clone(),
                        start: y,
                        y: None,
                    });
                    cx.notify();
                }),
                PointerPhase::Move => {
                    let count = drag.queue.len();
                    let target = drag.state.update(cx, |state, cx| {
                        let bottom = f32::from(state.bounds.get().bottom());
                        let held = state.drag.as_mut()?;
                        if held.y.is_none() && (y - held.start).abs() <= DRAG_SLOP {
                            return None;
                        }
                        let last = count.saturating_sub(1) as f32;
                        held.y = Some((y - bottom + height / 2.0).clamp(-last * pitch, 0.0));
                        cx.notify();
                        Some(((bottom - y) / pitch).floor().clamp(0.0, last) as usize)
                    });
                    if let Some(to) = target {
                        drag.move_to(&drag_id, to, window, cx);
                    }
                }
                PointerPhase::Up | PointerPhase::Cancel => drag.state.update(cx, |state, cx| {
                    let dragged = state.drag.take().is_some_and(|held| held.y.is_some());
                    state.pressing = false;
                    if touch && !dragged && pointer.phase == PointerPhase::Up {
                        state.pinned = true;
                    }
                    cx.notify();
                }),
                PointerPhase::Hover | PointerPhase::Leave => {}
            }
        },
        window,
        cx,
    )
    .into_any_element()
}
