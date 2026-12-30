//! Sidebar。手感记录见 `components/sidebar/craft.md`。
//!
//! 部件:`SidebarProvider` > `Sidebar` + `SidebarInset`;分区在 [`group`],菜单在 [`menu`],
//! 示例用的组合部件(顶栏、图标栏、工作区行、提示卡堆叠)在 [`extras`]。
//!
//! 与 Web 的差异:没有 cookie 持久化与 `asChild`。`useSidebar()` 在 Rust 里是
//! [`use_sidebar`];TSX 里用 Provider 的 `onStateChange`([`SidebarSnapshot`])读状态、
//! 用 ref 上的方法改状态。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_base::dialog as native_dialog;
use nsh_core::element::{
    ModalAnimation, layout_rtl, on_key_with_handle, request_animation_frame,
};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::time::now;
use nsh_core::{LayoutCurve, LayoutTransition, TouchEvent, TouchPhase, TransformKind};

use crate::button::{ButtonSize, ButtonSlot, ButtonVariant, button};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph};
use crate::kbd::{KbdTone, Keys, group_caps, keycaps, shortcut_mac};
use crate::menu::PopupCount;
use crate::primitives::{Scrub, ScrubPhase, Tier, fade, leave, scrub, travel};
use crate::theme::{
    Size, box_shadows, color, current_size, is_dark, palette, radii, radius, raise_surface,
    reduced_motion, surface_level,
};
use crate::tokens;
use crate::tooltip::{FollowCursor, TooltipBody, TooltipSide, tooltip};
use crate::typography::{SANS, TextRole, typed};
use crate::tokens::FontWeight as Weight;

mod extras;
mod group;
mod menu;
#[cfg(test)]
mod tests;

pub use extras::*;
pub use group::*;
pub use menu::*;

const WIDTH: f32 = 256.0;
const WIDTH_MOBILE: f32 = 288.0;
const BREAKPOINT: f32 = 768.0;
const WIDTH_MIN: f32 = 160.0;
const WIDTH_MAX: f32 = 360.0;
/// 拖到最小宽度以内这么多就预览收起。
const COLLAPSE_SLACK: f32 = 56.0;
/// 指针位移不到这个值算点击。
const DRAG_SLOP: f32 = 4.0;
/// 收起翻转后这段时间里的移动仍用弹簧。
const FLIP_GLIDE: Duration = Duration::from_millis(260);
const PEEK_OPEN: Duration = Duration::from_millis(150);
const PEEK_CLOSE: Duration = Duration::from_millis(250);
/// 指针出浮层矩形这么远才算离开。
const PEEK_REACH: f32 = 8.0;
/// 固定展开途中保持浮层摆法的时间。
const PIN_HOLD: Duration = Duration::from_millis(340);
/// 浮层与 floating 外观四周的留白。
const INSET: f32 = 8.0;
const PEEK_EDGE: f32 = 12.0;
const RAIL: f32 = 8.0;
const SCRIM: (u32, u32) = (0x0000_0066, 0x0000_00CC);
/// `shortcut` 未给时按 `side` 决定单键。
const AUTO_SHORTCUT: &str = "auto";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SidebarPeek {
    #[default]
    None,
    Hover,
    Click,
}

/// 浮层的呈现阶段:关闭与固定展开途中仍按浮层摆放。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Float {
    Off,
    Peek,
    Closing,
    Pinning,
}

/// 当前所在侧栏的状态,见 [`use_sidebar`]。
#[derive(Clone)]
pub struct SidebarState {
    open: Memo<bool>,
    request: Rc<dyn Fn(bool)>,
    open_mobile: Signal<bool>,
    mobile: Memo<bool>,
    /// 浮层被要求打开;是否真的浮出看 [`Self::is_peeking`]。
    peek_wanted: Signal<bool>,
    peeking: Memo<bool>,
    peek: Prop<SidebarPeek>,
    width: Memo<f32>,
    width_prop: Prop<f32>,
    /// 拖出来的宽度连同当时的 `width`:`width` 变了就作废。
    dragged: Signal<Option<(f32, f32)>>,
    width_mobile: Prop<f32>,
    side: Signal<SidebarSide>,
    variant: Signal<SidebarVariant>,
    collapsible: Signal<SidebarCollapsible>,
    shortcut: Memo<Option<SharedString>>,
    dragging: Signal<bool>,
    /// 最近用过的 `SidebarTrigger`,抽屉关闭后焦点还给它。
    last_trigger: Signal<Option<ElementRef>>,
    over_trigger: Signal<bool>,
    peek_timer: Rc<RefCell<Option<Spawned<()>>>>,
    /// 侧栏里开着的下拉菜单数:开着时浮层不收、高亮不动。
    popups: Signal<u32>,
}

impl SidebarState {
    /// `"expanded"` 或 `"collapsed"`。
    pub fn state(&self) -> &'static str {
        if self.open.get() {
            "expanded"
        } else {
            "collapsed"
        }
    }

    pub fn open(&self) -> bool {
        self.open.get()
    }

    pub fn set_open(&self, open: bool) {
        (self.request)(open);
    }

    pub fn open_mobile(&self) -> bool {
        self.open_mobile.get()
    }

    pub fn set_open_mobile(&self, open: bool) {
        self.open_mobile.set(open);
    }

    pub fn is_mobile(&self) -> bool {
        self.mobile.get()
    }

    /// 窄屏切换抽屉,桌面切换 `open`。
    pub fn toggle_sidebar(&self) {
        if self.mobile.get_untracked() {
            self.open_mobile.update(|open| *open = !*open);
        } else {
            let open = self.open.get_untracked();
            (self.request)(!open);
        }
    }

    pub fn is_peeking(&self) -> bool {
        self.peeking.get()
    }

    pub fn width(&self) -> f32 {
        self.width.get()
    }

    pub fn side(&self) -> SidebarSide {
        self.side.get()
    }

    pub fn shortcut(&self) -> Option<SharedString> {
        self.shortcut.get()
    }

    pub fn peek(&self) -> SidebarPeek {
        self.peek.get()
    }

    /// 触发按钮的提示文字与快捷键;快捷键关掉时仍给出该侧默认键。
    fn trigger_hint(&self) -> (SharedString, Keys) {
        let open = if self.mobile.get() {
            self.open_mobile.get()
        } else {
            self.open.get()
        };
        let label = if open {
            "Collapse sidebar"
        } else {
            "Expand sidebar"
        };
        let key = self
            .shortcut
            .get()
            .unwrap_or_else(|| default_key(self.side.get()).into());
        (label.into(), Keys::Text(key))
    }

    fn cancel_peek_timer(&self) {
        if let Some(timer) = self.peek_timer.borrow_mut().take() {
            timer.cancel();
        }
    }

    fn peek_show(&self) {
        self.cancel_peek_timer();
        self.peek_wanted.set(true);
    }

    fn peek_hide(&self) {
        self.cancel_peek_timer();
        self.peek_wanted.set(false);
    }

    fn peek_after(&self, delay: Duration, wanted: bool) {
        self.cancel_peek_timer();
        let target = self.peek_wanted;
        let timer = set_timeout(delay, move || target.set(wanted));
        *self.peek_timer.borrow_mut() = Some(timer);
    }

    /// 悬停打开模式下离开浮层:排一次收起,已经在等的不重排。
    fn peek_leave(&self) {
        if self.peek.get_untracked() == SidebarPeek::Hover
            && self.popups.get_untracked() == 0
            && self.peek_wanted.get_untracked()
            && self.peek_timer.borrow().is_none()
        {
            self.peek_after(PEEK_CLOSE, false);
        }
    }

    fn resize(&self, width: f32) {
        self.dragged
            .set(Some((self.width_prop.get_untracked(), width)));
    }

    /// 浮层从外缘起算的宽度与留白。
    fn float_box(&self) -> (f32, f32) {
        let floating = self.variant.get() == SidebarVariant::Floating;
        let margin = if floating { INSET } else { 0.0 };
        let trim = if floating { 2.0 * INSET } else { INSET };
        (margin, (self.width.get() - trim).max(0.0))
    }
}

fn default_key(side: SidebarSide) -> &'static str {
    match side {
        SidebarSide::Left => "[",
        SidebarSide::Right => "]",
    }
}

/// 当前侧栏的状态。只能在 `SidebarProvider` 的子树里调用。
pub fn use_sidebar() -> SidebarState {
    use_context::<SidebarState>()
        .expect("Sidebar 的部件和 use_sidebar() 要放在 <SidebarProvider> 里")
}

/// 有焦点的 Provider 个数,快捷键据此决定谁响应。
#[derive(Debug, Clone, Default, PartialEq)]
struct FocusedProviders(u32);

/// The props of [`SidebarProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarProviderProps {
    /// Controlled desktop open state.
    pub open: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default = true)]
    pub default_open: Prop<bool>,
    /// Lets the collapsed edge float the sidebar over the page without pinning it.
    #[prop(default)]
    pub peek: Prop<SidebarPeek>,
    /// Bare key that toggles the sidebar; null turns it off. Defaults to [ on the left and ] on
    /// the right.
    #[prop(default = Some(SharedString::from(AUTO_SHORTCUT)))]
    pub shortcut: Prop<Option<SharedString>>,
    /// Window width below which the sidebar becomes a modal drawer.
    #[prop(default = BREAKPOINT)]
    pub mobile_breakpoint: Prop<f32>,
    /// Width of the desktop sidebar in points.
    #[prop(default = WIDTH)]
    pub width: Prop<f32>,
    /// Width of the drawer in points.
    #[prop(default = WIDTH_MOBILE)]
    pub width_mobile: Prop<f32>,
    /// Sidebar and SidebarInset.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// What React's `useSidebar()` reads, reported by `onStateChange`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct SidebarSnapshot {
    /// `"expanded"` or `"collapsed"`.
    pub state: SharedString,
    pub open: bool,
    /// Whether the small-screen drawer is open.
    pub open_mobile: bool,
    /// The window is narrower than `mobileBreakpoint`.
    pub is_mobile: bool,
    /// The collapsed sidebar is floating over the page.
    pub is_peeking: bool,
    pub width: f64,
    pub side: SidebarSide,
    pub peek: SidebarPeek,
    pub shortcut: Option<SharedString>,
}

/// The events of a [`SidebarProvider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarProviderEvent {
    /// The trigger, rail or shortcut toggled the sidebar.
    OpenChange(bool),
    /// Something `useSidebar()` returns changed; also sent on mount.
    StateChange(SidebarSnapshot),
}

/// The ref methods of a [`SidebarProvider`], the setters of `useSidebar()`.
pub struct SidebarProviderApi {
    state: SidebarState,
}

#[methods]
impl SidebarProviderApi {
    /// Expands or collapses the desktop sidebar.
    pub fn set_open(&self, open: bool) {
        self.state.set_open(open);
    }

    /// Opens or closes the small-screen drawer.
    pub fn set_open_mobile(&self, open: bool) {
        self.state.set_open_mobile(open);
    }

    /// Toggles the drawer on small screens, the column otherwise.
    pub fn toggle_sidebar(&self) {
        self.state.toggle_sidebar();
    }
}

/// State, width and keyboard shortcut shared by a sidebar and the content beside it.
#[component(methods = SidebarProviderApi)]
pub fn SidebarProvider(
    props: SidebarProviderProps,
    cx: Scope<SidebarProviderEvent>,
) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own.get()));
    let mobile = computed(move || window().width.0 < props.mobile_breakpoint.get());
    let peek_wanted = signal(false);
    let peek = props.peek;
    let peeking = computed(move || {
        peek_wanted.get() && !open.get() && !mobile.get() && peek.get() != SidebarPeek::None
    });
    let dragged = signal(None::<(f32, f32)>);
    let width_prop = props.width;
    let width = computed(move || match dragged.get() {
        Some((base, width)) if base == width_prop.get() => width,
        _ => width_prop.get(),
    });
    let side = signal(SidebarSide::Left);
    let shortcut_prop = props.shortcut;
    let shortcut = computed(move || {
        shortcut_prop.get().map(|key| {
            if key == AUTO_SHORTCUT {
                default_key(side.get()).into()
            } else {
                key
            }
        })
    });
    let nested = use_context::<SidebarState>().is_some();
    let state = SidebarState {
        open,
        request: Rc::new(move |next| {
            if open.get_untracked() == next {
                return;
            }
            if props.open.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(SidebarProviderEvent::OpenChange(next));
        }),
        open_mobile: signal(false),
        mobile,
        peek_wanted,
        peeking,
        peek,
        width,
        width_prop,
        dragged,
        width_mobile: props.width_mobile,
        side,
        variant: signal(SidebarVariant::Sidebar),
        collapsible: signal(SidebarCollapsible::Offcanvas),
        shortcut,
        dragging: signal(false),
        last_trigger: signal(None),
        over_trigger: signal(false),
        peek_timer: Rc::default(),
        popups: signal(0),
    };
    provide_context(state.clone());
    provide_context(PopupCount(state.popups));
    cx.methods(SidebarProviderApi {
        state: state.clone(),
    });
    let snapshot = {
        let state = state.clone();
        computed(move || SidebarSnapshot {
            state: state.state().into(),
            open: state.open(),
            open_mobile: state.open_mobile(),
            is_mobile: state.is_mobile(),
            is_peeking: state.is_peeking(),
            width: f64::from(state.width()),
            side: state.side(),
            peek: state.peek(),
            shortcut: state.shortcut(),
        })
    };
    effect(move || {
        let snapshot = snapshot.get();
        untracked(|| cx.emit(SidebarProviderEvent::StateChange(snapshot)));
    });

    // 固定展开或关掉 peek 时,浮层与未到点的计时器一并清掉
    effect({
        let state = state.clone();
        move || {
            if state.open.get() || state.peek.get() == SidebarPeek::None || state.mobile.get() {
                untracked(|| state.peek_hide());
            }
        }
    });
    cleanup({
        let state = state.clone();
        move || state.cancel_peek_timer()
    });
    effect(move || {
        if peeking.get() {
            on_key("escape", move |_| peek_wanted.set(false));
        }
    });

    let root = element_ref();
    bind_shortcut(&state, root, nested);

    let root_width = Rc::new(Cell::new(0.0_f32));
    let measured = root_width.clone();
    // 指针离开浮层矩形(外扩 8)才收起,不看进出事件:浮层里的提示与菜单会抢走命中
    let track = {
        let state = state.clone();
        move |x: f32| {
            if !state.peeking.get_untracked() {
                return;
            }
            let (margin, panel) = untracked(|| state.float_box());
            let edge = margin + panel + PEEK_REACH;
            let from_edge = if state.side.get_untracked() == SidebarSide::Right {
                root_width.get() - x
            } else {
                x
            };
            if from_edge <= edge || state.over_trigger.get_untracked() {
                state.cancel_peek_timer();
            } else {
                state.peek_leave();
            }
        }
    };
    let pressed = {
        let state = state.clone();
        let width = measured.clone();
        move |x: f32| {
            if !state.peeking.get_untracked() || state.over_trigger.get_untracked() {
                return;
            }
            let (margin, panel) = untracked(|| state.float_box());
            let from_edge = if state.side.get_untracked() == SidebarSide::Right {
                width.get() - x
            } else {
                x
            };
            if from_edge > margin + panel && state.popups.get_untracked() == 0 {
                state.peek_hide();
            }
        }
    };
    let leaving = state.clone();

    let view = view()
        .element_ref(&root)
        .relative()
        .w_full()
        .min_h(move || -> Length { px(window().height.0).into() })
        .font_family(SANS.family)
        .text_size(move || -> Length { px(crate::typography::type_role(TextRole::Body).size).into() })
        .line_height(move || -> nsh_core::LineHeight {
            px(crate::typography::type_role(TextRole::Body).line_height).into()
        })
        .text_color(color(|p| p.foreground))
        .style_with(move |style| {
            // `side` 是物理侧:从右到左的布局里行本身已经翻转
            if (side.get() == SidebarSide::Right) != layout_rtl() {
                style.flex_row_reverse()
            } else {
                style.flex_row()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| measured.set(bounds.size.width.0))
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                track(event.position.x.0);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| leaving.peek_leave())
        .on_touch(move |event: &TouchEvent| {
            if event.phase == TouchPhase::Start
                && let Some(point) = event.points.first()
            {
                pressed(point.location.x.0);
            }
        });
    view.child(props.children)
}

/// 单键快捷键。同时挂着多个 Provider 时只响应一个:含焦点的最内层,否则最外层。
fn bind_shortcut(state: &SidebarState, root: ElementRef, nested: bool) {
    let focused = global::<FocusedProviders>();
    let within = Rc::new(Cell::new(false));
    let enter = {
        let within = within.clone();
        move || {
            if !within.replace(true) {
                focused.update(|count| count.0 += 1);
            }
        }
    };
    let exit = {
        let within = within.clone();
        move || {
            if within.replace(false) {
                focused.update(|count| count.0 = count.0.saturating_sub(1));
            }
        }
    };
    root.on_focus_in(enter);
    root.on_focus_out(exit.clone());
    cleanup(exit);

    let state = state.clone();
    effect(move || {
        let Some(key) = state.shortcut.get() else {
            return;
        };
        if key.is_empty() || state.collapsible.get() == SidebarCollapsible::None {
            return;
        }
        let key = key.to_lowercase();
        let slot: Rc<RefCell<Option<nsh_core::element::KeyBindingHandle>>> = Rc::default();
        let handler = {
            let (state, within, slot) = (state.clone(), within.clone(), slot.clone());
            move |_: &str| {
                let other = focused.with(|count| count.0) > u32::from(within.get());
                if !within.get() && (other || nested) {
                    if let Some(handle) = slot.borrow().as_ref() {
                        handle.pass_on();
                    }
                    return;
                }
                state.toggle_sidebar();
            }
        };
        let handle = on_key_with_handle(
            &key,
            KeyOptions {
                when: When::NotEditing,
                ..KeyOptions::default()
            },
            handler,
        );
        *slot.borrow_mut() = Some(handle);
    });
}

/// The props of [`Sidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarProps {
    /// Edge the sidebar sits on.
    #[prop(default)]
    pub side: Prop<SidebarSide>,
    /// Flat column, floating card, or a column beside an inset content card.
    #[prop(default)]
    pub variant: Prop<SidebarVariant>,
    /// Slides fully away, or stays as a static column.
    #[prop(default)]
    pub collapsible: Prop<SidebarCollapsible>,
    /// Shows the edge handle for resizing and collapsing.
    #[prop(default = true)]
    pub rail: Prop<bool>,
    /// Pins the handle's tooltip open or closed; unset follows hover.
    pub rail_tooltip_open: Prop<Option<bool>>,
    /// Inner edge border of the sidebar variant.
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Header, content and footer.
    #[prop(default)]
    pub children: Prop<Children>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Column,
    /// 换位置的中间帧:同一份子节点不能在一次提交里挪地方。
    Moving,
    Drawer,
}

/// The sidebar itself: a column beside the content, or a drawer on small screens.
#[component]
pub fn Sidebar(props: SidebarProps) -> impl IntoElement {
    let state = use_sidebar();
    provide_context(group::PanelParts::new());
    {
        let state = state.clone();
        effect(move || {
            let (side, variant, collapsible) =
                (props.side.get(), props.variant.get(), props.collapsible.get());
            untracked(|| {
                state.side.set(side);
                state.variant.set(variant);
                state.collapsible.set(collapsible);
            });
        });
    }
    let drawer = {
        let mobile = state.mobile;
        computed(move || mobile.get() && props.collapsible.get() != SidebarCollapsible::None)
    };
    let mode = signal(if drawer.get_untracked() {
        Mode::Drawer
    } else {
        Mode::Column
    });
    // 跨过断点时桌面列先淡出、按退场收回列宽,再换成抽屉
    let fading = Rc::new(animated_value(1.0));
    let leaving = signal(false);
    effect({
        let fading = fading.clone();
        move || {
            let drawer = drawer.get();
            untracked(|| {
                if drawer && mode.get_untracked() != Mode::Drawer {
                    if reduced_motion() {
                        mode.set(Mode::Moving);
                        request_animation_frame(move |_| {
                            mode.set(Mode::Drawer);
                        });
                        return;
                    }
                    leaving.set(true);
                    let end = leave(&fading, 0.0, Tier::Slow);
                    spawn(async move {
                        if end.await {
                            mode.set(Mode::Moving);
                            request_animation_frame(move |_| {
                                if leaving.try_get() == Some(true) {
                                    mode.set(Mode::Drawer);
                                }
                            });
                        }
                    });
                } else if !drawer && (mode.get_untracked() != Mode::Column || leaving.get_untracked())
                {
                    leaving.set(false);
                    mode.set(Mode::Moving);
                    request_animation_frame(move |_| {
                        mode.set(Mode::Column);
                    });
                    fade(&fading, 1.0, Tier::Slow);
                }
            });
        }
    });
    // 列与抽屉共用一份子节点,外层只占位置不占样式
    let host = element_ref();
    let shown = column_width(&state, props.collapsible, leaving, host);
    let (float, float_x) = float_stage(&state);
    let open = state.open;
    let statics = props.collapsible;
    view()
        .element_ref(&host)
        .test_id("zx-sidebar")
        .relative()
        .flex_shrink_0()
        .flex_col()
        .w(move || -> Length { px(shown.get()).into() })
        // 只在浮起或收起(贴边条伸到主区上)时抬层:层级也决定 Tab 顺序
        .style_with(move |style| {
            if float.get() != Float::Off {
                style.z_index(50)
            } else if !open.get() {
                style.z_index(1)
            } else {
                style
            }
        })
        .child(dynamic({
            let state = state.clone();
            let fading = fading.clone();
            move || match mode.get() {
                Mode::Column => {
                    let state = state.clone();
                    let fading = fading.clone();
                    let float_x = float_x.clone();
                    let props = props.clone();
                    untracked(move || {
                        column(state, props, (float, float_x), statics, fading).into_element()
                    })
                }
                Mode::Moving => view().into_element(),
                Mode::Drawer => {
                    let state = state.clone();
                    untracked(move || drawer_view(state, props.children).into_element())
                }
            }
        }))
}

/// 列宽:收起为 0;开合按 `slow` 档,收起用缓出曲线,拖动中贴着指针。
fn column_width(
    state: &SidebarState,
    collapsible: Prop<SidebarCollapsible>,
    leaving: Signal<bool>,
    host: ElementRef,
) -> Signal<f32> {
    let (open, mobile, width, dragging) =
        (state.open, state.mobile, state.width, state.dragging);
    let target = computed(move || {
        if collapsible.get() == SidebarCollapsible::None {
            width.get()
        } else if mobile.get() || leaving.get() {
            0.0
        } else if open.get() {
            width.get()
        } else {
            0.0
        }
    });
    let shown = signal(target.get_untracked());
    let flipped = Rc::new(Cell::new(None));
    let previous_open = Cell::new(open.get_untracked());
    effect(move || {
        let next = target.get();
        let is_open = open.get();
        untracked(|| {
            let toggled = previous_open.replace(is_open) != is_open;
            if dragging.get_untracked() && toggled {
                flipped.set(Some(now()));
            }
            let from = shown.get_untracked();
            if next == from {
                return;
            }
            let gliding = dragging.get_untracked()
                && flipped
                    .get()
                    .is_some_and(|at| now().duration_since(at) < FLIP_GLIDE);
            if !reduced_motion() {
                // 连同主区一起过渡(布局过渡作用于自己、子树和兄弟)
                if gliding {
                    host.animate_layout(if next > from {
                        Tier::Moderate.layout()
                    } else {
                        exit_layout(Tier::Moderate)
                    });
                } else if !dragging.get_untracked() {
                    host.animate_layout(if next > from {
                        Tier::Slow.layout()
                    } else {
                        exit_layout(Tier::Slow)
                    });
                }
            }
            shown.set(next);
        });
    });
    shown
}

/// 退场的缓出曲线版布局过渡。
fn exit_layout(tier: Tier) -> LayoutTransition {
    let token = match tier {
        Tier::Fast => tokens::Spring::FAST,
        Tier::Moderate => tokens::Spring::MODERATE,
        Tier::Slow => tokens::Spring::SLOW,
    };
    LayoutTransition::new(
        LayoutCurve::Bezier(tokens::EASE_EXIT),
        token.exit.as_secs_f32() * 1000.0,
    )
}

/// 浮层阶段与它的位移。
fn float_stage(state: &SidebarState) -> (Signal<Float>, Rc<AnimatedValue>) {
    let float = signal(Float::Off);
    let x = Rc::new(animated_value(0.0));
    let timer: Rc<RefCell<Option<Spawned<()>>>> = Rc::default();
    let state = state.clone();
    let moving = x.clone();
    effect(move || {
        let x = moving.clone();
        let peeking = state.peeking.get();
        let open = state.open.get();
        untracked(|| {
            let (margin, panel) = state.float_box();
            let slide = panel * 1.08 + margin;
            let slide = if state.side.get_untracked() == SidebarSide::Right {
                slide
            } else {
                -slide
            };
            if let Some(timer) = timer.borrow_mut().take() {
                timer.cancel();
            }
            let stage = float.get_untracked();
            if peeking {
                if stage == Float::Off {
                    x.set(if reduced_motion() { 0.0 } else { slide });
                }
                float.set(Float::Peek);
                travel(&x, 0.0, Tier::Moderate);
            } else if stage != Float::Off {
                if open {
                    x.set(0.0);
                    float.set(Float::Pinning);
                    let task = set_timeout(PIN_HOLD, move || float.set(Float::Off));
                    *timer.borrow_mut() = Some(task);
                } else if reduced_motion() {
                    float.set(Float::Off);
                } else {
                    float.set(Float::Closing);
                    let end = leave(&x, slide, Tier::Moderate);
                    spawn(async move {
                        if end.await {
                            x.set(0.0);
                            float.set(Float::Off);
                        }
                    });
                }
            }
        });
    });
    (float, x)
}

/// 桌面列:定宽面板贴着内侧边,收起时随列宽向外平移并被裁掉。
fn column(
    state: SidebarState,
    props: SidebarProps,
    (float, x): (Signal<Float>, Rc<AnimatedValue>),
    collapsible: Prop<SidebarCollapsible>,
    fading: Rc<AnimatedValue>,
) -> impl IntoElement + use<> {
    let variant = props.variant;
    let fixed = computed(move || collapsible.get() == SidebarCollapsible::None);
    let floating = computed(move || float.get() != Float::Off);
    let card = computed(move || variant.get() == SidebarVariant::Floating || floating.get());
    let level = surface_level();
    raise_surface(move || u8::from(card.get()));
    let width = state.width;
    let side = state.side;
    let panel_state = state.clone();
    let panel = view()
        .absolute()
        .flex_col()
        .min_h(px(0.0))
        .bind_transform(TransformKind::TranslateX, &*x)
        .style_with(move |style| {
            let right = side.get() == SidebarSide::Right;
            let stage = float.get();
            if fixed.get() {
                return style.top(px(0.0)).bottom(px(0.0)).left(px(0.0)).right(px(0.0));
            }
            let pinned_width = width.get();
            let (margin, peek_width) = panel_state.float_box();
            let (top, inline, panel_width) = match stage {
                Float::Peek | Float::Closing => (INSET, margin, peek_width),
                _ => (0.0, 0.0, pinned_width),
            };
            let style = style.top(px(top)).bottom(px(top)).w(px(panel_width));
            // 静止时锚在内侧边(随列收缩滑出),浮层与固定途中锚在外缘
            let outer = stage != Float::Off;
            if right == outer {
                style.right(px(inline))
            } else {
                style.left(px(inline))
            }
        })
        .style_with(move |style| {
            let stage = float.get();
            if matches!(stage, Float::Peek | Float::Closing) {
                return style;
            }
            match variant.get() {
                SidebarVariant::Floating => style.p(px(INSET)),
                SidebarVariant::Inset => style.py(px(INSET)),
                SidebarVariant::Sidebar => style,
            }
        })
        .child(
            view()
                .relative()
                .flex_1()
                .flex_col()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .style_when(
                    move || card.get(),
                    |style| style.rounded(px(radii().container)),
                )
                .bg(move || -> AdaptiveColor {
                    if card.get() {
                        rgba(palette().surface(level.saturating_add(1).min(8))).into()
                    } else {
                        rgba(0).into()
                    }
                })
                .child(dynamic(move || {
                    card.get().then(|| {
                        view()
                            .absolute()
                            .inset(px(0.0))
                            .pointer_events(PointerEvents::None)
                            .rounded(radius(|r| r.container))
                            .shadow(box_shadows(palette().shadow(3)))
                    })
                }))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .style_when(
                            move || floating.get(),
                            |style| style.overflow_hidden().rounded(px(radii().container)),
                        )
                        .child(props.children),
                ),
        )
        // sidebar 外观的内侧边线
        .child(view().absolute().top(px(0.0)).bottom(px(0.0)).w(px(1.0)).style_with(move |style| {
            let right = side.get() == SidebarSide::Right;
            let drawn = variant.get() == SidebarVariant::Sidebar
                && props.bordered.get()
                && !matches!(float.get(), Float::Peek | Float::Closing);
            let style = if right {
                style.left(px(0.0))
            } else {
                style.right(px(0.0))
            };
            if drawn {
                style.bg(rgba(palette().border))
            } else {
                style.hidden()
            }
        }));
    let rail = {
        let state = state.clone();
        when(
            move || props.rail.get() && !fixed.get() && !floating.get(),
            move || rail_view(state.clone(), props.rail_tooltip_open),
        )
    };
    let edge = {
        let state = state.clone();
        let open = state.open;
        let peek = state.peek;
        when(
            move || !fixed.get() && !open.get() && peek.get() != SidebarPeek::None,
            move || peek_edge(state.clone()),
        )
    };
    view()
        .absolute()
        .inset(px(0.0))
        .bind_opacity(&*fading)
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .style_when(move || !floating.get(), |style| style.overflow_hidden())
                .pointer_events(PointerEvents::BoxNone)
                .child(panel)
                .child(rail),
        )
        .child(edge)
}

/// 收起时贴边的窄条:点击立即浮出,悬停模式停 150ms 浮出。
fn peek_edge(state: SidebarState) -> impl IntoElement + use<> {
    let lit = signal(false);
    let opacity = Rc::new(animated_value(0.0));
    effect({
        let opacity = opacity.clone();
        move || {
            let lit = lit.get();
            untracked(|| fade(&opacity, if lit { 1.0 } else { 0.0 }, Tier::Fast));
        }
    });
    let (press, enter, leave_state) = (state.clone(), state.clone(), state.clone());
    let side = state.side;
    let peeking = state.peeking;
    view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .w(px(PEEK_EDGE))
        .style_with(move |style| {
            // 列宽为 0:左栏从外缘向内伸,右栏反向
            if side.get() == SidebarSide::Right {
                style.left(px(-PEEK_EDGE))
            } else {
                style.left(px(0.0))
            }
        })
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label("Peek sidebar")
        .accessibility_state(move || AccessibilityState {
            expanded: Some(peeking.get()),
            ..AccessibilityState::default()
        })
        .focusable(true)
        .on_press(move |_: &PressEvent| press.peek_show())
        .on_mouse_enter(move |event: &MouseEvent| {
            lit.set(true);
            if event.pointer_type != PointerType::Touch && enter.peek.get_untracked() == SidebarPeek::Hover
            {
                enter.peek_after(PEEK_OPEN, true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            lit.set(false);
            if leave_state.peeking.get_untracked() {
                leave_state.cancel_peek_timer();
            } else {
                leave_state.peek_hide();
            }
        })
        .on_focus(move |_: &()| lit.set(true))
        .on_blur(move |_: &()| lit.set(false))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(1.0))
                .pointer_events(PointerEvents::None)
                .bg(color(|p| p.border))
                .style_with(move |style| {
                    if side.get() == SidebarSide::Right {
                        style.right(px(0.0))
                    } else {
                        style.left(px(0.0))
                    }
                })
                .bind_opacity(&*opacity),
        )
}

/// 边缘拖动条:拖动改宽,越过阈值预览收起,原地松开是点击。
fn rail_view(state: SidebarState, pinned: Prop<Option<bool>>) -> impl IntoElement + use<> {
    let hovered = signal(false);
    let dragging = state.dragging;
    let side = state.side;
    let variant = state.variant;
    let shortcut = state.shortcut;
    let mac = shortcut_mac();

    // (按下时的宽度, 已经超过点击范围)
    let held = Rc::new(Cell::new((0.0_f32, false)));
    let drag = {
        let state = state.clone();
        move |scrubbed: Scrub| match scrubbed.phase {
            ScrubPhase::Down => {
                let width = if state.open.get_untracked() {
                    state.width.get_untracked()
                } else {
                    0.0
                };
                held.set((width, false));
            }
            ScrubPhase::Move => {
                let (from, mut moved) = held.get();
                if !moved && scrubbed.dx.abs() < DRAG_SLOP {
                    return;
                }
                moved = true;
                held.set((from, moved));
                state.dragging.set(true);
                let delta = if state.side.get_untracked() == SidebarSide::Right {
                    -scrubbed.dx
                } else {
                    scrubbed.dx
                };
                let next = from + delta;
                let open = state.open.get_untracked();
                if next < WIDTH_MIN - COLLAPSE_SLACK {
                    if open {
                        (state.request)(false);
                        state.resize(WIDTH_MIN);
                    }
                } else {
                    if !open {
                        (state.request)(true);
                    }
                    state.resize(next.clamp(WIDTH_MIN, WIDTH_MAX));
                }
            }
            ScrubPhase::Up => {
                if !held.get().1 {
                    state.toggle_sidebar();
                }
                state.dragging.set(false);
            }
            ScrubPhase::Cancel => state.dragging.set(false),
        }
    };

    let lit = computed(move || hovered.get() || dragging.get() || pinned.get() == Some(true));
    let line = Rc::new(animated_value(0.0));
    effect({
        let line = line.clone();
        move || {
            let lit = lit.get();
            untracked(|| fade(&line, if lit { 1.0 } else { 0.0 }, Tier::Fast));
        }
    });
    let height = signal(0.0_f32);
    let surface = view()
        .relative()
        .flex_1()
        .w(px(RAIL))
        .cursor(Cursor::ColResize)
        .role(AccessibilityRole::Button)
        .label("Resize or collapse sidebar")
        .focusable(false)
        .test_id("zx-sidebar-rail")
        .on_layout(move |bounds: &Bounds<Points>| height.set(bounds.size.height.0))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            view()
                .absolute()
                .w(px(1.0))
                .pointer_events(PointerEvents::None)
                .bg(move || -> AdaptiveColor { rgba(faded(palette().foreground, 0.25)).into() })
                .style_with(move |style| {
                    let right = side.get() == SidebarSide::Right;
                    let edge = match variant.get() {
                        SidebarVariant::Sidebar => 0.0,
                        _ => INSET,
                    };
                    let style = style.top(px(edge)).bottom(px(edge));
                    // floating 的抓取条内移 4,线在条内偏 4 处骑着卡片边
                    if variant.get() == SidebarVariant::Floating {
                        style.left(px(4.0))
                    } else if right {
                        style.left(px(0.0))
                    } else {
                        style.right(px(0.0))
                    }
                })
                // 卡片外观的线在圆角范围内全透明,再用 24 淡入
                .when(true, |line_view| {
                    line_view.mask_linear(
                        deg(180.0),
                        move || fade_stops(variant.get(), height.get()),
                    )
                })
                .bind_opacity(&*line),
        );
    let surface = scrub(surface, Some(DRAG_SLOP), || false, drag);

    provide_context(TooltipBody::new(move || {
        let caps = shortcut.get().map(|key| group_caps(&Keys::Text(key), mac()));
        let line = |strong: &'static str, rest: &'static str| {
            view()
                .flex_row()
                .items_center()
                .gap(px(3.0))
                .child(text(strong).when(true, |t| {
                    t.font_weight(FontWeight(Weight::SEMIBOLD.wght as u16))
                        .font_variation_settings(SharedString::from(format!(
                            "\"opsz\" {}",
                            Weight::SEMIBOLD.opsz
                        )))
                }))
                .child(text(rest))
        };
        let second = line("Click", "to collapse").children(caps.map(|caps| {
            view()
                .ml(px(3.0))
                .my(px(-5.0))
                .child(keycaps(move || caps.clone(), || KbdTone::Inverted))
        }));
        view()
            .flex_col()
            .gap(px(8.0))
            .child(line("Drag", "to resize"))
            .child(second)
            .into_element()
    }));

    let floating = computed(move || variant.get() == SidebarVariant::Floating);
    view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .w(px(RAIL))
        .flex_col()
        .style_with(move |style| {
            let inset = if floating.get() { 4.0 } else { 0.0 };
            if side.get() == SidebarSide::Right {
                style.left(px(inset))
            } else {
                style.right(px(inset))
            }
        })
        .child(
            tooltip()
                .content("Drag to resize, Click to collapse")
                .side(move || {
                    if side.get() == SidebarSide::Right {
                        TooltipSide::Left
                    } else {
                        TooltipSide::Right
                    }
                })
                .follow_cursor(Some(FollowCursor::Y))
                .open(move || {
                    if dragging.get() {
                        Some(false)
                    } else {
                        pinned.get()
                    }
                })
                .flex_1()
                .child(surface),
        )
}

/// 拖动条线的渐隐停靠点;sidebar 外观不渐隐。
fn fade_stops(variant: SidebarVariant, height: f32) -> Vec<ColorStop> {
    let (top, full) = match variant {
        SidebarVariant::Sidebar => return vec![
            ColorStop::from((black(), relative(0.0))),
            ColorStop::from((black(), relative(1.0))),
        ],
        _ => (radii().container, radii().container + 24.0),
    };
    let height = (height - 2.0 * INSET).max(2.0 * full + 1.0);
    let at = |from: f32| relative(from / height);
    vec![
        ColorStop::from((transparent_black(), at(top))),
        ColorStop::from((black(), at(full))),
        ColorStop::from((black(), at(height - full))),
        ColorStop::from((transparent_black(), at(height - top))),
    ]
}

/// 窄屏抽屉:模态浮层,从 `side` 那一边滑入。
fn drawer_view(state: SidebarState, children: Prop<Children>) -> impl IntoElement + use<> {
    let open = state.open_mobile;
    let side = state.side;
    let width_mobile = state.width_mobile;
    let mounted = signal(false);
    let opacity = Rc::new(animated_value(0.0));
    let x = Rc::new(animated_value(0.0));
    let panel = element_ref();
    let trigger = state.last_trigger;
    effect({
        let (opacity, x) = (opacity.clone(), x.clone());
        move || {
            let open = open.get();
            untracked(|| {
                let off = width_mobile.get_untracked();
                let off = if side.get_untracked() == SidebarSide::Right {
                    off
                } else {
                    -off
                };
                if open {
                    if !mounted.get_untracked() {
                        opacity.set(0.0);
                        x.set(if reduced_motion() { 0.0 } else { off });
                        mounted.set(true);
                        request_animation_frame(move |_| panel.focus());
                    }
                    fade(&opacity, 1.0, Tier::Moderate);
                    travel(&x, 0.0, Tier::Moderate);
                } else if mounted.get_untracked() {
                    if let Some(trigger) = trigger.get_untracked() {
                        trigger.focus_back(panel);
                    }
                    if !reduced_motion() {
                        leave(&x, off, Tier::Moderate);
                    }
                    let end = fade(&opacity, 0.0, Tier::Moderate);
                    spawn(async move {
                        if end.await {
                            mounted.set(false);
                        }
                    });
                }
            });
        }
    });
    let level = surface_level().saturating_add(2).min(8);
    raise_surface(|| 2);
    when(mounted, move || {
        let close = move || open.set(false);
        let passing = move || {
            if open.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        };
        let scrim = view()
            .absolute()
            .inset(px(0.0))
            .bg(move || -> AdaptiveColor {
                rgba(if is_dark() { SCRIM.1 } else { SCRIM.0 }).into()
            })
            .bind_opacity(&*opacity)
            .pointer_events(passing)
            .focusable(false)
            .accessibility_elements_hidden(true)
            .test_id("zx-sidebar-scrim")
            .on_press(move |_: &PressEvent| close());
        let drawer = view()
            .element_ref(&panel)
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .flex_col()
            .w(move || -> Length { px(width_mobile.get()).into() })
            .max_w_full()
            .style_with(move |style| {
                if side.get() == SidebarSide::Right {
                    style.right(px(0.0))
                } else {
                    style.left(px(0.0))
                }
            })
            .font_family(SANS.family)
            .text_color(color(|p| p.foreground))
            .bg(move || -> AdaptiveColor { rgba(palette().surface(level)).into() })
            .focusable(true)
            .pointer_events(passing)
            .bind_transform(TransformKind::TranslateX, &*x)
            .test_id("zx-sidebar-drawer")
            .child(dynamic(|| {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .shadow(box_shadows(palette().shadow(3)))
            }))
            .child(children);
        provide_context(InDrawer);
        native_dialog()
            .label("Sidebar")
            .animation(ModalAnimation::None)
            .close_on_escape(false)
            .close_on_swipe(false)
            .closing(move || !open.get())
            .on_cancel(close)
            .child(scrim)
            .child(typed(drawer, TextRole::Body, Weight::NORMAL))
    })
}

/// 在抽屉里:分隔线内缩,滚动区用原生滚动条。
#[derive(Clone, Copy)]
struct InDrawer;

/// The props of [`SidebarInset`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarInsetProps {
    /// Main content beside the sidebar.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The main content; a card when the sidebar variant is `inset`.
#[component]
pub fn SidebarInset(props: SidebarInsetProps) -> impl IntoElement {
    let state = use_sidebar();
    let (open, mobile, side, variant, collapsible) = (
        state.open,
        state.mobile,
        state.side,
        state.variant,
        state.collapsible,
    );
    let card = computed(move || variant.get() == SidebarVariant::Inset);
    let level = surface_level();
    view()
        .test_id("zx-sidebar-inset")
        .relative()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        .style_with(move |style| {
            if !card.get() {
                return style;
            }
            let expanded = open.get()
                && !mobile.get()
                && collapsible.get() == SidebarCollapsible::Offcanvas;
            let style = style
                .m(px(INSET))
                .rounded(px(radii().container))
                .bg(rgba(palette().surface(2)));
            match (expanded, side.get()) {
                (false, _) => style,
                (true, SidebarSide::Left) => style.ml(px(0.0)),
                (true, SidebarSide::Right) => style.mr(px(0.0)),
            }
        })
        .child(dynamic(move || {
            card.get().then(|| {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .rounded(radius(|r| r.container))
                    .shadow(box_shadows(palette().shadow(level.max(2))))
            })
        }))
        // 裁切放在内层:放在卡片自身上会连阴影一起裁掉
        .child(
            view()
                .flex_1()
                .flex_col()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .style_when(
                    move || card.get(),
                    |style| style.overflow_hidden().rounded(px(radii().container)),
                )
                .child(props.children),
        )
}

/// The props of [`SidebarTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarTriggerProps {
    /// Button size; follows the size setting by default.
    pub size: Prop<Option<ButtonSize>>,
    /// Replaces the panel icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`SidebarTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarTriggerEvent {
    /// Called before the sidebar toggles.
    Click,
}

/// The button that collapses and expands the sidebar.
#[component]
pub fn SidebarTrigger(
    props: SidebarTriggerProps,
    cx: Scope<SidebarTriggerEvent>,
) -> impl IntoElement {
    let state = use_sidebar();
    let mut slot = ButtonSlot::inherit();
    let anchor = slot.anchor();
    let over = state.over_trigger;
    let hovering = state.clone();
    slot.on_hover.push(Rc::new(move |inside| {
        over.set(inside);
        if inside {
            hovering.cancel_peek_timer();
        } else {
            hovering.peek_leave();
        }
    }));
    slot.provide();
    let last = state.last_trigger;
    let side = state.side;
    let toggle = state.clone();
    let (label, keys) = (state.clone(), state);
    let custom = !props.children.get_untracked().is_empty();
    let mut control = button()
        .variant(ButtonVariant::Ghost)
        .size(move || {
            Some(props.size.get().unwrap_or_else(|| match current_size() {
                Size::Default => ButtonSize::Icon,
                Size::Compact => ButtonSize::IconCompact,
            }))
        })
        .label("Toggle Sidebar")
        .on_click(move || {
            last.set(Some(anchor));
            cx.emit(SidebarTriggerEvent::Click);
            toggle.toggle_sidebar();
        });
    control = if custom {
        control.child(props.children)
    } else {
        control.child(
            view()
                .style_when(
                    move || side.get() == SidebarSide::Right,
                    |style| style.scale_x(-1.0),
                )
                .child(glyph(Glyph::Sidebar)),
        )
    };
    tooltip()
        .content(move || label.trigger_hint().0)
        .shortcut(move || keys.trigger_hint().1)
        .side(TooltipSide::Bottom)
        .child(control)
}
