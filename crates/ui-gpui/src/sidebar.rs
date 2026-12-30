//! `SidebarProvider` / `Sidebar` / `SidebarInset` 与菜单部件。手感记录见
//! `components/sidebar/craft.md`。
//!
//! ```ignore
//! SidebarProvider::new("app")
//!     .sidebar(Sidebar::new().child(SidebarContent::new("nav").child(
//!         SidebarGroup::new("platform").label("Platform").child(
//!             SidebarMenu::new("pages")
//!                 .child(SidebarMenuItem::new(SidebarMenuButton::new("Home").active(true))),
//!         ),
//!     )))
//!     .child(SidebarInset::new().child(SidebarTrigger::new("toggle")))
//! ```
//!
//! 子部件在 Provider 里通过 [`use_sidebar`] 读状态。

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    Button as BaseButton, FocusTrapElement as _, LayoutDirection, Scrollbar, ScrollbarMode,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Axis, Bounds, DispatchPhase, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Refineable as _, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Task,
    Window, anchored, black, canvas, deferred, div, linear_color_stop, linear_gradient, point, px,
    relative,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::dialog::provide;
use crate::dropdown::{DropdownContent, DropdownMenu, DropdownTrigger};
use crate::glyphs::{Glyph, glyph};
use crate::kbd::{KbdGroup, KbdTone, KeyboardShortcut, Shortcut};
use crate::primitives::{
    Group, Highlight, Indicator, Reveal, TextExt as _, TextRole, Tier, Weight, collapse, ease,
    spring, timed, wheel_area,
};
use crate::selection::{child_id, focus_ring_layer, measure, weighted_text};
use crate::theme::{
    ActiveZx as _, MAX_SURFACE, ZxSize, color, color_alpha, resolve_size, scoped, surface_level,
    SurfaceExt as _,
};
use crate::tokens::{Curve, EASE_EXIT, Spring, Timing};
use crate::tooltip::{Tooltip, TooltipContent, TooltipGroup};

const WIDTH: f32 = 256.0;
const WIDTH_MOBILE: f32 = 288.0;
const BREAKPOINT: f32 = 768.0;
/// 拖动改宽的范围;再往里拖过 `SNAP` 预览收起。
const MIN_WIDTH: f32 = 160.0;
const MAX_WIDTH: f32 = 360.0;
const SNAP: f32 = 56.0;
/// 指针位移超过它才算拖动。
const DRAG_START: f32 = 4.0;
const PEEK_OPEN: Duration = Duration::from_millis(150);
const PEEK_CLOSE: Duration = Duration::from_millis(250);
/// 浮层矩形外扩多少仍算在里面。
const PEEK_OUT: f32 = 8.0;
/// 收起时边缘窄条的宽度。
const EDGE: f32 = 12.0;
/// 内容区上下渐隐的长度。
const CONTENT_FADE: f32 = 48.0;

/// 侧栏在哪一边(物理方向)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// 透明底加内侧边线。
    #[default]
    Sidebar,
    /// 离边 8px 的卡片。
    Floating,
    /// 主内容是卡片,侧栏直接贴在页面上。
    Inset,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    /// 静态满高列。
    None,
}

/// 收起后能否从边缘浮出。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarPeek {
    #[default]
    None,
    Hover,
    Click,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarStatus {
    Idle,
    Active,
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarDot {
    Filled,
    Ring,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuSize {
    #[default]
    Default,
    Sm,
    /// 两行行。
    Lg,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarButtonVariant {
    #[default]
    Default,
    /// 带边框的独立行。
    Outline,
}

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type TextHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

struct RailDrag {
    start: f32,
    base: f32,
    moved: bool,
}

struct Store {
    open: bool,
    controlled: Option<bool>,
    on_open_change: Option<OpenHandler>,
    open_mobile: bool,
    mobile: bool,
    collapsible_peek: SidebarPeek,
    peeking: bool,
    /// 从浮层固定展开的途中:面板不平移、不裁切。
    pinning: bool,
    peek_timer: Option<(bool, Task<()>)>,
    /// 拖出来的宽度与它盖过的 `width`。
    dragged: Option<(f32, f32)>,
    drag: Option<RailDrag>,
    column: Reveal,
    column_tier: Tier,
    peek: Reveal,
    drawer: Reveal,
    drawer_shown: bool,
    /// 抽屉打开前的焦点。
    restore: Option<FocusHandle>,
    focus: FocusHandle,
    drawer_focus: FocusHandle,
    side: SidebarSide,
    /// 侧栏里开着的弹出菜单。
    popups: HashSet<ElementId>,
    edge: Rc<Cell<Bounds<Pixels>>>,
    trigger: Rc<Cell<Bounds<Pixels>>>,
    overlay: Rc<Cell<Bounds<Pixels>>>,
}

impl Store {
    fn new(open: bool, cx: &mut App) -> Self {
        Self {
            open,
            controlled: None,
            on_open_change: None,
            open_mobile: false,
            mobile: false,
            collapsible_peek: SidebarPeek::None,
            peeking: false,
            pinning: false,
            peek_timer: None,
            dragged: None,
            drag: None,
            column: Reveal::new(open, Tier::Slow, cx),
            column_tier: Tier::Slow,
            peek: Reveal::new(false, Tier::Moderate, cx),
            drawer: Reveal::new(false, Tier::Moderate, cx),
            drawer_shown: false,
            restore: None,
            focus: cx.focus_handle(),
            drawer_focus: cx.focus_handle(),
            side: SidebarSide::Left,
            popups: HashSet::new(),
            edge: Rc::default(),
            trigger: Rc::default(),
            overlay: Rc::default(),
        }
    }

    fn is_open(&self) -> bool {
        self.controlled.unwrap_or(self.open)
    }

    fn set_peeking(&mut self, peeking: bool) {
        self.peek_timer = None;
        self.peeking = peeking;
    }
}

fn set_open(store: &Entity<Store>, open: bool, window: &mut Window, cx: &mut App) {
    let handler = store.update(cx, |store, cx| {
        if store.is_open() == open {
            return None;
        }
        store.open = open;
        if open && store.peeking {
            store.pinning = true;
        }
        if open {
            store.set_peeking(false);
        }
        cx.notify();
        store.on_open_change.clone()
    });
    if let Some(handler) = handler {
        handler(open, window, cx);
    }
}

fn toggle(store: &Entity<Store>, window: &mut Window, cx: &mut App) {
    let (mobile, open) = {
        let store = store.read(cx);
        (store.mobile, store.is_open())
    };
    if mobile {
        store.update(cx, |store, cx| {
            store.open_mobile = !store.open_mobile;
            cx.notify();
        });
    } else {
        set_open(store, !open, window, cx);
    }
}

/// 过一会儿开或关浮层;同一方向的计时器已经在走就不重置。
fn schedule_peek(store: &Entity<Store>, peeking: bool, window: &mut Window, cx: &mut App) {
    if store
        .read(cx)
        .peek_timer
        .as_ref()
        .is_some_and(|(target, _)| *target == peeking)
    {
        return;
    }
    let delay = if peeking { PEEK_OPEN } else { PEEK_CLOSE };
    let weak = store.downgrade();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        weak.update(cx, |store, cx| {
            store.set_peeking(peeking);
            cx.notify();
        })
        .ok();
    });
    store.update(cx, |store, _| store.peek_timer = Some((peeking, task)));
}

/// 子部件读到的侧栏状态。
#[derive(Clone)]
pub struct SidebarContext {
    store: Entity<Store>,
    pub open: bool,
    pub open_mobile: bool,
    pub is_mobile: bool,
    pub is_peeking: bool,
    pub width: Pixels,
    pub side: SidebarSide,
    pub shortcut: Option<SharedString>,
    pub peek: SidebarPeek,
    pub variant: SidebarVariant,
    /// 内容背后的表面层级。
    surface: u8,
    drawer: bool,
}

impl SidebarContext {
    pub fn is_expanded(&self) -> bool {
        self.open
    }

    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        set_open(&self.store, open, window, cx);
    }

    pub fn set_open_mobile(&self, open: bool, cx: &mut App) {
        self.store.update(cx, |store, cx| {
            store.open_mobile = open;
            cx.notify();
        });
    }

    /// 桌面切换固定展开,窄屏切换抽屉。
    pub fn toggle_sidebar(&self, window: &mut Window, cx: &mut App) {
        toggle(&self.store, window, cx);
    }

    fn set_popup(&self, id: &ElementId, open: bool, cx: &mut App) {
        self.store.update(cx, |store, cx| {
            let changed = if open {
                store.popups.insert(id.clone())
            } else {
                store.popups.remove(id)
            };
            if changed {
                cx.notify();
            }
        });
    }
}

thread_local! {
    static CONTEXT: RefCell<Vec<SidebarContext>> = const { RefCell::new(Vec::new()) };
}

fn current() -> Option<SidebarContext> {
    CONTEXT.with_borrow(|stack| stack.last().cloned())
}

/// 当前所在侧栏的状态。只在渲染期间、`SidebarProvider` 的子树里有效。
///
/// # Panics
///
/// 在 `SidebarProvider` 外调用时 panic。
pub fn use_sidebar() -> SidebarContext {
    current().expect("Sidebar 的部件和 use_sidebar() 要放在 SidebarProvider 里")
}

/// 状态、宽度与快捷键;根是横向排列的侧栏与主内容。
#[derive(IntoElement)]
pub struct SidebarProvider {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
    peek: SidebarPeek,
    /// 外层 `None` 表示按侧别取默认键,内层 `None` 表示关闭。
    shortcut: Option<Option<SharedString>>,
    breakpoint: f32,
    width: f32,
    width_mobile: f32,
    sidebar: Option<Sidebar>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SidebarProvider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: true,
            on_open_change: None,
            peek: SidebarPeek::None,
            shortcut: None,
            breakpoint: BREAKPOINT,
            width: WIDTH,
            width_mobile: WIDTH_MOBILE,
            sidebar: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn peek(mut self, peek: SidebarPeek) -> Self {
        self.peek = peek;
        self
    }

    /// 单个裸键,默认左侧栏 `[`、右侧栏 `]`;`None` 关闭。
    pub fn shortcut(mut self, shortcut: Option<&str>) -> Self {
        self.shortcut = Some(shortcut.map(|key| SharedString::from(key.to_owned())));
        self
    }

    /// 视口窄于它时侧栏变成抽屉,默认 768。
    pub fn mobile_breakpoint(mut self, width: Pixels) -> Self {
        self.breakpoint = f32::from(width);
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = f32::from(width);
        self
    }

    pub fn width_mobile(mut self, width: Pixels) -> Self {
        self.width_mobile = f32::from(width);
        self
    }

    pub fn sidebar(mut self, sidebar: Sidebar) -> Self {
        self.sidebar = Some(sidebar);
        self
    }
}

impl Styled for SidebarProvider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for SidebarProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn default_key(side: SidebarSide) -> SharedString {
    match side {
        SidebarSide::Left => "[".into(),
        SidebarSide::Right => "]".into(),
    }
}

impl RenderOnce for SidebarProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open: controlled,
            default_open,
            on_open_change,
            peek,
            shortcut,
            breakpoint,
            width,
            width_mobile,
            sidebar,
            style,
            mut children,
        } = self;
        let store = window.use_keyed_state(child_id(&id, "zx-sidebar"), cx, |_, cx| {
            Store::new(controlled.unwrap_or(default_open), cx)
        });
        let side = sidebar.as_ref().map_or(SidebarSide::Left, |s| s.side);
        let variant = sidebar.as_ref().map_or_else(Default::default, |s| s.variant);
        let collapsible = sidebar
            .as_ref()
            .map_or_else(Default::default, |s| s.collapsible);
        let viewport = window.viewport_size();
        let mobile = collapsible != SidebarCollapsible::None
            && f32::from(viewport.width) < breakpoint;

        store.update(cx, |store, _| {
            // 受控值从外面改成展开,和点击固定一样走「浮层原地变固定栏」。
            if controlled == Some(true) && store.peeking {
                store.pinning = true;
            }
            store.controlled = controlled;
            if let Some(open) = controlled {
                store.open = open;
            }
            store.on_open_change = on_open_change;
            store.collapsible_peek = peek;
            store.side = side;
            if store.mobile && !mobile {
                store.open_mobile = false;
            }
            store.mobile = mobile;
            if store.is_open() || mobile || peek == SidebarPeek::None {
                store.set_peeking(false);
            }
        });

        let (open, open_mobile, peeking) = {
            let store = store.read(cx);
            (
                store.is_open(),
                store.open_mobile,
                store.peeking && store.drag.is_none(),
            )
        };
        let width = store
            .read(cx)
            .dragged
            .filter(|(base, _)| *base == width)
            .map_or(width, |(_, dragged)| dragged);
        let shortcut = shortcut.unwrap_or_else(|| Some(default_key(side)));
        let level = surface_level();
        let card_level = (level + 1).min(MAX_SURFACE);
        let raised = variant == SidebarVariant::Floating || peeking;
        let context = SidebarContext {
            store: store.clone(),
            open,
            open_mobile,
            is_mobile: mobile,
            is_peeking: peeking,
            width: px(width),
            side,
            shortcut: shortcut.clone(),
            peek,
            variant,
            surface: if raised { card_level } else { level },
            drawer: false,
        };

        // 列宽、浮层与抽屉三个显隐值。
        let column_open = collapsible == SidebarCollapsible::None || (open && !mobile);
        let (progress, peek_value, pinning, drawer_value) = store.update(cx, |store, cx| {
            let tier = if store.drag.is_some() {
                Tier::Moderate
            } else {
                Tier::Slow
            };
            if store.column_tier != tier && store.column.is_resting() {
                store.column_tier = tier;
                store.column = Reveal::new(store.column.is_open(), tier, cx);
            }
            // 减少动态效果时列宽与浮层直接到位;抽屉只淡入淡出,照常播。
            if cx.reduce_motion() {
                store.column = Reveal::new(column_open, store.column_tier, cx);
                store.peek = Reveal::new(peeking, Tier::Moderate, cx);
            }
            let progress = store.column.tick(column_open, window, cx).clamp(0.0, 1.0);
            if store.pinning && (store.column.is_resting() || !column_open) {
                store.pinning = false;
            }
            let peek_value = store.peek.tick(peeking, window, cx).clamp(0.0, 1.0);
            let drawer_value = store
                .drawer
                .tick(mobile && open_mobile, window, cx)
                .clamp(0.0, 1.0);
            (progress, peek_value, store.pinning, drawer_value)
        });
        let fade = timed(
            child_id(&id, "zx-breakpoint"),
            if mobile { 0.0 } else { 1.0 },
            Timing {
                duration: Spring::SLOW.exit,
                curve: Curve::Bezier(EASE_EXIT),
            },
            window,
            cx,
        );
        let drawer_hidden = store.read(cx).drawer.is_hidden();
        let drawer_open = mobile && (open_mobile || !drawer_hidden);

        // 抽屉:打开时把焦点交给面板自身,关闭时立即还回去,不等退场。
        let wanted = mobile && open_mobile;
        if wanted != store.read(cx).drawer_shown {
            let focus = store.read(cx).drawer_focus.clone();
            if wanted {
                let previous = window.focused(cx);
                store.update(cx, |store, _| {
                    store.drawer_shown = true;
                    store.restore = previous;
                });
                window.focus(&focus, cx);
            } else {
                let restore = store.update(cx, |store, _| {
                    store.drawer_shown = false;
                    store.restore.take()
                });
                if let Some(restore) = restore {
                    window.focus(&restore, cx);
                }
            }
        }

        // 焦点不在任何 Provider 里时的快捷键;在里面的由根上的按键处理。
        if let Some(key) = &shortcut {
            let store = store.clone();
            KeyboardShortcut::new(child_id(&id, "zx-shortcut"), key.clone())
                .listen(move |_, window, cx| toggle(&store, window, cx), window, cx);
        }
        {
            let store = store.clone();
            KeyboardShortcut::new(child_id(&id, "zx-escape"), "escape")
                .enabled(peeking)
                .listen(
                    move |_, _, cx| {
                        store.update(cx, |store, cx| {
                            store.set_peeking(false);
                            cx.notify();
                        })
                    },
                    window,
                    cx,
                );
        }

        let mut drawer = None;
        let mut column = None;
        let mut overlaying = false;
        if let Some(sidebar) = sidebar {
            let Sidebar {
                rail,
                rail_tooltip_open,
                bordered,
                sections,
                ..
            } = sidebar;
            let theme = cx.zx();
            let border = color(theme.colors().border);
            let container_radius = px(theme.radii().container);
            let has_header = sections
                .iter()
                .any(|s| matches!(s, SidebarSection::Header(_)));
            let has_footer = sections
                .iter()
                .any(|s| matches!(s, SidebarSection::Footer(_)));
            let sections: Vec<AnyElement> = sections
                .into_iter()
                .map(|section| match section {
                    SidebarSection::Header(header) => header.into_any_element(),
                    SidebarSection::Content(mut content) => {
                        content.has_header = has_header;
                        content.has_footer = has_footer;
                        content.into_any_element()
                    }
                    SidebarSection::Footer(footer) => footer.into_any_element(),
                    SidebarSection::Separator(separator) => separator.into_any_element(),
                })
                .collect();
            let card = |sections: Vec<AnyElement>| {
                div()
                    .debug_selector(|| "zx-sidebar-card".into())
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .children(sections)
            };

            let mut sections = Some(sections);
            if mobile {
                if drawer_open && let Some(sections) = sections.take() {
                    drawer = Some(drawer_element(
                        &store,
                        &context,
                        sections,
                        width_mobile.min(f32::from(viewport.width)),
                        drawer_value,
                        level,
                        viewport,
                        cx,
                    ));
                }
            }

            let collapsed = !column_open && progress <= 0.0;
            let floating = variant == SidebarVariant::Floating;
            let peek_shown = !store.read(cx).peek.is_hidden() && !pinning;
            // 浮层与窄边条要盖在主内容上:这时侧栏画在最后。
            overlaying = !mobile
                && collapsible == SidebarCollapsible::Offcanvas
                && peek != SidebarPeek::None
                && (!open || pinning);

            let mut root = div()
                .debug_selector(|| "zx-sidebar".into())
                .relative()
                .flex_none()
                .h_full()
                .w(px(width * progress))
                .opacity(fade);

            if let Some(sections) = sections.take() {
                if peek_shown {
                    let gap = if floating { 8.0 } else { 0.0 };
                    let panel_width = width - if floating { 16.0 } else { 8.0 };
                    let offset = gap - (1.08 * panel_width + gap) * (1.0 - peek_value);
                    let bounds = store.read(cx).overlay.clone();
                    let panel = card(sections)
                        .rounded(container_radius)
                        .overflow_hidden()
                        .zx_surface(card_level, 3, cx);
                    root = root.child(
                        div()
                            .debug_selector(|| "zx-sidebar-peek".into())
                            .absolute()
                            .top(px(8.))
                            .bottom(px(8.))
                            .w(px(panel_width))
                            .flex()
                            .flex_col()
                            .occlude()
                            .map(|this| match side {
                                SidebarSide::Left => this.left(px(offset)),
                                SidebarSide::Right => this.right(px(offset)),
                            })
                            .child(measure(bounds))
                            .child(scoped(panel).surface(card_level)),
                    );
                } else {
                    let mut content = card(sections);
                    if floating {
                        content = content
                            .rounded(container_radius)
                            .zx_surface(card_level, 3, cx);
                    }
                    let inner = if floating { card_level } else { level };
                    let panel = div()
                        .debug_selector(|| "zx-sidebar-panel".into())
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .flex()
                        .flex_col()
                        .w(px(width))
                        .map(|panel| match variant {
                            SidebarVariant::Floating => panel.p(px(8.)),
                            SidebarVariant::Inset => panel.py(px(8.)),
                            SidebarVariant::Sidebar if bordered => match side {
                                SidebarSide::Left => panel.border_r_1().border_color(border),
                                SidebarSide::Right => panel.border_l_1().border_color(border),
                            },
                            SidebarVariant::Sidebar => panel,
                        })
                        // 收起时面板随列宽向外滑出;固定浮层时原地不动。
                        .map(|panel| match (side, pinning) {
                            (SidebarSide::Left, false) | (SidebarSide::Right, true) => {
                                panel.right_0()
                            }
                            (SidebarSide::Right, false) | (SidebarSide::Left, true) => {
                                panel.left_0()
                            }
                        })
                        .child(scoped(content).surface(inner));
                    // 收起后内容仍然渲染(保住分组开合等状态),但不可见、不可聚焦。
                    root = root.child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .when(!pinning, |clip| clip.overflow_hidden())
                            .when(collapsed, |clip| clip.invisible())
                            .child(panel),
                    );
                }
            }

            if collapsed && !mobile && peek != SidebarPeek::None {
                root = root.child(peek_edge(&store, &id, side, peeking, window, cx));
            }
            if rail && !mobile && collapsible == SidebarCollapsible::Offcanvas && progress > 0.0 {
                root = root.child(rail_element(
                    &store,
                    &id,
                    side,
                    floating,
                    variant == SidebarVariant::Inset,
                    width,
                    shortcut.clone(),
                    rail_tooltip_open,
                    window,
                    cx,
                ));
            }
            column = Some(root.into_any_element());
        }

        // 列在元素顺序里的位置决定绘制与 Tab 顺序;方向决定它画在哪一边。
        let reverse = match side {
            SidebarSide::Left => overlaying,
            SidebarSide::Right => !overlaying,
        };
        if reverse {
            children.reverse();
        }
        let listeners = global_listeners(&store);
        let height = style.size.height;
        let key_store = store.clone();
        let key = shortcut.as_deref().and_then(Shortcut::parse);
        let mut root = div()
            .id(id)
            .debug_selector(|| "zx-sidebar-provider".into())
            .relative()
            .flex()
            .when(reverse, |root| root.flex_row_reverse())
            .w_full()
            .when(height.is_none(), |root| root.min_h(viewport.height))
            .track_focus(&store.read(cx).focus.clone().tab_stop(false))
            .zx_text(TextRole::Body, resolve_size(None, cx))
            .text_color(color(cx.zx().colors().foreground))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let typing = window
                    .context_stack()
                    .iter()
                    .any(|context| context.contains("Input"));
                if event.keystroke.key == "escape" && key_store.read(cx).peeking {
                    key_store.update(cx, |store, cx| {
                        store.set_peeking(false);
                        cx.notify();
                    });
                    cx.stop_propagation();
                } else if !typing
                    && !event.keystroke.modifiers.modified()
                    && key
                        .as_ref()
                        .is_some_and(|key| key.matches(&event.keystroke))
                {
                    toggle(&key_store, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                }
            });
        root.style().refine(&style);
        if overlaying {
            root = root.children(children).children(column);
        } else {
            root = root.children(column).children(children);
        }
        provide(&CONTEXT, context, root.child(listeners).children(drawer))
    }
}

/// 拖动改宽与浮层开合要看整个窗口里的指针。
fn global_listeners(store: &Entity<Store>) -> impl IntoElement + use<> {
    let store = store.clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, cx| {
            let (dragging, peek, open) = {
                let store = store.read(cx);
                (
                    store.drag.is_some(),
                    store.collapsible_peek,
                    store.is_open(),
                )
            };
            if dragging {
                let state = store.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        drag_move(&state, event, window, cx);
                    }
                });
                let state = store.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let click = state.update(cx, |store, cx| {
                        cx.notify();
                        store.drag.take().is_some_and(|drag| !drag.moved)
                    });
                    // R6:没超过 4px 就是点击。
                    if click {
                        toggle(&state, window, cx);
                    }
                });
            }
            if peek == SidebarPeek::None || open {
                return;
            }
            let inside = |store: &Store, position: Point<Pixels>| {
                let out = if store.peeking { PEEK_OUT } else { 0.0 };
                let overlay = store.peeking
                    && store.overlay.get().dilate(px(out)).contains(&position);
                let entry = store.edge.get().contains(&position)
                    || store.trigger.get().contains(&position);
                (overlay, entry)
            };
            if peek == SidebarPeek::Hover {
                let state = store.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || window.last_input_was_touch() {
                        return;
                    }
                    let (overlay, entry, peeking, busy) = {
                        let store = state.read(cx);
                        let (overlay, entry) = inside(store, event.position);
                        (overlay, entry, store.peeking, !store.popups.is_empty())
                    };
                    if peeking && (overlay || entry || busy) {
                        state.update(cx, |store, _| store.peek_timer = None);
                    } else if peeking {
                        schedule_peek(&state, false, window, cx);
                    } else if entry {
                        schedule_peek(&state, true, window, cx);
                    } else {
                        state.update(cx, |store, _| store.peek_timer = None);
                    }
                });
            }
            let state = store.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let store = state.read(cx);
                if !store.peeking || !store.popups.is_empty() {
                    return;
                }
                let (overlay, entry) = inside(store, event.position);
                if !overlay && !entry {
                    state.update(cx, |store, cx| {
                        store.set_peeking(false);
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn drag_move(store: &Entity<Store>, event: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
    if event.pressed_button != Some(MouseButton::Left) {
        // 指针被打断:拖动原地结束,不算点击。
        store.update(cx, |store, cx| {
            store.drag = None;
            cx.notify();
        });
        return;
    }
    let next = store.update(cx, |store, cx| {
        let side = store.side;
        let drag = store.drag.as_mut()?;
        let mut delta = f32::from(event.position.x) - drag.start;
        if side == SidebarSide::Right {
            delta = -delta;
        }
        if !drag.moved && delta.abs() < DRAG_START {
            return None;
        }
        drag.moved = true;
        let width = drag.base + delta;
        let collapse = width < MIN_WIDTH - SNAP;
        let next = if collapse {
            MIN_WIDTH
        } else {
            width.clamp(MIN_WIDTH, MAX_WIDTH)
        };
        if let Some((_, dragged)) = store.dragged.as_mut() {
            *dragged = next;
        }
        cx.notify();
        Some(!collapse)
    });
    if let Some(open) = next {
        set_open(store, open, window, cx);
    }
    window.refresh();
}

#[allow(clippy::too_many_arguments)]
fn drawer_element(
    store: &Entity<Store>,
    context: &SidebarContext,
    sections: Vec<AnyElement>,
    width: f32,
    value: f32,
    level: u8,
    viewport: gpui_kit::Size<Pixels>,
    cx: &mut App,
) -> AnyElement {
    let surface = (level + 2).min(MAX_SURFACE);
    let dim = if cx.zx().is_dark() { 0.8 } else { 0.4 };
    let focus = store.read(cx).drawer_focus.clone();
    let exiting = !context.open_mobile;
    let slide = if cx.reduce_motion() { 1.0 } else { value };
    let offset = -width * (1.0 - slide);
    let close = {
        let store = store.clone();
        move |cx: &mut App| {
            store.update(cx, |store, cx| {
                store.open_mobile = false;
                cx.notify();
            })
        }
    };
    let escape = close.clone();
    let panel = div()
        .id("zx-sidebar-drawer")
        .debug_selector(|| "zx-sidebar-drawer".into())
        .role(Role::Dialog)
        .aria_label("Sidebar")
        .absolute()
        .top_0()
        .bottom_0()
        .map(|panel| match context.side {
            SidebarSide::Left => panel.left(px(offset)),
            SidebarSide::Right => panel.right(px(offset)),
        })
        .w(px(width))
        .flex()
        .flex_col()
        .zx_surface(surface, 3, cx)
        .when(cx.reduce_motion(), |panel| panel.opacity(value))
        .occlude()
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" {
                escape(cx);
                cx.stop_propagation();
            }
        })
        .children(sections);
    let inner = SidebarContext {
        surface,
        drawer: true,
        ..context.clone()
    };
    let panel = provide(&CONTEXT, inner, scoped(panel.focus_trap("zx-drawer-trap", &focus)).surface(surface));
    let scrim = div()
        .id("zx-sidebar-scrim")
        .debug_selector(|| "zx-sidebar-scrim".into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(black().opacity(dim * value))
        .when(!exiting, |scrim| {
            scrim
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, _, cx| close(cx))
        });
    deferred(
        anchored().position(point(px(0.), px(0.))).child(
            div()
                .relative()
                .w(viewport.width)
                .h(viewport.height)
                .child(scrim)
                .child(panel),
        ),
    )
    .with_priority(2)
    .into_any_element()
}

/// P1:收起时贴边的 12px 窄条。
fn peek_edge(
    store: &Entity<Store>,
    id: &ElementId,
    side: SidebarSide,
    peeking: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let edge_id = child_id(id, "zx-peek-edge");
    let state = window.use_keyed_state(edge_id.clone(), cx, |_, cx| {
        (cx.focus_handle().tab_stop(true), false)
    });
    let (focus, hovered) = {
        let (focus, hovered) = state.read(cx);
        (focus.clone(), *hovered)
    };
    let lit = hovered || (focus.is_focused(window) && window.last_input_was_keyboard());
    let line = ease(
        child_id(&edge_id, "zx-line"),
        if lit { 1.0 } else { 0.0 },
        Tier::Fast,
        window,
        cx,
    );
    let border = color(cx.zx().colors().border);
    let bounds = store.read(cx).edge.clone();
    let store = store.clone();
    BaseButton::new(edge_id)
        .track_focus(&focus)
        .accessibility_label("Peek sidebar")
        .on_click(move |_, _, cx| {
            store.update(cx, |store, cx| {
                store.set_peeking(true);
                cx.notify();
            })
        })
        .aria_expanded(peeking)
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(EDGE))
        .cursor_pointer()
        .map(|edge| match side {
            SidebarSide::Left => edge.left_0(),
            SidebarSide::Right => edge.right_0(),
        })
        .on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                state.1 = *hovered;
                cx.notify();
            })
        })
        .child(measure(bounds))
        .child(
            div()
                .debug_selector(|| "zx-sidebar-edge".into())
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(1.))
                .map(|line| match side {
                    SidebarSide::Left => line.left_0(),
                    SidebarSide::Right => line.right_0(),
                })
                .bg(border)
                .opacity(line),
        )
}

/// R2–R6:贴内侧边的 8px 抓取条。
#[allow(clippy::too_many_arguments)]
fn rail_element(
    store: &Entity<Store>,
    id: &ElementId,
    side: SidebarSide,
    floating: bool,
    inset: bool,
    width: f32,
    shortcut: Option<SharedString>,
    tooltip_open: Option<bool>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let rail_id = child_id(id, "zx-rail");
    let hovered = window.use_keyed_state(rail_id.clone(), cx, |_, _| false);
    let dragging = store.read(cx).drag.is_some();
    let lit = *hovered.read(cx) || dragging || tooltip_open == Some(true);
    let line = ease(
        child_id(&rail_id, "zx-line"),
        if lit { 1.0 } else { 0.0 },
        Tier::Fast,
        window,
        cx,
    );
    let ink = color(cx.zx().colors().foreground).opacity(0.25 * line);
    let content = TooltipContent::element(move |_, _| {
        let semibold = Weight::Semibold.font_weight();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .whitespace_nowrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(div().font_weight(semibold).child("Drag"))
                    .child("to resize"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(div().font_weight(semibold).child("Click"))
                    .child("to collapse")
                    .when_some(shortcut.clone(), |row, key| {
                        row.child(
                            div()
                                .pl(px(3.))
                                .child(KbdGroup::new(key).tone(KbdTone::Inverted)),
                        )
                    }),
            )
    });
    let store = store.clone();
    let grip = div()
        .id(rail_id.clone())
        .debug_selector(|| "zx-sidebar-rail".into())
        .aria_label("Resize or collapse sidebar")
        .role(Role::Button)
        .relative()
        .size_full()
        .cursor_col_resize()
        .on_hover(move |over, _, cx| {
            hovered.update(cx, |hovered, cx| {
                *hovered = *over;
                cx.notify();
            })
        })
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            store.update(cx, |store, cx| {
                // 宽度基准:拖出来的值盖过当前的 `width`。
                let base = store
                    .dragged
                    .filter(|(_, dragged)| *dragged == width)
                    .map_or(width, |(base, _)| base);
                store.dragged = Some((base, width));
                store.drag = Some(RailDrag {
                    start: f32::from(event.position.x),
                    base: width,
                    moved: false,
                });
                cx.notify();
            });
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(
            div()
                .absolute()
                .w(px(1.))
                .map(|line| {
                    if floating || inset {
                        line.top(px(8.)).bottom(px(8.))
                    } else {
                        line.top_0().bottom_0()
                    }
                })
                .map(|line| match (side, floating) {
                    (SidebarSide::Left, false) => line.right_0(),
                    (SidebarSide::Right, false) => line.left_0(),
                    (_, true) => line.left(px(4.)),
                })
                .bg(ink),
        );
    let tooltip = Tooltip::new(child_id(&rail_id, "zx-tooltip"))
        .content(content)
        .side(match side {
            SidebarSide::Left => crate::primitives::Side::Right,
            SidebarSide::Right => crate::primitives::Side::Left,
        })
        .side_offset(px(8.))
        .follow_cursor(Axis::Vertical)
        .map(|tooltip| match (dragging, tooltip_open) {
            (true, _) => tooltip.open(false),
            (false, Some(open)) => tooltip.open(open),
            (false, None) => tooltip,
        })
        .child(grip);
    let offset = px(if floating { 4.0 } else { 0.0 });
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(8.))
        .flex()
        .flex_col()
        .map(|rail| match side {
            SidebarSide::Left => rail.right(offset),
            SidebarSide::Right => rail.left(offset),
        })
        .child(tooltip)
}

/// [`Sidebar`] 的直接子部件。
pub enum SidebarSection {
    Header(SidebarHeader),
    Content(SidebarContent),
    Footer(SidebarFooter),
    Separator(SidebarSeparator),
}

impl From<SidebarHeader> for SidebarSection {
    fn from(section: SidebarHeader) -> Self {
        Self::Header(section)
    }
}

impl From<SidebarContent> for SidebarSection {
    fn from(section: SidebarContent) -> Self {
        Self::Content(section)
    }
}

impl From<SidebarFooter> for SidebarSection {
    fn from(section: SidebarFooter) -> Self {
        Self::Footer(section)
    }
}

impl From<SidebarSeparator> for SidebarSection {
    fn from(section: SidebarSeparator) -> Self {
        Self::Separator(section)
    }
}

/// 侧栏本体,交给 [`SidebarProvider::sidebar`]。
pub struct Sidebar {
    side: SidebarSide,
    variant: SidebarVariant,
    collapsible: SidebarCollapsible,
    rail: bool,
    rail_tooltip_open: Option<bool>,
    bordered: bool,
    sections: Vec<SidebarSection>,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            side: SidebarSide::Left,
            variant: SidebarVariant::Sidebar,
            collapsible: SidebarCollapsible::Offcanvas,
            rail: true,
            rail_tooltip_open: None,
            bordered: true,
            sections: Vec::new(),
        }
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// 内侧的拖动条,默认有。
    pub fn rail(mut self, rail: bool) -> Self {
        self.rail = rail;
        self
    }

    /// 钉住拖动条的 tooltip。
    pub fn rail_tooltip_open(mut self, open: bool) -> Self {
        self.rail_tooltip_open = Some(open);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn child(mut self, section: impl Into<SidebarSection>) -> Self {
        self.sections.push(section.into());
        self
    }
}

macro_rules! sidebar_container {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Default, IntoElement)]
        pub struct $name {
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}

sidebar_container!(
    /// 顶部固定区。
    SidebarHeader
);
sidebar_container!(
    /// 底部固定区。
    SidebarFooter
);
sidebar_container!(
    /// 主内容;`inset` 外观时是一张卡片。
    SidebarInset
);

impl RenderOnce for SidebarHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut header = div()
            .flex()
            .flex_col()
            .flex_none()
            .min_w_0()
            .gap(px(8.))
            .p(px(8.));
        header.style().refine(&self.style);
        header.children(self.children)
    }
}

impl RenderOnce for SidebarFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut footer = div()
            .flex()
            .flex_col()
            .flex_none()
            .min_w_0()
            .gap(px(8.))
            .p(px(8.))
            .mt_auto();
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

impl RenderOnce for SidebarInset {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar();
        let card = context.variant == SidebarVariant::Inset && !context.is_mobile;
        // 靠侧栏一侧的外边距:展开时为 0。
        let near = ease(
            ("zx-inset", context.store.entity_id()),
            if context.open { 0.0 } else { 8.0 },
            Tier::Fast,
            window,
            cx,
        );
        let mut inset = div()
            .debug_selector(|| "zx-sidebar-inset".into())
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0();
        if card {
            let (left, right) = match context.side {
                SidebarSide::Left => (near, 8.0),
                SidebarSide::Right => (8.0, near),
            };
            inset = inset
                .mt(px(8.))
                .mb(px(8.))
                .ml(px(left))
                .mr(px(right))
                .overflow_hidden()
                .rounded(px(cx.zx().radii().container))
                .zx_surface(2, 2, cx);
        }
        inset.style().refine(&self.style);
        let inset = inset.children(self.children);
        if card {
            scoped(inset).surface(2)
        } else {
            scoped(inset)
        }
    }
}

/// 主区顶栏:高 48,浮层出现时淡出。
#[derive(Default, IntoElement)]
pub struct SidebarTopbar {
    children: Vec<AnyElement>,
}

impl SidebarTopbar {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarTopbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarTopbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let context = use_sidebar();
        let pinning = context.store.read(cx).pinning;
        let opacity = timed(
            ("zx-topbar", context.store.entity_id()),
            if context.is_peeking || pinning {
                0.0
            } else {
                1.0
            },
            Timing {
                duration: Spring::SLOW.exit,
                curve: Curve::Bezier(EASE_EXIT),
            },
            window,
            cx,
        );
        div()
            .debug_selector(|| "zx-sidebar-topbar".into())
            .flex()
            .when(rtl, |bar| bar.flex_row_reverse())
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(48.))
            .px(px(6.))
            .opacity(opacity)
            .children(self.children)
    }
}

/// 分区之间的横线。
#[derive(Default, IntoElement)]
pub struct SidebarSeparator;

impl SidebarSeparator {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for SidebarSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .debug_selector(|| "zx-sidebar-separator".into())
            .id("zx-sidebar-separator")
            .role(Role::Splitter)
            .flex_none()
            .h(px(1.))
            .mx(px(8.))
            .bg(color(cx.zx().colors().border))
    }
}

/// 唯一的滚动区:上下渐隐,滚出内容后出现分隔线。
#[derive(IntoElement)]
pub struct SidebarContent {
    id: ElementId,
    has_header: bool,
    has_footer: bool,
    children: Vec<AnyElement>,
}

impl SidebarContent {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            has_header: false,
            has_footer: false,
            children: Vec::new(),
        }
    }
}

impl ParentElement for SidebarContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar();
        let scroll = window
            .use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let offset = f32::from(scroll.offset().y);
        let max = f32::from(scroll.max_offset().y);
        let above = offset < -0.5;
        let below = max + offset > 0.5;
        let colors = cx.zx().colors();
        let surface = color(colors.surface(context.surface));
        let border = color(colors.border);
        let inset = context.drawer || context.variant == SidebarVariant::Inset;
        let fade = |top: bool| {
            let (from, to) = if top {
                (surface, surface.opacity(0.0))
            } else {
                (surface.opacity(0.0), surface)
            };
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(CONTENT_FADE))
                .map(|fade| if top { fade.top_0() } else { fade.bottom_0() })
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
        };
        let line = |top: bool| {
            div()
                .debug_selector(move || {
                    format!("zx-sidebar-line-{}", if top { "top" } else { "bottom" })
                })
                .absolute()
                .h(px(1.))
                .left(px(if inset { 8. } else { 0. }))
                .right(px(if inset { 8. } else { 0. }))
                .map(|line| if top { line.top_0() } else { line.bottom_0() })
                .bg(border)
        };
        // 滚动范围要等布局后才知道:变了就补一帧。
        let watch = {
            let scroll = scroll.clone();
            canvas(
                move |_, window, _| {
                    if (f32::from(scroll.max_offset().y) - max).abs() > 0.5 {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_0()
        };
        let viewport = div()
            .id(child_id(&self.id, "zx-viewport"))
            .debug_selector(|| "zx-sidebar-content".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(self.children);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(viewport)
            .child(watch)
            .when(above, |root| root.child(fade(true)))
            .when(below, |root| root.child(fade(false)))
            .when(above && self.has_header, |root| root.child(line(true)))
            .when(below && self.has_footer, |root| root.child(line(false)))
            .child(wheel_area(&scroll))
            .when(!context.drawer, |root| {
                root.child(
                    div().absolute().top_0().left_0().size_full().child(
                        Scrollbar::new(&scroll)
                            .id(child_id(&self.id, "zx-scrollbar"))
                            .mode(ScrollbarMode::Hover),
                    ),
                )
            })
    }
}

/// C3:侧栏里的下拉菜单左移 4px,图标与文字落在侧栏行的同两条竖线上。
fn popup(menu: DropdownContent) -> DropdownContent {
    let offset = menu.align_offset - px(4.);
    menu.align_offset(offset)
}

/// 分区与行尾的 24px 图标按钮。
pub struct SidebarActionSpec {
    label: SharedString,
    icon: Glyph,
    menu: Option<DropdownContent>,
    on_click: Option<Action>,
}

/// 单独放在头尾里时直接当元素用。
#[derive(IntoElement)]
pub struct SidebarAction(SidebarActionSpec);

impl SidebarAction {
    /// `label` 是可访问名称与 tooltip,在所在分区里唯一。
    pub fn new(label: impl Into<SharedString>, icon: Glyph) -> Self {
        Self(SidebarActionSpec {
            label: label.into(),
            icon,
            menu: None,
            on_click: None,
        })
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.on_click = Some(Rc::new(handler));
        self
    }

    /// 点开下拉菜单;有菜单的动作不加 tooltip。
    pub fn menu(mut self, menu: DropdownContent) -> Self {
        self.0.menu = Some(menu);
        self
    }
}

impl RenderOnce for SidebarAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::from(SharedString::from(format!("zx-action-{}", self.0.label)));
        action_element(id, self.0, |_, _| {}, window, cx)
    }
}

fn action_element(
    id: ElementId,
    action: SidebarActionSpec,
    on_menu: impl Fn(bool, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let context = current();
    let state = window.use_keyed_state(id.clone(), cx, |_, cx| {
        (cx.focus_handle().tab_stop(true), false, false)
    });
    let (focus, hovered, menu_open) = {
        let (focus, hovered, open) = state.read(cx);
        (focus.clone(), *hovered, *open)
    };
    let size = resolve_size(None, cx);
    let theme = cx.zx();
    let palette = theme.colors();
    let radius = px(theme.radii().item);
    let (muted, foreground) = (color(palette.muted_foreground), color(palette.foreground));
    let (hover, ring) = (color(palette.hover), color(palette.focus_ring));
    let lit = (hovered && !window.last_input_was_touch()) || menu_open;
    let background = ease(
        child_id(&id, "zx-bg"),
        if lit { hover } else { hover.opacity(0.0) },
        Tier::Fast,
        window,
        cx,
    );
    let ink = ease(
        child_id(&id, "zx-ink"),
        if lit { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );
    let keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
    let label = action.label.clone();
    let selector = label.clone();
    let hover_state = state.clone();
    let mut button = BaseButton::new(child_id(&id, "zx-button"))
        .track_focus(&focus)
        .accessibility_label(label.clone());
    let on_click = action.on_click;
    button = button.on_click(move |_, window, cx| {
        // 不触发所在的行。
        cx.stop_propagation();
        if let Some(on_click) = &on_click {
            on_click(window, cx);
        }
    });
    let button = button
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded(radius)
        .bg(background)
        .text_color(ink)
        .cursor_pointer()
        .on_hover(move |over, _, cx| {
            hover_state.update(cx, |state, cx| {
                state.1 = *over;
                cx.notify();
            })
        })
        .child(
            glyph(action.icon)
                .size(px(size.sizes().icon))
                .stroke_width(if lit { 2.0 } else { 1.5 }),
        )
        .when(keyboard, |button| {
            button.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .border_1()
                    .border_color(ring)
                    .rounded(radius),
            )
        });
    let body = div()
        .debug_selector(move || format!("zx-sidebar-action-{selector}"))
        .flex()
        .flex_none()
        .child(button);
    match action.menu {
        Some(menu) => {
            let menu = popup(menu);
            let state = state.clone();
            let key = id.clone();
            DropdownMenu::new(child_id(&id, "zx-menu"))
                .trigger_focus(&focus)
                .on_open_change(move |open, _, cx| {
                    state.update(cx, |state, cx| {
                        state.2 = open;
                        cx.notify();
                    });
                    if let Some(context) = &context {
                        context.set_popup(&key, open, cx);
                    }
                    on_menu(open, cx);
                })
                .child(DropdownTrigger::element(body))
                .child(menu)
                .into_any_element()
        }
        None => Tooltip::new(child_id(&id, "zx-tooltip"))
            .content(label)
            .child(body)
            .into_any_element(),
    }
}

/// 一组动作按钮,共用一个气泡。
#[derive(IntoElement)]
pub struct SidebarActions {
    id: ElementId,
    actions: Vec<SidebarAction>,
}

impl SidebarActions {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            actions: Vec::new(),
        }
    }

    pub fn child(mut self, action: SidebarAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn children(mut self, actions: impl IntoIterator<Item = SidebarAction>) -> Self {
        self.actions.extend(actions);
        self
    }
}

impl RenderOnce for SidebarActions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        TooltipGroup::new(self.id)
            .flex()
            .when(LayoutDirection::global(cx).is_rtl(), |group| {
                group.flex_row_reverse()
            })
            .flex_none()
            .items_center()
            .gap(px(4.))
            .children(self.actions)
    }
}

/// 并排的一行:第一个子元素占满,其余是 24px 按钮,与行内动作同一竖轴。
#[derive(Default, IntoElement)]
pub struct SidebarBar {
    children: Vec<AnyElement>,
}

impl SidebarBar {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .min_w_0()
            .map(|bar| {
                if rtl {
                    bar.flex_row_reverse().pl(px(6.))
                } else {
                    bar.pr(px(6.))
                }
            })
            .children(self.children.into_iter().enumerate().map(|(index, child)| {
                if index == 0 {
                    div().flex_1().min_w_0().child(child)
                } else {
                    div().flex_none().child(child)
                }
            }))
    }
}

/// 分区:标签、动作与内容;`collapsible` 时标签开合内容。
#[derive(IntoElement)]
pub struct SidebarGroup {
    id: ElementId,
    label: Option<SharedString>,
    collapsible: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
    action: Option<SidebarAction>,
    actions: Vec<SidebarAction>,
    children: Vec<AnyElement>,
}

impl SidebarGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            collapsible: false,
            open: None,
            default_open: true,
            on_open_change: None,
            action: None,
            actions: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// 单个动作,绝对定位在标题行右端。
    pub fn action(mut self, action: SidebarAction) -> Self {
        self.action = Some(action);
        self
    }

    /// 1–3 个动作。
    pub fn actions(mut self, actions: impl IntoIterator<Item = SidebarAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }
}

impl ParentElement for SidebarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

struct GroupOpen {
    open: bool,
    hovered: bool,
    header: FocusHandle,
    toggle: FocusHandle,
}

impl RenderOnce for SidebarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let default_open = self.default_open;
        let state = window.use_keyed_state(child_id(&id, "zx-group"), cx, |_, cx| GroupOpen {
            open: default_open,
            hovered: false,
            header: cx.focus_handle(),
            toggle: cx.focus_handle().tab_stop(true),
        });
        let (open, hovered, header_focus, toggle_focus) = {
            let state = state.read(cx);
            (
                self.open.unwrap_or(state.open),
                state.hovered,
                state.header.clone(),
                state.toggle.clone(),
            )
        };
        let open = !self.collapsible || open;
        let size = resolve_size(None, cx);
        let theme = cx.zx();
        let palette = theme.colors();
        let radius = px(theme.radii().item);
        let muted = color(palette.muted_foreground);
        let ring = color(palette.focus_ring);
        let actions = self.actions.len() + usize::from(self.action.is_some());
        let pad_end = match actions {
            0 => 8.0,
            n => 6.0 + 28.0 * n as f32,
        };
        // E5:标签、chevron 与动作按逻辑方向镜像。
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (pad_left, pad_right) = if rtl {
            (pad_end, 8.0)
        } else {
            (8.0, pad_end)
        };

        let header = self.label.map(|label| {
            let selector = label.clone();
            let text = div().min_w_0().truncate().child(label.clone());
            let row = if self.collapsible {
                let touch = window.last_input_was_touch();
                // G5:展开且静止时槽宽为 0。
                let shown = !open
                    || touch
                    || hovered
                    || (header_focus.contains_focused(window, cx)
                        && window.last_input_was_keyboard());
                let turn = ease(
                    child_id(&id, "zx-turn"),
                    if open { 90.0 } else { 0.0 },
                    Tier::Fast,
                    window,
                    cx,
                );
                let keyboard =
                    toggle_focus.is_focused(window) && window.last_input_was_keyboard();
                let controlled = self.open.is_some();
                let handler = self.on_open_change;
                let state = state.clone();
                BaseButton::new(child_id(&id, "zx-toggle"))
                    .track_focus(&toggle_focus)
                    .accessibility_label(label)
                    .on_click(move |_, window, cx| {
                        let next = !open;
                        if !controlled {
                            state.update(cx, |state, cx| {
                                state.open = next;
                                cx.notify();
                            });
                        }
                        if let Some(handler) = &handler {
                            handler(next, window, cx);
                        }
                    })
                    .aria_expanded(open)
                    .relative()
                    .flex()
                    .when(rtl, |row| row.flex_row_reverse())
                    .items_center()
                    .w_full()
                    .h(px(32.))
                    .gap(px(8.))
                    .pl(px(pad_left))
                    .pr(px(pad_right))
                    .rounded(radius)
                    .cursor_pointer()
                    .child(text)
                    .child(
                        div()
                            .debug_selector(|| "zx-sidebar-group-chevron".into())
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .map(|slot| if rtl { slot.mr_auto() } else { slot.ml_auto() })
                            .h(px(24.))
                            .w(px(if shown { 24. } else { 0. }))
                            .overflow_hidden()
                            .child(
                                glyph(if rtl {
                                    Glyph::ChevronLeft
                                } else {
                                    Glyph::ChevronRight
                                })
                                .rotate(if rtl { -turn } else { turn })
                                .size(px(size.sizes().icon)),
                            ),
                    )
                    .when(keyboard, |row| {
                        row.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .border_1()
                                .border_color(ring)
                                .rounded(radius),
                        )
                    })
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .when(rtl, |row| row.flex_row_reverse())
                    .items_center()
                    .w_full()
                    .h(px(32.))
                    .gap(px(8.))
                    .pl(px(pad_left))
                    .pr(px(pad_right))
                    .child(text)
                    .into_any_element()
            };
            div()
                .debug_selector(move || format!("zx-sidebar-group-label-{selector}"))
                .zx_text(TextRole::Caption, size)
                .text_color(muted)
                .child(row)
        });

        let single = self.action.map(|action| {
            div()
                .absolute()
                .top(px(4.))
                .map(|this| if rtl { this.left(px(6.)) } else { this.right(px(6.)) })
                .child(action)
        });
        let several = (!self.actions.is_empty()).then(|| {
            div()
                .absolute()
                .top_0()
                .map(|this| if rtl { this.left(px(6.)) } else { this.right(px(6.)) })
                .h(px(32.))
                .flex()
                .items_center()
                .child(SidebarActions::new(child_id(&id, "zx-actions")).children(self.actions))
        });
        let hover_state = state.clone();
        let header = (header.is_some() || actions > 0).then(|| {
            div()
                .id(child_id(&id, "zx-header"))
                .relative()
                .flex_none()
                .min_h(px(if actions > 0 { 32. } else { 0. }))
                .track_focus(&header_focus.tab_stop(false))
                .on_hover(move |over, _, cx| {
                    hover_state.update(cx, |state, cx| {
                        state.hovered = *over;
                        cx.notify();
                    })
                })
                .children(header)
                .children(single)
                .children(several)
        });

        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .children(self.children);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .min_w_0()
            .p(px(8.))
            .children(header)
            .map(|group| {
                if self.collapsible {
                    group.child(collapse(child_id(&id, "zx-collapse"), open, body))
                } else {
                    group.child(body)
                }
            })
    }
}

/// 一行按钮的内容与行为,[`SidebarMenuButton`] 与 [`SidebarMenuSubButton`] 共用。
struct RowSpec {
    label: SharedString,
    /// 名称会变的行(工作区行)用固定的键,换名时菜单和焦点不丢。
    stable_key: Option<&'static str>,
    icon: Option<Glyph>,
    avatar: Option<SharedString>,
    status: Option<SidebarStatus>,
    dot: Option<SidebarDot>,
    active: bool,
    disabled: bool,
    size: SidebarMenuSize,
    variant: SidebarButtonVariant,
    expanded: Option<bool>,
    trailing: Option<Glyph>,
    /// 尾部图标不占 24px 槽(工作区行的 chevron)。
    trailing_bare: bool,
    pad_start: f32,
    strong: bool,
    on_click: Option<Action>,
    href: Option<SharedString>,
    menu: Option<DropdownContent>,
}

impl RowSpec {
    fn new(label: SharedString) -> Self {
        Self {
            label,
            stable_key: None,
            icon: None,
            avatar: None,
            status: None,
            dot: None,
            active: false,
            disabled: false,
            size: SidebarMenuSize::Default,
            variant: SidebarButtonVariant::Default,
            expanded: None,
            trailing: None,
            trailing_bare: false,
            pad_start: 8.0,
            strong: false,
            on_click: None,
            href: None,
            menu: None,
        }
    }

    /// 同一级里认行用的键。
    fn key(&self) -> SharedString {
        self.stable_key
            .map_or_else(|| self.label.clone(), SharedString::from)
    }
}

macro_rules! row_builders {
    ($name:ident) => {
        impl $name {
            /// `label` 在同一级里唯一。
            pub fn new(label: impl Into<SharedString>) -> Self {
                Self(RowSpec::new(label.into()))
            }

            pub fn icon(mut self, icon: Glyph) -> Self {
                self.0.icon = Some(icon);
                self
            }

            /// 当前行。
            pub fn active(mut self, active: bool) -> Self {
                self.0.active = active;
                self
            }

            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }

            pub fn size(mut self, size: SidebarMenuSize) -> Self {
                self.0.size = size;
                self
            }

            pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
                self.0.on_click = Some(Rc::new(handler));
                self
            }
        }
    };
}

/// 菜单行。
pub struct SidebarMenuButton(RowSpec);
/// 子菜单行。
pub struct SidebarMenuSubButton(RowSpec);

row_builders!(SidebarMenuButton);
row_builders!(SidebarMenuSubButton);

impl SidebarMenuSubButton {
    /// 链接地址:点按或 Enter 时打开,在 `on_click` 之后。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.0.href = Some(href.into());
        self
    }
}

impl SidebarMenuButton {
    /// 20px 圆形字母头像,占图标位。
    pub fn avatar(mut self, initials: impl Into<SharedString>) -> Self {
        self.0.avatar = Some(initials.into());
        self
    }

    /// 图标位画状态圆点;`Active` 等同当前行。
    pub fn status(mut self, status: SidebarStatus) -> Self {
        self.0.status = Some(status);
        self
    }

    pub fn dot(mut self, dot: SidebarDot) -> Self {
        self.0.dot = Some(dot);
        self
    }

    pub fn variant(mut self, variant: SidebarButtonVariant) -> Self {
        self.0.variant = variant;
        self
    }

    /// 父行的展开状态:行尾画 chevron。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded = Some(expanded);
        self
    }

    /// 行尾 24px 槽里的图标。
    pub fn trailing(mut self, glyph: Glyph) -> Self {
        self.0.trailing = Some(glyph);
        self
    }

    /// 点开下拉菜单;宽度默认比行宽 10px、至少 240。
    pub fn menu(mut self, menu: DropdownContent) -> Self {
        self.0.menu = Some(menu);
        self
    }
}

/// 一行菜单:按钮、徽标、动作与子菜单。
pub struct SidebarMenuItem {
    row: RowSpec,
    badge: Option<SharedString>,
    actions: Vec<SidebarActionSpec>,
    show_on_hover: bool,
    sub: Option<SidebarMenuSub>,
    /// 加载占位;值是要不要图标方块。
    skeleton: Option<bool>,
}

macro_rules! item_builders {
    ($name:ident) => {
        impl $name {
            pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
                self.badge = Some(badge.into());
                self
            }

            pub fn action(mut self, action: SidebarAction) -> Self {
                self.actions.push(action.0);
                self
            }

            pub fn actions(mut self, actions: impl IntoIterator<Item = SidebarAction>) -> Self {
                self.actions.extend(actions.into_iter().map(|a| a.0));
                self
            }

            /// 动作只在行悬停、聚焦或菜单打开时显示并占位。
            pub fn show_on_hover(mut self, show_on_hover: bool) -> Self {
                self.show_on_hover = show_on_hover;
                self
            }
        }
    };
}

item_builders!(SidebarMenuItem);
item_builders!(SidebarMenuSubItem);

impl SidebarMenuItem {
    pub fn new(button: SidebarMenuButton) -> Self {
        Self {
            row: button.0,
            badge: None,
            actions: Vec::new(),
            show_on_hover: false,
            sub: None,
            skeleton: None,
        }
    }

    /// 加载中的占位行。
    pub fn skeleton(show_icon: bool) -> Self {
        Self {
            skeleton: Some(show_icon),
            ..Self::new(SidebarMenuButton::new(""))
        }
    }

    pub fn sub(mut self, sub: SidebarMenuSub) -> Self {
        self.sub = Some(sub);
        self
    }
}

/// 子菜单里的一行。
pub struct SidebarMenuSubItem {
    row: RowSpec,
    badge: Option<SharedString>,
    actions: Vec<SidebarActionSpec>,
    show_on_hover: bool,
}

impl SidebarMenuSubItem {
    pub fn new(button: SidebarMenuSubButton) -> Self {
        Self {
            row: button.0,
            badge: None,
            actions: Vec::new(),
            show_on_hover: false,
        }
    }
}

/// 缩进一级的子菜单。
pub struct SidebarMenuSub {
    open: bool,
    items: Vec<SidebarMenuSubItem>,
}

impl Default for SidebarMenuSub {
    fn default() -> Self {
        Self::new()
    }
}

impl SidebarMenuSub {
    pub fn new() -> Self {
        Self {
            open: true,
            items: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn child(mut self, item: SidebarMenuSubItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = SidebarMenuSubItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// 一棵菜单树:共用一个悬停高亮与焦点环,一个 Tab 停靠点。
#[derive(IntoElement)]
pub struct SidebarMenu {
    id: ElementId,
    size: Option<ZxSize>,
    focus_ring: bool,
    items: Vec<SidebarMenuItem>,
}

impl SidebarMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: None,
            focus_ring: true,
            items: Vec::new(),
        }
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// `false` 时键盘焦点只移动悬停底。
    pub fn focus_ring(mut self, focus_ring: bool) -> Self {
        self.focus_ring = focus_ring;
        self
    }

    pub fn child(mut self, item: SidebarMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = SidebarMenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

#[derive(Default)]
struct MenuState {
    focus: HashMap<SharedString, FocusHandle>,
    /// 菜单开着的行。
    open: HashSet<SharedString>,
    lit: Option<usize>,
}

/// 菜单一帧里所有行共用的量。
struct Frame {
    id: ElementId,
    state: Entity<MenuState>,
    group: Group,
    size: ZxSize,
    context: SidebarContext,
    rtl: bool,
    /// 本帧占 Tab 停靠点的行。
    stops: HashSet<SharedString>,
    focused: Option<usize>,
    ring: Option<(usize, Rc<Cell<Bounds<Pixels>>>)>,
    /// 下一行在整组里的序号。
    next: usize,
}

fn sub_key(parent: &SharedString, label: &SharedString) -> SharedString {
    format!("{parent}/{label}").into()
}

impl RenderOnce for SidebarMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar();
        let id = self.id;
        let size = resolve_size(self.size, cx);
        let state = window.use_keyed_state(child_id(&id, "zx-menu"), cx, |_, _| {
            MenuState::default()
        });
        let group = Group::new(child_id(&id, "zx-highlight"), window, cx);
        // H5:任何弹出菜单开着时冻结悬停。
        group.set_locked(!context.store.read(cx).popups.is_empty(), cx);

        // 可见且可用的行,按树序。
        let mut order: Vec<(SharedString, bool)> = Vec::new();
        for item in &self.items {
            if item.skeleton.is_some() {
                continue;
            }
            let current = |row: &RowSpec| row.active || row.status == Some(SidebarStatus::Active);
            if !item.row.disabled {
                order.push((item.row.key(), current(&item.row)));
            }
            if let Some(sub) = item.sub.as_ref().filter(|sub| sub.open) {
                for child in sub.items.iter().filter(|child| !child.row.disabled) {
                    order.push((
                        sub_key(&item.row.key(), &child.row.key()),
                        current(&child.row),
                    ));
                }
            }
        }
        let mut stops: HashSet<SharedString> = order
            .iter()
            .filter(|(_, current)| *current)
            .map(|(key, _)| key.clone())
            .collect();
        if stops.is_empty() {
            stops.extend(order.first().map(|(key, _)| key.clone()));
        }
        let handles: Vec<FocusHandle> = state.update(cx, |state, cx| {
            order
                .iter()
                .map(|(key, _)| {
                    state
                        .focus
                        .entry(key.clone())
                        .or_insert_with(|| cx.focus_handle())
                        .clone()
                })
                .collect()
        });

        let rtl = LayoutDirection::global(cx).is_rtl();
        let mut frame = Frame {
            id: id.clone(),
            state: state.clone(),
            group: group.clone(),
            size,
            context,
            rtl,
            stops,
            focused: None,
            ring: None,
            next: 0,
        };
        let selection = Group::new(child_id(&id, "zx-selection"), window, cx);
        let border = color(cx.zx().colors().border);
        let active_fill = color(cx.zx().colors().active);
        let indicator = Indicator::fill().color(active_fill);

        let mut rows: Vec<AnyElement> = Vec::with_capacity(self.items.len());
        for (position, item) in self.items.into_iter().enumerate() {
            if let Some(show_icon) = item.skeleton {
                rows.push(skeleton(position, show_icon, size, window, cx));
                continue;
            }
            let SidebarMenuItem {
                row,
                badge,
                actions,
                show_on_hover,
                sub,
                ..
            } = item;
            let parent = row.key();
            let selected = row.active || row.status == Some(SidebarStatus::Active);
            let parts = RowParts {
                key: parent.clone(),
                sub: false,
                row,
                badge,
                actions,
                show_on_hover,
            };
            let button = menu_row(&mut frame, parts, window, cx);
            let button = selection.item(position, button).selected(selected);
            let mut entry = div().flex().flex_col().min_w_0().child(button);
            if let Some(sub) = sub {
                let level = Group::new(
                    child_id(&id, format!("zx-selection-{parent}")),
                    window,
                    cx,
                );
                let mut children: Vec<AnyElement> = Vec::new();
                if sub.open || !sub.items.is_empty() {
                    for (index, child) in sub.items.into_iter().enumerate() {
                        let SidebarMenuSubItem {
                            row,
                            badge,
                            actions,
                            show_on_hover,
                        } = child;
                        let selected = row.active;
                        let parts = RowParts {
                            key: sub_key(&parent, &row.key()),
                            sub: true,
                            row,
                            badge,
                            actions,
                            show_on_hover,
                        };
                        let button = menu_row(&mut frame, parts, window, cx);
                        children.push(
                            level
                                .item(index, button)
                                .selected(selected)
                                .into_any_element(),
                        );
                    }
                }
                // M13:左线对齐父行图标中心,子行文字与父行文字对齐。
                let list = div()
                    .flex()
                    .flex_col()
                    .pt(px(2.))
                    .map(|list| {
                        if rtl {
                            list.mr(px(15.)).pr(px(8.)).border_r_1()
                        } else {
                            list.ml(px(15.)).pl(px(8.)).border_l_1()
                        }
                    })
                    .border_color(border)
                    .child(
                        level
                            .container()
                            .indicator(indicator.clone())
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .children(children),
                    );
                // 外层撑满:量高度时子列表按内容收窄,子行的高亮就只有文字那么宽。
                entry = entry.child(collapse(
                    child_id(&id, format!("zx-sub-{parent}")),
                    sub.open,
                    div().flex().flex_col().w_full().child(list),
                ));
            }
            rows.push(entry.into_any_element());
        }

        // 键盘焦点移动时高亮跟着走;指针按下即撤掉。
        let focused = frame.focused;
        if state.read(cx).lit != focused {
            state.update(cx, |state, _| state.lit = focused);
            group.set_active(focused, cx);
        }
        let ring = self.focus_ring.then(|| {
            focus_ring_layer(child_id(&id, "zx-ring"), frame.ring.take(), window, cx)
        });
        let keys: Vec<FocusHandle> = handles;
        let list = group
            .container()
            .highlight(Highlight::new())
            .relative()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(rows)
            .children(ring);
        let list = selection
            .container()
            .indicator(indicator)
            .relative()
            .flex()
            .flex_col()
            .child(list);
        div()
            .id(id)
            .debug_selector(|| "zx-sidebar-menu".into())
            .role(Role::List)
            .min_w_0()
            .zx_text(TextRole::Body, size)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let Some(at) = keys.iter().position(|focus| focus.is_focused(window)) else {
                    return;
                };
                let count = keys.len();
                let (back, forward) = if rtl {
                    ("right", "left")
                } else {
                    ("left", "right")
                };
                let next = match event.keystroke.key.as_str() {
                    "down" => (at + 1) % count,
                    "up" => (at + count - 1) % count,
                    key if key == forward => (at + 1) % count,
                    key if key == back => (at + count - 1) % count,
                    "home" => 0,
                    "end" => count - 1,
                    _ => return,
                };
                window.focus(&keys[next], cx);
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(list)
    }
}

struct RowParts {
    key: SharedString,
    sub: bool,
    row: RowSpec,
    badge: Option<SharedString>,
    actions: Vec<SidebarActionSpec>,
    show_on_hover: bool,
}

fn menu_row(
    frame: &mut Frame,
    parts: RowParts,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let RowParts {
        key,
        sub,
        row,
        badge,
        actions,
        show_on_hover,
    } = parts;
    let index = frame.next;
    frame.next += 1;
    let id = child_id(&frame.id, format!("row-{key}"));
    let focus = frame.state.update(cx, |state, cx| {
        state
            .focus
            .entry(key.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone()
    });
    let focus = focus.tab_stop(!row.disabled && frame.stops.contains(&key));
    let keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
    if keyboard {
        frame.focused = Some(index);
    }
    let bounds = window
        .use_keyed_state(child_id(&id, "zx-bounds"), cx, |_, _| {
            Rc::new(Cell::new(Bounds::default()))
        })
        .read(cx)
        .clone();
    let row_width = f32::from(bounds.get().size.width);
    if keyboard {
        frame.ring = Some((index, bounds.clone()));
    }

    let size = frame.size;
    let dense = size == ZxSize::Compact;
    let height = match (sub, row.size) {
        (false, SidebarMenuSize::Default) if dense => 28.0,
        (false, SidebarMenuSize::Default) => 32.0,
        (false, SidebarMenuSize::Sm) => 28.0,
        (_, SidebarMenuSize::Lg) => 48.0,
        (true, SidebarMenuSize::Default) if dense => 24.0,
        (true, SidebarMenuSize::Default) => 28.0,
        (true, SidebarMenuSize::Sm) => 24.0,
    };
    let text_size = if row.size == SidebarMenuSize::Sm {
        ZxSize::Compact
    } else {
        size
    };
    let icon_size = size.sizes().icon;
    let current = row.active || row.status == Some(SidebarStatus::Active);
    let menu_open = frame.state.read(cx).open.contains(&key)
        || actions.iter().any(|action| {
            frame
                .state
                .read(cx)
                .open
                .contains(&sub_key(&key, &action.label))
        });
    let pointed = frame.group.active(cx) == Some(index);
    let lit = !row.disabled && (pointed || keyboard);
    let actions_focused = actions.len() > 0
        && frame
            .state
            .read(cx)
            .focus
            .get(&sub_key(&key, &"zx-actions".into()))
            .is_some_and(|focus| focus.contains_focused(window, cx));
    let revealed = !show_on_hover || lit || menu_open || actions_focused;

    let theme = cx.zx();
    let palette = theme.colors();
    let radius = px(theme.radii().item);
    let dot_radius = px(9999.);
    let (muted, foreground) = (color(palette.muted_foreground), color(palette.foreground));
    let (background, border) = (color(palette.background), color(palette.border));
    let avatar_bg = color(palette.muted);
    // 头像内缩描边:浅色黑 10%,深色白 10%。
    let avatar_edge = color_alpha(
        if theme.is_dark() { 0xFFFFFFFF } else { 0x000000FF },
        0.1,
    );
    let ink = if current || lit || row.strong || menu_open {
        foreground
    } else {
        muted
    };
    let ink = ease(child_id(&id, "zx-ink"), ink, Tier::Fast, window, cx);
    let emphasized = current || lit || menu_open;

    // M9:行尾留白按实际内容算。
    let count = actions.len() as f32;
    let actions_width = if actions.is_empty() {
        0.0
    } else {
        24.0 * count + 4.0 * (count - 1.0)
    };
    let pad_end = match (badge.is_some(), !actions.is_empty() && revealed) {
        (false, false) => 8.0,
        (false, true) => 6.0 + actions_width + 4.0,
        (true, false) => 36.0,
        (true, true) => 8.0 + 24.0 + 4.0 + actions_width + 4.0,
    };
    let pad_end = ease(child_id(&id, "zx-pad"), pad_end, Tier::Fast, window, cx);

    let icon: Option<AnyElement> = if let Some(initials) = row.avatar {
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(20.))
                .mx(px(-2.))
                .rounded(dot_radius)
                .bg(avatar_bg)
                .border_1()
                .border_color(avatar_edge)
                .text_size(px(9.))
                .child(initials)
                .into_any_element(),
        )
    } else if let Some(icon) = row.icon {
        Some(
            glyph(icon)
                .size(px(icon_size))
                .stroke_width(if emphasized { 2.0 } else { 1.5 })
                .into_any_element(),
        )
    } else {
        let dot = row.dot.or(row.status.map(|status| match status {
            SidebarStatus::Idle => SidebarDot::Ring,
            SidebarStatus::Active | SidebarStatus::Unread => SidebarDot::Filled,
        }));
        dot.map(|dot| {
            let tone = if emphasized {
                foreground.opacity(0.6)
            } else {
                muted.opacity(0.5)
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(icon_size))
                .child(div().size(px(8.)).rounded(dot_radius).map(|circle| match dot {
                    SidebarDot::Filled => circle.bg(tone),
                    SidebarDot::Ring => circle.border_1().border_color(tone),
                }))
                .into_any_element()
        })
    };

    let name = if row.status == Some(SidebarStatus::Unread) {
        SharedString::from(format!("{}, unread", row.label))
    } else {
        row.label.clone()
    };
    let trailing = row.trailing;
    let chevron = row.expanded.map(|open| {
        let turn = ease(
            child_id(&id, "zx-turn"),
            if open { 90.0 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        // C6:展开且静止时不可见。
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(24.))
            .when(open && !lit, |slot| slot.opacity(0.0))
            .child(
                glyph(if frame.rtl {
                    Glyph::ChevronLeft
                } else {
                    Glyph::ChevronRight
                })
                .rotate(if frame.rtl { -turn } else { turn })
                .size(px(icon_size))
                .stroke_width(if emphasized { 2.0 } else { 1.5 }),
            )
    });
    let pad_end = if chevron.is_some() { 6.0 } else { pad_end };
    let trailing = trailing.map(|trailing| {
        let icon = glyph(trailing)
            .size(px(icon_size))
            .stroke_width(if emphasized { 2.0 } else { 1.5 });
        if row.trailing_bare {
            // 工作区行只有名称是正文色,chevron 随行的点亮变色。
            div()
                .flex()
                .flex_none()
                .text_color(if lit || menu_open { foreground } else { muted })
                .child(icon)
        } else {
            // C6:24px 槽右移 2px,图标落在动作按钮的竖轴上。
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(24.))
                .map(|slot| {
                    if frame.rtl {
                        slot.ml(px(-2.))
                    } else {
                        slot.mr(px(-2.))
                    }
                })
                .child(icon)
        }
    });

    let on_click = row.on_click;
    let disabled = row.disabled;
    let mut button = BaseButton::new(id.clone())
        .track_focus(&focus)
        .accessibility_label(name)
        .disabled(disabled)
        .selected(current);
    if sub {
        button = button.role(Role::Link);
    }
    let href = row.href;
    if on_click.is_some() || href.is_some() {
        button = button.on_click(move |_, window, cx| {
            if let Some(on_click) = &on_click {
                on_click(window, cx);
            }
            if let Some(href) = &href {
                cx.open_url(href);
            }
        });
    }
    let selector = key.clone();
    let button = button
        .when_some(row.expanded, |button, open| button.aria_expanded(open))
        .relative()
        .flex()
        .when(frame.rtl, |button| button.flex_row_reverse())
        .items_center()
        .w_full()
        .min_w_0()
        .h(px(height))
        .gap(px(8.))
        .map(|button| {
            if frame.rtl {
                button.pr(px(row.pad_start)).pl(px(pad_end))
            } else {
                button.pl(px(row.pad_start)).pr(px(pad_end))
            }
        })
        .rounded(radius)
        .zx_text(TextRole::Body, text_size)
        .text_color(ink)
        .when(row.variant == SidebarButtonVariant::Outline, |button| {
            // 描边画在里面,不挤动内容。
            button.bg(background).child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius)
                    .border_1()
                    .border_color(border),
            )
        })
        .when(!disabled, |button| button.cursor_pointer())
        .child(measure(bounds))
        .children(icon)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(weighted_text(row.label, current || row.strong)),
        )
        .children(chevron)
        .children(trailing);

    let body: AnyElement = match row.menu {
        Some(menu) => {
            // C3:比触发行宽 10px、至少 240。
            let mut menu = popup(menu);
            if menu.width.is_none() {
                menu = menu.width(px((row_width + 10.0).max(240.0)));
            }
            let state = frame.state.clone();
            let context = frame.context.clone();
            let open_key = key.clone();
            let popup = id.clone();
            DropdownMenu::new(child_id(&id, "zx-menu"))
                .trigger_focus(&focus)
                .fill_trigger()
                .disabled(disabled)
                .on_open_change(move |open, _, cx| {
                    state.update(cx, |state, cx| {
                        if open {
                            state.open.insert(open_key.clone());
                        } else {
                            state.open.remove(&open_key);
                        }
                        cx.notify();
                    });
                    context.set_popup(&popup, open, cx);
                })
                .child(DropdownTrigger::element(button))
                .child(menu)
                .into_any_element()
        }
        None => button.into_any_element(),
    };

    let top = (height - 20.0) / 2.0;
    let rtl = frame.rtl;
    let badge_selector = key.clone();
    let has_badge = badge.is_some();
    let badge = badge.map(|badge| {
        div()
            .debug_selector(move || format!("zx-sidebar-badge-{badge_selector}"))
            .absolute()
            .top(px(top))
            .map(|this| if rtl { this.left(px(8.)) } else { this.right(px(8.)) })
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(20.))
            .h(px(20.))
            .px(px(4.))
            .zx_text(TextRole::Micro, size)
            .text_color(if current { foreground } else { muted })
            .when(current, |badge| {
                badge.font_weight(Weight::Semibold.font_weight())
            })
            .child(badge)
    });

    let cluster = (!actions.is_empty()).then(|| {
        let focus = frame.state.update(cx, |state, cx| {
            state
                .focus
                .entry(sub_key(&key, &"zx-actions".into()))
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        let buttons: Vec<AnyElement> = actions
            .into_iter()
            .map(|action| {
                let open_key = sub_key(&key, &action.label);
                let action_id = child_id(&id, format!("action-{}", action.label));
                let state = frame.state.clone();
                // 菜单开合记在菜单状态里,行的留白与动作显隐据此保持。
                let on_menu = move |open: bool, cx: &mut App| {
                    state.update(cx, |state, cx| {
                        if open {
                            state.open.insert(open_key.clone());
                        } else {
                            state.open.remove(&open_key);
                        }
                        cx.notify();
                    })
                };
                action_element(action_id, action, on_menu, window, cx)
            })
            .collect();
        let offset = px(if has_badge { 34. } else { 6. });
        div()
            .absolute()
            .top(px((height - 24.0) / 2.0))
            .map(|this| if rtl { this.left(offset) } else { this.right(offset) })
            .track_focus(&focus.tab_stop(false))
            .when(!revealed, |this| this.opacity(0.0))
            .child(
                TooltipGroup::new(child_id(&id, "zx-actions"))
                    .flex()
                    .gap(px(4.))
                    .children(buttons),
            )
    });

    let row = div()
        .debug_selector(move || format!("zx-sidebar-row-{selector}"))
        .relative()
        .min_w_0()
        .when(disabled, |row| row.opacity(0.5))
        .child(body)
        .children(badge)
        .children(cluster);
    frame
        .group
        .item(index, row)
        .disabled(disabled)
        .into_any_element()
}

/// M12:加载占位行。
fn skeleton(
    position: usize,
    show_icon: bool,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    const WIDTHS: [f32; 5] = [0.62, 0.74, 0.55, 0.82, 0.68];
    let opacity = if cx.reduce_motion() {
        1.0
    } else {
        window.request_animation_frame();
        pulse(cx)
    };
    let fill = color(cx.zx().colors().hover);
    let bar = move || div().h(px(16.)).rounded(px(6.)).bg(fill).opacity(opacity);
    div()
        .debug_selector(|| "zx-sidebar-skeleton".into())
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .h(px(if size == ZxSize::Compact { 28. } else { 32. }))
        .when(show_icon, |row| row.child(bar().flex_none().w(px(16.))))
        .child(bar().flex_1().max_w(relative(WIDTHS[position % WIDTHS.len()])))
        .into_any_element()
}

/// 脉冲:周期中点降到一半不透明度。
pub(crate) fn pulse(cx: &App) -> f32 {
    thread_local!(static START: Cell<Option<web_time::Instant>> = const { Cell::new(None) });
    let now = cx.background_executor().now();
    let start = START.get().unwrap_or(now);
    START.set(Some(start));
    let period = Timing::LOOP_PULSE.duration.as_secs_f32();
    let turn = now.saturating_duration_since(start).as_secs_f32() % period / period;
    let half = 1.0 - (2.0 * turn - 1.0).abs();
    let eased = match Timing::LOOP_PULSE.curve {
        Curve::Bezier([x1, y1, x2, y2]) => {
            gpui_kit::base::animation::cubic_bezier(x1, y1, x2, y2)(half)
        }
        _ => half,
    };
    1.0 - 0.5 * eased
}

/// 开合侧栏的按钮。给了子元素时用它代替面板图标。
#[derive(IntoElement)]
pub struct SidebarTrigger {
    id: ElementId,
    compact: bool,
    plain: bool,
    on_click: Option<Action>,
    children: Vec<AnyElement>,
}

impl ParentElement for SidebarTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl SidebarTrigger {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            compact: false,
            plain: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    /// 在切换之前调用。
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// 28px 的小号。
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// 不画悬停底(工作区行里叠在字母方块上时)。
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar();
        let size = if self.compact || resolve_size(None, cx) == ZxSize::Compact {
            ButtonSize::IconCompact
        } else {
            ButtonSize::Icon
        };
        let open = if context.is_mobile {
            context.open_mobile
        } else {
            context.open
        };
        // 快捷键关闭时仍显示这一侧的默认键。
        let key = context
            .shortcut
            .clone()
            .unwrap_or_else(|| default_key(context.side));
        let right = context.side == SidebarSide::Right;
        let icon = if self.children.is_empty() {
            glyph(Glyph::Sidebar)
                .size(px(16.))
                .rotate(if right { 180.0 } else { 0.0 })
                .into_any_element()
        } else {
            div().flex().children(self.children).into_any_element()
        };
        let store = context.store.clone();
        let on_click = self.on_click;
        let button = Button::new(child_id(&self.id, "zx-button"))
            .variant(ButtonVariant::Ghost)
            .size(size)
            .label("Toggle Sidebar")
            .child(icon)
            .when(self.plain, |button| button.lit(false))
            .on_click(move |_, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(window, cx);
                }
                toggle(&store, window, cx);
            });
        // 收起态的触发按钮也能悬停打开浮层。
        let bounds = (!context.open && !self.plain).then(|| {
            measure(context.store.read(cx).trigger.clone())
        });
        div()
            .debug_selector(|| "zx-sidebar-trigger".into())
            .relative()
            .flex()
            .flex_none()
            .children(bounds)
            .child(
                Tooltip::new(child_id(&self.id, "zx-tooltip"))
                    .content(if open {
                        "Collapse sidebar"
                    } else {
                        "Expand sidebar"
                    })
                    .shortcut(key)
                    .side(crate::primitives::Side::Bottom)
                    .child(button),
            )
    }
}

/// 侧栏里的输入框;给了 [`Self::search`] 时左边放大镜、右边快捷键提示。
#[derive(IntoElement)]
pub struct SidebarInput {
    id: ElementId,
    placeholder: SharedString,
    label: Option<SharedString>,
    search: Option<SharedString>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_value_change: Option<TextHandler>,
}

impl SidebarInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            placeholder: SharedString::default(),
            label: None,
            search: None,
            value: None,
            default_value: None,
            on_value_change: None,
        }
    }

    /// 受控文字。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 非受控的初始文字。
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// 每次输入时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 搜索框:`keys` 是右端悬停或聚焦时显示的快捷键。
    pub fn search(mut self, keys: impl Into<SharedString>) -> Self {
        self.search = Some(keys.into());
        self
    }
}

impl RenderOnce for SidebarInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "zx-input"), cx, |_, cx| {
            (cx.focus_handle(), false)
        });
        let (focus, hovered) = {
            let (focus, hovered) = state.read(cx);
            (focus.clone(), *hovered)
        };
        let focused = focus.contains_focused(window, cx);
        let size = resolve_size(None, cx);
        let theme = cx.zx();
        let palette = theme.colors();
        let (muted, border) = (color(palette.muted), color(palette.border));
        let (card, ring) = (color(palette.surface_3), color(palette.focus_ring));
        let placeholder = color(palette.muted_foreground);
        let (fill, outline) = if focused {
            let keyboard = window.last_input_was_keyboard();
            (card, if keyboard { ring } else { border })
        } else if hovered {
            (muted.opacity(0.5), border)
        } else {
            (muted.opacity(0.0), border.opacity(0.0))
        };
        let height = if size == ZxSize::Compact { 28. } else { 32. };
        let search = self.search;
        let mut input = crate::Input::new(self.id.clone())
            .placeholder(self.placeholder)
            .size(size)
            .h(px(height))
            .bg(fill)
            .border_color(outline)
            .when_some(self.label, |input, label| input.aria_label(label));
        input = if search.is_some() {
            input.pl(px(32.)).pr(px(48.))
        } else {
            input.px(px(12.))
        };
        if let Some(value) = self.value {
            input = input.value(value);
        }
        if let Some(value) = self.default_value {
            input = input.default_value(value);
        }
        if let Some(handler) = self.on_value_change {
            input = input.on_value_change(move |value, window, cx| handler(value, window, cx));
        }
        let shown = ease(
            child_id(&self.id, "zx-keys"),
            if hovered || focused { 1.0 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        div()
            .id(child_id(&self.id, "zx-wrap"))
            .debug_selector(|| "zx-sidebar-input".into())
            .relative()
            .flex_none()
            .w_full()
            .track_focus(&focus.tab_stop(false))
            .on_hover(move |over, _, cx| {
                state.update(cx, |state, cx| {
                    state.1 = *over;
                    cx.notify();
                })
            })
            .child(input)
            .when_some(search, |root, keys| {
                root.child(
                    div()
                        .absolute()
                        .left(px(8.))
                        .top(px((height - size.sizes().icon) / 2.))
                        .text_color(placeholder)
                        .child(glyph(Glyph::Search).size(px(size.sizes().icon))),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(8.))
                        .top_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .opacity(shown)
                        .child(KbdGroup::new(keys)),
                )
            })
    }
}

/// C1:工作区行。20px 字母方块;给了菜单时行可点,浮层里方块换成收起按钮。
#[derive(IntoElement)]
pub struct SidebarWorkspace {
    id: ElementId,
    name: SharedString,
    menu: Option<DropdownContent>,
}

impl SidebarWorkspace {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            menu: None,
        }
    }

    pub fn menu(mut self, menu: DropdownContent) -> Self {
        self.menu = Some(menu);
        self
    }
}

impl RenderOnce for SidebarWorkspace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar();
        let size = resolve_size(None, cx);
        let height = if size == ZxSize::Compact { 28.0 } else { 32.0 };
        let theme = cx.zx();
        let palette = theme.colors();
        let (foreground, background) = (color(palette.foreground), color(palette.background));
        let radius = px(theme.radii().item.min(6.0));
        let rtl = LayoutDirection::global(cx).is_rtl();
        let initial: SharedString = self
            .name
            .chars()
            .next()
            .map(String::from)
            .unwrap_or_default()
            .into();
        let peek = ease(
            child_id(&self.id, "zx-peek"),
            if context.is_peeking { 1.0 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let row: AnyElement = match self.menu {
            Some(menu) => {
                let mut button = SidebarMenuButton::new(self.name.clone()).menu(menu);
                button.0.stable_key = Some("workspace");
                button.0.pad_start = 32.0;
                button.0.strong = true;
                // 行宽不足 7rem 时不放 chevron。
                if f32::from(context.width) - 16.0 >= 112.0 {
                    button = button.trailing(Glyph::ChevronDown);
                    button.0.trailing_bare = true;
                }
                SidebarMenu::new(child_id(&self.id, "zx-menu"))
                    .child(SidebarMenuItem::new(button))
                    .into_any_element()
            }
            None => div()
                .flex()
                .items_center()
                .h(px(32.))
                .pl(px(32.))
                .font_weight(Weight::Semibold.font_weight())
                .child(self.name.clone())
                .into_any_element(),
        };
        let slot = move || {
            div()
                .absolute()
                .top(px((height - 20.0) / 2.0))
                .map(|this| if rtl { this.right(px(6.)) } else { this.left(px(6.)) })
                .flex()
                .items_center()
                .justify_center()
                .size(px(20.))
        };
        div()
            .relative()
            .min_w_0()
            .child(row)
            .child(
                slot()
                    .debug_selector(|| "zx-sidebar-workspace-mark".into())
                    .rounded(radius)
                    .bg(foreground)
                    .text_color(background)
                    .text_size(px(10.))
                    .font_weight(Weight::Semibold.font_weight())
                    .opacity(1.0 - peek)
                    .child(initial),
            )
            .when(peek > 0.0, |root| {
                root.child(
                    slot().opacity(peek).child(
                        SidebarTrigger::new(child_id(&self.id, "zx-trigger"))
                            .compact(true)
                            .plain(true),
                    ),
                )
            })
    }
}

/// 页脚的提示卡。
pub struct SidebarCallout {
    value: SharedString,
    title: SharedString,
    body: SharedString,
}

impl SidebarCallout {
    pub fn new(
        value: impl Into<SharedString>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            body: body.into(),
        }
    }
}

type Dismiss = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// C7:提示卡堆叠,最前面一张在下标 0。
#[derive(IntoElement)]
pub struct SidebarCallouts {
    id: ElementId,
    banner: bool,
    callouts: Vec<SidebarCallout>,
    on_dismiss: Option<Dismiss>,
}

impl SidebarCallouts {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            banner: false,
            callouts: Vec::new(),
            on_dismiss: None,
        }
    }

    /// 带横幅图,不随悬停展开。
    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }

    pub fn child(mut self, callout: SidebarCallout) -> Self {
        self.callouts.push(callout);
        self
    }

    pub fn children(mut self, callouts: impl IntoIterator<Item = SidebarCallout>) -> Self {
        self.callouts.extend(callouts);
        self
    }

    /// 关掉一张后调用;调用方从列表里去掉它。
    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct CalloutState {
    reveals: HashMap<SharedString, Reveal>,
    leaving: HashSet<SharedString>,
    hovered: bool,
    started: bool,
    /// 每张卡内容的自然高度,按布局结果记。
    heights: HashMap<SharedString, Rc<Cell<Bounds<Pixels>>>>,
    /// 每张卡离底的距离:关掉时原地退场。
    bottoms: HashMap<SharedString, f32>,
}

struct CalloutFrame {
    value: f32,
    leaving: bool,
    height: f32,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

impl RenderOnce for SidebarCallouts {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let state = window.use_keyed_state(id.clone(), cx, |_, _| CalloutState::default());
        // 新卡从下方淡入;首屏直接在位。
        let (frames, hovered, finished) = state.update(cx, |state, cx| {
            let first = !state.started;
            state.started = true;
            let present = |value: &SharedString| self.callouts.iter().any(|c| &c.value == value);
            state.reveals.retain(|value, _| present(value));
            state.leaving.retain(&present);
            state.heights.retain(|value, _| present(value));
            state.bottoms.retain(|value, _| present(value));
            let mut frames = Vec::with_capacity(self.callouts.len());
            let mut finished = Vec::new();
            for callout in &self.callouts {
                let leaving = state.leaving.contains(&callout.value);
                let reveal = state
                    .reveals
                    .entry(callout.value.clone())
                    .or_insert_with(|| Reveal::new(first, Tier::Moderate, cx));
                let value = reveal.tick(!leaving, window, cx).clamp(0.0, 1.0);
                if leaving && reveal.is_hidden() {
                    finished.push(callout.value.clone());
                }
                let bounds = state.heights.entry(callout.value.clone()).or_default().clone();
                frames.push(CalloutFrame {
                    value,
                    leaving,
                    height: f32::from(bounds.get().size.height),
                    bounds,
                });
            }
            (frames, state.hovered, finished)
        });
        if let Some(handler) = &self.on_dismiss {
            for value in finished {
                let handler = handler.clone();
                window.defer(cx, move |window, cx| handler(&value, window, cx));
            }
        }

        // 展开成竖列的进度。
        let fanned = hovered && !self.banner;
        let fan = spring(
            child_id(&id, "zx-fan"),
            if fanned { 1.0 } else { 0.0 },
            Tier::Moderate,
            window,
            cx,
        )
        .clamp(0.0, 1.0);
        let level = surface_level();
        let theme = cx.zx();
        let radius = px(theme.radii().container);
        let muted = color(theme.colors().muted_foreground);
        let accent = color(theme.accent());
        let size = resolve_size(None, cx);
        // 正在退场的卡不占位次:后一张立刻顶上来。
        let standing = || frames.iter().filter(|frame| !frame.leaving);
        // 最前一张后面最多露两张,每张向上 12px。
        let behind = standing().count().saturating_sub(1).min(2);
        let front_height = standing().next().map_or(0.0, |frame| frame.height);
        let above: f32 = standing().skip(1).map(|frame| frame.height + 4.0).sum();
        let measured: Vec<(Rc<Cell<Bounds<Pixels>>>, f32)> = frames
            .iter()
            .map(|frame| (frame.bounds.clone(), frame.height))
            .collect();

        let mut cards: Vec<AnyElement> = Vec::new();
        let mut departing: Vec<AnyElement> = Vec::new();
        let mut next_index = 0;
        let mut offset = 0.0;
        for (callout, frame) in self.callouts.into_iter().zip(frames) {
            let CalloutFrame {
                value,
                leaving,
                height,
                bounds,
            } = frame;
            let card_id = child_id(&id, format!("card-{}", callout.value));
            let (index, stacked) = if leaving {
                (0, 0.0)
            } else {
                next_index += 1;
                let index = next_index - 1;
                let stacked = offset;
                offset += height + 4.0;
                (index, stacked)
            };
            if !leaving && index > 2 && fan <= 0.0 {
                continue;
            }
            // 位次变化(后一张顶上来)走弹簧。
            let place = spring(
                child_id(&card_id, "zx-place"),
                index as f32,
                Tier::Moderate,
                window,
                cx,
            )
            .clamp(0.0, 2.0);
            let bottom = if leaving {
                state.read(cx).bottoms.get(&callout.value).copied().unwrap_or(0.0)
            } else {
                let bottom = mix(12.0 * place, stacked, fan);
                state.update(cx, |state, _| {
                    state.bottoms.insert(callout.value.clone(), bottom)
                });
                bottom
            };
            let scaled = front_height * (1.0 - 0.05 * place);
            let collapsed_height = if place < 1.0 {
                mix(height, front_height * 0.95, place)
            } else {
                scaled
            };
            let inset = mix(0.025 * place, 0.0, fan);
            let shown = if index > 2 { fan } else { 1.0 };
            // 叠在后面的卡点不到。
            let inert = !leaving && index > 0 && fan < 0.5;

            let over = window.use_keyed_state(card_id.clone(), cx, |_, _| false);
            let (surface, shadow) = if *over.read(cx) {
                ((level + 2).min(MAX_SURFACE), 3)
            } else {
                ((level + 1).min(MAX_SURFACE), 2)
            };
            let dismiss = (!inert).then(|| {
                let state = state.clone();
                let value = callout.value.clone();
                SidebarAction::new(format!("Dismiss {}", callout.title), Glyph::Close).on_click(
                    move |_, cx| {
                        state.update(cx, |state, cx| {
                            state.leaving.insert(value.clone());
                            cx.notify();
                        })
                    },
                )
            });
            let selector = callout.value.clone();
            let rise = if cx.reduce_motion() || leaving {
                0.0
            } else {
                14.0 * (1.0 - value)
            };
            let content = div()
                .relative()
                .flex_none()
                .flex()
                .flex_col()
                .child(measure(bounds))
                .when(self.banner, |content| {
                    // gpui 的裁切是矩形的,横幅自己跟卡片的上圆角。
                    content.child(div().h(px(72.)).rounded_t(radius).bg(linear_gradient(
                        135.,
                        linear_color_stop(accent, 0.),
                        linear_color_stop(accent.opacity(0.2), 1.),
                    )))
                })
                .child(
                    div()
                        .pt(px(8.))
                        .pb(px(8.))
                        .pl(px(12.))
                        .pr(px(36.))
                        .child(
                            div()
                                .font_weight(Weight::Semibold.font_weight())
                                .child(callout.title),
                        )
                        .child(
                            div()
                                .zx_text(TextRole::Caption, size)
                                .text_color(muted)
                                .child(callout.body),
                        ),
                );
            let card = div()
                .id(card_id)
                .debug_selector(move || format!("zx-sidebar-callout-{selector}"))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(radius)
                .zx_surface(surface, shadow, cx)
                .opacity(value * shown)
                .on_hover(move |hovered, _, cx| {
                    over.update(cx, |over, cx| {
                        *over = *hovered;
                        cx.notify();
                    })
                })
                .map(|card| {
                    if leaving {
                        // 关掉的卡缩到 0.9 淡出。
                        let inset = 0.05 * (1.0 - value);
                        card.absolute()
                            .bottom(px(bottom))
                            .left(relative(inset))
                            .right(relative(inset))
                    } else if index == 0 {
                        card.relative()
                            .top(px(rise - bottom))
                            .ml(relative(inset))
                            .mr(relative(inset))
                    } else {
                        card.absolute()
                            .bottom(px(bottom - rise))
                            .h(px(mix(collapsed_height, height, fan)))
                            .left(relative(inset))
                            .right(relative(inset))
                    }
                })
                .child(content)
                .children(
                    dismiss.map(|dismiss| {
                        div().absolute().top(px(6.)).right(px(6.)).child(dismiss)
                    }),
                );
            let card = scoped(card).surface(surface).into_any_element();
            if leaving {
                departing.push(card);
            } else {
                cards.push(card);
            }
        }
        // 后面的卡先画,前面的盖住它。
        cards.reverse();
        // 卡片高度要等布局后才知道:变了就补一帧。
        let watch = canvas(
            move |_, window, _| {
                if measured
                    .iter()
                    .any(|(bounds, used)| (f32::from(bounds.get().size.height) - used).abs() > 0.5)
                {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0();
        let hover_state = state.clone();
        div()
            .id(child_id(&id, "zx-stack"))
            .debug_selector(|| "zx-sidebar-callouts".into())
            .relative()
            .flex_none()
            .flex()
            .flex_col()
            .pt(px(mix(12.0 * behind as f32, above, fan)))
            .on_hover(move |over, _, cx| {
                hover_state.update(cx, |state, cx| {
                    state.hovered = *over;
                    cx.notify();
                })
            })
            .children(cards)
            .children(departing)
            .child(watch)
    }
}
