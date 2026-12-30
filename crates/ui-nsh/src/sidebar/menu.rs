//! 菜单:`SidebarMenu` 的整组高亮、每层一块选中底、移动的焦点环与单一 Tab 停靠点;行、
//! 行尾动作与徽标、子菜单、骨架。

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::{Animation, Child, Timing, layout_rtl, open_url};
use nsh_core::prelude::*;
use nsh_core::{AccessibilityCurrent, TransformKind};
use nsh_core::platform::InputModality;

use super::group::CollapseBody;
use crate::button::{ButtonSlot, Popup};
use crate::menu::{FillRow, track_count};
use crate::field::faded;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, icon_size_scope, stroke_scope};
use crate::primitives::{
    Group, Highlight, Indicator, IndicatorShape, Roving, Tier, collapse_kept, fade, group,
    highlight, indicator, roving, travel,
};
use crate::theme::{
    RadiusStyle, Size, color, config, current_size, palette, radius, reduced_motion, scope_size,
};
use crate::tokens::{self, FontWeight as Weight};
use crate::tooltip::{tooltip, tooltip_group};
use crate::typography::{TextRole, type_role, typed};

const ROW_GAP: f32 = 2.0;
const ACTION: f32 = 24.0;
const ACTION_GAP: f32 = 4.0;
/// 动作离行尾的距离;有徽标时让到徽标左边。
const ACTION_END: f32 = 6.0;
const ACTION_END_BADGED: f32 = 34.0;
const LIT_STROKE: f32 = 2.0;
const DIMMED: f32 = 0.5;
/// 禁用状态点的底色比例。
const DOT_IDLE: f32 = 0.5;
const DOT_LIT: f32 = 0.6;
/// 骨架文字条的最大宽度按行号循环。
const SKELETON_WIDTHS: [f32; 5] = [0.62, 0.74, 0.55, 0.82, 0.68];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SidebarStatus {
    Active,
    Unread,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SidebarDot {
    Filled,
    Ring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarButtonVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarSubSize {
    #[default]
    Md,
    Sm,
}

/// 图标边长。
pub(crate) fn icon_side() -> f32 {
    match current_size() {
        Size::Default => 16.0,
        Size::Compact => 14.0,
    }
}

fn row_height() -> f32 {
    match current_size() {
        Size::Default => 32.0,
        Size::Compact => 28.0,
    }
}

fn sub_row_height() -> f32 {
    match current_size() {
        Size::Default => 28.0,
        Size::Compact => 24.0,
    }
}

/// 整棵菜单树(子行也在内)共用的高亮、焦点环与行登记。
#[derive(Clone)]
struct Tree {
    group: Group,
    hover: Highlight,
    roving: Roving,
    rows: Stored<BTreeMap<usize, Row>>,
    /// 登记的行增减时加一,排序与停靠点据此重算。
    version: Signal<u32>,
    next: Stored<usize>,
    /// 方向键正在移过去的行:移焦点前它得先可聚焦。
    moving: Signal<Option<usize>>,
    /// 各层的选中指示器。
    indicators: Stored<BTreeMap<usize, Indicator>>,
}

#[derive(Clone)]
struct Row {
    node: ElementRef,
    /// 等同按一下这一行。
    press: Rc<dyn Fn()>,
    level: usize,
    active: Memo<bool>,
    usable: Memo<bool>,
}

/// 一层菜单:根菜单或某个子菜单。
#[derive(Clone, Copy)]
struct Level {
    id: usize,
    /// 所在的子菜单链都展开着。
    visible: Memo<bool>,
    /// 这一层已经放置的行数,骨架宽度按它取。
    items: Stored<usize>,
}

impl Tree {
    /// 可用的行,按画出的位置从上到下。
    fn ordered(&self) -> Vec<usize> {
        self.version.get();
        let mut order: Vec<(f32, usize)> = self.rows.with(|rows| {
            rows.iter()
                .filter(|(_, row)| row.usable.get())
                .map(|(&id, _)| (self.group.rect(id).map_or(0.0, |rect| rect.y), id))
                .collect()
        });
        order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        order.into_iter().map(|(_, id)| id).collect()
    }

    /// Tab 停靠点:当前行都停;没有当前行时首行。
    fn stops(&self, id: usize) -> bool {
        if let Some(moving) = self.moving.get() {
            return moving == id;
        }
        let order = self.ordered();
        let current = self.rows.with(|rows| {
            order
                .iter()
                .any(|at| rows.get(at).is_some_and(|row| row.active.get()))
        });
        if current {
            self.rows
                .with(|rows| rows.get(&id).is_some_and(|row| row.active.get()))
        } else {
            order.first() == Some(&id)
        }
    }

    fn move_focus(&self, from: usize, key: &str) -> bool {
        let rtl = layout_rtl();
        let delta = match key {
            "ArrowUp" => Some(-1),
            "ArrowDown" => Some(1),
            "ArrowLeft" => Some(if rtl { 1 } else { -1 }),
            "ArrowRight" => Some(if rtl { -1 } else { 1 }),
            "Home" | "End" => None,
            _ => return false,
        };
        let order = untracked(|| self.ordered());
        let target = match delta {
            None if key == "Home" => order.first().copied(),
            None => order.last().copied(),
            Some(delta) => order.iter().position(|&at| at == from).and_then(|at| {
                let count = order.len() as isize;
                order
                    .get((at as isize + delta).rem_euclid(count) as usize)
                    .copied()
            }),
        };
        if let Some(target) = target
            && let Some(node) = self.rows.with(|rows| rows.get(&target).map(|row| row.node))
        {
            self.moving.set(Some(target));
            node.focus();
        }
        true
    }

    /// 一层的选中指示器;选中项是这层里第一个当前行。
    fn level_indicator(&self, level: Level) {
        let tree = self.clone();
        let layer = indicator(
            self.group.clone(),
            move || {
                tree.version.get();
                if !level.visible.get() {
                    return None;
                }
                tree.rows.with(|rows| {
                    rows.iter()
                        .find(|(_, row)| row.level == level.id && row.active.get())
                        .map(|(&id, _)| id)
                })
            },
            IndicatorShape::Fill,
        );
        self.indicators
            .with(|indicators| indicators.insert(level.id, layer));
        let (indicators, version) = (self.indicators, self.version);
        version.update(|v| *v += 1);
        cleanup(move || {
            indicators.try_with(|indicators| indicators.remove(&level.id));
        });
    }
}

/// The props of [`SidebarMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuProps {
    /// Pins the rows to one size step.
    pub size: Prop<Option<Size>>,
    /// Draws the travelling keyboard ring; off, keyboard focus moves only the hover fill.
    #[prop(default = true)]
    pub focus_ring: Prop<bool>,
    /// Menu items.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A list of rows sharing one hover highlight, selection fill and focus ring.
#[component]
pub fn SidebarMenu(props: SidebarMenuProps) -> impl IntoElement {
    let body = CollapseBody::take();
    let _ = scope_size(move || props.size.get());
    let group = group();
    let hover = highlight(group.clone()).over_selected();
    let roving = roving(group.clone());
    roving.light(hover.clone());
    let tree = Tree {
        group: group.clone(),
        hover: hover.clone(),
        roving: roving.clone(),
        rows: stored(BTreeMap::new()),
        version: signal(0),
        next: stored(0),
        moving: signal(None),
        indicators: stored(BTreeMap::new()),
    };
    let level = Level {
        id: 0,
        visible: computed(|| true),
        items: stored(0),
    };
    tree.level_indicator(level);
    provide_context(tree.clone());
    provide_context(level);
    // 焦点离开整组:停靠点回到当前行
    {
        let (roving, moving) = (roving.clone(), tree.moving);
        effect(move || {
            if roving.focused().is_none() {
                untracked(|| moving.set(None));
            }
        });
    }
    if let Some(content) = use_context::<super::group::ContentScroll>() {
        content.follow(hover.clone());
    }
    // 弹层开着时高亮冻结:遮挡层盖住后不会再有移动事件
    let (indicators, version) = (tree.indicators, tree.version);
    let layers = dynamic(move || {
        version.get();
        indicators.with(|all| {
            all.values()
                .map(|layer| {
                    layer
                        .follower_view()
                        .bg(color(|p| p.active))
                        .rounded(radius(|r| r.item))
                        .into_element()
                })
                .collect::<Vec<_>>()
        })
    });
    let ring = {
        let roving = roving.clone();
        when(
            move || props.focus_ring.get(),
            move || roving.ring_view(),
        )
    };
    let activate = tree.rows;
    let menu = hover
        .attach(view(), move |id| {
            // 点在缝里:触发亮着的行
            let press = activate.with(|rows| rows.get(&id).map(|row| row.press.clone()));
            if let Some(press) = press {
                press();
            }
        })
        // 点缝隙的 `on_press` 不该让整组成为停靠点
        .focusable(false)
        .relative()
        .flex_col()
        .min_w(px(0.0))
        .select_none()
        .child(layers)
        .child(hover.layer())
        .child(
            view()
                .flex_col()
                .gap(px(ROW_GAP))
                .min_w(px(0.0))
                .children_each(props.children, |child, _| child.into_element()),
        )
        .child(ring);
    CollapseBody::wrap(body, menu)
}

/// 一行的尾部:徽标、动作与展开状态,决定留白与摆位。
#[derive(Clone, Copy)]
struct ItemContext {
    /// 父行带展开箭头:行尾留白固定。
    chevron: Signal<bool>,
    /// 箭头的开合,行按钮据此报给辅助功能。
    expanded: Signal<Option<bool>>,
    sub: bool,
    /// 在本层里的行号。
    index: usize,
    height: Signal<f32>,
    badges: Signal<u32>,
    /// 常显与悬停才显的动作数。
    actions: Signal<(u32, u32)>,
    current: Signal<bool>,
    /// 行按钮亮着或有键盘焦点。
    lit: Signal<bool>,
    /// 指针停在某个动作上或焦点在动作里。
    hot: Signal<u32>,
    /// 行尾动作里开着的菜单数。
    open_menus: Signal<u32>,
}

impl ItemContext {
    fn new(sub: bool) -> Self {
        let index = use_context::<Level>().map_or(0, |level| {
            level.items.with(|count| {
                *count += 1;
                *count - 1
            })
        });
        Self {
            chevron: signal(false),
            expanded: signal(None),
            sub,
            index,
            height: signal(if sub { 28.0 } else { 32.0 }),
            badges: signal(0),
            actions: signal((0, 0)),
            current: signal(false),
            lit: signal(false),
            hot: signal(0),
            open_menus: signal(0),
        }
    }

    /// 悬停才显的动作此刻是否亮着。
    fn revealed(&self) -> bool {
        self.lit.get() || self.hot.get() > 0 || self.open_menus.get() > 0
    }

    /// 行尾留白,按实际内容算。
    fn padding_end(&self) -> f32 {
        if !self.sub && self.chevron.get() {
            return 8.0;
        }
        let (fixed, hover) = self.actions.get();
        let count = fixed + if self.revealed() { hover } else { 0 };
        let actions = if count == 0 {
            0.0
        } else {
            count as f32 * ACTION + (count - 1) as f32 * ACTION_GAP
        };
        match (self.badges.get() > 0, count) {
            (false, 0) => 8.0,
            (false, _) => ACTION_END + actions + 4.0,
            (true, 0) => 36.0,
            (true, _) => 8.0 + ACTION + 4.0 + actions + 4.0,
        }
    }
}

fn item(sub: bool, children: Prop<Children>) -> impl IntoElement {
    let context = ItemContext::new(sub);
    provide_context(context);
    provide_context(FillRow);
    view()
        .relative()
        .flex_col()
        .min_w(px(0.0))
        .child(children)
}

/// The props of [`SidebarMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuItemProps {
    /// A button with its badge, actions and sub-menu.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row of a menu with everything that belongs to it.
#[component]
pub fn SidebarMenuItem(props: SidebarMenuItemProps) -> impl IntoElement {
    item(false, props.children)
}

/// The props of [`SidebarMenuSubItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuSubItemProps {
    /// A sub button with its badge and actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row of a sub-menu.
#[component]
pub fn SidebarMenuSubItem(props: SidebarMenuSubItemProps) -> impl IntoElement {
    item(true, props.children)
}

/// The props of [`SidebarMenuButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuButtonProps {
    /// Marks the current row.
    #[prop(default)]
    pub is_active: Prop<bool>,
    /// Leading icon; its stroke thickens while the row is lit.
    pub icon: Prop<Option<Slot>>,
    /// Status dot in place of an icon. Active also marks the row current.
    pub status: Prop<Option<SidebarStatus>>,
    /// Visual-only dot that overrides the one from status.
    pub dot: Prop<Option<SidebarDot>>,
    /// Row height: 32, 28 or 48; default follows the size setting.
    #[prop(default)]
    pub size: Prop<SidebarButtonSize>,
    /// Outlined row for standalone use.
    #[prop(default)]
    pub variant: Prop<SidebarButtonVariant>,
    /// Dimmed and skipped by hover and keyboard.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label and trailing elements.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarMenuButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarMenuButtonEvent {
    /// Click, Enter or Space.
    Click,
}

/// A menu row.
#[component]
pub fn SidebarMenuButton(
    props: SidebarMenuButtonProps,
    cx: Scope<SidebarMenuButtonEvent>,
) -> impl IntoElement {
    let current = computed(move || {
        props.is_active.get() || props.status.get() == Some(SidebarStatus::Active)
    });
    let size = props.size;
    row(RowConfig {
        current,
        height: computed(move || match size.get() {
            SidebarButtonSize::Default => row_height(),
            SidebarButtonSize::Sm => 28.0,
            SidebarButtonSize::Lg => 48.0,
        }),
        small: computed(move || size.get() == SidebarButtonSize::Sm),
        outline: computed(move || props.variant.get() == SidebarButtonVariant::Outline),
        disabled: props.disabled,
        icon: props.icon,
        dot: computed(move || {
            props.dot.get().or(match props.status.get() {
                Some(SidebarStatus::Active | SidebarStatus::Unread) => Some(SidebarDot::Filled),
                Some(SidebarStatus::Idle) => Some(SidebarDot::Ring),
                None => None,
            })
        }),
        unread: computed(move || props.status.get() == Some(SidebarStatus::Unread)),
        link: false,
        children: props.children,
        activate: Rc::new(move || cx.emit(SidebarMenuButtonEvent::Click)),
    })
}

/// The props of [`SidebarMenuSubButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuSubButtonProps {
    /// Link target. A `#` fragment is left to `onClick`.
    pub href: Prop<Option<SharedString>>,
    /// Row height: 24 or 28.
    #[prop(default)]
    pub size: Prop<SidebarSubSize>,
    /// Leading icon.
    pub icon: Prop<Option<Slot>>,
    /// Marks the current page.
    #[prop(default)]
    pub is_active: Prop<bool>,
    /// Label.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarMenuSubButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarMenuSubButtonEvent {
    /// Click, Enter or Space.
    Click,
}

/// A row of a sub-menu.
#[component]
pub fn SidebarMenuSubButton(
    props: SidebarMenuSubButtonProps,
    cx: Scope<SidebarMenuSubButtonEvent>,
) -> impl IntoElement {
    let size = props.size;
    let href = props.href;
    row(RowConfig {
        current: computed(move || props.is_active.get()),
        height: computed(move || match size.get() {
            SidebarSubSize::Md => sub_row_height(),
            SidebarSubSize::Sm => 24.0,
        }),
        small: computed(move || size.get() == SidebarSubSize::Sm),
        outline: computed(|| false),
        disabled: Prop::from(false),
        icon: props.icon,
        dot: computed(|| None),
        unread: computed(|| false),
        link: href.get_untracked().is_some(),
        children: props.children,
        activate: Rc::new(move || {
            cx.emit(SidebarMenuSubButtonEvent::Click);
            if let Some(href) = href.get_untracked().filter(|href| !href.starts_with('#')) {
                drop(open_url(href.to_string()));
            }
        }),
    })
}

struct RowConfig {
    current: Memo<bool>,
    height: Memo<f32>,
    small: Memo<bool>,
    outline: Memo<bool>,
    disabled: Prop<bool>,
    icon: Prop<Option<Slot>>,
    dot: Memo<Option<SidebarDot>>,
    unread: Memo<bool>,
    link: bool,
    children: Prop<Children>,
    activate: Rc<dyn Fn()>,
}

fn row(config: RowConfig) -> AnyElement {
    let RowConfig {
        current,
        height,
        small,
        outline,
        disabled,
        icon,
        dot,
        unread,
        link,
        children,
        activate,
    } = config;
    let slot = use_context::<ButtonSlot>();
    if slot.is_some() {
        provide_context(ButtonSlot::default());
    }
    let slot = slot.unwrap_or_default();
    let tree = use_context::<Tree>().expect("菜单行要放在 <SidebarMenu> 里");
    let level = use_context::<Level>().expect("菜单行要放在 <SidebarMenu> 里");
    let item = use_context::<ItemContext>().unwrap_or_else(|| ItemContext::new(false));
    let workspace = use_context::<super::extras::WorkspaceRow>();
    let id = tree.next.with(|next| {
        *next += 1;
        *next
    });
    let usable = computed(move || !disabled.get() && level.visible.get());
    let entry = tree
        .group
        .item(id, move || !usable.get(), move || current.get());
    let node = slot.anchor.unwrap_or_else(element_ref);
    let press: Rc<dyn Fn()> = {
        let (click, outer) = (activate, slot.on_press);
        Rc::new(move || {
            if !disabled.get_untracked() {
                click();
                outer.iter().for_each(|handler| handler());
            }
        })
    };
    tree.rows.with(|rows| {
        rows.insert(
            id,
            Row {
                node,
                press: press.clone(),
                level: level.id,
                active: current,
                usable,
            },
        )
    });
    tree.version.update(|v| *v += 1);
    tree.roving.register(id, node);
    {
        let (rows, version) = (tree.rows, tree.version);
        cleanup(move || {
            if rows.try_with(|rows| rows.remove(&id)).is_some() {
                version.update(|v| *v += 1);
            }
        });
    }
    effect(move || item.current.set(current.get()));
    effect(move || item.height.set(height.get()));

    let expanded = slot.expanded.clone();
    let own_open = computed(move || expanded.as_ref().is_some_and(|open| open()));
    // 自己的菜单开着时高亮停在本行
    {
        let hover = tree.hover.clone();
        let held = Cell::new(false);
        let open_menus = item.open_menus;
        effect(move || {
            let open = own_open.get() || open_menus.get() > 0;
            untracked(|| {
                if open {
                    held.set(true);
                    hover.set(Some(id));
                } else if held.replace(false) {
                    hover.set(None);
                }
            });
        });
    }
    let focused = {
        let roving = tree.roving.clone();
        computed(move || {
            roving.focused() == Some(id) && input_modality() == Some(InputModality::Keyboard)
        })
    };
    let lit = {
        let hover = tree.hover.clone();
        computed(move || usable.get() && (hover.active() == Some(id) || own_open.get()))
    };
    effect(move || item.lit.set(lit.get() || focused.get()));
    let bright = computed(move || current.get() || lit.get() || focused.get());

    let stroke = stroke_scope();
    effect(move || {
        let width = if bright.get() { LIT_STROKE } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    icon_size_scope(icon_side);

    let stops = {
        let tree = tree.clone();
        computed(move || usable.get() && tree.stops(id))
    };
    let keys = tree.clone();
    let has_popup = slot.popup.is_some();
    let popup_state = slot.expanded;
    let mut row = view()
        .element_ref(&node)
        .relative()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .min_w(px(0.0))
        .h(move || -> Length { px(height.get()).into() })
        .rounded(radius(|r| r.item))
        .cursor(move || {
            if disabled.get() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .style_with(move |style| {
            let start = if workspace.is_some() { 32.0 } else { 8.0 };
            let end = item.padding_end();
            if layout_rtl() {
                style.pr(px(start)).pl(px(end))
            } else {
                style.pl(px(start)).pr(px(end))
            }
        })
        .style_when(move || disabled.get(), |style| style.opacity(DIMMED))
        .style_when(
            move || outline.get(),
            |style| style.bg(rgba(palette().background)),
        )
        .text_size(move || -> Length {
            px(if small.get() {
                12.0
            } else {
                type_role(TextRole::Body).size
            })
            .into()
        })
        .line_height(move || -> nsh_core::LineHeight {
            px(if small.get() {
                18.0
            } else {
                type_role(TextRole::Body).line_height
            })
            .into()
        })
        .style_with(move |style| {
            style.font_weight(FontWeight(if current.get() {
                Weight::SEMIBOLD.wght as u16
            } else {
                Weight::NORMAL.wght as u16
            }))
        })
        .font_variation_settings(move || {
            let weight = if current.get() || workspace.is_some() {
                Weight::SEMIBOLD
            } else {
                Weight::NORMAL
            };
            SharedString::from(format!("\"wght\" {}, \"opsz\" {}", weight.wght, weight.opsz))
        })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if bright.get() || workspace.is_some() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .role(if link {
            AccessibilityRole::Link
        } else {
            AccessibilityRole::Button
        })
        .accessibility_state(move || AccessibilityState {
            disabled: disabled.get(),
            expanded: popup_state
                .as_ref()
                .map(|open| open())
                .or_else(|| item.expanded.get()),
            has_popup,
            current: current.get().then_some(AccessibilityCurrent::Page),
            ..AccessibilityState::default()
        })
        .disabled(move || disabled.get())
        .focusable(move || stops.get())
        .on_press(move |_: &PressEvent| press());
    for handler in slot.on_press_down {
        row = row.on_press_down(move |_: &PressEvent| {
            if !disabled.get_untracked() {
                handler();
            }
        });
    }
    if let Some(description) = slot.description {
        row = row.accessibility_description(move || description());
    } else {
        row = row.accessibility_description(move || {
            SharedString::from(if unread.get() { "unread" } else { "" })
        });
    }
    let roving = tree.roving.clone();
    let owner = nsh_core::element::Owner::current();
    let focus_handlers: Rc<[_]> = slot.on_focus.into();
    let blur_handlers = focus_handlers.clone();
    let blurred = roving.clone();
    row = row
        .on_focus(move |_: &()| {
            roving.has_focus(id);
            focus_handlers.iter().for_each(|handler| handler(true));
        })
        .on_blur(move |_: &()| {
            blurred.lost_focus(id, &owner);
            blur_handlers.iter().for_each(|handler| handler(false));
        })
        .on_key_down(move |event: &KeyEvent| {
            let modifiers = event.modifiers;
            if !(modifiers.alt || modifiers.ctrl || modifiers.cmd || modifiers.shift) {
                keys.move_focus(id, &event.key);
            }
        });
    for handler in slot.on_key_down {
        row = row.on_key_down(move |event: &KeyEvent| handler(event));
    }

    // 自身底色盖住整组的悬停与选中底
    if outline.get_untracked() {
        row = row.child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .border_1()
                .border_color(color(|p| p.border))
                .rounded(radius(|r| r.item)),
        );
    }
    let leading = when(
        move || icon.get().is_some() || dot.get().is_some(),
        move || {
            view()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w(move || -> Length { px(icon_side()).into() })
                .h(move || -> Length { px(icon_side()).into() })
                .child(dynamic(move || {
                    if icon.get().is_some() {
                        view()
                            .items_center()
                            .justify_center()
                            .child(icon.place(|place| place.flex_shrink_0()))
                            .into_element()
                    } else {
                        dot_view(dot, bright).into_element()
                    }
                }))
        },
    );
    let narrow = workspace.map(|workspace| workspace.narrow);
    row = row.child(leading).children_each(children, move |child, _| {
        labelled(child, narrow)
    });
    entry
        .attach(view().flex_col().w_full().min_w(px(0.0)))
        .child(row)
        .into_element()
}

/// 文字归到可截断的标签里,其余元素保持原样。
fn labelled(child: Child, narrow: Option<Signal<bool>>) -> AnyElement {
    if child.is_text() {
        view()
            .flex_1()
            .min_w(px(0.0))
            .child(text("").truncate().child(child))
            .into_element()
    } else {
        view()
            .flex_shrink_0()
            .when(true, |view| match narrow {
                Some(narrow) => view.style_when(move || narrow.get(), |style| style.hidden()),
                None => view,
            })
            .child(child)
            .into_element()
    }
}

fn dot_view(dot: Memo<Option<SidebarDot>>, lit: Memo<bool>) -> impl IntoElement {
    let tint = move || {
        let palette = palette();
        rgba(if lit.get() {
            faded(palette.foreground, DOT_LIT)
        } else {
            faded(palette.muted_foreground, DOT_IDLE)
        })
    };
    view()
        .w(px(8.0))
        .h(px(8.0))
        .rounded_full()
        .bg(move || -> AdaptiveColor {
            if dot.get() == Some(SidebarDot::Filled) {
                tint().into()
            } else {
                rgba(0).into()
            }
        })
        .border_1()
        .border_color(move || -> AdaptiveColor {
            if dot.get() == Some(SidebarDot::Ring) {
                tint().into()
            } else {
                rgba(0).into()
            }
        })
}

/// The props of [`SidebarRowChevron`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarRowChevronProps {
    /// Turns the arrow down and hides it while the row is at rest. Unset for a fixed icon.
    pub open: Prop<Option<bool>>,
    /// Replaces the arrow.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The arrow at the end of a parent row.
#[component]
pub fn SidebarRowChevron(props: SidebarRowChevronProps) -> impl IntoElement {
    let item = use_context::<ItemContext>();
    let open = props.open;
    if let Some(item) = item {
        item.chevron.set(true);
        effect(move || item.expanded.set(open.get()));
        cleanup(move || {
            if item.chevron.try_get().is_some() {
                item.chevron.set(false);
                item.expanded.set(None);
            }
        });
    }
    let angle = Rc::new(animated_value(0.0));
    let first = stored(true);
    effect({
        let angle = angle.clone();
        move || {
            let to = if open.get() == Some(true) { 90.0 } else { 0.0 };
            untracked(|| {
                if first.with(|first| std::mem::replace(first, false)) {
                    angle.set(to);
                } else {
                    travel(&angle, to, Tier::Fast);
                }
            });
        }
    });
    let custom = !props.children.get_untracked().is_empty();
    let content = if custom {
        view().child(props.children)
    } else {
        view().child(glyph(Glyph::ChevronRight))
    };
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px(ACTION))
        .h(px(ACTION))
        .accessibility_elements_hidden(true)
        .opacity(move || {
            if open.get() == Some(true) && !item.is_some_and(|item| item.lit.get()) {
                0.0_f32
            } else {
                1.0
            }
        })
        .style_with(|style| {
            if layout_rtl() {
                style.relative().left(px(-2.0)).scale_x(-1.0)
            } else {
                style.relative().left(px(2.0))
            }
        })
        .child(content.bind_transform(TransformKind::Rotate, &*angle))
}

/// The props of [`SidebarMenuAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuActionProps {
    /// Hidden until its row is hovered or focused.
    #[prop(default)]
    pub show_on_hover: Prop<bool>,
    /// Accessible name, also shown as a tooltip unless it opens a menu.
    pub label: Prop<Option<SharedString>>,
    /// Icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarMenuAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarMenuActionEvent {
    /// Press; the row is not triggered.
    Click,
}

/// 一簇行尾动作。
#[derive(Clone, Copy)]
struct Cluster {
    show_on_hover: Prop<bool>,
}

/// A 24px icon button at the end of a row.
#[component]
pub fn SidebarMenuAction(
    props: SidebarMenuActionProps,
    cx: Scope<SidebarMenuActionEvent>,
) -> impl IntoElement {
    let item = use_context::<ItemContext>().expect("SidebarMenuAction 要放在菜单项里");
    let cluster = use_context::<Cluster>();
    let slot = use_context::<ButtonSlot>();
    let in_menu = slot
        .as_ref()
        .is_some_and(|slot| slot.popup == Some(Popup::Menu));
    let hover_only = computed(move || {
        props.show_on_hover.get()
            || cluster.is_some_and(|cluster| cluster.show_on_hover.get())
    });
    // 登记数量,行据此让位
    let counted = stored((0_u32, 0_u32));
    effect(move || {
        let next = if hover_only.get() { (0, 1) } else { (1, 0) };
        let before = counted.with(|counted| std::mem::replace(counted, next));
        untracked(|| {
            item.actions.update(|actions| {
                actions.0 = actions.0 + next.0 - before.0;
                actions.1 = actions.1 + next.1 - before.1;
            });
        });
    });
    cleanup(move || {
        let before = counted.try_with(|counted| *counted).unwrap_or_default();
        if item.actions.try_get().is_some() {
            item.actions.update(|actions| {
                actions.0 = actions.0.saturating_sub(before.0);
                actions.1 = actions.1.saturating_sub(before.1);
            });
        }
    });
    if let Some(expanded) = slot.and_then(|slot| slot.expanded) {
        track_count(item.open_menus, computed(move || expanded()));
    }
    let shown = computed(move || !hover_only.get() || item.revealed());
    let action = action_button(ActionButtonConfig {
        label: props.label,
        tip: !in_menu,
        hot: Some(item.hot),
        children: props.children.into_element(),
        click: Rc::new(move || cx.emit(SidebarMenuActionEvent::Click)),
    });
    let placed = view()
        .flex_shrink_0()
        .opacity(move || if shown.get() { 1.0_f32 } else { 0.0 })
        .pointer_events(move || {
            if shown.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        });
    if cluster.is_some() {
        return placed.child(action).into_element();
    }
    // 菜单触发器的包裹层排在行按钮下面,偏移从行底往回量
    place_end(placed, item, ACTION, in_menu)
        .child(action)
        .into_element()
}

/// 绝对定位到行尾:垂直居中,有徽标时让到它左边。
fn place_end(view: View, item: ItemContext, height: f32, below_row: bool) -> View {
    view.absolute().style_with(move |style| {
        let row = item.height.get();
        let top = (row - height) / 2.0 - if below_row { row } else { 0.0 };
        let end = if item.badges.get() > 0 {
            ACTION_END_BADGED
        } else {
            ACTION_END
        };
        let style = style.top(px(top));
        if layout_rtl() {
            style.left(px(end))
        } else {
            style.right(px(end))
        }
    })
}

pub(super) struct ActionButtonConfig {
    pub label: Prop<Option<SharedString>>,
    /// 有下拉菜单的动作不挂 tooltip。
    pub tip: bool,
    pub hot: Option<Signal<u32>>,
    pub children: AnyElement,
    pub click: Rc<dyn Fn()>,
}

/// 分区与行内的 24px 动作按钮,带名称的同时带 tooltip。
pub(super) fn action_button(config: ActionButtonConfig) -> AnyElement {
    let ActionButtonConfig {
        label,
        tip,
        hot,
        children,
        click,
    } = config;
    let core = sidebar_action_core()
        .label(label)
        .on_click(move || click())
        .child(children);
    let core = match hot {
        Some(hot) => {
            provide_context(Hot(hot));
            core
        }
        None => core,
    };
    if tip && label.get_untracked().is_some() {
        tooltip()
            .content(move || label.get().unwrap_or_default())
            .child(core)
            .into_element()
    } else {
        core.into_element()
    }
}

#[derive(Clone, Copy)]
struct Hot(Signal<u32>);

/// The props of [`SidebarActionCore`].
#[derive(Debug, Clone, PartialEq, Props)]
pub(crate) struct SidebarActionCoreProps {
    /// Accessible name.
    pub label: Prop<Option<SharedString>>,
    /// Icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarActionCore`].
#[derive(Debug, Clone, PartialEq, Event)]
pub(crate) enum SidebarActionCoreEvent {
    /// Press.
    Click,
}

/// 动作按钮本体:接住外层触发器(菜单、tooltip)交下来的行为。
#[component]
pub(crate) fn SidebarActionCore(
    props: SidebarActionCoreProps,
    cx: Scope<SidebarActionCoreEvent>,
) -> impl IntoElement {
    let slot = use_context::<ButtonSlot>();
    if slot.is_some() {
        provide_context(ButtonSlot::default());
    }
    let slot = slot.unwrap_or_default();
    let hovered = signal(false);
    let focused = signal(false);
    let expanded = slot.expanded;
    let popup_state = expanded.clone();
    let lit = computed(move || hovered.get() || expanded.as_ref().is_some_and(|open| open()));
    if let Some(Hot(hot)) = use_context::<Hot>() {
        track_count(hot, computed(move || lit.get() || focused.get()));
    }
    let stroke = stroke_scope();
    effect(move || {
        let width = if lit.get() { LIT_STROKE } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    icon_size_scope(icon_side);
    let node = slot.anchor.unwrap_or_else(element_ref);
    let has_popup = slot.popup.is_some();
    let on_hover: Rc<[_]> = slot.on_hover.into();
    let leave_hover = on_hover.clone();
    let on_focus: Rc<[_]> = slot.on_focus.into();
    let blur = on_focus.clone();
    let mut root = view()
        .element_ref(&node)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px(ACTION))
        .h(px(ACTION))
        .rounded(radius(|r| r.item))
        .cursor(Cursor::Pointer)
        .bg(move || -> AdaptiveColor { rgba(if lit.get() { palette().hover } else { 0 }).into() })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if lit.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .role(AccessibilityRole::Button)
        .accessibility_state(move || AccessibilityState {
            expanded: popup_state.as_ref().map(|open| open()),
            has_popup,
            ..AccessibilityState::default()
        })
        .optional_label(props.label)
        .focusable(true)
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        })
        .on_press(move |_: &PressEvent| cx.emit(SidebarActionCoreEvent::Click))
        .on_mouse_enter(move |_: &MouseEvent| {
            hovered.set(true);
            on_hover.iter().for_each(|handler| handler(true));
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            leave_hover.iter().for_each(|handler| handler(false));
        })
        .on_focus(move |_: &()| {
            focused.set(true);
            on_focus.iter().for_each(|handler| handler(true));
        })
        .on_blur(move |_: &()| {
            focused.set(false);
            blur.iter().for_each(|handler| handler(false));
        });
    for handler in slot.on_press {
        root = root.on_press(move |_: &PressEvent| handler());
    }
    for handler in slot.on_press_down {
        root = root.on_press_down(move |_: &PressEvent| handler());
    }
    for handler in slot.on_key_down {
        root = root.on_key_down(move |event: &KeyEvent| handler(event));
    }
    if let Some(description) = slot.description {
        root = root.accessibility_description(move || description());
    }
    root.child(props.children)
}

/// The props of [`SidebarMenuActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuActionsProps {
    /// Hides the whole cluster until the row is hovered or focused.
    #[prop(default)]
    pub show_on_hover: Prop<bool>,
    /// Two or three actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Several actions sharing one tooltip bubble.
#[component]
pub fn SidebarMenuActions(props: SidebarMenuActionsProps) -> impl IntoElement {
    let item = use_context::<ItemContext>().expect("SidebarMenuActions 要放在菜单项里");
    provide_context(Cluster {
        show_on_hover: props.show_on_hover,
    });
    place_end(view(), item, ACTION, false)
        .flex_row()
        .child(
            tooltip_group().child(
                view()
                    .flex_row()
                    .gap(px(ACTION_GAP))
                    .child(props.children),
            ),
        )
}

/// The props of [`SidebarMenuBadge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuBadgeProps {
    /// Trailing count.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A count at the end of a row.
#[component]
pub fn SidebarMenuBadge(props: SidebarMenuBadgeProps) -> impl IntoElement {
    let item = use_context::<ItemContext>().expect("SidebarMenuBadge 要放在菜单项里");
    item.badges.update(|count| *count += 1);
    cleanup(move || {
        if item.badges.try_get().is_some() {
            item.badges.update(|count| *count = count.saturating_sub(1));
        }
    });
    let current = item.current;
    typed(view(), TextRole::Micro, Weight::NORMAL)
        .absolute()
        .flex_row()
        .items_center()
        .justify_center()
        .min_w(px(20.0))
        .h(px(20.0))
        .px(px(4.0))
        .tabular_nums()
        .pointer_events(PointerEvents::None)
        .style_with(move |style| {
            let top = (item.height.get() - 20.0) / 2.0;
            let style = style.top(px(top));
            if layout_rtl() {
                style.left(px(8.0))
            } else {
                style.right(px(8.0))
            }
        })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if current.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .style_with(move |style| {
            style.font_weight(FontWeight(if current.get() {
                Weight::SEMIBOLD.wght as u16
            } else {
                Weight::NORMAL.wght as u16
            }))
        })
        .children_each(props.children, |child, _| {
            if child.__is_string() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`SidebarMenuSkeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuSkeletonProps {
    /// Adds an icon placeholder.
    #[prop(default)]
    pub show_icon: Prop<bool>,
}

/// A loading row.
#[component]
pub fn SidebarMenuSkeleton(props: SidebarMenuSkeletonProps) -> impl IntoElement {
    let index = use_context::<ItemContext>().map_or(0, |item| item.index);
    let pulse = Rc::new(animated_value(1.0));
    effect({
        let pulse = pulse.clone();
        move || {
            pulse.stop();
            if reduced_motion() {
                pulse.set(1.0);
                return;
            }
            let token = tokens::Timing::LOOP_PULSE;
            let ms = token.duration.as_secs_f32() * 500.0;
            let tokens::Curve::Bezier([x1, y1, x2, y2]) = token.curve else {
                return;
            };
            let timing = Timing::new(ms, Easing::Bezier(x1, y1, x2, y2));
            Animation::sequence([
                Animation::timing(&pulse, 0.5, timing),
                Animation::timing(&pulse, 1.0, timing),
            ])
            .looped(None)
            .start();
        }
    });
    let block = move || {
        view()
            .h(px(16.0))
            .rounded(move || -> Length {
                px(if config().radius == RadiusStyle::Sharp {
                    0.0
                } else {
                    6.0
                })
                .into()
            })
            .bg(color(|p| p.hover))
    };
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || -> Length { px(row_height()).into() })
        .px(px(8.0))
        .accessibility_elements_hidden(true)
        .bind_opacity(&*pulse)
        .child(when(
            move || props.show_icon.get(),
            move || block().w(px(16.0)).flex_shrink_0(),
        ))
        .child(
            view().flex_1().min_w(px(0.0)).child(
                block().w(relative(SKELETON_WIDTHS[index % SKELETON_WIDTHS.len()])),
            ),
        )
}

/// The props of [`SidebarMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuSubProps {
    /// Expands or collapses the sub-menu.
    #[prop(default = true)]
    pub open: Prop<bool>,
    /// Sub items.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Nested rows under an item.
#[component]
pub fn SidebarMenuSub(props: SidebarMenuSubProps) -> impl IntoElement {
    let tree = use_context::<Tree>().expect("SidebarMenuSub 要放在 <SidebarMenu> 里");
    let parent = use_context::<Level>().expect("SidebarMenuSub 要放在 <SidebarMenu> 里");
    let open = props.open;
    let level = Level {
        id: tree.next.with(|next| {
            *next += 1;
            *next
        }),
        visible: computed(move || parent.visible.get() && open.get()),
        items: stored(0),
    };
    tree.level_indicator(level);
    provide_context(level);
    let children = props.children;
    collapse_kept(
        Tier::Moderate,
        move || open.get(),
        move || {
            view()
                .flex_col()
                .gap(px(ROW_GAP))
                .min_w(px(0.0))
                .pt(px(ROW_GAP))
                .style_with(|style| {
                    let style = style.border_color(rgba(palette().border));
                    if layout_rtl() {
                        style.mr(px(15.0)).pr(px(8.0)).border_r_1()
                    } else {
                        style.ml(px(15.0)).pl(px(8.0)).border_l_1()
                    }
                })
                .children_each(children, |child, _| child.into_element())
        },
    )
}
