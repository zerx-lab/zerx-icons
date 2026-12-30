//! 分区:顶部与底部、唯一的滚动区、分组(可折叠)、分组动作、分隔线与搜索框。

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::{Child, input, layout_rtl};
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;
use nsh_core::{FadingEdge, TransformKind};

use super::menu::{ActionButtonConfig, action_button, icon_side};
use super::{InDrawer, SidebarVariant, use_sidebar};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph, icon_size_scope};
use crate::kbd::{KbdTone, Keys, group_caps, keycaps, shortcut_mac};
use crate::menu::track_count;
use crate::primitives::{Highlight, Tier, collapse_kept, travel};
use crate::theme::{Size, color, current_size, palette, radius};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip_group;
use crate::typography::{TextRole, typed};

const LABEL: f32 = 32.0;
const PADDING: f32 = 8.0;
const ACTION: f32 = 24.0;
const ACTION_GAP: f32 = 4.0;
/// 分组动作离分组边缘的距离。
const ACTION_END: f32 = 14.0;
/// 内容区上下的渐隐高度。
const FADE: f32 = 48.0;

/// 侧栏里有没有头部与底部:有内容滚出时才画对应的分隔线。
#[derive(Clone, Copy)]
pub(super) struct PanelParts {
    header: Signal<u32>,
    footer: Signal<u32>,
}

impl PanelParts {
    pub(super) fn new() -> Self {
        Self {
            header: signal(0),
            footer: signal(0),
        }
    }
}

fn count_part(count: Signal<u32>) {
    count.update(|count| *count += 1);
    cleanup(move || {
        if count.try_get().is_some() {
            count.update(|count| *count = count.saturating_sub(1));
        }
    });
}

/// The props of [`SidebarHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarHeaderProps {
    /// Workspace row, search and actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The fixed block above the scroll area.
#[component]
pub fn SidebarHeader(props: SidebarHeaderProps) -> impl IntoElement {
    if let Some(parts) = use_context::<PanelParts>() {
        count_part(parts.header);
    }
    stack().child(props.children)
}

/// The props of [`SidebarFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarFooterProps {
    /// Callouts, user row and actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The fixed block below the scroll area.
#[component]
pub fn SidebarFooter(props: SidebarFooterProps) -> impl IntoElement {
    if let Some(parts) = use_context::<PanelParts>() {
        count_part(parts.footer);
    }
    stack().mt(auto()).child(props.children)
}

fn stack() -> View {
    view()
        .flex_col()
        .flex_shrink_0()
        .gap(px(8.0))
        .min_w(px(0.0))
        .p(px(PADDING))
}

/// The props of [`SidebarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarSeparatorProps {}

/// A hairline between blocks.
#[component]
pub fn SidebarSeparator(_props: SidebarSeparatorProps) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .h(px(1.0))
        .mx(px(8.0))
        .bg(color(|p| p.border))
        .test_id("zx-sidebar-separator")
}

/// 菜单把整组高亮交给滚动区:内容在停着的指针下滚动时重新命中。
#[derive(Clone, Copy)]
pub(super) struct ContentScroll {
    highlights: Stored<BTreeMap<usize, Highlight>>,
    next: Stored<usize>,
}

impl ContentScroll {
    pub(super) fn follow(&self, highlight: Highlight) {
        let id = self.next.with(|next| {
            *next += 1;
            *next
        });
        let highlights = self.highlights;
        highlights.with(|all| all.insert(id, highlight));
        cleanup(move || {
            highlights.try_with(|all| all.remove(&id));
        });
    }
}

/// The props of [`SidebarContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarContentProps {
    /// Groups.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The only scroll area of the sidebar.
#[component]
pub fn SidebarContent(props: SidebarContentProps) -> impl IntoElement {
    let state = use_sidebar();
    let drawer = use_context::<InDrawer>().is_some();
    let parts = use_context::<PanelParts>();
    let follow = ContentScroll {
        highlights: stored(BTreeMap::new()),
        next: stored(0),
    };
    provide_context(follow);
    let port = signal(0.0_f32);
    let content = signal(0.0_f32);
    let offset = signal(0.0_f32);
    let variant = state.variant;
    let line = move |top: bool| {
        let shown = computed(move || {
            let part = parts.is_some_and(|parts| {
                if top {
                    parts.header.get() > 0
                } else {
                    parts.footer.get() > 0
                }
            });
            part && if top {
                offset.get() > 0.5
            } else {
                content.get() - port.get() - offset.get() > 0.5
            }
        });
        view()
            .absolute()
            .h(px(1.0))
            .pointer_events(PointerEvents::None)
            .test_id(if top {
                "zx-sidebar-line-top"
            } else {
                "zx-sidebar-line-bottom"
            })
            .style_with(move |style| {
                let inset = if drawer || variant.get() == SidebarVariant::Inset {
                    8.0
                } else {
                    0.0
                };
                let style = style.left(px(inset)).right(px(inset));
                let style = if top {
                    style.top(px(0.0))
                } else {
                    style.bottom(px(0.0))
                };
                if shown.get() {
                    style.bg(rgba(palette().border))
                } else {
                    style.hidden()
                }
            })
    };
    let viewport = scroll()
        .focusable(false)
        .flex_1()
        .flex_col()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .test_id("zx-sidebar-content")
        .fading_edge_length(move || {
            FadingEdge::both(px(if drawer { 0.0 } else { FADE }))
        })
        .on_layout(move |bounds: &Bounds<Points>| port.set(bounds.size.height.0))
        .on_scroll(move |event: &ScrollEvent| {
            offset.set(event.offset.y.0);
            follow.highlights.with(|all| {
                for highlight in all.values() {
                    highlight.scrolled(event);
                }
            });
        })
        .child(
            view()
                .flex_col()
                .flex_shrink_0()
                .min_w(px(0.0))
                .on_layout(move |bounds: &Bounds<Points>| content.set(bounds.size.height.0))
                .child(props.children),
        );
    view()
        .relative()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .child(viewport)
        .child(line(true))
        .child(line(false))
}

/// 分组的开合与标题行状态。
#[derive(Clone, Copy)]
pub(super) struct GroupContext {
    collapsible: bool,
    open: Memo<bool>,
    toggle: Stored<Rc<dyn Fn()>>,
    /// 指针或焦点在标题行里的部件数。
    hot: Signal<u32>,
    actions: Signal<u32>,
}

/// 可折叠分组里的内容:菜单或 `SidebarGroupContent` 自己收起,里层不再重复。
#[derive(Clone, Copy)]
pub(super) struct CollapseBody(Option<Memo<bool>>);

impl CollapseBody {
    /// 本部件该随哪个开合收起;取走后里层看不到。
    pub(super) fn take() -> Option<Memo<bool>> {
        let open = use_context::<CollapseBody>().and_then(|body| body.0);
        if open.is_some() {
            provide_context(CollapseBody(None));
        }
        open
    }

    pub(super) fn wrap(open: Option<Memo<bool>>, content: View) -> AnyElement {
        let Some(open) = open else {
            return content.into_element();
        };
        // 内容一直挂载,折叠容器只建一次
        let content = Rc::new(RefCell::new(Some(content)));
        view()
            .flex_col()
            .child(collapse_kept(
                Tier::Moderate,
                move || open.get(),
                move || content.borrow_mut().take().unwrap_or_else(view),
            ))
            .into_element()
    }
}

/// The props of [`SidebarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupProps {
    /// The label toggles the content. Read once.
    #[prop(default)]
    pub collapsible: Prop<bool>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default = true)]
    pub default_open: Prop<bool>,
    /// Label, actions and content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarGroupEvent {
    /// The label toggled the group.
    OpenChange(bool),
}

/// A block of rows with a label.
#[component]
pub fn SidebarGroup(props: SidebarGroupProps, cx: Scope<SidebarGroupEvent>) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let collapsible = props.collapsible.get_untracked();
    let controlled = props.open;
    let open = computed(move || !collapsible || controlled.get().unwrap_or_else(|| own.get()));
    let toggle: Rc<dyn Fn()> = Rc::new(move || {
        let next = !open.get_untracked();
        if controlled.get_untracked().is_none() {
            own.set(next);
        }
        cx.emit(SidebarGroupEvent::OpenChange(next));
    });
    provide_context(GroupContext {
        collapsible,
        open,
        toggle: stored(toggle),
        hot: signal(0),
        actions: signal(0),
    });
    provide_context(CollapseBody(collapsible.then_some(open)));
    view()
        .relative()
        .flex_col()
        .flex_shrink_0()
        .min_w(px(0.0))
        .p(px(PADDING))
        .child(props.children)
}

/// The props of [`SidebarGroupLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupLabelProps {
    /// Label text; other elements follow it.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarGroupLabel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarGroupLabelEvent {
    /// Press.
    Click,
}

/// The heading of a group; in a collapsible group it is the toggle.
#[component]
pub fn SidebarGroupLabel(
    props: SidebarGroupLabelProps,
    cx: Scope<SidebarGroupLabelEvent>,
) -> impl IntoElement {
    let group = use_context::<GroupContext>();
    let toggle = group.filter(|group| group.collapsible);
    let hovered = signal(false);
    let focused = signal(false);
    if let Some(group) = group {
        track_count(group.hot, computed(move || hovered.get() || focused.get()));
    }
    let actions = group.map(|group| group.actions);
    let mut label = view()
        .relative()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .min_w(px(0.0))
        .h(px(LABEL))
        .rounded(radius(|r| r.item))
        .text_color(color(|p| p.muted_foreground))
        .style_with(move |style| {
            let end = match actions.map_or(0, |actions| actions.get()) {
                0 => 8.0,
                count => 34.0 + (count - 1) as f32 * (ACTION + ACTION_GAP),
            };
            if layout_rtl() {
                style.pl(px(end)).pr(px(8.0))
            } else {
                style.pl(px(8.0)).pr(px(end))
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &PressEvent| {
            cx.emit(SidebarGroupLabelEvent::Click);
            if let Some(group) = toggle {
                let toggle = group.toggle.with(|toggle| toggle.clone());
                toggle();
            }
        });
    // 带 `on_press` 的视图默认可聚焦:只有开合按钮进 Tab 顺序
    label = label.focusable(toggle.is_some());
    if let Some(group) = toggle {
        label = label
            .cursor(Cursor::Pointer)
            .role(AccessibilityRole::Button)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(group.open.get()),
                ..AccessibilityState::default()
            })
            .focus_visible(|style| {
                style
                    .outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(-1.0))
            })
            .on_focus(move |_: &()| focused.set(true))
            .on_blur(move |_: &()| focused.set(false));
    }
    label = label.children_each(props.children, |child, _| label_part(child));
    if let Some(group) = toggle {
        label = label.child(chevron(group));
    }
    typed(label, TextRole::Caption, Weight::NORMAL)
}

fn label_part(child: Child) -> AnyElement {
    if child.is_text() {
        view()
            .min_w(px(0.0))
            .flex_shrink_1()
            .child(text("").truncate().child(child))
            .into_element()
    } else {
        view().flex_shrink_0().child(child).into_element()
    }
}

/// 展开且静止时槽宽为 0,不占位;宽度不做过渡,箭头转向做过渡。
fn chevron(group: GroupContext) -> impl IntoElement + use<> {
    icon_size_scope(icon_side);
    // 触屏没有悬停,一直显示
    let touch = cfg!(any(target_os = "ios", target_os = "android"));
    let shown = computed(move || touch || !group.open.get() || group.hot.get() > 0);
    let angle = Rc::new(animated_value(0.0));
    let first = signal(true);
    effect({
        let angle = angle.clone();
        move || {
            let open = group.open.get();
            let to = if !open {
                0.0
            } else if layout_rtl() {
                -90.0
            } else {
                90.0
            };
            untracked(|| {
                if first.get_untracked() {
                    first.set(false);
                    angle.set(to);
                } else {
                    travel(&angle, to, Tier::Fast);
                }
            });
        }
    });
    view()
        .flex_shrink_0()
        .ml(auto())
        .items_center()
        .justify_center()
        .overflow_hidden()
        .h(px(ACTION))
        .w(move || -> Length { px(if shown.get() { ACTION } else { 0.0 }).into() })
        .accessibility_elements_hidden(true)
        .test_id("zx-sidebar-group-chevron")
        .child(
            view()
                .flex_shrink_0()
                .bind_transform(TransformKind::Rotate, &*angle)
                .child(dynamic(|| {
                    glyph(if layout_rtl() {
                        Glyph::ChevronLeft
                    } else {
                        Glyph::ChevronRight
                    })
                })),
        )
}

/// The props of [`SidebarGroupContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupContentProps {
    /// Anything that folds with the group.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Group content that is not a menu.
#[component]
pub fn SidebarGroupContent(props: SidebarGroupContentProps) -> impl IntoElement {
    let open = CollapseBody::take();
    CollapseBody::wrap(
        open,
        view().flex_col().min_w(px(0.0)).child(props.children),
    )
}

/// The props of [`SidebarGroupAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupActionProps {
    /// Accessible name, also shown as a tooltip unless it opens a menu.
    pub label: Prop<Option<SharedString>>,
    /// Icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarGroupAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarGroupActionEvent {
    /// Press.
    Click,
}

#[derive(Clone, Copy)]
struct GroupCluster;

/// A 24px icon button on the group heading, or in a header or footer row.
#[component]
pub fn SidebarGroupAction(
    props: SidebarGroupActionProps,
    cx: Scope<SidebarGroupActionEvent>,
) -> impl IntoElement {
    let group = use_context::<GroupContext>();
    let cluster = use_context::<GroupCluster>();
    let in_menu = use_context::<crate::button::ButtonSlot>()
        .is_some_and(|slot| slot.popup == Some(crate::button::Popup::Menu));
    if let Some(group) = group {
        count_part(group.actions);
    }
    let action = action_button(ActionButtonConfig {
        label: props.label,
        tip: !in_menu,
        hot: group.map(|group| group.hot),
        children: props.children.into_element(),
        click: Rc::new(move || cx.emit(SidebarGroupActionEvent::Click)),
    });
    let placed = view().flex_shrink_0();
    if group.is_none() || cluster.is_some() {
        return placed.child(action).into_element();
    }
    // 菜单触发器的包裹层排在标题行下面,坐标从它量起
    let (top, end) = if in_menu {
        (-(LABEL - 4.0), ACTION_END - PADDING)
    } else {
        (PADDING + 4.0, ACTION_END)
    };
    placed
        .absolute()
        .top(px(top))
        .style_with(move |style| {
            if layout_rtl() {
                style.left(px(end))
            } else {
                style.right(px(end))
            }
        })
        .child(action)
        .into_element()
}

/// The props of [`SidebarGroupActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupActionsProps {
    /// Up to three actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Several actions sharing one tooltip bubble.
#[component]
pub fn SidebarGroupActions(props: SidebarGroupActionsProps) -> impl IntoElement {
    let group = use_context::<GroupContext>();
    provide_context(GroupCluster);
    let row = tooltip_group().child(
        view()
            .flex_row()
            .items_center()
            .gap(px(ACTION_GAP))
            .child(props.children),
    );
    let placed = view().flex_row().flex_shrink_0().items_center();
    if group.is_none() {
        return placed.child(row);
    }
    placed
        .absolute()
        .top(px(PADDING))
        .h(px(LABEL))
        .style_with(move |style| {
            if layout_rtl() {
                style.left(px(ACTION_END))
            } else {
                style.right(px(ACTION_END))
            }
        })
        .child(row)
}

/// The props of [`SidebarInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarInputProps {
    /// Controlled text.
    pub value: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Accessible name.
    pub label: Prop<Option<SharedString>>,
    /// Icon inside the start of the field.
    pub icon: Prop<Option<Slot>>,
    /// Key caps shown at the end while the field is hovered or focused. Display only.
    pub shortcut: Prop<Option<SharedString>>,
}

/// The events of a [`SidebarInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarInputEvent {
    /// The text changed.
    ValueChange(SharedString),
}

/// A quiet text field sized to the menu rows.
#[component]
pub fn SidebarInput(
    props: SidebarInputProps,
    cx: Scope<SidebarInputEvent>,
) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let hovered = signal(false);
    let focused = signal(false);
    let field = element_ref();
    let icon = props.icon;
    let keys = props.shortcut;
    let height = || match current_size() {
        Size::Default => 32.0,
        Size::Compact => 28.0,
    };
    let editor = input()
        .element_ref(&field)
        .flex_1()
        .min_w(px(0.0))
        .h(move || -> Length { px(height()).into() })
        .style_with(move |style| {
            let start = if icon.get().is_some() { 32.0 } else { 12.0 };
            let end = if keys.get().is_some() { 48.0 } else { 12.0 };
            if layout_rtl() {
                style.pr(px(start)).pl(px(end))
            } else {
                style.pl(px(start)).pr(px(end))
            }
        })
        .value(move || value.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .auto_correct(false)
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .label(props.label.get_untracked().unwrap_or_default())
        .on_change(move |next: &str| {
            let next = SharedString::from(next.to_owned());
            if props.value.get_untracked().is_none() {
                own.set(next.clone());
            }
            cx.emit(SidebarInputEvent::ValueChange(next));
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false));
    let ring = view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::None)
        .rounded(radius(|r| r.control))
        .style_with(move |style| {
            let palette = palette();
            let keyboard = focused.get() && input_modality() == Some(InputModality::Keyboard);
            let tint = if keyboard {
                Some(palette.focus_ring)
            } else if focused.get() || hovered.get() {
                Some(palette.border)
            } else {
                None
            };
            match tint {
                Some(tint) => style
                    .outline(px(1.0))
                    .outline_color(rgba(tint))
                    .outline_offset(px(0.0)),
                None => style,
            }
        });
    let caps = {
        let mac = shortcut_mac();
        move || keys.get().map(|key| group_caps(&Keys::Text(key), mac()))
    };
    let hint = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .flex_row()
        .items_center()
        .pointer_events(PointerEvents::None)
        .style_with(move |style| {
            let shown = hovered.get() || focused.get();
            let style = style.opacity(if shown { 1.0 } else { 0.0 });
            if layout_rtl() {
                style.left(px(8.0))
            } else {
                style.right(px(8.0))
            }
        })
        .child(dynamic(move || {
            caps().map(|caps| keycaps(move || caps.clone(), || KbdTone::Default))
        }));
    view()
        .relative()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .w_full()
        .rounded(radius(|r| r.control))
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if focused.get() {
                palette.surface(3)
            } else if hovered.get() {
                faded(palette.muted, 0.5)
            } else {
                0
            })
            .into()
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .focusable(false)
        .on_press(move |_: &PressEvent| field.focus())
        .child(typed(editor, TextRole::Body, Weight::NORMAL))
        .child(when(
            move || icon.get().is_some(),
            move || {
                icon_size_scope(icon_side);
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .style_with(|style| {
                        if layout_rtl() {
                            style.right(px(8.0))
                        } else {
                            style.left(px(8.0))
                        }
                    })
                    .text_color(color(|p| p.muted_foreground))
                    .child(icon.place(|place| place.flex_shrink_0()))
            },
        ))
        .child(hint)
        .child(ring)
}
