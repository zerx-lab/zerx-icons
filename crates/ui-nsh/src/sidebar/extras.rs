//! 组合部件:主区顶栏、头尾并排行、工作区行、头像与页脚提示卡堆叠。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::TransformKind;
use nsh_core::element::{Child, layout_rtl};
use nsh_core::prelude::*;

use super::menu::{ActionButtonConfig, action_button};
use super::{default_key, use_sidebar};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph};
use crate::kbd::Keys;
use crate::primitives::{Tier, fade, leave, travel};
use crate::theme::{box_shadows, color, is_dark, palette, radii, radius, reduced_motion};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::{TooltipSide, tooltip};
use crate::typography::{TextRole, typed};

const TOPBAR: f32 = 48.0;
/// 固定展开后顶栏过这么久才淡回来。
const TOPBAR_RETURN: Duration = Duration::from_millis(200);
/// 工作区行窄于它时藏掉下拉箭头。
const NARROW: f32 = 112.0;
const MARK: f32 = 20.0;
const MARK_START: f32 = 6.0;
const BANNER: f32 = 72.0;
/// 背后每张卡片上移与缩小的量。
const PEEK_STEP: f32 = 12.0;
const SHRINK_STEP: f32 = 0.05;
const EXPANDED_GAP: f32 = 4.0;

/// The props of [`SidebarTopbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarTopbarProps {
    /// Trigger and title.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The 48px bar above the main content; it fades while the sidebar floats over it.
#[component]
pub fn SidebarTopbar(props: SidebarTopbarProps) -> impl IntoElement {
    let state = use_sidebar();
    let opacity = Rc::new(animated_value(1.0));
    let timer: Stored<Option<Spawned<()>>> = stored(None);
    let was = stored(false);
    effect({
        let opacity = opacity.clone();
        move || {
            let peeking = state.is_peeking();
            untracked(|| {
                if peeking == was.with(|was| std::mem::replace(was, peeking)) {
                    return;
                }
                if let Some(timer) = timer.with(Option::take) {
                    timer.cancel();
                }
                if peeking {
                    fade(&opacity, 0.0, Tier::Slow);
                } else if state.open.get_untracked() {
                    let opacity = opacity.clone();
                    let task = set_timeout(TOPBAR_RETURN, move || {
                        fade(&opacity, 1.0, Tier::Slow);
                    });
                    timer.with(|timer| *timer = Some(task));
                } else {
                    fade(&opacity, 1.0, Tier::Slow);
                }
            });
        }
    });
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.0))
        .h(px(TOPBAR))
        .px(px(6.0))
        .bind_opacity(&*opacity)
        .children_each(props.children, |child, _| {
            if child.is_text() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`SidebarBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarBarProps {
    /// The first child takes the remaining width; the rest are 24px buttons.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A header or footer row whose trailing buttons share the row actions' column.
#[component]
pub fn SidebarBar(props: SidebarBarProps) -> impl IntoElement {
    let count = Cell::new(0_usize);
    view()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .min_w(px(0.0))
        .style_with(|style| {
            if layout_rtl() {
                style.pl(px(6.0))
            } else {
                style.pr(px(6.0))
            }
        })
        .children_each(props.children, move |child, _| {
            let index = count.replace(count.get() + 1);
            if index == 0 {
                view().flex_col().flex_1().min_w(px(0.0)).child(child)
            } else {
                view().flex_shrink_0().child(child)
            }
            .into_element()
        })
}

/// 工作区行里的菜单行读它:行首让出标记的位置,文字加粗。
#[derive(Clone, Copy)]
pub(super) struct WorkspaceRow {
    pub(super) narrow: Signal<bool>,
}

/// The props of [`SidebarWorkspace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarWorkspaceProps {
    /// The letter in the square at the start of the row.
    #[prop(default)]
    pub mark: Prop<SharedString>,
    /// Cross-fades the mark to a collapse button while the sidebar floats.
    #[prop(default = true)]
    pub trigger: Prop<bool>,
    /// A menu with the workspace button, or a plain row.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The workspace row at the top of a sidebar.
#[component]
pub fn SidebarWorkspace(props: SidebarWorkspaceProps) -> impl IntoElement {
    let state = use_sidebar();
    let narrow = signal(false);
    provide_context(WorkspaceRow { narrow });
    let peeking = {
        let state = state.clone();
        computed(move || state.is_peeking() && props.trigger.get())
    };
    let swap = Rc::new(animated_value(0.0));
    effect({
        let swap = swap.clone();
        move || {
            let on = peeking.get();
            untracked(|| fade(&swap, if on { 1.0 } else { 0.0 }, Tier::Fast));
        }
    });
    let slot = || {
        view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .w(px(MARK))
            .items_center()
            .justify_center()
            .style_with(|style| {
                if layout_rtl() {
                    style.right(px(MARK_START))
                } else {
                    style.left(px(MARK_START))
                }
            })
    };
    let mark = slot()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .opacity(move || if peeking.get() { 0.0_f32 } else { 1.0 })
        .child(
            view()
                .w(px(MARK))
                .h(px(MARK))
                .items_center()
                .justify_center()
                .rounded(move || -> Length { px(radii().item.min(6.0)).into() })
                .bg(color(|p| p.foreground))
                .child(
                    text(move || props.mark.get())
                        .text_size(px(10.0))
                        .line_height(px(15.0))
                        .font_weight(FontWeight(Weight::SEMIBOLD.wght as u16))
                        .font_variation_settings(SharedString::from(format!(
                            "\"wght\" {}, \"opsz\" {}",
                            Weight::SEMIBOLD.wght,
                            Weight::SEMIBOLD.opsz
                        )))
                        .text_color(color(|p| p.background)),
                ),
        );
    let trigger = when(
        move || props.trigger.get(),
        move || {
            let (label, keys, toggle) = (state.clone(), state.clone(), state.clone());
            let hovered = signal(false);
            let button = view()
                .w(px(MARK))
                .h(px(MARK))
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .role(AccessibilityRole::Button)
                .label("Toggle Sidebar")
                .focusable(move || peeking.get())
                .text_color(move || -> AdaptiveColor {
                    let palette = palette();
                    rgba(if hovered.get() {
                        palette.foreground
                    } else {
                        palette.muted_foreground
                    })
                    .into()
                })
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                .on_press(move |_: &PressEvent| toggle.toggle_sidebar())
                .child(glyph(Glyph::Sidebar));
            let side = label.side;
            slot()
                .opacity(move || if peeking.get() { 1.0_f32 } else { 0.0 })
                .pointer_events(move || {
                    if peeking.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .child(
                    tooltip()
                        .content(move || label.trigger_hint().0)
                        .shortcut(move || {
                            keys.shortcut()
                                .map_or_else(
                                    || Keys::Text(default_key(side.get()).into()),
                                    Keys::Text,
                                )
                        })
                        .side(TooltipSide::Bottom)
                        .child(button),
                )
        },
    );
    view()
        .relative()
        .flex_col()
        .min_w(px(0.0))
        .on_layout(move |bounds: &Bounds<Points>| narrow.set(bounds.size.width.0 < NARROW))
        .child(props.children)
        .child(mark)
        .child(trigger)
}

/// The props of [`SidebarAvatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarAvatarProps {
    /// Initials or a picture.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The round 20px picture of a user row.
#[component]
pub fn SidebarAvatar(props: SidebarAvatarProps) -> impl IntoElement {
    view()
        .relative()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px(MARK))
        .h(px(MARK))
        .mx(px(-2.0))
        .overflow_hidden()
        .rounded_full()
        .bg(color(|p| p.muted))
        .text_size(px(9.0))
        .line_height(px(13.5))
        .children_each(props.children, |child, _| initials(child))
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded_full()
                .border_1()
                .border_color(move || -> AdaptiveColor {
                    rgba(if is_dark() {
                        0xFFFF_FF1A
                    } else {
                        0x0000_001A
                    })
                    .into()
                }),
        )
}

fn initials(child: Child) -> AnyElement {
    if child.is_text() {
        text("").child(child).into_element()
    } else {
        child.into_element()
    }
}

/// The 72px accent gradient at the top of a banner card.
#[component]
pub fn SidebarCalloutBanner() -> impl IntoElement {
    view()
        .flex_shrink_0()
        .h(px(BANNER))
        .accessibility_elements_hidden(true)
        .bg_linear(deg(135.0))
        .gradient_from(color(|p| p.accent))
        .gradient_to(color(|p| faded(p.accent, 0.2)))
}

/// 一张卡片在堆叠里的登记。
#[derive(Clone, Copy, PartialEq)]
struct Card {
    id: usize,
    /// 内容的自然高度。
    height: Signal<f32>,
    leaving: Signal<bool>,
}

#[derive(Clone)]
struct Stack {
    cards: Signal<Vec<Card>>,
    next: Stored<usize>,
    expanded: Memo<bool>,
    /// 首次摆好之后新来的卡片有入场。
    mounted: Stored<bool>,
    dismiss: Rc<dyn Fn(SharedString)>,
}

/// 一张卡片此刻的位置。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    index: usize,
    count: usize,
    /// 相对底边的纵向位移。
    y: f32,
    scale: f32,
    opacity: f32,
    /// 显示高度:背后的卡片裁成最前一张的高度。
    height: f32,
    behind: bool,
}

impl Stack {
    fn live(&self) -> Vec<Card> {
        self.cards.with(|cards| {
            cards
                .iter()
                .filter(|card| !card.leaving.get())
                .copied()
                .collect()
        })
    }

    fn place(&self, id: usize) -> Option<Place> {
        let cards = self.live();
        let index = cards.iter().position(|card| card.id == id)?;
        let front = cards.first().map_or(0.0, |card| card.height.get());
        let expanded = self.expanded.get();
        let own = cards[index].height.get();
        let behind = !expanded && index > 0;
        let (y, scale, opacity) = if expanded {
            let below: f32 = cards[..index]
                .iter()
                .map(|card| card.height.get() + EXPANDED_GAP)
                .sum();
            (-below, 1.0, 1.0)
        } else if index <= 2 {
            (
                -PEEK_STEP * index as f32,
                1.0 - SHRINK_STEP * index as f32,
                1.0,
            )
        } else {
            (-2.0 * PEEK_STEP, 0.9, 0.0)
        };
        Some(Place {
            index,
            count: cards.len(),
            y,
            scale,
            opacity,
            height: if behind { front } else { own },
            behind,
        })
    }

    fn height(&self) -> f32 {
        let cards = self.live();
        let front = cards.first().map_or(0.0, |card| card.height.get());
        if self.expanded.get() {
            let all: f32 = cards
                .iter()
                .map(|card| card.height.get() + EXPANDED_GAP)
                .sum();
            (all - EXPANDED_GAP).max(0.0)
        } else {
            front + PEEK_STEP * cards.len().saturating_sub(1).min(2) as f32
        }
    }
}

/// The props of [`SidebarCallouts`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarCalloutsProps {
    /// Rows of cards spread into a column on hover.
    #[prop(default = true)]
    pub expandable: Prop<bool>,
    /// `SidebarCallout`s, the front one first.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarCallouts`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarCalloutsEvent {
    /// A card was closed and has finished leaving; remove it.
    Dismiss(SharedString),
}

/// A stack of dismissible cards in the footer.
#[component]
pub fn SidebarCallouts(
    props: SidebarCalloutsProps,
    cx: Scope<SidebarCalloutsEvent>,
) -> impl IntoElement {
    let hovered = signal(false);
    let stack = Stack {
        cards: signal(Vec::new()),
        next: stored(0),
        expanded: computed(move || hovered.get() && props.expandable.get()),
        mounted: stored(false),
        dismiss: Rc::new(move |value| cx.emit(SidebarCalloutsEvent::Dismiss(value))),
    };
    provide_context(stack.clone());
    let root = element_ref();
    let height = {
        let stack = stack.clone();
        computed(move || stack.height())
    };
    let shown = signal(0.0_f32);
    let mounted = stack.mounted;
    effect(move || {
        let next = height.get();
        untracked(|| {
            if shown.get_untracked() == next {
                return;
            }
            if mounted.with(|mounted| *mounted) && !reduced_motion() {
                root.animate_layout(Tier::Moderate.layout());
            }
            shown.set(next);
        });
    });
    // 第一批卡片量完高度后,再来的才播入场
    effect(move || {
        if shown.get() > 0.0 {
            untracked(|| {
                request_animation_frame(move |_| {
                    mounted.try_with(|mounted| *mounted = true);
                });
            });
        }
    });
    view()
        .element_ref(&root)
        .relative()
        .flex_shrink_0()
        .h(move || -> Length { px(shown.get()).into() })
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(props.children)
}

/// The props of [`SidebarCallout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarCalloutProps {
    /// Passed back by `onDismiss`.
    pub value: Prop<SharedString>,
    /// Accessible name of the close button.
    #[prop(default = SharedString::from("Dismiss"))]
    pub label: Prop<SharedString>,
    /// Card content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One card of a `SidebarCallouts` stack.
#[component]
pub fn SidebarCallout(props: SidebarCalloutProps) -> impl IntoElement {
    let stack = use_context::<Stack>().expect("SidebarCallout 要放在 <SidebarCallouts> 里");
    let id = stack.next.with(|next| {
        *next += 1;
        *next
    });
    let card = Card {
        id,
        height: signal(0.0),
        leaving: signal(false),
    };
    let entering = stack.mounted.with(|mounted| *mounted);
    let cards = stack.cards;
    cards.update(|cards| cards.push(card));
    cleanup(move || {
        if cards.try_get().is_some() {
            cards.update(|cards| cards.retain(|at| at.id != id));
        }
    });
    let place = {
        let stack = stack.clone();
        computed(move || stack.place(id))
    };
    let y = Rc::new(animated_value(if entering { 14.0 } else { 0.0 }));
    let scale = Rc::new(animated_value(if entering { 0.96 } else { 1.0 }));
    let opacity = Rc::new(animated_value(if entering { 0.0 } else { 1.0 }));
    // 离场的卡片停在原来的叠放层级
    let layer = signal(1_u32);
    let shown_height = signal(None::<f32>);
    let root = element_ref();
    effect({
        let (y, scale, opacity) = (y.clone(), scale.clone(), opacity.clone());
        let stack = stack.clone();
        let first = stored(true);
        move || {
            let Some(place) = place.get() else {
                return;
            };
            untracked(|| {
                layer.set((place.count - place.index) as u32);
                shown_height.set(Some(place.height));
                // 缩放绕中心:补一段位移让底边对齐
                let to = place.y + place.height * (1.0 - place.scale) / 2.0;
                let settled = stack.mounted.with(|mounted| *mounted);
                if first.with(|first| std::mem::replace(first, false)) && !entering || !settled {
                    y.set(to);
                    scale.set(place.scale);
                    opacity.set(place.opacity);
                } else {
                    travel(&y, to, Tier::Moderate);
                    travel(&scale, place.scale, Tier::Moderate);
                    fade(&opacity, place.opacity, Tier::Moderate);
                }
            });
        }
    });
    let value = props.value;
    let close = {
        let (y, scale, opacity) = (y.clone(), scale.clone(), opacity.clone());
        let dismiss = stack.dismiss.clone();
        let height = card.height;
        move || {
            if card.leaving.get_untracked() {
                return;
            }
            card.leaving.set(true);
            if !reduced_motion() {
                let bottom = height.get_untracked() * 0.05;
                leave(&y, bottom, Tier::Moderate);
                leave(&scale, 0.9, Tier::Moderate);
            }
            let end = leave(&opacity, 0.0, Tier::Moderate);
            let (dismiss, value) = (dismiss.clone(), value.get_untracked());
            spawn(async move {
                if end.await {
                    dismiss(value);
                }
            });
        }
    };
    let close = Rc::new(close);
    let hovered = signal(false);
    let interactive = move || {
        !card.leaving.get() && place.get().is_some_and(|place| !place.behind)
    };
    let action = action_button(ActionButtonConfig {
        label: Prop::from(Some(props.label.get_untracked())),
        tip: true,
        hot: None,
        children: glyph(Glyph::Close).into_element(),
        click: close,
    });
    view()
        .element_ref(&root)
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .overflow_hidden()
        .z_index(move || layer.get() as i32)
        .style_with(move |style| match shown_height.get() {
            Some(height) if height > 0.0 => style.h(px(height)),
            _ => style,
        })
        .rounded(radius(|r| r.container))
        .bg(move || -> AdaptiveColor {
            rgba(palette().surface(if hovered.get() { 3 } else { 2 })).into()
        })
        .bind_transform(TransformKind::TranslateY, &*y)
        .bind_transform(TransformKind::Scale, &*scale)
        .bind_opacity(&*opacity)
        .pointer_events(move || {
            if interactive() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .accessibility_elements_hidden(move || !interactive())
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(dynamic(move || {
            let shadow = if hovered.get() { 3 } else { 2 };
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(radius(|r| r.container))
                .shadow(box_shadows(palette().shadow(shadow)))
        }))
        .child(typed(
            view()
                .flex_col()
                .flex_shrink_0()
                .on_layout(move |bounds: &Bounds<Points>| card.height.set(bounds.size.height.0))
                .child(props.children),
            TextRole::Body,
            Weight::NORMAL,
        ))
        .child(
            view()
                .absolute()
                .top(px(6.0))
                .style_with(|style| {
                    if layout_rtl() {
                        style.left(px(6.0))
                    } else {
                        style.right(px(6.0))
                    }
                })
                .child(action),
        )
}
