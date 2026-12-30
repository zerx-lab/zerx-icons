//! `Dialog`:压暗页面后居中弹出的面板,行为见 `components/dialog/craft.md`。
//!
//! ```ignore
//! Dialog::new("rename")
//!     .child(DialogTrigger::new("open").as_child(true).child(Button::new("b").text("Rename")))
//!     .child(
//!         DialogContent::new()
//!             .child(DialogHeader::new().child(DialogTitle::new("Rename project")))
//!             .child(
//!                 DialogFooter::new().child(
//!                     DialogClose::new("cancel")
//!                         .as_child(true)
//!                         .child(Button::new("c").text("Cancel")),
//!                 ),
//!             ),
//!     )
//! ```
//!
//! `DialogTrigger`、`DialogContent`、`DialogClose` 在渲染时向外层 `Dialog` 取状态,所以必须是它的后代。

use std::cell::RefCell;
use std::rc::Rc;
use std::thread::LocalKey;
use std::time::Duration;

use gpui_kit::base::actions::Cancel;
use gpui_kit::base::{Button as BaseButton, FocusTrapElement as _, LayoutDirection, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, Empty, Entity, FocusHandle, Global,
    GlobalElementId, InspectorElementId, KeyDownEvent, KeyUpEvent, LayoutId, MouseButton, Pixels,
    Role, SharedString, StyleRefinement, WeakEntity, WeakFocusHandle, Window, accesskit, anchored,
    canvas, deferred, div, point, px, relative, size,
};

use crate::primitives::{SANS, TextExt as _, TextRole, Tier, Weight, claim_wheel, presence};
use crate::theme::{
    ActiveZx as _, SurfaceExt as _, ZxSize, color, color_alpha, dialog_level, resolve_size, scoped,
    surface_level,
};
use crate::tokens::Z_MODAL;
use crate::{Button, ButtonSize, ButtonVariant, Glyph, glyph};

/// 面板与视口左右两边至少留的距离。
const EDGE: f32 = 16.0;
/// 退场没有帧推进时(后台页面),到点补一次重绘好卸载。
const EXIT_FALLBACK: Duration = Duration::from_millis(100);
/// `position="top"` 时面板顶边占视口高度的比例。
const TOP_RATIO: f32 = 0.12;
/// 进场起点的缩放比例。
const SCALE_FROM: f32 = 0.97;

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// 面板最大宽度。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    #[default]
    Sm,
    Lg,
    Xl,
}

impl DialogSize {
    fn max_width(self, size: ZxSize) -> f32 {
        match (self, size) {
            (Self::Sm, ZxSize::Default) => 400.0,
            (Self::Lg, ZxSize::Default) => 540.0,
            (Self::Xl, ZxSize::Default) => 880.0,
            (Self::Sm, ZxSize::Compact) => 360.0,
            (Self::Lg, ZxSize::Compact) => 480.0,
            (Self::Xl, ZxSize::Compact) => 800.0,
        }
    }
}

/// 面板的纵向位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogPosition {
    #[default]
    Center,
    /// 顶边固定在视口高度的 12% 处,内容变高时顶边不动。
    Top,
}

// ------------------------------------------------------------------------------------------------
// 向子树提供上下文

/// 在子元素布局与预绘制期间把 `value` 压到 `stack` 上,子树里的部件据此找到所属的根。
pub(crate) struct Provide<T: Clone + 'static> {
    child: AnyElement,
    value: T,
    stack: &'static LocalKey<RefCell<Vec<T>>>,
}

pub(crate) fn provide<T: Clone + 'static>(
    stack: &'static LocalKey<RefCell<Vec<T>>>,
    value: T,
    child: impl IntoElement,
) -> Provide<T> {
    Provide {
        child: child.into_any_element(),
        value,
        stack,
    }
}

fn with_value<T: Clone, R>(
    stack: &'static LocalKey<RefCell<Vec<T>>>,
    value: &T,
    f: impl FnOnce() -> R,
) -> R {
    stack.with_borrow_mut(|values| values.push(value.clone()));
    let result = f();
    stack.with_borrow_mut(|values| values.pop());
    result
}

impl<T: Clone + 'static> Element for Provide<T> {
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
        let child = &mut self.child;
        let layout = with_value(self.stack, &self.value, || child.request_layout(window, cx));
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
        let child = &mut self.child;
        with_value(self.stack, &self.value, || child.prepaint(window, cx));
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

/// 退场中的内容:照常绘制,但预绘制时给一个空的裁剪区,于是它插入的 hitbox 都点不中。
/// gpui 没有 `pointer-events: none`,这是唯一不改子元素就能做到的办法。
struct Inert {
    child: AnyElement,
    inert: bool,
}

impl Element for Inert {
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
        (self.child.request_layout(window, cx), ())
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
        let mask = self.inert.then(|| ContentMask {
            bounds: Bounds::new(point(px(-1.), px(-1.)), size(px(0.), px(0.))),
        });
        window.with_content_mask(mask, |window| self.child.prepaint(window, cx));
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

// ------------------------------------------------------------------------------------------------
// 状态

struct DialogState {
    /// 非受控时的开合。
    open: bool,
    /// 上一次渲染实际的开合,用来发现切换。
    shown: bool,
    panel: FocusHandle,
    /// 打开前的焦点,通常就是触发器。
    restore: Option<WeakFocusHandle>,
}

#[derive(Clone)]
struct DialogContext {
    state: Entity<DialogState>,
    open: bool,
    modal: bool,
    /// 0 是最外层;嵌套在另一个对话框内容里的逐层加一。
    depth: usize,
    change: OpenChange,
    title: Rc<RefCell<Option<SharedString>>>,
    description: Rc<RefCell<Option<SharedString>>>,
}

thread_local! {
    static DIALOGS: RefCell<Vec<DialogContext>> = const { RefCell::new(Vec::new()) };
}

fn current() -> Option<DialogContext> {
    DIALOGS.with_borrow(|stack| stack.last().cloned())
}

fn require(part: &str) -> DialogContext {
    current().unwrap_or_else(|| panic!("{part} 必须放在 Dialog 里面"))
}

/// 按打开顺序排的对话框,只有最后一个响应面板外的按下。
#[derive(Default)]
struct OpenDialogs(Vec<WeakEntity<DialogState>>);

impl Global for OpenDialogs {}

fn is_topmost(state: &Entity<DialogState>, cx: &App) -> bool {
    cx.try_global::<OpenDialogs>()
        .and_then(|open| open.0.iter().rev().find_map(WeakEntity::upgrade))
        .is_none_or(|top| top == *state)
}

/// 开合切换的那一帧处理焦点:打开时记下原焦点并移入面板,关闭时立即归还,不等退场。
fn sync_open(state: &Entity<DialogState>, open: bool, window: &mut Window, cx: &mut App) {
    let (shown, panel, restore) = {
        let state = state.read(cx);
        (state.shown, state.panel.clone(), state.restore.clone())
    };
    if shown == open {
        return;
    }
    let weak = state.downgrade();
    let dialogs = &mut cx.default_global::<OpenDialogs>().0;
    dialogs.retain(|other| other.upgrade().is_some() && *other != weak);
    if open {
        dialogs.push(weak);
        let previous = window.focused(cx).map(|focus| focus.downgrade());
        state.update(cx, |state, _| {
            state.shown = true;
            state.restore = previous;
        });
        window.focus(&panel, cx);
        // 触屏停在面板自身,免得直接弹出软键盘。
        if !window.last_input_was_touch() {
            // 要等面板画过一帧,Tab 顺序里才有它和它的后代。
            window.on_next_frame(move |window, cx| {
                if panel.is_focused(window) {
                    window.focus_next(cx);
                    if !panel.contains_focused(window, cx) {
                        window.focus(&panel, cx);
                    }
                }
            });
        }
    } else {
        state.update(cx, |state, cx| {
            state.shown = false;
            let exit = Tier::Slow.token().exit + EXIT_FALLBACK;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(exit).await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
        });
        // 焦点已经被别处拿走时(非模态下点了外面)不抢回来。
        if panel.is_focused(window)
            || panel.contains_focused(window, cx)
            || window.focused(cx).is_none()
        {
            match restore.and_then(|focus| focus.upgrade()) {
                Some(focus) => window.focus(&focus, cx),
                None => window.blur(cx),
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Dialog

/// 对话框的根:只持有开合状态。自身是一个不带样式的纵向容器,装着触发器。
///
/// `DialogContent::contained` 时内容铺满它所在的父元素,需要给 `Dialog` 自己设尺寸。
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    modal: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            modal: true,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// 受控的开合。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// 非受控时的初始开合。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        on_open_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(on_open_change));
        self
    }

    /// 默认 `true`:困住焦点、挡住背后的指针与滚动、对读屏隐藏背景。
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }
}

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let state = window.use_keyed_state(self.id, cx, |_, cx| DialogState {
            open: default_open,
            shown: false,
            panel: cx.focus_handle(),
            restore: None,
        });
        let controlled = self.open.is_some();
        let open = self.open.unwrap_or(state.read(cx).open);
        sync_open(&state, open, window, cx);

        let change: OpenChange = Rc::new({
            let state = state.clone();
            let on_open_change = self.on_open_change;
            move |next: bool, window: &mut Window, cx: &mut App| {
                // 受控时以上一帧的实际值为准:外部拒绝了关闭,下一次按键还要再报。
                let current = {
                    let state = state.read(cx);
                    if controlled { state.shown } else { state.open }
                };
                if current == next {
                    return;
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.open = next;
                        cx.notify();
                    });
                }
                if let Some(on_open_change) = &on_open_change {
                    on_open_change(next, window, cx);
                }
            }
        });
        let context = DialogContext {
            state,
            open,
            modal: self.modal,
            depth: current().map_or(0, |parent| parent.depth + 1),
            change,
            title: Rc::default(),
            description: Rc::default(),
        };
        let root = div()
            .flex()
            .flex_col()
            .refine_style(&self.style)
            .children(self.children);
        provide(&DIALOGS, context, root)
    }
}

// ------------------------------------------------------------------------------------------------
// 触发器与关闭

/// 默认自己渲染一个无样式按钮;`as_child(true)` 时把行为套在唯一的子元素上。
fn activator(
    id: ElementId,
    as_child: bool,
    next: bool,
    context: DialogContext,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let change = context.change.clone();
    if !as_child {
        let open = context.open;
        return BaseButton::new(id)
            .flex()
            .items_center()
            .justify_center()
            .refine_style(&style)
            .when(next, |this| {
                this.aria_expanded(open).a11y_synthetic_children(|builder| {
                    builder
                        .parent_node()
                        .set_has_popup(accesskit::HasPopup::Dialog)
                })
            })
            .on_click(move |_, window, cx| change(next, window, cx))
            .children(children)
            .into_any_element();
    }

    // 子元素自己处理焦点和指针;键盘激活从它冒泡上来,按下和松开要落在同一个焦点上。
    let pending = window.use_keyed_state((id.clone(), "key"), cx, |_, _| None::<FocusHandle>);
    div()
        .id(id)
        .flex()
        .flex_col()
        .refine_style(&style)
        .on_click({
            let change = change.clone();
            move |_, window, cx| change(next, window, cx)
        })
        .on_key_down({
            let pending = pending.clone();
            move |event: &KeyDownEvent, window, cx| {
                if event.is_held {
                    return;
                }
                let focus = is_activation(&event.keystroke)
                    .then(|| window.focused(cx))
                    .flatten();
                pending.update(cx, |pending, _| *pending = focus);
            }
        })
        .on_key_up(move |event: &KeyUpEvent, window, cx| {
            let started = pending.update(cx, |pending, _| pending.take());
            if started.is_some() && started == window.focused(cx) && is_activation(&event.keystroke)
            {
                change(next, window, cx);
            }
        })
        .children(children)
        .into_any_element()
}

fn is_activation(keystroke: &gpui_kit::Keystroke) -> bool {
    matches!(keystroke.key.as_str(), "enter" | "space") && !keystroke.modifiers.modified()
}

macro_rules! activator_part {
    ($(#[$meta:meta])* $name:ident, $next:literal) => {
        $(#[$meta])*
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            as_child: bool,
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    id: id.into(),
                    as_child: false,
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }

            /// 把行为合并到唯一的子元素上,不另外渲染按钮。
            pub fn as_child(mut self, as_child: bool) -> Self {
                self.as_child = as_child;
                self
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

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                let context = require(stringify!($name));
                activator(
                    self.id,
                    self.as_child,
                    $next,
                    context,
                    self.style,
                    self.children,
                    window,
                    cx,
                )
            }
        }
    };
}

activator_part!(
    /// 打开所在的对话框。
    DialogTrigger,
    true
);

activator_part!(
    /// 关闭所在的对话框,可以放在内容的任意位置。
    DialogClose,
    false
);

// ------------------------------------------------------------------------------------------------
// 内容

/// scrim、面板和右上角的关闭按钮。样式设在面板上:尺寸类作用于整个面板,其余作用于内容层。
#[derive(IntoElement)]
pub struct DialogContent {
    size: DialogSize,
    position: DialogPosition,
    /// [`DialogPosition::Top`] 时代替默认比例的顶边位置。
    top: Option<gpui_kit::Pixels>,
    show_close_button: bool,
    contained: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogContent {
    pub fn new() -> Self {
        Self {
            size: DialogSize::Sm,
            position: DialogPosition::Center,
            top: None,
            show_close_button: true,
            contained: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    pub fn position(mut self, position: DialogPosition) -> Self {
        self.position = position;
        self
    }

    pub(crate) fn top(mut self, top: gpui_kit::Pixels) -> Self {
        self.top = Some(top);
        self
    }

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// scrim 与面板只铺在父元素内,不盖整个窗口;通常配 `Dialog::modal(false)`。
    pub fn contained(mut self, contained: bool) -> Self {
        self.contained = contained;
        self
    }
}

impl Default for DialogContent {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for DialogContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for DialogContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = require("DialogContent");
        let entity = context.state.entity_id();
        let sample = presence(
            ("zx-dialog", entity),
            context.open,
            Tier::Slow,
            window,
            cx,
        );
        if !sample.mounted {
            return Empty.into_any_element();
        }

        let exiting = sample.exiting;
        let modal = context.modal;
        let contained = self.contained;
        let top = is_topmost(&context.state, cx);
        let panel_focus = context.state.read(cx).panel.clone();
        let ui_size = resolve_size(None, cx);
        let radius = px(cx.zx().radii().container);
        let level = dialog_level(surface_level());
        let foreground = color(cx.zx().colors().foreground);
        // 只缩放表面层:gpui 不能缩放整棵子树,内容原地淡入。
        let shrink = if cx.reduce_motion() {
            0.0
        } else {
            (1.0 - SCALE_FROM) * (1.0 - sample.progress) / 2.0
        };

        // 尺寸类样式决定面板盒子,其余(内边距、排布、裁剪)给内容层,阴影才不会被裁掉。
        let mut style = self.style;
        let mut panel = div()
            .id(("zx-dialog-panel", entity))
            .debug_selector(|| "zx-dialog-panel".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .max_w(px(self.size.max_width(ui_size)));
        {
            let outer = panel.style();
            outer.size.width = style.size.width.take().or(outer.size.width);
            outer.size.height = style.size.height.take();
            outer.min_size.width = style.min_size.width.take();
            outer.min_size.height = style.min_size.height.take();
            outer.max_size.width = style.max_size.width.take().or(outer.max_size.width);
            outer.max_size.height = style.max_size.height.take();
        }

        let surface = div()
            .debug_selector(|| "zx-dialog-surface".into())
            .absolute()
            .top(relative(shrink))
            .bottom(relative(shrink))
            .left(relative(shrink))
            .right(relative(shrink))
            .rounded(radius)
            .zx_surface(level, level, cx);

        let inner = div()
            .relative()
            .flex()
            .flex_col()
            .flex_auto()
            .w_full()
            .min_h_0()
            .p(px(24.))
            .refine_style(&style)
            .children(self.children);

        let close = self.show_close_button.then(|| {
            let change = context.change.clone();
            let rtl = LayoutDirection::global(cx).is_rtl();
            div()
                .debug_selector(|| "zx-dialog-close".into())
                .absolute()
                .top(px(12.))
                .map(|this| {
                    if rtl {
                        this.left(px(12.))
                    } else {
                        this.right(px(12.))
                    }
                })
                .child(
                    Button::new(("zx-dialog-close", entity))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconCompact)
                        .label("Close")
                        .on_click(move |_, window, cx| change(false, window, cx))
                        .child(glyph(Glyph::Close).size(px(14.))),
                )
        });

        let title = context.title.clone();
        let description = context.description.clone();
        let change = context.change.clone();
        let panel = panel
            .opacity(sample.opacity())
            .font_family(SANS)
            .zx_text(TextRole::Body, ui_size)
            .text_color(foreground)
            .role(Role::Dialog)
            // 标题和说明在子元素布局时登记,这个回调在绘制阶段才跑,读得到。
            .a11y_synthetic_children(move |builder| {
                let node = builder.parent_node();
                if modal && top && !exiting {
                    node.set_modal();
                }
                if let Some(title) = title.borrow().as_ref() {
                    node.set_label(title.to_string());
                }
                if let Some(description) = description.borrow().as_ref() {
                    node.set_description(description.to_string());
                }
            })
            .key_context("Dialog")
            .when(!exiting, |this| {
                this.occlude()
                    .on_action(move |_: &Cancel, window, cx| change(false, window, cx))
            })
            .child(surface)
            .child(inner)
            .children(close);
        let panel = if modal && !exiting {
            panel
                .focus_trap(("zx-dialog-panel", entity), &panel_focus)
                .into_any_element()
        } else {
            panel.track_focus(&panel_focus).into_any_element()
        };

        let dim = if cx.zx().is_dark() { 0.8 } else { 0.4 };
        let mut scrim = div()
            .debug_selector(|| "zx-dialog-scrim".into())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .opacity(sample.opacity())
            // 内层对话框不再叠一层压暗。
            .when(context.depth == 0, |this| {
                this.bg(color_alpha(0x000000FF, dim))
            });
        if !exiting {
            let change = context.change.clone();
            if modal {
                scrim = scrim
                    .occlude()
                    .on_any_mouse_down(move |event, window, cx| {
                        cx.stop_propagation();
                        if event.button == MouseButton::Left {
                            change(false, window, cx);
                        }
                    });
            } else if top {
                // 非模态:不挡指针,按下照常落到背后的内容上。
                let outside = change.clone();
                scrim = scrim
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        change(false, window, cx)
                    })
                    .when(contained, |this| {
                        this.on_mouse_down_out(move |_, window, cx| outside(false, window, cx))
                    });
            }
        }

        let align = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(EDGE))
            .map(|this| match self.position {
                DialogPosition::Center => this.justify_center(),
                DialogPosition::Top => this.child(match self.top {
                    Some(top) => div().flex_none().h(top),
                    None => div().flex_none().h(relative(TOP_RATIO)),
                }),
            })
            .child(scoped(panel).surface(level));

        // 模态时整个视口的滚轮归应用,网页里背后的页面才不会跟着滚。
        let lock = (modal && !contained && !exiting).then(|| {
            canvas(|_, _, _| {}, |bounds, _, _, cx| claim_wheel(bounds, cx))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
        });
        let host = div()
            .children(lock)
            .child(scrim)
            .child(align)
            .map(|this| {
                if contained {
                    this.absolute().top_0().left_0().size_full()
                } else {
                    let viewport = window.viewport_size();
                    this.relative().w(viewport.width).h(viewport.height)
                }
            });
        let host = Inert {
            child: host.into_any_element(),
            inert: exiting,
        };
        if contained {
            host.into_any_element()
        } else {
            deferred(anchored().position(point(px(0.), px(0.))).child(host))
                .with_priority(Z_MODAL as usize + context.depth)
                .into_any_element()
        }
    }
}

// ------------------------------------------------------------------------------------------------
// 标题区与底部

macro_rules! text_part {
    ($(#[$meta:meta])* $name:ident, $slot:ident, $role:expr, $weight:expr, $ink:ident) => {
        $(#[$meta])*
        #[derive(IntoElement)]
        pub struct $name {
            text: SharedString,
            visually_hidden: bool,
            style: StyleRefinement,
        }

        impl $name {
            pub fn new(text: impl Into<SharedString>) -> Self {
                Self {
                    text: text.into(),
                    visually_hidden: false,
                    style: StyleRefinement::default(),
                }
            }

            /// 不画出来,但仍给对话框命名。
            pub fn visually_hidden(mut self, hidden: bool) -> Self {
                self.visually_hidden = hidden;
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                if let Some(context) = current() {
                    *context.$slot.borrow_mut() = Some(self.text.clone());
                }
                if self.visually_hidden {
                    return Empty.into_any_element();
                }
                div()
                    .zx_text($role, resolve_size(None, cx))
                    .zx_weight($weight)
                    .text_color(color(cx.zx().colors().$ink))
                    .refine_style(&self.style)
                    .child(self.text)
                    .into_any_element()
            }
        }
    };
}

text_part!(
    /// 对话框的标题,同时是它的可访问名称。
    DialogTitle,
    title,
    TextRole::Title,
    Weight::Semibold,
    foreground
);

text_part!(
    /// 标题下的说明,同时是对话框的可访问描述。
    DialogDescription,
    description,
    TextRole::Body,
    Weight::Normal,
    muted_foreground
);

macro_rules! box_part {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(IntoElement)]
        pub struct $name {
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self {
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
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

box_part!(
    /// 标题与说明,纵向排列。
    DialogHeader
);

impl RenderOnce for DialogHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .debug_selector(|| "zx-dialog-header".into())
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(6.))
            .mb(px(16.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

box_part!(
    /// 操作按钮,靠行尾对齐。
    DialogFooter
);

impl RenderOnce for DialogFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .debug_selector(|| "zx-dialog-footer".into())
            .flex()
            .flex_row()
            .when(rtl, |this| this.flex_row_reverse())
            .flex_none()
            .justify_end()
            .gap(px(8.))
            .mt(px(24.))
            .refine_style(&self.style)
            .children(self.children)
    }
}
