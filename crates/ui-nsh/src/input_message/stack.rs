//! QueuedStack:叠放的排队卡片,队首在前。手感记录见
//! `components/input-message/craft.md` 的 Q9–Q18。

use std::collections::{HashMap, HashSet};

use nsh_core::element::{ClaimRequest, TouchClaim, os, watch_measure};
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_core::{PointerType, TouchEvent, TouchPhase, TransformKind, TransformOrigin};

use super::QueuedMessage;
use super::queue::{keystrokes, queued_text};
use super::region::{Exiting, Shown};
use crate::button::{ButtonSize, ButtonVariant, button};
use crate::chat_message::offer_morph;
use crate::field::faded;
use crate::file_thumbnail::thumbnail;
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{Tier, fade, leave, recoil, travel};
use crate::theme::{Size, box_shadows, color, palette, radii, reduced_motion, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::{TooltipSide, tooltip, tooltip_group};
use crate::typography::{TextRole, typed};

/// 收起时露出的边、展开时的间距。
const PEEK: f32 = 12.0;
const GAP: f32 = 8.0;
const DRAG_SLOP: f32 = 4.0;
/// 左侧槽宽,卡片两侧也各留这么多。
const SLOT: f32 = 40.0;
/// 新卡的起点与退场终点。
const FROM_Y: f32 = 14.0;
const FROM_SCALE: f32 = 0.96;
const EXIT_SCALE: f32 = 0.9;
/// 回弹的起点。
const RECOIL_FROM: f32 = -7.0;

fn card_height(size: Size) -> f32 {
    if size == Size::Compact { 38.0 } else { 44.0 }
}

/// 收起时整叠的高度,给对话区预留下内边距用。
pub fn queued_stack_height(count: usize, size: Size) -> f32 {
    if count == 0 {
        0.0
    } else {
        card_height(size) + (count - 1).min(2) as f32 * PEEK
    }
}

/// TSX 里的 `queuedStackHeight`。
#[module]
pub struct QueuedStackMetrics;

#[module(flat)]
impl QueuedStackMetrics {
    /// Height of the collapsed stack; reserve it below the transcript.
    pub fn queued_stack_height(count: u32, size: Option<Size>) -> f64 {
        f64::from(queued_stack_height(
            count as usize,
            size.unwrap_or_default(),
        ))
    }
}

/// The props of [`QueuedStack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QueuedStackProps {
    /// Waiting messages, next one first.
    #[prop(default)]
    pub queue: Prop<Vec<QueuedMessage>>,
    /// Offset from the container bottom, usually composer height plus 8.
    #[prop(default)]
    pub bottom: Prop<f64>,
    /// A dispatched text-only card turns into its sent bubble.
    #[prop(default)]
    pub morph_to_message: Prop<bool>,
    /// Size step; overrides the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`QueuedStack`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueuedStackEvent {
    /// Fires while cards are reordered.
    #[args(queue)]
    QueueChange(Vec<QueuedMessage>),
    /// Move a card back into the composer.
    #[args(item)]
    Edit(QueuedMessage),
    /// Discard a card.
    #[args(item)]
    Remove(QueuedMessage),
}

#[derive(Debug, Clone, PartialEq)]
struct CardDrag {
    id: SharedString,
    touch: u32,
    start: f32,
    /// 超过死区后卡片的位移。
    y: Option<f32>,
}

#[derive(Clone, Copy)]
struct Stack {
    cx: Scope<QueuedStackEvent>,
    queue: Prop<Vec<QueuedMessage>>,
    morph: Prop<bool>,
    hovering: Signal<bool>,
    pressing: Signal<bool>,
    pinned: Signal<bool>,
    /// 焦点在哪张卡里(只记键盘带来的焦点)。
    focused: Signal<Option<SharedString>>,
    drag: Signal<Option<CardDrag>>,
    /// 队列同步的次数;首次挂载就在的卡不播进场。
    runs: Stored<u32>,
    /// 上一次同步时队列是空的。
    filling: Stored<bool>,
    previous: Stored<Vec<QueuedMessage>>,
    /// 使用者自己编辑或移除的,不做变气泡。
    taken: Stored<HashSet<String>>,
    /// 出队后要变成气泡的卡。
    morphing: Stored<Option<String>>,
    nodes: Stored<HashMap<SharedString, ElementRef>>,
    frames: Stored<HashMap<String, Bounds<Points>>>,
    /// 叠底的页面坐标。
    bottom_y: Stored<f32>,
    touch_input: Stored<bool>,
    /// 内层整叠的回弹位移。
    bounce: Signal<u32>,
}

impl Stack {
    fn expanded(self) -> bool {
        !self.queue.with(Vec::is_empty)
            && (self.hovering.get()
                || self.pressing.get()
                || self.pinned.get()
                || self.focused.with(Option::is_some)
                || self.drag.with(|drag| drag.as_ref().is_some_and(|drag| drag.y.is_some())))
    }

    /// 队列变了:出队的队首交出矩形,看不见的新消息让整叠回弹。
    fn sync(self, next: &[QueuedMessage]) {
        let before = self
            .previous
            .with(|previous| std::mem::replace(previous, next.to_vec()));
        let runs = self.runs.with(|runs| {
            *runs += 1;
            *runs
        });
        self.filling.with(|filling| *filling = before.is_empty());
        if next.is_empty() {
            self.pinned.set(false);
            self.hovering.set(false);
            self.focused.set(None);
        }
        if runs == 1 {
            return;
        }
        if let Some(head) = before.first()
            && self.morph.get_untracked()
            && !next.iter().any(|item| item.id == head.id)
            && head.files.is_empty()
            && !self.taken.with(|taken| taken.contains(&head.id))
            && !self.pressing.get_untracked()
            && self.drag.with_untracked(Option::is_none)
            && let Some(card) = self.frames.with(|frames| frames.get(&head.id).copied())
        {
            offer_morph(card);
            self.morphing
                .with(|morphing| *morphing = Some(head.id.clone()));
        }
        // 超过两张露边后新消息看不见
        if !before.is_empty() && next.len() > before.len() && !untracked(|| self.expanded()) {
            self.bounce.update(|count| *count = count.wrapping_add(1));
        }
    }

    fn item(self, id: &str) -> Option<QueuedMessage> {
        self.queue
            .with_untracked(|queue| queue.iter().find(|item| item.id == id).cloned())
    }

    fn collapse(self) {
        self.pinned.set(false);
        self.hovering.set(false);
        self.focused.set(None);
    }

    fn edit(self, id: &str) {
        let Some(item) = self.item(id) else { return };
        self.taken.with(|taken| taken.insert(item.id.clone()));
        self.focused.set(None);
        self.pinned.set(false);
        self.cx.emit(QueuedStackEvent::Edit(item));
    }

    fn remove(self, id: &str) {
        let queue = self.queue.get_untracked();
        let Some(at) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        let item = queue[at].clone();
        self.taken.with(|taken| taken.insert(item.id.clone()));
        if self
            .focused
            .with_untracked(|focused| focused.as_deref() == Some(id))
        {
            let neighbour = queue
                .get(at + 1)
                .or_else(|| at.checked_sub(1).and_then(|at| queue.get(at)));
            if let Some(node) = neighbour.and_then(|item| {
                self.nodes
                    .with(|nodes| nodes.get(item.id.as_str()).copied())
            }) {
                node.focus();
            }
        }
        self.cx.emit(QueuedStackEvent::Remove(item));
    }

    fn move_to(self, id: &str, to: usize) {
        let mut queue = self.queue.get_untracked();
        let Some(at) = queue.iter().position(|item| item.id == id) else {
            return;
        };
        if to >= queue.len() || to == at {
            return;
        }
        let item = queue.remove(at);
        queue.insert(to, item);
        self.cx.emit(QueuedStackEvent::QueueChange(queue));
    }

    /// 键盘移动:队首在下,向上就是往队尾挪。
    fn nudge(self, id: &str, up: bool) {
        let Some(at) = self
            .queue
            .with_untracked(|queue| queue.iter().position(|item| item.id == id))
        else {
            return;
        };
        let to = if up { at + 1 } else { at.wrapping_sub(1) };
        self.move_to(id, to);
        if let Some(node) = self.nodes.with(|nodes| nodes.get(id).copied()) {
            request_animation_frame(move |_| node.focus());
        }
    }

    fn touch(self, id: &SharedString, height: f32, event: &TouchEvent) {
        let Some(point) = event.points.iter().find(|point| point.changed) else {
            return;
        };
        match event.phase {
            TouchPhase::Start => {
                self.touch_input
                    .with(|touch| *touch = point.pointer_type == PointerType::Touch);
                // 拖动只在展开时
                if untracked(|| self.expanded()) {
                    self.drag.set(Some(CardDrag {
                        id: id.clone(),
                        touch: point.id,
                        start: point.page.y.0,
                        y: None,
                    }));
                }
                self.pressing.set(true);
            }
            TouchPhase::Move => {
                let Some(mut drag) = self.drag.get_untracked() else {
                    return;
                };
                if drag.touch != point.id
                    || (drag.y.is_none() && (point.page.y.0 - drag.start).abs() <= DRAG_SLOP)
                {
                    return;
                }
                let count = self.queue.with_untracked(Vec::len);
                let Some(last) = count.checked_sub(1) else {
                    return;
                };
                let bottom = self.bottom_y.with(|bottom| *bottom);
                let pitch = height + GAP;
                drag.y = Some(
                    (point.page.y.0 - bottom + height / 2.0).clamp(-(last as f32) * pitch, 0.0),
                );
                self.drag.set(Some(drag));
                let slot = ((bottom - point.page.y.0) / pitch).floor().max(0.0) as usize;
                self.move_to(id, slot.min(last));
            }
            TouchPhase::End | TouchPhase::Cancel => {
                self.pressing.set(false);
                self.drag.set(None);
            }
        }
    }
}

/// Waiting messages as a stack of cards above the composer, next one in front.
#[component]
pub fn QueuedStack(props: QueuedStackProps, cx: Scope<QueuedStackEvent>) -> impl IntoElement {
    let QueuedStackProps {
        queue,
        bottom,
        morph_to_message,
        size,
    } = props;
    let size = scope_size(move || size.get());
    let stack = Stack {
        cx,
        queue,
        morph: morph_to_message,
        hovering: signal(false),
        pressing: signal(false),
        pinned: signal(false),
        focused: signal(None),
        drag: signal(None),
        runs: stored(0),
        filling: stored(true),
        previous: stored(Vec::new()),
        taken: stored(HashSet::new()),
        morphing: stored(None),
        nodes: stored(HashMap::new()),
        frames: stored(HashMap::new()),
        bottom_y: stored(0.0),
        touch_input: stored(false),
        bounce: signal(0),
    };
    let entries = Exiting::new(move || {
        let next = queue.get();
        untracked(|| stack.sync(&next));
        next.into_iter()
            .map(|item| (SharedString::from(item.id.clone()), item))
            .collect()
    });
    let expanded = computed(move || stack.expanded());
    let count = computed(move || queue.with(Vec::len));
    let compact = move || size() == Size::Compact;
    let height = move || card_height(size());

    let root = element_ref();
    watch_measure(
        move || root.node(),
        move |measured, _| {
            let bottom = measured.page.y.0 + measured.frame.size.height.0;
            stack.bottom_y.with(|bottom_y| *bottom_y = bottom);
        },
    );

    let bounce = animated_value(0.0);
    effect(move || {
        if stack.bounce.get() > 0 && !reduced_motion() {
            bounce.set(RECOIL_FROM);
            recoil(&bounce, 0.0);
        }
    });

    let cards = view()
        .absolute()
        .inset(px(0.0))
        .bind_translate_y(&bounce)
        .pointer_events(PointerEvents::BoxNone)
        .child(each(
            move || {
                entries.entries.with(|entries| {
                    entries
                        .iter()
                        .map(|entry| entry.key.clone())
                        .collect::<Vec<_>>()
                })
            },
            |key| key.clone(),
            move |key, _| card(stack, entries, key.get_untracked(), expanded, size),
        ));

    view()
        .element_ref(&root)
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(move || -> Length { px(bottom.get() as f32).into() })
        .z_index(10)
        .h(move || -> Length {
            let count = count.get();
            px(if expanded.get() {
                count as f32 * height() + (count.saturating_sub(1)) as f32 * GAP
            } else {
                queued_stack_height(count, size())
            })
            .into()
        })
        .pointer_events(move || {
            if expanded.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::BoxNone
            }
        })
        .on_mouse_enter(move |event: &MouseEvent| {
            // 触屏点按会合成进入事件,不算悬停
            if event.pointer_type != PointerType::Touch {
                stack.hovering.set(true);
            }
        })
        .on_mouse_leave(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                stack.hovering.set(false);
            }
        })
        .child(
            // 组里只放一个铺满叠的盒子:卡片和左侧槽都以叠的底边定位
            tooltip_group().child(
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::BoxNone)
                    .child(cards)
                    .child(slot(stack, count, size, compact)),
            ),
        )
}

/// 左侧槽:总数、指示图标,触屏固定展开时换成收起按钮。
fn slot(
    stack: Stack,
    count: Memo<usize>,
    size: impl Fn() -> Size + Copy + 'static,
    compact: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let total = animated_value(0.0);
    let total_scale = animated_value(0.6);
    effect(move || {
        let shown = count.get() > 3;
        fade(&total, if shown { 1.0 } else { 0.0 }, Tier::Fast);
        travel(&total_scale, if shown { 1.0 } else { 0.6 }, Tier::Fast);
    });
    let pinned = stack.pinned;
    let name = move || {
        let count = count.get();
        SharedString::from(if count == 1 {
            "1 queued message".to_owned()
        } else {
            format!("{count} queued messages")
        })
    };
    when(
        move || count.get() > 0,
        move || {
            view()
                .absolute()
                .left(px(0.0))
                .bottom(px(0.0))
                .w(px(SLOT))
                .h(move || -> Length { px(card_height(size())).into() })
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(4.0))
                .pr(px(4.0))
                .pointer_events(PointerEvents::Auto)
                .text_color(color(|p| p.muted_foreground))
                .child(when(
                    move || !pinned.get(),
                    move || {
                        view()
                            .bind_opacity(&total)
                            .bind_transform(TransformKind::Scale, &total_scale)
                            .child(
                                typed(view(), TextRole::Micro, Weight::SEMIBOLD)
                                    .text_size(px(10.0))
                                    .child(text(move || count.get().to_string()).tabular_nums()),
                            )
                    },
                ))
                .child(when(
                    move || !pinned.get(),
                    move || {
                        tooltip().content(name).side(TooltipSide::Left).child(
                            view()
                                .role(AccessibilityRole::Image)
                                .label(name)
                                .child(glyph_with(
                                    Glyph::CornerDownRight,
                                    Some(16.0),
                                    Some(2.0),
                                )),
                        )
                    },
                ))
                .child(when(pinned, move || {
                    tooltip().content("Collapse").side(TooltipSide::Left).child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(Some(ButtonSize::Icon))
                            .label("Collapse queued messages")
                            .on_click(move || stack.collapse())
                            .child(dynamic(move || {
                                glyph_with(
                                    Glyph::ChevronDown,
                                    Some(if compact() { 14.0 } else { 16.0 }),
                                    None,
                                )
                            })),
                    )
                }))
        },
    )
}

fn card(
    stack: Stack,
    entries: Exiting<QueuedMessage>,
    key: SharedString,
    expanded: Memo<bool>,
    size: impl Fn() -> Size + Copy + 'static,
) -> impl IntoElement {
    let entry = {
        let key = key.clone();
        computed(move || entries.get(&key))
    };
    let leaving = computed(move || entry.get().is_none_or(|entry: Shown<_>| entry.leaving));
    let item = computed(move || entry.get().map(|entry| entry.item).unwrap_or_default());
    let position = {
        let key = key.clone();
        computed(move || {
            stack
                .queue
                .with(|queue| queue.iter().position(|item| *item.id == *key))
        })
    };
    let dragged = {
        let key = key.clone();
        computed(move || {
            stack.drag.with(|drag| {
                drag.as_ref()
                    .filter(|drag| drag.id == key)
                    .and_then(|drag| drag.y)
            })
        })
    };
    let compact = move || size() == Size::Compact;
    let height = move || card_height(size());

    let index = position.get_untracked().unwrap_or(0);
    let initial = stack.runs.with(|runs| *runs) <= 1;
    let filling = stack.filling.with(|filling| *filling);
    let target = move |index: usize| -> (f32, f32, f32) {
        if expanded.get() {
            (-(index as f32) * (height() + GAP), 1.0, 1.0)
        } else {
            let depth = index.min(2) as f32;
            (
                -depth * PEEK,
                1.0 - depth * 0.05,
                if index > 2 { 0.0 } else { 1.0 },
            )
        }
    };
    let (y0, scale0, opacity0) = untracked(|| target(index));
    let enters = !initial && !reduced_motion();
    let y = animated_value(if enters && !filling { y0 + FROM_Y } else { y0 });
    let scale = animated_value(if enters && !filling {
        FROM_SCALE
    } else {
        scale0
    });
    let opacity = animated_value(if initial { opacity0 } else { 0.0 });
    effect({
        let key = key.clone();
        move || {
            if leaving.get() {
                untracked(|| {
                    let morph = stack
                        .morphing
                        .with(|morphing| morphing.as_deref() == Some(&*key));
                    let end = if morph {
                        // 矩形已经交给气泡,卡片立刻让位
                        opacity.set(0.0);
                        leave(&opacity, 0.0, Tier::Fast)
                    } else {
                        travel(&scale, EXIT_SCALE, Tier::Moderate);
                        fade(&opacity, 0.0, Tier::Moderate)
                    };
                    let key = key.clone();
                    spawn(async move {
                        if end.await {
                            stack.taken.with(|taken| taken.remove(&*key));
                            stack.frames.with(|frames| frames.remove(&*key));
                            stack.nodes.with(|nodes| nodes.remove(&key));
                            entries.exited(&key);
                        }
                    });
                });
                return;
            }
            let index = position.get().unwrap_or(0);
            if let Some(drag) = dragged.get() {
                y.set(drag);
                scale.set(1.03);
                opacity.set(1.0);
                return;
            }
            let (to_y, to_scale, to_opacity) = target(index);
            travel(&y, to_y, Tier::Moderate);
            travel(&scale, to_scale, Tier::Moderate);
            fade(&opacity, to_opacity, Tier::Moderate);
        }
    });

    let node = element_ref();
    stack
        .nodes
        .with(|nodes| nodes.insert(key.clone(), node));
    watch_measure(move || node.node(), {
        let key = key.clone();
        move |measured, _| {
            let bounds = Bounds {
                origin: measured.page,
                size: measured.frame.size,
            };
            stack
                .frames
                .with(|frames| frames.insert(key.to_string(), bounds));
        }
    });

    let touch = matches!(os(), Os::Ios | Os::Android);
    let hovered = signal(false);
    let within = signal(false);
    let edit_node = element_ref();
    let remove_node = element_ref();
    // 焦点在卡内的按钮上:卡片的按键让给按钮
    let on_edit = signal(false);
    let on_remove = signal(false);
    for (button, flag) in [(edit_node, on_edit), (remove_node, on_remove)] {
        button.on_focus_in(move || flag.set(true));
        button.on_focus_out(move || flag.set(false));
    }
    let inner = computed(move || on_edit.get() || on_remove.get());
    let actions_shown = computed(move || touch || hovered.get() || within.get());
    node.on_focus_in({
        let key = key.clone();
        move || {
            within.set(true);
            // 指针带来的焦点不算
            if !stack.pressing.get_untracked() {
                stack.focused.set(Some(key.clone()));
            }
        }
    });
    node.on_focus_out({
        let key = key.clone();
        move || {
            within.set(false);
            if stack
                .focused
                .with_untracked(|focused| focused.as_ref() == Some(&key))
            {
                stack.focused.set(None);
            }
        }
    });

    let label = move || {
        SharedString::from(format!(
            "Queued message {} of {}: {}",
            position.get().map_or(0, |at| at + 1),
            stack.queue.with(Vec::len),
            item.with(queued_text)
        ))
    };
    let keys = {
        let key = key.clone();
        move |event: &KeyEvent| {
            if inner.get_untracked() {
                return;
            }
            let name: &str = &event.key;
            match name {
                "Enter" | "F2" => stack.edit(&key),
                "Delete" | "Backspace" => stack.remove(&key),
                "ArrowUp" | "ArrowDown" if event.modifiers.alt => {
                    stack.nudge(&key, name == "ArrowUp");
                }
                _ => {}
            }
        }
    };
    let pressed = {
        let key = key.clone();
        move |event: &PressEvent| {
            if event.clicks == 2 {
                stack.edit(&key);
            } else if stack.touch_input.with(|touch| *touch) {
                stack.pinned.set(true);
            }
        }
    };
    let touched = {
        let key = key.clone();
        move |event: &TouchEvent| {
            if !inner.get_untracked() {
                stack.touch(&key, untracked(height), event);
            }
        }
    };

    let has_files = move || item.with(|item| !item.files.is_empty());
    let thumb = move || if compact() { 24.0 } else { 28.0 };
    let corner =
        move || (radii().item - if compact() { 7.0 } else { 8.0 }).max(0.0);
    let files = move || {
        let more = move || item.with(|item| item.files.len().saturating_sub(3));
        view()
            .flex_row()
            .flex_shrink_0()
            .gap(px(4.0))
            .child(each(
                move || {
                    item.with(|item| (0..item.files.len().min(3)).collect::<Vec<_>>())
                },
                |at| *at,
                move |at, _| {
                    thumbnail(
                        move || {
                            let at = at.get();
                            item.with(|item| item.files.get(at).cloned().unwrap_or_default())
                        },
                        thumb,
                        move || Some(corner()),
                    )
                },
            ))
            .child(when(
                move || more() > 0,
                move || {
                    typed(view(), TextRole::Micro, Weight::NORMAL)
                        .items_center()
                        .justify_center()
                        .w(move || -> Length { px(thumb()).into() })
                        .h(move || -> Length { px(thumb()).into() })
                        .rounded(move || -> Length { px(corner()).into() })
                        .bg(move || -> AdaptiveColor {
                            rgba(faded(palette().background, 0.4)).into()
                        })
                        .text_color(color(|p| p.foreground))
                        .child(text(move || format!("+{}", more())).tabular_nums())
                },
            ))
    };

    let action = move |node: ElementRef,
                       glyph: Glyph,
                       verb: &'static str,
                       hint: &'static str,
                       run: Box<dyn Fn()>| {
        tooltip().content(hint).child(
            button()
                .element_ref(&node)
                .variant(ButtonVariant::Ghost)
                .size(Some(ButtonSize::IconCompact))
                .label(move || {
                    Some(SharedString::from(format!(
                        "{verb} queued message: {}",
                        item.with(queued_text)
                    )))
                })
                .on_click(move || run())
                .child(dynamic(move || {
                    glyph_with(glyph, Some(if compact() { 14.0 } else { 16.0 }), None)
                })),
        )
    };
    let edit = {
        let key = key.clone();
        Box::new(move || stack.edit(&key))
    };
    let discard = {
        let key = key.clone();
        Box::new(move || stack.remove(&key))
    };
    let gap = move || if compact() { 6.0 } else { 8.0 };
    // 隐藏时不占宽度,但留在焦点顺序里
    let actions = view()
        .flex_row()
        .flex_shrink_0()
        .gap(px(4.0))
        .overflow_hidden()
        .style_when(move || !actions_shown.get(), |style| style.w(px(0.0)))
        .ml(move || -> Length { px(if actions_shown.get() { 0.0 } else { -gap() }).into() })
        .opacity(move || if actions_shown.get() { 1.0_f32 } else { 0.0 })
        .child(action(edit_node, Glyph::Pencil, "Edit", "Edit", edit))
        .child(action(remove_node, Glyph::Close, "Remove", "Remove", discard));

    typed(view(), TextRole::Subtitle, Weight::NORMAL)
        .element_ref(&node)
        .absolute()
        .left(px(SLOT))
        .right(px(SLOT))
        .bottom(px(0.0))
        .h(move || -> Length { px(height()).into() })
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(gap()).into() })
        .pl(move || -> Length {
            px(match (has_files(), compact()) {
                (true, false) => 8.0,
                (true, true) => 6.0,
                (false, false) => 14.0,
                (false, true) => 12.0,
            })
            .into()
        })
        .pr(move || -> Length { px(if compact() { 4.0 } else { 6.0 }).into() })
        .rounded(move || -> Length { px(radii().item).into() })
        .bg(color(|p| p.background))
        .shadow(box_shadows(palette().shadow(3)))
        .text_color(color(|p| p.muted_foreground))
        .z_index(move || {
            if dragged.get().is_some() {
                200
            } else {
                100 - position.get().unwrap_or(0) as i32
            }
        })
        .transform_origin(TransformOrigin {
            x: DefiniteLength::Fraction(Percentage(0.5)),
            y: DefiniteLength::Fraction(Percentage(1.0)),
            z: px(0.0),
        })
        .bind_translate_y(&y)
        .bind_scale(&scale)
        .bind_opacity(&opacity)
        .pointer_events(move || {
            // 透明的卡不接指针
            if leaving.get() || (!expanded.get() && position.get().is_some_and(|at| at > 2)) {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .cursor(move || {
            if dragged.get().is_some() {
                Cursor::Grabbing
            } else if expanded.get() {
                Cursor::Grab
            } else {
                Cursor::Default
            }
        })
        .focusable(true)
        .role(AccessibilityRole::Group)
        .label(label)
        .capture_keys(move || {
            if inner.get() {
                KeyCapture::None
            } else {
                KeyCapture::keys(keystrokes(&[
                    "enter",
                    "delete",
                    "backspace",
                    "alt+up",
                    "alt+down",
                    "f2",
                ]))
            }
        })
        .on_key_down(keys)
        .on_press(pressed)
        .claim_touches(TouchClaim::on_move().ask(move |request: &ClaimRequest| {
            if dragged.get_untracked().is_some() {
                request.claim();
            }
        }))
        .keep_touches(true)
        .on_touch(touched)
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(move || -> Length { px(radii().item).into() })
                .bg(move || -> AdaptiveColor { rgba(faded(palette().tint, 0.32)).into() }),
        )
        .child(when(has_files, files))
        .child(
            text(move || item.with(queued_text))
                .flex_1()
                .min_w(px(0.0))
                .truncate(),
        )
        .child(actions)
}
