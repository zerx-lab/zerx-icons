//! ChatMessage:对话里的一条消息。行为见 `components/chat-message/craft.md`。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::TransformKind;
use nsh_core::element::{Child, Slot, watch_measure};
use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};

use crate::button::ButtonBox;
use crate::field::faded;
use crate::file_thumbnail::{ThumbnailFile, thumbnail};
use crate::glyphs::icon_size_scope;
use crate::primitives::{Tier, fade, travel};
use crate::theme::{Size, color, palette, radii, radius, reduced_motion, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 谁发的消息。
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum ChatMessageFrom {
    #[default]
    User,
    Assistant,
}

/// 进场起点:下移量与缩放(craft L10)。
const FROM_Y: f32 = 8.0;
const FROM_SCALE: f32 = 0.96;

/// 操作按钮的边长(craft L7);图标 13px。
const ACTION_SIDE: f32 = 24.0;
/// 排队卡片交出矩形后,这段时间内挂载的用户气泡接手。
const MORPH_WINDOW: Duration = Duration::from_millis(450);

/// 对话区是否已经完成首次布局;之前挂载的是历史消息,不播进场。
#[derive(Clone, Copy)]
pub(crate) struct ScrollerReady(pub Signal<bool>);

/// 消息挂上或卸下的次数:紧接着的位移是列表变动引起的,要滑过去。
#[derive(Clone, Copy, Default, PartialEq)]
struct Appended(u64);

/// 出队的纯文字卡片交出的矩形(页面坐标),随后挂载的用户气泡接手。
#[derive(Clone, Copy, Default, PartialEq)]
struct Morph(Option<(Bounds<Points>, Instant)>);

pub(crate) fn offer_morph(card: Bounds<Points>) {
    global::<Morph>().set(Morph(Some((card, now()))));
}

fn take_morph() -> Option<Bounds<Points>> {
    let slot = global::<Morph>();
    let (card, at) = slot.get_untracked().0?;
    slot.set(Morph(None));
    (now().duration_since(at) <= MORPH_WINDOW).then_some(card)
}

fn labelled(child: Child) -> AnyElement {
    if child.__is_string() {
        text("").child(child).into_element()
    } else {
        child.into_element()
    }
}

/// The props of [`ChatMessage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatMessageProps {
    /// Which side the message is on.
    #[prop(default)]
    pub from: Prop<ChatMessageFrom>,
    /// Message text or rich content; omit for an attachment-only message.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Attachments above the text.
    #[prop(default)]
    pub files: Prop<Vec<ThumbnailFile>>,
    /// Attachment side length, 64 when omitted.
    pub thumbnail_size: Prop<Option<f64>>,
    /// Formatted time, shown for user messages.
    pub time: Prop<Option<SharedString>>,
    /// Action buttons, revealed on hover or focus.
    pub actions: Prop<Option<Slot>>,
    /// Play the entrance animation on mount.
    #[prop(default = true)]
    pub animate_entrance: Prop<bool>,
    /// Control size; omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// One message of a conversation.
#[component]
pub fn ChatMessage(props: ChatMessageProps) -> impl IntoElement {
    let ChatMessageProps {
        from,
        children,
        files,
        thumbnail_size,
        time,
        actions,
        animate_entrance,
        size,
    } = props;
    let size = scope_size(move || size.get());
    icon_size_scope(|| 13.0);
    let user = computed(move || from.get() == ChatMessageFrom::User);

    let history = use_context::<ScrollerReady>().is_some_and(|ready| !ready.0.get_untracked());
    let enters = animate_entrance.get_untracked() && !history;
    let still = !enters || reduced_motion();
    let opacity = Rc::new(animated_value(if enters { 0.0 } else { 1.0 }));
    let y = Rc::new(animated_value(if still { 0.0 } else { FROM_Y }));
    let scale = Rc::new(animated_value(if still { 1.0 } else { FROM_SCALE }));

    // 排队卡片变气泡时,气泡从卡片的位置和尺寸走到自己的
    let body_node = element_ref();
    let from_size = signal(None::<(f32, f32)>);
    let shift_x = animated_value(0.0);
    let shift_y = animated_value(0.0);
    if enters {
        let (opacity, y, scale) = (opacity.clone(), y.clone(), scale.clone());
        let enter = move || {
            fade(&opacity, 1.0, Tier::Moderate);
            travel(&y, 0.0, Tier::Moderate);
            travel(&scale, 1.0, Tier::Moderate);
        };
        let plain_user = from.get_untracked() == ChatMessageFrom::User
            && !children.get_untracked().is_empty()
            && files.with_untracked(Vec::is_empty)
            && !reduced_motion();
        if plain_user && global::<Morph>().get_untracked().0.is_some() {
            spawn(async move {
                // 晚一帧:排队卡片要先在这次提交里交出矩形
                next_frame().await;
                let body = body_node.measure().await;
                let Some((card, body)) = body.and_then(|body| Some((take_morph()?, body))) else {
                    enter();
                    return;
                };
                shift_x.set(card.origin.x.0 - body.page.x.0);
                // 进场起点的下移量和缩放先归零,只走卡片到气泡这一段
                shift_y.set(card.origin.y.0 - body.page.y.0);
                from_size.set(Some((card.size.width.0, card.size.height.0)));
                enter();
                next_frame().await;
                body_node.animate_layout(Tier::Moderate.layout());
                from_size.set(None);
                travel(&shift_x, 0.0, Tier::Moderate);
                travel(&shift_y, 0.0, Tier::Moderate);
            });
        } else {
            enter();
        }
    }

    // 列表末尾追加(或删掉)消息时,留下的消息滑到新位置
    let node = element_ref();
    let slide = animated_value(0.0);
    let appended = global::<Appended>();
    appended.update(|count| count.0 = count.0.wrapping_add(1));
    cleanup(move || {
        if appended.try_get().is_some() {
            appended.update(|count| count.0 = count.0.wrapping_add(1));
        }
    });
    // 用计数:上一次提交的收尾可能晚于下一次追加,不能把后者的标记清掉
    let moving = Rc::new(Cell::new(0_u32));
    effect({
        let moving = moving.clone();
        move || {
            appended.get();
            moving.set(moving.get() + 1);
            let moving = moving.clone();
            spawn(async move {
                node.measure().await;
                moving.set(moving.get() - 1);
            });
        }
    });
    let last = RefCell::new(None::<f32>);
    let offset = Cell::new(0.0_f32);
    watch_measure(
        move || node.node(),
        move |measured, _| {
            let top = measured.frame.origin.y.0;
            let Some(previous) = last.replace(Some(top)) else {
                return;
            };
            if moving.get() > 0 && previous != top && !reduced_motion() {
                offset.set(offset.get() + previous - top);
                slide.set_offset(offset.get());
                slide.spring(-offset.get(), Tier::Moderate.spring());
            }
        },
    );

    // 操作按钮压到 24px,连焦点环一起
    provide_context(ButtonBox {
        height: Prop::bind(|| Some(ACTION_SIDE)),
        caption: false,
    });

    let hovered = signal(cfg!(any(target_os = "ios", target_os = "android")));
    let timed = computed(move || user.get() && time.get().is_some_and(|time| !time.is_empty()));
    let has_meta = computed(move || timed.get() || actions.get().is_some());

    let attachments = move || {
        view()
            .flex_row()
            .flex_wrap()
            .gap(px(6.0))
            .style_when(move || user.get(), |style| style.justify_end())
            .child(each(
                move || files.get().into_iter().enumerate().collect::<Vec<_>>(),
                |(index, _)| *index,
                move |file, _| {
                    thumbnail(
                        move || file.get().1,
                        move || thumbnail_size.get().map_or(64.0, |side| side as f32),
                        || Some(radii().item),
                    )
                },
            ))
    };

    let body = move || {
        typed(view(), TextRole::Subtitle, Weight::NORMAL)
            .max_w_full()
            .py(move || -> Length {
                px(match size() {
                    Size::Default => 8.0,
                    Size::Compact => 6.0,
                })
                .into()
            })
            .text_color(color(|p| p.foreground))
            .style_when(
                move || user.get(),
                move |style| {
                    style
                        .px(move || -> Length {
                            px(match size() {
                                Size::Default => 14.0,
                                Size::Compact => 12.0,
                            })
                            .into()
                        })
                        .rounded(radius(|r| r.item))
                        .bg(|| -> AdaptiveColor { rgba(faded(palette().tint, 0.55)).into() })
                },
            )
            .element_ref(&body_node)
            .bind_translate_x(&shift_x)
            .bind_translate_y(&shift_y)
            .style_when(
                move || from_size.get().is_some(),
                move |style| {
                    style
                        .w(move || -> Length { px(from_size.get().unwrap_or_default().0).into() })
                        .h(move || -> Length { px(from_size.get().unwrap_or_default().1).into() })
                },
            )
            .children_each(children, |child, _| labelled(child))
    };

    let meta = move || {
        typed(view(), TextRole::Caption, Weight::NORMAL)
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .px(px(4.0))
            .text_color(color(|p| p.muted_foreground))
            .opacity(move || if hovered.get() { 1.0_f32 } else { 0.0_f32 })
            .focus_within(|style| style.opacity(1.0))
            .transition_opacity()
            .child(when(timed, move || {
                text(move || time.get().unwrap_or_default()).tabular_nums()
            }))
            .child(when(
                move || actions.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .gap(px(2.0))
                        .child(view().flex_row().gap(px(2.0)).slot(actions.get(), |slot| slot))
                },
            ))
    };

    view()
        .element_ref(&node)
        .bind_translate_y(&slide)
        .flex_shrink_0()
        .gap(px(6.0))
        .min_w(px(0.0))
        .max_w(relative(0.8))
        .style_when(
            move || user.get(),
            |style| style.self_end().items_end(),
        )
        .style_when(
            move || !user.get(),
            |style| style.self_start().items_start(),
        )
        .app_class(move || {
            Some(SharedString::from(if user.get() {
                "origin-bottom-right"
            } else {
                "origin-bottom-left"
            }))
        })
        .bind_opacity(&*opacity)
        .bind_transform(TransformKind::TranslateY, &*y)
        .bind_transform(TransformKind::Scale, &*scale)
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(when(move || files.with(|files| !files.is_empty()), attachments))
        .child(when(move || !children.get().is_empty(), body))
        .child(when(has_meta, meta))
}

#[cfg(test)]
mod tests;
