//! Sidebar:应用侧栏。桌面是推挤主内容的吸顶列,窄屏是模态抽屉,收起后可以从边缘浮出预览。
//!
//! 手感记录见 `components/sidebar/craft.md`。
//!
//! ```ignore
//! let provider = SidebarProvider::new().mount(doc, body);
//! let sidebar = Sidebar::new().mount(doc, provider);
//! let header = SidebarHeader::new().mount(doc, sidebar);
//! let content = SidebarContent::new().mount(doc, sidebar);
//! let group = SidebarGroup::new().mount(doc, content);
//! SidebarGroupLabel::new("Platform").mount(doc, group);
//! let menu = SidebarMenu::new().mount(doc, group);
//! let item = SidebarMenuItem::new().mount(doc, menu);
//! SidebarMenuButton::new("Home").is_active(true).mount(doc, item);
//! let inset = SidebarInset::new().mount(doc, provider);
//! ```
//!
//! 与 Web 版的差别:没有 `persist`(桌面应用自己保存开合状态,见 `on_open_change`)。
//! `asChild` 对应各部件的 `attach`。

use std::{cell::RefCell, rc::Rc};

use brayer::{
	base::{Link, LinkOpen},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{
		Document, ElementState, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
		css::Property,
		top_layer::{InputTrap, LayerTier},
	},
};

use crate::{
	button::{Button, ButtonSize, ButtonVariant},
	dropdown::DropdownContent,
	glyphs::Glyph,
	input,
	kbd::{KbdGroup, KbdTone},
	primitives::{
		Tier, collapse, highlight::Highlight, indicator::Indicator, place, presence, presence::Kind,
		resize,
	},
	theme::{self, Size},
	tooltip::{self, FollowCursor, Tooltip, TooltipGroup, TooltipSide},
};

const SHEET: Sheet = sheet!("sidebar.css");

/// 侧栏里下拉菜单的弹层加这个类:与侧栏行的两条竖线对齐(Web 版的 `SIDEBAR_POPUP`)。
pub const SIDEBAR_POPUP: &str = "zx-sidebar-popup";

const WIDTH: &str = "16rem";
const WIDTH_MOBILE: &str = "18rem";
const BREAKPOINT: f32 = 768.0;

const MIN_WIDTH: f32 = 160.0;
const MAX_WIDTH: f32 = 360.0;
/// 拖到比最小宽度再窄 56px 时预览收起。
const COLLAPSE_AT: f32 = MIN_WIDTH - 56.0;
const DRAG_SLOP: f32 = 4.0;
/// 拖动中收起状态翻转后,这段时间内的指针移动继续用弹簧改目标(毫秒)。
const FLIP_WINDOW: f64 = 260.0;
const PEEK_OPEN: f64 = 150.0;
const PEEK_CLOSE: f64 = 250.0;
const PEEK_REACH: f32 = 8.0;
/// 从浮层固定展开后,主区顶栏晚这么久淡回。
const TOPBAR_RETURN: f64 = 200.0;
/// 提示卡露出的高度与缩小幅度。
const CALLOUT_LIFT: f32 = 12.0;
const CALLOUT_SHRINK: f32 = 0.05;
const CALLOUT_GAP: f32 = 4.0;

type Toggle = Rc<dyn Fn(&mut Document, bool)>;
type Click = Rc<dyn Fn(&mut Document)>;

macro_rules! choices {
	($(#[$meta:meta])* $name:ident { $($variant:ident = $value:literal),+ $(,)? }) => {
		$(#[$meta])*
		#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
		pub enum $name {
			#[default]
			$($variant),+
		}

		impl $name {
			pub fn parse(value: &str) -> Option<Self> {
				match value {
					$($value => Some(Self::$variant),)+
					_ => None,
				}
			}

			pub const fn as_str(self) -> &'static str {
				match self {
					$(Self::$variant => $value),+
				}
			}
		}
	};
}

choices!(SidebarSide { Left = "left", Right = "right" });
choices!(SidebarVariant { Sidebar = "sidebar", Floating = "floating", Inset = "inset" });
choices!(SidebarCollapsible { Offcanvas = "offcanvas", None = "none" });
choices!(SidebarPeek { None = "none", Hover = "hover", Click = "click" });
choices!(SidebarStatus { Active = "active", Unread = "unread", Idle = "idle" });
choices!(SidebarDot { Filled = "filled", Ring = "ring" });
choices!(SidebarMenuSize { Default = "default", Sm = "sm", Lg = "lg" });
choices!(SidebarButtonVariant { Default = "default", Outline = "outline" });
choices!(SidebarSubSize { Md = "md", Sm = "sm" });

fn el(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

fn text_el(doc: &mut Document, parent: NodeId, tag: Tag, class: &str, value: &str) -> NodeId {
	let node = el(doc, parent, tag, class);
	doc.set_text(node, value);
	node
}

fn set_flag(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, "");
	} else {
		doc.remove_attr(node, name);
	}
}

fn attr_is(doc: &Document, node: NodeId, name: &str, value: &str) -> bool {
	doc.attr(node, name).and_then(|v| v.text()).is_some_and(|v| v == value)
}

fn within(doc: &Document, node: NodeId, ancestor: NodeId) -> bool {
	doc.inclusive_ancestors(node).any(|n| n == ancestor)
}

/// `root` 子树里按文档顺序的节点。
fn walk(doc: &Document, root: NodeId) -> impl Iterator<Item = NodeId> + '_ {
	let mut stack = vec![root];
	std::iter::from_fn(move || {
		let node = stack.pop()?;
		stack.extend(doc.children(node).iter().rev());
		Some(node)
	})
}

/* ── Provider ─────────────────────────────────────────────── */

/// 状态、宽度与快捷键。根是横向排列的侧栏与主内容。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarProvider {
	open:           Option<bool>,
	default_open:   Option<bool>,
	on_open_change: Option<Toggle>,
	peek:           SidebarPeek,
	/// 外层 `None` 表示按侧别取默认键,内层 `None` 表示关闭。
	shortcut:       Option<Option<String>>,
	breakpoint:     Option<f32>,
	width:          Option<String>,
	width_mobile:   Option<String>,
}

impl SidebarProvider {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控:开合由应用决定,之后用 [`set_open`] 改。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	/// 默认 `true`。
	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = Some(open);
		self
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 收起状态下边缘预览的打开方式,默认不预览。
	pub fn peek(mut self, peek: SidebarPeek) -> Self {
		self.peek = peek;
		self
	}

	/// 单个裸键;默认左侧栏 `[`、右侧栏 `]`,`None` 关闭。
	pub fn shortcut(mut self, key: Option<&str>) -> Self {
		self.shortcut = Some(key.map(str::to_owned));
		self
	}

	/// 视口窄于它时侧栏是抽屉,默认 768。
	pub fn mobile_breakpoint(mut self, width: f32) -> Self {
		self.breakpoint = Some(width);
		self
	}

	/// 展开宽度,CSS 长度,默认 `16rem`。
	pub fn width(mut self, width: impl Into<String>) -> Self {
		self.width = Some(width.into());
		self
	}

	/// 抽屉宽度,默认 `18rem`。
	pub fn width_mobile(mut self, width: impl Into<String>) -> Self {
		self.width_mobile = Some(width.into());
		self
	}

	/// 装到 `parent` 下,返回根。侧栏与主内容装进根里。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = el(doc, parent, Tag::Div, "zx-sidebar-provider");
		let width = self.width.unwrap_or_else(|| WIDTH.to_owned());
		let width_mobile = self.width_mobile.unwrap_or_else(|| WIDTH_MOBILE.to_owned());
		doc.style(root).var("--sidebar-width", &width);
		doc.style(root).var("--sidebar-width-mobile", &width_mobile);
		let controlled = self.open.is_some();
		let breakpoint = self.breakpoint.unwrap_or(BREAKPOINT);
		doc.set_state(root, Provider {
			open: self.open.or(self.default_open).unwrap_or(true),
			controlled,
			on_open_change: self.on_open_change,
			open_mobile: false,
			mobile: doc.viewport.w > 0.0 && doc.viewport.w < breakpoint,
			peek: self.peek,
			peeking: false,
			shortcut: self.shortcut,
			breakpoint,
			width,
			dragging: false,
			side: SidebarSide::Left,
			sidebar: None,
			drawer: None,
			triggers: Vec::new(),
			peek_open: None,
			peek_close: None,
			topbar: None,
		});
		hook(doc);
		doc.ext::<Registry>().providers.push(root);
		let body = doc.body();
		resize::watch(doc, body, move |doc| update_mobile(doc, root));
		root
	}
}

struct Provider {
	open:           bool,
	controlled:     bool,
	on_open_change: Option<Toggle>,
	open_mobile:    bool,
	mobile:         bool,
	peek:           SidebarPeek,
	peeking:        bool,
	shortcut:       Option<Option<String>>,
	breakpoint:     f32,
	width:          String,
	dragging:       bool,
	side:           SidebarSide,
	sidebar:        Option<Parts>,
	drawer:         Option<Drawer>,
	triggers:       Vec<NodeId>,
	peek_open:      Option<brayer::ui::TimerId>,
	peek_close:     Option<brayer::ui::TimerId>,
	topbar:         Option<brayer::ui::TimerId>,
}

impl Provider {
	fn shortcut(&self) -> Option<String> {
		match &self.shortcut {
			Some(key) => key.clone(),
			None => Some(default_shortcut(self.side).to_owned()),
		}
	}

	fn peek_enabled(&self) -> bool {
		self.peek != SidebarPeek::None && !self.open && !self.mobile && !self.dragging
	}

	fn collapsible(&self) -> bool {
		self.sidebar.is_some_and(|s| s.collapsible != SidebarCollapsible::None)
	}
}

const fn default_shortcut(side: SidebarSide) -> &'static str {
	match side {
		SidebarSide::Left => "[",
		SidebarSide::Right => "]",
	}
}

#[derive(Clone, Copy)]
struct Parts {
	root:        NodeId,
	panel:       NodeId,
	card:        NodeId,
	peek_edge:   Option<NodeId>,
	variant:     SidebarVariant,
	collapsible: SidebarCollapsible,
}

#[derive(Clone, Copy)]
struct Drawer {
	root:  NodeId,
	scrim: NodeId,
	panel: NodeId,
}

#[derive(Default)]
struct Registry {
	providers: Vec<NodeId>,
	hooked:    bool,
}

/// 侧栏的当前状态,相当于 Web 版的 `useSidebar()`。
#[derive(Clone, Debug)]
pub struct SidebarContext {
	/// 根节点,之后的操作传它或它里面任一节点。
	pub provider:    NodeId,
	pub open:        bool,
	pub open_mobile: bool,
	pub is_mobile:   bool,
	pub is_peeking:  bool,
	pub width:       String,
	pub side:        SidebarSide,
	pub shortcut:    Option<String>,
	pub peek:        SidebarPeek,
}

impl SidebarContext {
	/// `"expanded"` 或 `"collapsed"`。
	pub const fn state(&self) -> &'static str {
		if self.open { "expanded" } else { "collapsed" }
	}
}

fn provider_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.state::<Provider>(n).is_some())
}

fn expect_provider(doc: &Document, node: NodeId) -> NodeId {
	provider_of(doc, node).expect("Sidebar 的部件和 use_sidebar() 要放在 SidebarProvider 里")
}

fn get(doc: &Document, provider: NodeId) -> Option<&Provider> {
	doc.state::<Provider>(provider)
}

/// `node` 所在侧栏的状态。
///
/// # Panics
///
/// `node` 不在任何 [`SidebarProvider`] 里。
pub fn use_sidebar(doc: &Document, node: NodeId) -> SidebarContext {
	let provider = expect_provider(doc, node);
	let state = get(doc, provider).expect("provider_of 只返回带状态的节点");
	SidebarContext {
		provider,
		open: state.open,
		open_mobile: state.open_mobile,
		is_mobile: state.mobile,
		is_peeking: state.peeking,
		width: state.width.clone(),
		side: state.side,
		shortcut: state.shortcut(),
		peek: state.peek,
	}
}

/// 由应用展开或收起,不调用 `on_open_change`。
pub fn set_open(doc: &mut Document, node: NodeId, open: bool) {
	let provider = expect_provider(doc, node);
	apply_open(doc, provider, open);
}

/// 打开或关闭窄屏抽屉。
pub fn set_open_mobile(doc: &mut Document, node: NodeId, open: bool) {
	let provider = expect_provider(doc, node);
	let Some(state) = doc.state_mut::<Provider>(provider) else { return };
	if state.open_mobile == open {
		return;
	}
	state.open_mobile = open;
	if open {
		open_drawer(doc, provider);
	} else {
		close_drawer(doc, provider, false);
	}
}

/// 换展开宽度(CSS 长度);拖动改出的宽度随之作废。
pub fn set_width(doc: &mut Document, node: NodeId, width: impl Into<String>) {
	let provider = expect_provider(doc, node);
	let width = width.into();
	doc.style(provider).var("--sidebar-width", &width);
	if let Some(state) = doc.state_mut::<Provider>(provider) {
		state.width = width;
	}
}

/// 用户开合:桌面切 `open`,窄屏切抽屉。
pub fn toggle_sidebar(doc: &mut Document, node: NodeId) {
	let provider = expect_provider(doc, node);
	let Some(state) = get(doc, provider) else { return };
	if state.mobile {
		let open = !state.open_mobile;
		set_open_mobile(doc, provider, open);
	} else {
		let open = !state.open;
		request_open(doc, provider, open);
	}
}

/// 用户要求开合:受控时只报告。
fn request_open(doc: &mut Document, provider: NodeId, open: bool) {
	let Some(state) = get(doc, provider) else { return };
	if state.open == open {
		return;
	}
	let (controlled, report) = (state.controlled, state.on_open_change.clone());
	if !controlled {
		apply_open(doc, provider, open);
	}
	if let Some(report) = report {
		report(doc, open);
	}
}

fn apply_open(doc: &mut Document, provider: NodeId, open: bool) {
	let Some(state) = doc.state_mut::<Provider>(provider) else { return };
	if state.open == open {
		return;
	}
	state.open = open;
	let (peeking, parts) = (state.peeking, state.sidebar);
	if peeking && open {
		// 浮层原地变成固定栏。
		set_peeking(doc, provider, false);
		return;
	}
	if !open
		&& let Some(parts) = parts
	{
		doc.remove_attr(parts.root, "data-peek");
		doc.remove_attr(parts.panel, "data-peek-off");
	}
	refresh(doc, provider);
}

/// 把状态写到各个节点上。
fn refresh(doc: &mut Document, provider: NodeId) {
	let Some(state) = get(doc, provider) else { return };
	let (open, mobile, peeking, side, peek) =
		(state.open, state.mobile, state.peeking, state.side, state.peek);
	let parts = state.sidebar;
	let triggers = state.triggers.clone();
	doc.set_attr(provider, "data-side", side.as_str());
	set_flag(doc, provider, "data-expanded", open && !mobile);
	for trigger in triggers {
		if doc.contains(trigger) {
			doc.set_attr(trigger, "data-side", side.as_str());
		}
	}
	let Some(parts) = parts else {
		doc.remove_attr(provider, "data-variant");
		return;
	};
	if mobile {
		doc.remove_attr(provider, "data-variant");
	} else {
		doc.set_attr(provider, "data-variant", parts.variant.as_str());
	}
	let fixed = parts.collapsible == SidebarCollapsible::None;
	doc.set_attr(parts.root, "data-state", if open || fixed { "expanded" } else { "collapsed" });
	set_flag(doc, parts.panel, "inert", !(fixed || open || peeking || mobile));
	if let Some(edge) = parts.peek_edge {
		set_flag(doc, edge, "hidden", peek == SidebarPeek::None);
		doc.set_attr(edge, "aria-expanded", if peeking { "true" } else { "false" });
	}
	let floating_peek = ["entering", "open", "closing"]
		.iter()
		.any(|&v| attr_is(doc, parts.root, "data-peek", v));
	if !mobile && (parts.variant == SidebarVariant::Floating || floating_peek) {
		let level = theme::surface_of(doc, provider).saturating_add(1);
		theme::set_surface(doc, parts.card, level);
	} else {
		doc.remove_attr(parts.card, "data-zx-surface");
	}
}

/* ── 断点 ─────────────────────────────────────────────────── */

fn update_mobile(doc: &mut Document, provider: NodeId) {
	let width = doc.viewport.w;
	let Some(state) = doc.state_mut::<Provider>(provider) else { return };
	if width <= 0.0 || !state.collapsible() {
		return;
	}
	let mobile = width < state.breakpoint;
	if mobile == state.mobile {
		return;
	}
	state.mobile = mobile;
	let parts = state.sidebar;
	if mobile {
		set_peeking(doc, provider, false);
		if let Some(parts) = parts {
			doc.remove_attr(parts.root, "data-returned");
			doc.set_attr(parts.root, "data-zx-tier", Tier::Slow.as_str());
			presence::exit(doc, parts.root, move |doc| doc.set_attr(parts.root, "hidden", true));
		}
	} else {
		let open_mobile = get(doc, provider).is_some_and(|s| s.open_mobile);
		if open_mobile {
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.open_mobile = false;
			}
			close_drawer(doc, provider, true);
		}
		if let Some(parts) = parts {
			presence::cancel(doc, parts.root);
			doc.set_attr(parts.root, "data-returned", "");
			doc.remove_attr(parts.root, "hidden");
		}
	}
	refresh(doc, provider);
}

/* ── 窄屏抽屉 ─────────────────────────────────────────────── */

fn open_drawer(doc: &mut Document, provider: NodeId) {
	let Some(state) = get(doc, provider) else { return };
	let (side, parts, existing) = (state.side, state.sidebar, state.drawer);
	let Some(parts) = parts else { return };
	let opener = doc.focused();
	let drawer = match existing {
		Some(drawer) => drawer,
		None => {
			let root = el(doc, provider, Tag::Div, "zx-sidebar-drawer-root");
			let scrim = el(doc, root, Tag::Div, "zx-sidebar-scrim");
			doc.set_attr(scrim, "aria-hidden", "true");
			let panel = el(doc, root, Tag::Div, "zx-sidebar-drawer");
			doc.set_attr(panel, "role", "dialog");
			doc.set_attr(panel, "aria-modal", "true");
			doc.set_attr(panel, "aria-label", "Sidebar");
			doc.set_attr(panel, "tabindex", "-1");
			doc.set_attr(panel, "data-side", side.as_str());
			let level = theme::surface_of(doc, provider).saturating_add(2);
			theme::set_surface(doc, panel, level);
			presence::attach(doc, scrim, Kind::Fade, Tier::Moderate);
			presence::attach(doc, panel, Kind::Fade, Tier::Moderate);
			doc.on(scrim, EventKind::PointerDown, move |doc, ev| {
				ev.prevent();
				set_open_mobile(doc, provider, false);
			});
			doc.on_layer_dismiss(root, move |doc| set_open_mobile(doc, provider, false));
			let drawer = Drawer { root, scrim, panel };
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.drawer = Some(drawer);
			}
			drawer
		},
	};
	doc.append(drawer.panel, parts.card);
	doc.remove_attr(parts.card, "data-zx-surface");
	presence::show(doc, drawer.scrim);
	presence::show(doc, drawer.panel);
	doc.show_top_layer(drawer.root, LayerTier::Modal, InputTrap::Modal);
	doc.set_layer_return_focus(drawer.root, opener);
	// 焦点落在面板自身:落在第一行上会像被选中。
	doc.after_layout(drawer.panel, move |doc| {
		if !doc.focused().is_some_and(|f| within(doc, f, drawer.panel)) {
			doc.focus(drawer.panel);
		}
	});
}

fn close_drawer(doc: &mut Document, provider: NodeId, now: bool) {
	let Some(drawer) = get(doc, provider).and_then(|s| s.drawer) else { return };
	doc.retire_top_layer(drawer.root);
	let finish = move |doc: &mut Document| {
		let Some(state) = doc.state_mut::<Provider>(provider) else { return };
		if state.open_mobile {
			return;
		}
		state.drawer = None;
		let parts = state.sidebar;
		if let Some(parts) = parts {
			doc.append(parts.panel, parts.card);
		}
		doc.hide_top_layer(drawer.root);
		doc.remove(drawer.root);
		refresh(doc, provider);
	};
	if now {
		finish(doc);
	} else {
		presence::hide(doc, drawer.scrim);
		presence::exit(doc, drawer.panel, finish);
	}
}

/* ── 浮层 ─────────────────────────────────────────────────── */

fn cancel_timers(doc: &mut Document, provider: NodeId) {
	let Some(state) = doc.state_mut::<Provider>(provider) else { return };
	let timers = [state.peek_open.take(), state.peek_close.take()];
	for timer in timers.into_iter().flatten() {
		doc.cancel_timer_for(provider, timer);
	}
}

fn set_peeking(doc: &mut Document, provider: NodeId, next: bool) {
	cancel_timers(doc, provider);
	let Some(state) = doc.state_mut::<Provider>(provider) else { return };
	if state.peeking == next {
		return;
	}
	state.peeking = next;
	let (open, parts, topbar) = (state.open, state.sidebar, state.topbar.take());
	if let Some(timer) = topbar {
		doc.cancel_timer_for(provider, timer);
	}
	let Some(parts) = parts else { return };
	if next {
		doc.set_attr(provider, "data-topbar-hidden", "");
		if attr_is(doc, parts.root, "data-peek", "closing") {
			presence::cancel(doc, parts.panel);
			doc.set_attr(parts.root, "data-peek", "open");
		} else {
			// 先停在屏外,下一次排版后再滑进来。
			doc.set_attr(parts.panel, "data-peek-off", "");
			doc.set_attr(parts.root, "data-peek", "entering");
			doc.after_layout(parts.panel, move |doc| {
				if get(doc, provider).is_some_and(|s| s.peeking) {
					doc.remove_attr(parts.panel, "data-peek-off");
					doc.set_attr(parts.root, "data-peek", "open");
					refresh(doc, provider);
				}
			});
		}
		refresh(doc, provider);
		return;
	}
	if open {
		presence::cancel(doc, parts.panel);
		doc.remove_attr(parts.panel, "data-peek-off");
		doc.set_attr(parts.root, "data-peek", "pinning");
		let timer = doc.after_for(provider, TOPBAR_RETURN, move |doc| {
			doc.remove_attr(provider, "data-topbar-hidden");
		});
		if let Some(state) = doc.state_mut::<Provider>(provider) {
			state.topbar = Some(timer);
		}
		refresh(doc, provider);
		return;
	}
	doc.remove_attr(provider, "data-topbar-hidden");
	doc.remove_attr(parts.panel, "data-peek-off");
	if parts.root_has_peek(doc) {
		doc.set_attr(parts.root, "data-peek", "closing");
		doc.set_attr(parts.panel, "data-zx-tier", Tier::Moderate.as_str());
		presence::exit(doc, parts.panel, move |doc| {
			doc.remove_attr(parts.root, "data-peek");
			refresh(doc, provider);
		});
	}
	refresh(doc, provider);
}

impl Parts {
	fn root_has_peek(&self, doc: &Document) -> bool {
		["entering", "open"].iter().any(|&v| attr_is(doc, self.root, "data-peek", v))
	}
}

fn is_handle(doc: &Document, provider: NodeId, node: NodeId) -> bool {
	let Some(state) = get(doc, provider) else { return false };
	state.sidebar.and_then(|s| s.peek_edge).is_some_and(|edge| within(doc, node, edge))
		|| state.triggers.iter().any(|&t| within(doc, node, t))
}

/// 窄边条与收起按钮:悬停打开,离开取消。
fn peek_handle(doc: &mut Document, provider: NodeId, handle: NodeId) {
	doc.on(handle, EventKind::PointerEnter, move |doc, ev| {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		let Some(state) = doc.state_mut::<Provider>(provider) else { return };
		let close = state.peek_close.take();
		let wanted = state.peek == SidebarPeek::Hover && state.peek_enabled() && !state.peeking;
		let pending = state.peek_open.take();
		for timer in [close, pending].into_iter().flatten() {
			doc.cancel_timer_for(provider, timer);
		}
		if wanted {
			let timer = doc.after_for(provider, PEEK_OPEN, move |doc| {
				if get(doc, provider).is_some_and(Provider::peek_enabled) {
					set_peeking(doc, provider, true);
				}
			});
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.peek_open = Some(timer);
			}
		}
	});
	doc.on(handle, EventKind::PointerLeave, move |doc, _| {
		let pending = doc.state_mut::<Provider>(provider).and_then(|s| s.peek_open.take());
		if let Some(timer) = pending {
			doc.cancel_timer_for(provider, timer);
		}
	});
}

/// 指针离开浮层矩形(外扩 8px)后 250ms 收起;按坐标判断,浮层里打开的菜单会抢走命中。
fn track_peek(doc: &mut Document, provider: NodeId, ev: &Event) {
	let Some(state) = get(doc, provider) else { return };
	if !state.peeking || state.peek != SidebarPeek::Hover || ev.pointer.kind == PointerType::Touch {
		return;
	}
	let Some(parts) = state.sidebar else { return };
	let pending = state.peek_close;
	let handle = is_handle(doc, provider, ev.target);
	let rect = doc.rect(parts.panel).raw();
	let inside = handle
		|| (ev.x >= rect.x - PEEK_REACH
			&& ev.x <= rect.x + rect.w + PEEK_REACH
			&& ev.y >= rect.y - PEEK_REACH
			&& ev.y <= rect.y + rect.h + PEEK_REACH);
	if inside {
		if let Some(timer) = pending {
			doc.cancel_timer_for(provider, timer);
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.peek_close = None;
			}
		}
	} else if pending.is_none() {
		let timer =
			doc.after_for(provider, PEEK_CLOSE, move |doc| set_peeking(doc, provider, false));
		if let Some(state) = doc.state_mut::<Provider>(provider) {
			state.peek_close = Some(timer);
		}
	}
}

/* ── 页面级监听:快捷键、浮层的外部关闭 ──────────────────── */

fn providers(doc: &mut Document) -> Vec<NodeId> {
	let mut list = std::mem::take(&mut doc.ext::<Registry>().providers);
	list.retain(|&n| doc.contains(n));
	doc.ext::<Registry>().providers.clone_from(&list);
	list
}

fn hook(doc: &mut Document) {
	if doc.ext::<Registry>().hooked {
		return;
	}
	doc.ext::<Registry>().hooked = true;
	let body = doc.body();
	doc.on(body, EventKind::KeyDown, shortcut);
	doc.on_capture(body, EventKind::PointerMove, |doc, ev| {
		for provider in providers(doc) {
			track_peek(doc, provider, ev);
		}
	});
	doc.on_capture(body, EventKind::KeyDown, |doc, ev| {
		if ev.key != Some(Key::Escape) || ev.is_prevented() || doc.top_layer().is_some() {
			return;
		}
		for provider in providers(doc) {
			if get(doc, provider).is_some_and(|s| s.peeking) {
				ev.prevent();
				set_peeking(doc, provider, false);
			}
		}
	});
	doc.on_capture(body, EventKind::PointerDown, |doc, ev| {
		let target = ev.target;
		for provider in providers(doc) {
			let Some(state) = get(doc, provider) else { continue };
			if !state.peeking || is_handle(doc, provider, target) {
				continue;
			}
			if state.sidebar.is_some_and(|s| within(doc, target, s.panel)) {
				continue;
			}
			// 气泡挂在页面上,仍属于浮层。
			if doc.inclusive_ancestors(target).any(|n| doc.has_class(n, "zx-tooltip")) {
				continue;
			}
			set_peeking(doc, provider, false);
		}
	});
}

/// 一次按键只有一个 Provider 响应:包含焦点的最内层,否则最外层。
fn shortcut(doc: &mut Document, ev: &mut Event) {
	if ev.is_prevented() || ev.repeat || ev.mods.primary || ev.mods.secondary || ev.mods.alt {
		return;
	}
	let Some(Key::Char(c)) = ev.key else { return };
	let focused = doc.focused().filter(|&n| n != doc.body());
	if let Some(focused) = focused {
		let editable = matches!(doc.node(focused).tag(), Some(Tag::Input | Tag::Textarea))
			|| doc
				.inclusive_ancestors(focused)
				.any(|n| doc.attr(n, "contenteditable").and_then(|v| v.text()).is_some_and(|v| v != "false"));
		if editable {
			return;
		}
	}
	let key: String = c.to_lowercase().collect();
	let mut candidates: Vec<NodeId> = providers(doc)
		.into_iter()
		.filter(|&p| {
			get(doc, p)
				.and_then(Provider::shortcut)
				.is_some_and(|s| s.to_lowercase() == key)
		})
		.collect();
	let outermost = |doc: &Document, list: &[NodeId]| {
		list
			.iter()
			.copied()
			.find(|&p| !list.iter().any(|&other| other != p && within(doc, p, other)))
	};
	let mut target = None;
	if let Some(focused) = focused {
		let scope = doc
			.inclusive_ancestors(focused)
			.find(|&n| doc.attr(n, "data-keyboard-scope").is_some());
		if let Some(scope) = scope {
			candidates.retain(|&p| within(doc, p, scope));
		}
		target = doc
			.inclusive_ancestors(focused)
			.find(|n| candidates.contains(n))
			.or_else(|| {
				let wrapped: Vec<NodeId> =
					candidates.iter().copied().filter(|&p| within(doc, p, focused)).collect();
				outermost(doc, &wrapped)
			});
	}
	let Some(provider) = target.or_else(|| outermost(doc, &candidates)) else { return };
	ev.prevent();
	toggle_sidebar(doc, provider);
}

/* ── Sidebar ──────────────────────────────────────────────── */

/// 侧栏本体。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug)]
pub struct Sidebar {
	side:         SidebarSide,
	variant:      SidebarVariant,
	collapsible:  SidebarCollapsible,
	rail:         bool,
	rail_tooltip: Option<bool>,
	bordered:     bool,
}

impl Default for Sidebar {
	fn default() -> Self {
		Self {
			side:         SidebarSide::Left,
			variant:      SidebarVariant::Sidebar,
			collapsible:  SidebarCollapsible::Offcanvas,
			rail:         true,
			rail_tooltip: None,
			bordered:     true,
		}
	}
}

impl Sidebar {
	pub fn new() -> Self {
		Self::default()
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

	/// 默认带拖动条。
	pub fn rail(mut self, rail: bool) -> Self {
		self.rail = rail;
		self
	}

	/// 钉住拖动条气泡的显示或隐藏。
	pub fn rail_tooltip_open(mut self, open: bool) -> Self {
		self.rail_tooltip = Some(open);
		self
	}

	/// 默认在内侧画 1px 边(`sidebar` 外观)。
	pub fn bordered(mut self, bordered: bool) -> Self {
		self.bordered = bordered;
		self
	}

	/// 装到 `provider` 下,返回放 header、content、footer 的元素。
	///
	/// # Panics
	///
	/// `provider` 不在 [`SidebarProvider`] 里。
	pub fn mount(self, doc: &mut Document, provider: NodeId) -> NodeId {
		let provider = expect_provider(doc, provider);
		let fixed = self.collapsible == SidebarCollapsible::None;
		let root = el(doc, provider, Tag::Div, "zx-sidebar-root");
		doc.set_attr(root, "data-side", self.side.as_str());
		doc.set_attr(root, "data-variant", self.variant.as_str());
		doc.set_attr(root, "data-collapsible", self.collapsible.as_str());
		set_flag(doc, root, "data-bordered", self.bordered);
		let clip = el(doc, root, Tag::Div, "zx-sidebar-clip");
		let panel = el(doc, clip, Tag::Div, "zx-sidebar-panel");
		let card = el(doc, panel, Tag::Div, "zx-sidebar-card");
		if self.rail && !fixed {
			mount_rail(doc, provider, clip, self.rail_tooltip);
		}
		let peek_edge = (!fixed).then(|| {
			let edge = el(doc, root, Tag::Button, "zx-sidebar-peek-edge");
			doc.set_attr(edge, "type", "button");
			doc.set_attr(edge, "aria-label", "Peek sidebar");
			doc.on(edge, EventKind::Click, move |doc, _| {
				if get(doc, provider).is_some_and(Provider::peek_enabled) {
					set_peeking(doc, provider, true);
				}
			});
			peek_handle(doc, provider, edge);
			edge
		});
		let mobile = if let Some(state) = doc.state_mut::<Provider>(provider) {
			state.side = self.side;
			state.sidebar = Some(Parts {
				root,
				panel,
				card,
				peek_edge,
				variant: self.variant,
				collapsible: self.collapsible,
			});
			state.mobile &= !fixed;
			state.mobile
		} else {
			false
		};
		if mobile {
			doc.set_attr(root, "hidden", true);
		}
		refresh(doc, provider);
		card
	}
}

/// 贴内侧边的拖动条:拖动改宽,点击开合。
fn mount_rail(doc: &mut Document, provider: NodeId, clip: NodeId, tooltip_open: Option<bool>) {
	let rail = el(doc, clip, Tag::Button, "zx-sidebar-rail");
	doc.set_attr(rail, "type", "button");
	doc.set_attr(rail, "tabindex", "-1");
	doc.set_attr(rail, "aria-label", "Resize or collapse sidebar");
	set_flag(doc, rail, "data-lit", tooltip_open == Some(true));
	let side = get(doc, provider).map_or(SidebarSide::Left, |s| s.side);
	let side = if clip_side(doc, clip).unwrap_or(side) == SidebarSide::Left {
		TooltipSide::Right
	} else {
		TooltipSide::Left
	};
	let mut tip = Tooltip::rich(move |doc, node| {
		let shortcut = get(doc, provider).and_then(Provider::shortcut);
		let tip = el(doc, node, Tag::Span, "zx-sidebar-rail-tip");
		let drag = el(doc, tip, Tag::Span, "zx-sidebar-rail-line");
		text_el(doc, drag, Tag::Span, "zx-sidebar-rail-bold", "Drag");
		text_el(doc, drag, Tag::Span, "zx-sidebar-rail-rest", "to resize");
		let click = el(doc, tip, Tag::Span, "zx-sidebar-rail-line");
		text_el(doc, click, Tag::Span, "zx-sidebar-rail-bold", "Click");
		text_el(doc, click, Tag::Span, "zx-sidebar-rail-rest", "to collapse");
		if let Some(key) = shortcut {
			KbdGroup::new(vec![key]).tone(KbdTone::Inverted).mount(doc, click);
		}
	})
	.side(side)
	.side_offset(8.0)
	.follow_cursor(FollowCursor::Y);
	if let Some(open) = tooltip_open {
		tip = tip.open(open);
	}
	tip.attach(doc, rail);
	drag(doc, provider, rail, tooltip_open);
}

/// 拖动条此刻所在的侧栏朝向。
fn clip_side(doc: &Document, clip: NodeId) -> Option<SidebarSide> {
	doc
		.parent(clip)
		.and_then(|root| doc.attr(root, "data-side"))
		.and_then(|v| v.text())
		.and_then(|v| SidebarSide::parse(&v))
}

struct Drag {
	x:     f32,
	width: f32,
	moved: bool,
	open:  bool,
	flip:  Option<brayer::ui::TimerId>,
}

fn drag(doc: &mut Document, provider: NodeId, rail: NodeId, tooltip_open: Option<bool>) {
	let state: Rc<RefCell<Option<Drag>>> = Rc::default();
	let held = state.clone();
	doc.on(rail, EventKind::PointerDown, move |doc, ev| {
		if ev.button != PointerButton::Primary {
			return;
		}
		ev.prevent();
		let Some(p) = get(doc, provider) else { return };
		let Some(parts) = p.sidebar else { return };
		let open = p.open;
		let width = if open { doc.box_size(parts.panel).w } else { 0.0 };
		doc.set_pointer_capture(rail);
		*held.borrow_mut() = Some(Drag { x: ev.x, width, moved: false, open, flip: None });
	});
	let held = state.clone();
	doc.on(rail, EventKind::PointerMove, move |doc, ev| {
		let Some(p) = get(doc, provider) else { return };
		let (Some(parts), side) = (p.sidebar, p.side) else { return };
		let mut guard = held.borrow_mut();
		let Some(drag) = guard.as_mut() else { return };
		let delta = ev.x - drag.x;
		if !drag.moved {
			if delta.abs() < DRAG_SLOP {
				return;
			}
			drag.moved = true;
			doc.set_attr(parts.root, "data-dragging", "");
			tooltip::set_open(doc, rail, Some(false));
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.dragging = true;
			}
			set_peeking(doc, provider, false);
		}
		let raw = drag.width + if side == SidebarSide::Left { delta } else { -delta };
		let open = raw >= COLLAPSE_AT;
		let flip = open != drag.open;
		if flip {
			drag.open = open;
			doc.set_attr(parts.root, "data-flip", "");
			if let Some(timer) = drag.flip.take() {
				doc.cancel_timer_for(parts.root, timer);
			}
			drag.flip = Some(doc.after_for(parts.root, FLIP_WINDOW, move |doc| {
				doc.remove_attr(parts.root, "data-flip");
			}));
		}
		drop(guard);
		if flip {
			request_open(doc, provider, open);
		}
		let width = if open { raw.clamp(MIN_WIDTH, MAX_WIDTH) } else { MIN_WIDTH };
		set_width(doc, provider, format!("{width}px"));
	});
	let end = move |doc: &mut Document, drag: &Drag| {
		let Some(parts) = get(doc, provider).and_then(|s| s.sidebar) else { return };
		doc.remove_attr(parts.root, "data-dragging");
		if drag.moved {
			tooltip::set_open(doc, rail, tooltip_open);
			if let Some(state) = doc.state_mut::<Provider>(provider) {
				state.dragging = false;
			}
		}
	};
	let held = state.clone();
	doc.on(rail, EventKind::PointerUp, move |doc, _| {
		let Some(drag) = held.borrow_mut().take() else { return };
		end(doc, &drag);
		if !drag.moved {
			toggle_sidebar(doc, provider);
		}
	});
	doc.on(rail, EventKind::PointerCancel, move |doc, _| {
		let Some(drag) = state.borrow_mut().take() else { return };
		end(doc, &drag);
	});
}

/* ── 触发按钮 ─────────────────────────────────────────────── */

/// 开合侧栏的图标按钮,下方气泡写动作与快捷键。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarTrigger {
	compact:  bool,
	icon:     Option<AnyIcon>,
	on_click: Option<Click>,
}

impl SidebarTrigger {
	pub fn new() -> Self {
		Self::default()
	}

	/// `IconCompact` 是 28px 的小号,其余按 36px。
	pub fn size(mut self, size: ButtonSize) -> Self {
		self.compact = matches!(size, ButtonSize::IconCompact | ButtonSize::Compact);
		self
	}

	/// 换掉默认图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 点击时先调用,再开合。
	pub fn on_click(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(f));
		self
	}

	/// 装到 `parent` 下,返回按钮。
	///
	/// # Panics
	///
	/// `parent` 不在 [`SidebarProvider`] 里。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let provider = expect_provider(doc, parent);
		let size = if self.compact { ButtonSize::IconCompact } else { ButtonSize::Icon };
		let button = match self.icon {
			Some(icon) => Button::icon(icon),
			None => Button::icon(Glyph::Sidebar),
		}
		.variant(ButtonVariant::Ghost)
		.size(size)
		.label("Toggle Sidebar")
		.mount(doc, parent);
		doc.add_class(button, "zx-sidebar-trigger");
		let side = get(doc, provider).map_or(SidebarSide::Left, |s| s.side);
		doc.set_attr(button, "data-side", side.as_str());
		Tooltip::rich(move |doc, node| {
			let Some(state) = get(doc, provider) else { return };
			let open = if state.mobile { state.open_mobile } else { state.open };
			let label = if open { "Collapse sidebar" } else { "Expand sidebar" };
			// 快捷键关闭时仍显示这一侧的默认键。
			let key = state.shortcut().unwrap_or_else(|| default_shortcut(state.side).to_owned());
			let row = el(doc, node, Tag::Span, "zx-tooltip-row");
			text_el(doc, row, Tag::Span, "zx-tooltip-text", label);
			KbdGroup::new(vec![key]).tone(KbdTone::Inverted).mount(doc, row);
		})
		.side(TooltipSide::Bottom)
		.attach(doc, button);
		let on_click = self.on_click;
		doc.on(button, EventKind::Click, move |doc, _| {
			if let Some(f) = &on_click {
				f(doc);
			}
			toggle_sidebar(doc, provider);
		});
		peek_handle(doc, provider, button);
		if let Some(state) = doc.state_mut::<Provider>(provider) {
			state.triggers.retain(|&n| n != button);
			state.triggers.push(button);
		}
		button
	}
}

/* ── 主内容与分区 ─────────────────────────────────────────── */

macro_rules! plain_part {
	($(#[$meta:meta])* $name:ident, $tag:expr, $class:literal) => {
		$(#[$meta])*
		#[must_use = "调用 `mount` 才会显示"]
		#[derive(Clone, Copy, Debug, Default)]
		pub struct $name;

		impl $name {
			pub fn new() -> Self {
				Self
			}

			pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
				theme::use_sheet(doc, &SHEET);
				let parent = body_of(doc, parent);
				el(doc, parent, $tag, $class)
			}
		}
	};
}

plain_part!(/** 主内容。 */ SidebarInset, Tag::Main, "zx-sidebar-inset");
plain_part!(/** 顶部区,不收缩。 */ SidebarHeader, Tag::Div, "zx-sidebar-header");
plain_part!(/** 底部区,贴底。 */ SidebarFooter, Tag::Div, "zx-sidebar-footer");
plain_part!(/** 分组内容。 */ SidebarGroupContent, Tag::Div, "zx-sidebar-group-content");

/// 分隔线。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct SidebarSeparator;

impl SidebarSeparator {
	pub fn new() -> Self {
		Self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = el(doc, parent, Tag::Div, "zx-sidebar-separator");
		doc.set_attr(node, "role", "separator");
		node
	}
}

/// 侧栏里的搜索框等输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarInput {
	value:     Option<String>,
	default:   Option<String>,
	on_change: Option<Rc<dyn Fn(&mut Document, &str)>>,
	hint:      Option<String>,
	label:     Option<String>,
}

impl SidebarInput {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控值。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default = Some(value.into());
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_change = Some(Rc::new(f));
		self
	}

	pub fn placeholder(mut self, text: impl Into<String>) -> Self {
		self.hint = Some(text.into());
		self
	}

	/// 可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = el(doc, parent, Tag::Input, "zx-sidebar-input");
		if let Some(hint) = self.hint {
			doc.set_attr(node, "placeholder", hint);
		}
		if let Some(label) = self.label {
			doc.set_attr(node, "aria-label", label);
		}
		if let Some(value) = self.default {
			doc.set_input_value(node, &value);
		}
		input::bind(doc, node, self.value, self.on_change);
		node
	}
}

/// 唯一滚动区:滚出内容时画分隔线并渐隐。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarContent {
	viewport_class: Option<String>,
}

impl SidebarContent {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn viewport_class(mut self, class: impl Into<String>) -> Self {
		self.viewport_class = Some(class.into());
		self
	}

	/// 装到 `parent` 下,返回放分组的元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = el(doc, parent, Tag::Div, "zx-sidebar-content");
		let viewport = el(doc, root, Tag::Div, "zx-sidebar-viewport");
		if let Some(class) = &self.viewport_class {
			doc.add_class(viewport, class);
		}
		let inner = el(doc, viewport, Tag::Div, "zx-sidebar-viewport-content");
		let read = move |doc: &mut Document| {
			let top = doc.node(viewport).scroll.y;
			let rest = doc.scroll_size(viewport).h - doc.client_size(viewport).h - top;
			set_flag(doc, root, "data-more-above", top > 0.5);
			set_flag(doc, viewport, "data-more-above", top > 0.5);
			set_flag(doc, root, "data-more-below", rest > 0.5);
			set_flag(doc, viewport, "data-more-below", rest > 0.5);
			let footer = doc.parent(root).is_some_and(|parent| {
				doc.children(parent).iter().any(|&n| doc.has_class(n, "zx-sidebar-footer"))
			});
			set_flag(doc, root, "data-has-footer", footer);
		};
		doc.on(viewport, EventKind::Scroll, move |doc, _| read(doc));
		resize::watch(doc, viewport, read);
		resize::watch(doc, inner, read);
		inner
	}
}

/* ── 分组 ─────────────────────────────────────────────────── */

struct Group {
	open:       bool,
	controlled: bool,
	on_change:  Option<Toggle>,
	header:     NodeId,
	body:       NodeId,
	collapse:   Option<NodeId>,
	label:      Option<NodeId>,
}

/// 分组内容节点上的标记:标签与分区动作改挂到头部。
struct Body(NodeId);

/// 分组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarGroup {
	collapsible:  bool,
	open:         Option<bool>,
	default_open: Option<bool>,
	on_change:    Option<Toggle>,
}

impl SidebarGroup {
	pub fn new() -> Self {
		Self::default()
	}

	/// 标题可收起其后内容。
	pub fn collapsible(mut self, collapsible: bool) -> Self {
		self.collapsible = collapsible;
		self
	}

	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = Some(open);
		self
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_change = Some(Rc::new(f));
		self
	}

	/// 装到 `parent` 下,返回放内容的元素。标签与分区动作装进它时会归到标题行。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let group = el(doc, parent, Tag::Div, "zx-sidebar-group");
		let header = el(doc, group, Tag::Div, "zx-sidebar-group-header");
		let open = !self.collapsible || self.open.or(self.default_open).unwrap_or(true);
		let (body, fold) = if self.collapsible {
			let fold = el(doc, group, Tag::Div, "zx-sidebar-collapse");
			let content = el(doc, fold, Tag::Div, "zx-sidebar-collapse-content");
			let body = el(doc, content, Tag::Div, "zx-sidebar-group-body");
			collapse::attach(doc, fold, Tier::Moderate, open);
			doc.set_attr(group, "data-collapsible", "");
			(body, Some(fold))
		} else {
			(el(doc, group, Tag::Div, "zx-sidebar-group-body"), None)
		};
		doc.set_attr(group, "data-state", if open { "open" } else { "closed" });
		doc.set_state(group, Group {
			open,
			controlled: self.open.is_some(),
			on_change: self.on_change,
			header,
			body,
			collapse: fold,
			label: None,
		});
		doc.set_state(body, Body(group));
		body
	}
}

fn group_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.state::<Group>(n).is_some())
}

/// 装进分组内容的部件改挂到标题行。
fn header_of(doc: &Document, parent: NodeId) -> NodeId {
	doc
		.state::<Body>(parent)
		.and_then(|b| doc.state::<Group>(b.0))
		.map_or(parent, |g| g.header)
}

fn body_of(doc: &Document, parent: NodeId) -> NodeId {
	doc.state::<Group>(parent).map_or(parent, |g| g.body)
}

/// 由应用开合 `node` 所在的分组,不调用回调。
pub fn set_group_open(doc: &mut Document, node: NodeId, open: bool) {
	let Some(group) = group_of(doc, node) else { return };
	let Some(state) = doc.state_mut::<Group>(group) else { return };
	if state.open == open {
		return;
	}
	state.open = open;
	let (fold, label) = (state.collapse, state.label);
	doc.set_attr(group, "data-state", if open { "open" } else { "closed" });
	if let Some(fold) = fold {
		collapse::set_open(doc, fold, open);
	}
	if let Some(label) = label {
		doc.set_attr(label, "aria-expanded", if open { "true" } else { "false" });
	}
	let menus: Vec<NodeId> = walk(doc, group).filter(|&n| doc.state::<Menu>(n).is_some()).collect();
	for menu in menus {
		schedule_rows(doc, menu);
	}
}

fn toggle_group(doc: &mut Document, group: NodeId) {
	let Some(state) = doc.state::<Group>(group) else { return };
	if state.collapse.is_none() {
		return;
	}
	let (next, controlled, report) = (!state.open, state.controlled, state.on_change.clone());
	if !controlled {
		set_group_open(doc, group, next);
	}
	if let Some(report) = report {
		report(doc, next);
	}
}

/// 分组标题;可收起的分组里它是按钮。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarGroupLabel {
	text: String,
}

impl SidebarGroupLabel {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	/// 装到分组下,返回标题元素;其后装进它的元素排在文字之后、箭头之前。
	pub fn mount(self, doc: &mut Document, group: NodeId) -> NodeId {
		let header = header_of(doc, group);
		let collapsible = group_of(doc, header)
			.and_then(|g| doc.state::<Group>(g))
			.is_some_and(|g| g.collapse.is_some());
		let label = el(
			doc,
			header,
			if collapsible { Tag::Button } else { Tag::Div },
			"zx-sidebar-group-label",
		);
		if collapsible {
			doc.set_attr(label, "type", "button");
		}
		text_el(doc, label, Tag::Span, "zx-sidebar-group-text", &self.text);
		adorn_label(doc, label);
		label
	}

	/// 把已有元素(比如链接)当分组标题(`asChild`)。
	pub fn attach(doc: &mut Document, group: NodeId, node: NodeId) {
		let header = header_of(doc, group);
		doc.append(header, node);
		doc.add_class(node, "zx-sidebar-group-label");
		adorn_label(doc, node);
	}
}

fn adorn_label(doc: &mut Document, label: NodeId) {
	let Some(group) = group_of(doc, label) else { return };
	let Some(state) = doc.state_mut::<Group>(group) else { return };
	state.label = Some(label);
	let (collapsible, open) = (state.collapse.is_some(), state.open);
	if !collapsible {
		return;
	}
	let chevron = el(doc, label, Tag::Span, "zx-sidebar-group-chevron");
	doc.set_attr(chevron, "aria-hidden", "true");
	Glyph::ChevronRight.mount(doc, chevron);
	doc.set_attr(label, "aria-expanded", if open { "true" } else { "false" });
	doc.on(label, EventKind::Click, move |doc, ev| {
		if !ev.is_prevented() {
			toggle_group(doc, group);
		}
	});
}

/* ── 动作按钮 ─────────────────────────────────────────────── */

#[derive(Clone, Default)]
struct Action {
	icon:          Option<AnyIcon>,
	label:         Option<String>,
	aria_label:    Option<String>,
	on_click:      Option<Click>,
	show_on_hover: bool,
}

impl Action {
	fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let button = doc.create(Tag::Button);
		doc.set_attr(button, "type", "button");
		doc.append(parent, button);
		if let Some(icon) = self.icon.clone() {
			IconHandle::mount(icon, doc, button);
		}
		self.apply(doc, button);
		button
	}

	fn apply(self, doc: &mut Document, button: NodeId) {
		doc.add_class(button, "zx-sidebar-action");
		let parent = doc.parent(button).unwrap_or(button);
		let cluster = doc.inclusive_ancestors(parent).find(|&n| doc.state::<Cluster>(n).is_some());
		if self.show_on_hover && cluster.is_none() {
			doc.set_attr(button, "data-show-on-hover", "");
		}
		if let Some(name) = self.label.clone().or(self.aria_label) {
			doc.set_attr(button, "aria-label", name);
		}
		let on_click = self.on_click;
		// 阻止冒泡,不触发所在的行。
		doc.on(button, EventKind::Click, move |doc, ev| {
			ev.stop();
			if let Some(f) = &on_click {
				f(doc);
			}
		});
		if let Some(label) = self.label {
			Tooltip::new(label).attach(doc, button);
		}
		let hover = cluster
			.and_then(|c| doc.state::<Cluster>(c))
			.map_or(self.show_on_hover, |c| c.show_on_hover);
		let host = doc.inclusive_ancestors(parent).find(|&n| {
			doc.has_class(n, "zx-sidebar-item") || doc.has_class(n, "zx-sidebar-group-header")
		});
		if let Some(host) = host {
			let name = if hover { "data-hover-actions" } else { "data-actions" };
			let count = doc
				.attr(host, name)
				.and_then(|v| v.text())
				.and_then(|v| v.parse::<u32>().ok())
				.unwrap_or(0);
			doc.set_attr(host, name, (count + 1).to_string());
			// 行旁浮着的动作仍算停在那一行上。
			alias(doc, host, button);
		}
	}
}

/// 动作与徽标上的指针算作停在所在的行上。
fn alias(doc: &mut Document, item: NodeId, node: NodeId) {
	let row = walk(doc, item).find(|&n| doc.state::<Row>(n).is_some());
	let Some(row) = row else { return };
	let menu = doc.state::<Row>(row).map(|r| r.menu);
	if let Some(highlight) = menu.and_then(|m| doc.state::<Menu>(m)).map(|m| m.highlight.clone()) {
		highlight.alias(doc, node, row);
	}
}

macro_rules! action_builder {
	($(#[$meta:meta])* $name:ident) => {
		$(#[$meta])*
		#[must_use = "调用 `mount` 才会显示"]
		#[derive(Clone, Default)]
		pub struct $name(Action);

		impl $name {
			pub fn new(icon: impl IconSet) -> Self {
				Self(Action { icon: Some(icon.any()), ..Action::default() })
			}

			/// 可访问名称与气泡文字。
			pub fn label(mut self, label: impl Into<String>) -> Self {
				self.0.label = Some(label.into());
				self
			}

			/// 只给可访问名称,不带气泡;用作下拉菜单触发器时用它。
			pub fn aria_label(mut self, label: impl Into<String>) -> Self {
				self.0.aria_label = Some(label.into());
				self
			}

			pub fn on_click(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
				self.0.on_click = Some(Rc::new(f));
				self
			}

			/// 装到 `parent` 下,返回按钮。
			pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
				let parent = header_of(doc, parent);
				self.0.mount(doc, parent)
			}

			/// 把已有元素当动作按钮(`asChild`)。
			pub fn attach(self, doc: &mut Document, node: NodeId) {
				self.0.apply(doc, node);
			}
		}
	};
}

action_builder!(/** 分组标题行右侧的单个动作。 */ SidebarGroupAction);
action_builder!(/** 菜单行右侧的动作。 */ SidebarMenuAction);

impl SidebarMenuAction {
	/// 只在行悬停、聚焦或菜单打开时显示。
	pub fn show_on_hover(mut self, show: bool) -> Self {
		self.0.show_on_hover = show;
		self
	}
}

struct Cluster {
	show_on_hover: bool,
}

fn mount_cluster(doc: &mut Document, parent: NodeId, show_on_hover: bool) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let cluster = el(doc, parent, Tag::Div, "zx-sidebar-action-cluster");
	if show_on_hover {
		doc.set_attr(cluster, "data-show-on-hover", "");
	}
	doc.set_state(cluster, Cluster { show_on_hover });
	// 一组动作共用一个气泡。
	TooltipGroup::new().mount(doc, cluster)
}

/// 分组标题行上的一组动作。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct SidebarGroupActions;

impl SidebarGroupActions {
	pub fn new() -> Self {
		Self
	}

	/// 装到 `parent` 下,返回放动作的元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let parent = header_of(doc, parent);
		mount_cluster(doc, parent, false)
	}
}

/// 菜单行上的一组动作。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct SidebarMenuActions {
	show_on_hover: bool,
}

impl SidebarMenuActions {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn show_on_hover(mut self, show: bool) -> Self {
		self.show_on_hover = show;
		self
	}

	/// 装到菜单项下,返回放动作的元素。
	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		mount_cluster(doc, item, self.show_on_hover)
	}
}

/* ── 菜单 ─────────────────────────────────────────────────── */

struct Menu {
	highlight:  Highlight,
	ring:       NodeId,
	focus_ring: bool,
	ringed:     Option<NodeId>,
	/// 各层级(根与子菜单)的列表与它的选中底。
	levels:     Vec<(NodeId, Indicator)>,
	scheduled:  bool,
}

struct Row {
	menu:     NodeId,
	labels:   Option<[NodeId; 2]>,
	/// 状态点节点与显式指定的外观。
	dot:      Option<(NodeId, Option<SidebarDot>)>,
	/// “, unread” 的读屏文字。
	unread:   Option<NodeId>,
	active:   bool,
	disabled: bool,
}

/// 菜单。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug)]
pub struct SidebarMenu {
	size:       Option<Size>,
	focus_ring: bool,
}

impl Default for SidebarMenu {
	fn default() -> Self {
		Self { size: None, focus_ring: true }
	}
}

impl SidebarMenu {
	pub fn new() -> Self {
		Self::default()
	}

	/// 固定尺寸档位。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// `false` 时键盘焦点只移动悬停底。
	pub fn focus_ring(mut self, ring: bool) -> Self {
		self.focus_ring = ring;
		self
	}

	/// 装到 `parent` 下,返回放菜单项的 `ul`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let parent = body_of(doc, parent);
		let menu = el(doc, parent, Tag::Div, "zx-sidebar-menu");
		if let Some(size) = self.size {
			theme::scope_size(doc, menu, Some(size));
		}
		// 装饰的插入顺序决定层叠:高亮画在选中底之上。
		let highlight = Highlight::attach(doc, menu).include_selected();
		let indicator = Indicator::attach(doc, menu);
		let ring = el(doc, menu, Tag::Div, "zx-sidebar-focus-ring");
		doc.set_attr(ring, "aria-hidden", "true");
		let ul = el(doc, menu, Tag::Ul, "zx-sidebar-menu-list");
		highlight.frozen_when(move |doc| popup_open(doc, menu));
		doc.set_state(menu, Menu {
			highlight,
			ring,
			focus_ring: self.focus_ring,
			ringed: None,
			levels: vec![(ul, indicator)],
			scheduled: false,
		});
		doc.on_capture(menu, EventKind::PointerDown, move |doc, _| set_ring(doc, menu, None));
		doc.on(menu, EventKind::FocusOut, move |doc, _| {
			if !doc.focused().is_some_and(|f| within(doc, f, menu)) {
				set_ring(doc, menu, None);
			}
		});
		resize::watch(doc, menu, move |doc| {
			let ringed = doc.state::<Menu>(menu).and_then(|m| m.ringed);
			place_ring(doc, menu, ringed, false);
			schedule_rows(doc, menu);
		});
		ul
	}
}

/// 侧栏里有弹出菜单开着(折叠行的 `aria-expanded` 不算)。
fn popup_open(doc: &Document, menu: NodeId) -> bool {
	let scope = doc
		.inclusive_ancestors(menu)
		.find(|&n| doc.has_class(n, "zx-sidebar-card"))
		.unwrap_or(menu);
	walk(doc, scope).any(|n| {
		attr_is(doc, n, "aria-expanded", "true")
			&& doc.attr(n, "aria-haspopup").and_then(|v| v.text()).is_some_and(|v| v != "false")
	})
}

fn menu_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.state::<Menu>(n).is_some())
}

fn set_ring(doc: &mut Document, menu: NodeId, row: Option<NodeId>) {
	let Some(state) = doc.state_mut::<Menu>(menu) else { return };
	if state.ringed == row {
		return;
	}
	let moving = state.ringed.is_some();
	state.ringed = row;
	let ring = state.ring;
	if row.is_none() {
		doc.set_attr(ring, "data-state", "off");
		return;
	}
	place_ring(doc, menu, row, moving);
	doc.set_attr(ring, "data-state", "on");
}

fn place_ring(doc: &mut Document, menu: NodeId, row: Option<NodeId>, moving: bool) {
	let Some(ring) = doc.state::<Menu>(menu).map(|m| m.ring) else { return };
	let Some(row) = row else { return };
	if let Some(area) = place::measure(doc, ring, row, menu) {
		place::put(doc, ring, area, !moving);
	}
}

/// 菜单里按文档顺序可到达的行:跳过禁用、收起的子菜单与分组里的。
fn reachable(doc: &Document, menu: NodeId) -> Vec<NodeId> {
	if doc
		.inclusive_ancestors(menu)
		.any(|n| doc.has_class(n, "zx-collapse") && attr_is(doc, n, "data-state", "closed"))
	{
		return Vec::new();
	}
	walk(doc, menu)
		.filter(|&n| doc.state::<Row>(n).is_some_and(|r| !r.disabled))
		.filter(|&n| {
			!doc
				.inclusive_ancestors(n)
				.take_while(|&a| a != menu)
				.any(|a| doc.has_class(a, "zx-collapse") && attr_is(doc, a, "data-state", "closed"))
		})
		.collect()
}

/// 布局之后刷新选中底与 Tab 停靠点。
fn schedule_rows(doc: &mut Document, menu: NodeId) {
	let Some(state) = doc.state_mut::<Menu>(menu) else { return };
	if state.scheduled {
		return;
	}
	state.scheduled = true;
	doc.after_layout(menu, move |doc| update_rows(doc, menu));
}

fn update_rows(doc: &mut Document, menu: NodeId) {
	let Some(state) = doc.state_mut::<Menu>(menu) else { return };
	state.scheduled = false;
	let levels = state.levels.clone();
	let rows: Vec<NodeId> = walk(doc, menu).filter(|&n| doc.state::<Row>(n).is_some()).collect();
	let visible = reachable(doc, menu);
	let active: Vec<NodeId> = visible
		.iter()
		.copied()
		.filter(|&n| doc.state::<Row>(n).is_some_and(|r| r.active))
		.collect();
	for (ul, indicator) in levels {
		if !doc.contains(ul) {
			continue;
		}
		let selected = rows.iter().copied().find(|&row| {
			doc.state::<Row>(row).is_some_and(|r| r.active) && level_of(doc, row) == Some(ul)
		});
		if indicator.selected() != selected {
			indicator.select(doc, selected);
		}
	}
	// 当前行都是停靠点,没有当前行时首行。
	let stops: &[NodeId] = if active.is_empty() {
		visible.get(..1).unwrap_or_default()
	} else {
		&active
	};
	for row in rows {
		let index = if stops.contains(&row) { "0" } else { "-1" };
		if !attr_is(doc, row, "tabindex", index) {
			doc.set_attr(row, "tabindex", index);
		}
	}
}

fn level_of(doc: &Document, row: NodeId) -> Option<NodeId> {
	doc.ancestors(row).find(|&n| doc.node(n).tag() == Some(Tag::Ul))
}

/// 菜单项。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct SidebarMenuItem;

/// 子菜单项。
pub type SidebarMenuSubItem = SidebarMenuItem;

impl SidebarMenuItem {
	pub fn new() -> Self {
		Self
	}

	/// 装到菜单下,返回 `li`。
	pub fn mount(self, doc: &mut Document, menu: NodeId) -> NodeId {
		el(doc, menu, Tag::Li, "zx-sidebar-item")
	}
}

#[derive(Clone, Default)]
struct RowSpec {
	text:     String,
	icon:     Option<AnyIcon>,
	avatar:   Option<String>,
	status:   Option<SidebarStatus>,
	dot:      Option<SidebarDot>,
	active:   bool,
	disabled: bool,
	on_click: Option<Click>,
}

impl RowSpec {
	/// 给 `row` 装上图标、文字与菜单行为。
	fn apply(self, doc: &mut Document, row: NodeId) {
		doc.add_class(row, "zx-sidebar-row");
		let dot = self.dot.or(self.status.map(dot_of));
		let mut dot_node = None;
		if self.icon.is_some() || self.avatar.is_some() || dot.is_some() {
			let slot = el(doc, row, Tag::Span, "zx-sidebar-icon");
			doc.set_attr(slot, "aria-hidden", "true");
			if let Some(icon) = self.icon {
				IconHandle::mount(icon, doc, slot);
			} else if let Some(initials) = &self.avatar {
				text_el(doc, slot, Tag::Span, "zx-sidebar-avatar", initials);
			} else if let Some(dot) = dot {
				let node = el(doc, slot, Tag::Span, "zx-sidebar-dot");
				doc.set_attr(node, "data-dot", dot.as_str());
				dot_node = Some((node, self.dot));
			}
		}
		let labels = (!self.text.is_empty()).then(|| {
			let label = el(doc, row, Tag::Span, "zx-sidebar-label");
			// 不可见的 semibold 副本预留宽度。
			let ghost = text_el(doc, label, Tag::Span, "zx-sidebar-label-ghost", &self.text);
			doc.set_attr(ghost, "aria-hidden", "true");
			let text = text_el(doc, label, Tag::Span, "zx-sidebar-label-text", &self.text);
			[ghost, text]
		});
		let unread = (self.status == Some(SidebarStatus::Unread)).then(|| unread_note(doc, row));
		let menu = menu_of(doc, row);
		if let Some(menu) = menu {
			doc.set_state(row, Row {
				menu,
				labels,
				dot: dot_node,
				unread,
				active: false,
				disabled: self.disabled,
			});
		}
		set_active(doc, row, self.active || self.status == Some(SidebarStatus::Active));
		if self.disabled {
			doc.set_attr(row, "aria-disabled", "true");
			doc.set_attr(row, "data-disabled", "");
		}
		let on_click = self.on_click;
		doc.on(row, EventKind::Click, move |doc, ev| {
			if doc.state::<Row>(row).is_some_and(|r| r.disabled) {
				ev.prevent();
			} else if let Some(f) = &on_click {
				f(doc);
			}
		});
		let Some(menu) = menu else { return };
		let Some(highlight) = doc.state::<Menu>(menu).map(|m| m.highlight.clone()) else { return };
		highlight.add(doc, row);
		doc.on(row, EventKind::Focus, move |doc, _| {
			let visible = doc.node(row).element_state.contains(ElementState::FOCUS_VISIBLE);
			let ring = doc.state::<Menu>(menu).is_some_and(|m| m.focus_ring);
			set_ring(doc, menu, (visible && ring).then_some(row));
		});
		doc.on(row, EventKind::KeyDown, move |doc, ev| {
			if ev.is_prevented()
				|| ev.mods.primary
				|| ev.mods.secondary
				|| ev.mods.alt
				|| ev.mods.shift
			{
				return;
			}
			let list = reachable(doc, menu);
			let Some(at) = list.iter().position(|&n| n == row) else { return };
			let next = match ev.key {
				Some(Key::Down | Key::Right) => list[(at + 1) % list.len()],
				Some(Key::Up | Key::Left) => list[(at + list.len() - 1) % list.len()],
				Some(Key::Home) => list[0],
				Some(Key::End) => list[list.len() - 1],
				_ => return,
			};
			ev.prevent();
			ev.stop();
			doc.focus(next);
		});
		schedule_rows(doc, menu);
	}
}

/// 切换当前行。
pub fn set_active(doc: &mut Document, row: NodeId, active: bool) {
	if active {
		doc.set_attr(row, "aria-current", "page");
	} else {
		doc.remove_attr(row, "aria-current");
	}
	let Some(state) = doc.state_mut::<Row>(row) else { return };
	state.active = active;
	let menu = state.menu;
	schedule_rows(doc, menu);
}

const fn dot_of(status: SidebarStatus) -> SidebarDot {
	match status {
		SidebarStatus::Idle => SidebarDot::Ring,
		_ => SidebarDot::Filled,
	}
}

fn unread_note(doc: &mut Document, row: NodeId) -> NodeId {
	text_el(doc, row, Tag::Span, "zx-sidebar-sr", ", unread")
}

/// 换行的状态;`Active` 等同当前行。
pub fn set_status(doc: &mut Document, row: NodeId, status: SidebarStatus) {
	doc.set_attr(row, "data-status", status.as_str());
	let Some((dot, unread)) = doc.state::<Row>(row).map(|r| (r.dot, r.unread)) else { return };
	if let Some((node, explicit)) = dot {
		doc.set_attr(node, "data-dot", explicit.unwrap_or_else(|| dot_of(status)).as_str());
	}
	let unread = match (unread, status == SidebarStatus::Unread) {
		(None, true) => Some(unread_note(doc, row)),
		(Some(node), false) => {
			doc.remove(node);
			None
		},
		(node, _) => node,
	};
	if let Some(state) = doc.state_mut::<Row>(row) {
		state.unread = unread;
	}
	set_active(doc, row, status == SidebarStatus::Active);
}

/// 换行上的文字。
pub fn set_label(doc: &mut Document, row: NodeId, text: &str) {
	if let Some(labels) = doc.state::<Row>(row).and_then(|r| r.labels) {
		for node in labels {
			doc.set_text(node, text);
		}
	}
}

/// 菜单行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarMenuButton {
	spec:    RowSpec,
	size:    SidebarMenuSize,
	variant: SidebarButtonVariant,
}

impl SidebarMenuButton {
	pub fn new(text: impl Into<String>) -> Self {
		Self { spec: RowSpec { text: text.into(), ..RowSpec::default() }, ..Self::default() }
	}

	pub fn is_active(mut self, active: bool) -> Self {
		self.spec.active = active;
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.spec.icon = Some(icon.any());
		self
	}

	/// 图标位放 20px 的字母头像。
	pub fn avatar(mut self, initials: impl Into<String>) -> Self {
		self.spec.avatar = Some(initials.into());
		self
	}

	/// 图标位画状态点;`active` 等同 `is_active`。
	pub fn status(mut self, status: SidebarStatus) -> Self {
		self.spec.status = Some(status);
		self
	}

	/// 只改状态点外观;有图标时忽略。
	pub fn dot(mut self, dot: SidebarDot) -> Self {
		self.spec.dot = Some(dot);
		self
	}

	pub fn size(mut self, size: SidebarMenuSize) -> Self {
		self.size = size;
		self
	}

	pub fn variant(mut self, variant: SidebarButtonVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.spec.disabled = disabled;
		self
	}

	pub fn on_click(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.spec.on_click = Some(Rc::new(f));
		self
	}

	/// 装到菜单项下,返回按钮。其后装进按钮的元素排在文字之后。
	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let button = el(doc, item, Tag::Button, "zx-sidebar-menu-button");
		doc.set_attr(button, "type", "button");
		self.apply(doc, button);
		button
	}

	/// 把已有元素(比如链接)当菜单行(`asChild`)。
	pub fn attach(self, doc: &mut Document, node: NodeId) {
		doc.add_class(node, "zx-sidebar-menu-button");
		self.apply(doc, node);
	}

	fn apply(self, doc: &mut Document, button: NodeId) {
		doc.set_attr(button, "data-size", self.size.as_str());
		doc.set_attr(button, "data-variant", self.variant.as_str());
		if let Some(status) = self.spec.status {
			doc.set_attr(button, "data-status", status.as_str());
		}
		if let Some(item) = item_of(doc, button)
			&& self.size != SidebarMenuSize::Default
		{
			doc.set_attr(item, "data-row", self.size.as_str());
		}
		// 装在下拉菜单根里时记下触发行宽度,菜单比它宽 10px。
		if let Some(root) = doc.parent(button).filter(|&p| doc.has_class(p, "zx-menu-root")) {
			resize::watch(doc, button, move |doc| {
				let width = format!("{}px", doc.box_size(button).w);
				doc.style(root).var("--zx-sidebar-anchor", &width);
			});
		}
		self.spec.apply(doc, button);
	}
}

fn item_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.has_class(n, "zx-sidebar-item"))
}

/// 把下拉面板装到 `root` 下并对齐侧栏行:比触发行宽 10px、左移 4px,至少 240px。返回面板。
pub fn popup(doc: &mut Document, root: NodeId, content: DropdownContent) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	// 弹层按坐标摆放,CSS 外边距推不动它,偏移交给摆放参数。
	let panel = content.align_offset(-4.0).mount(doc, root);
	doc.add_class(panel, SIDEBAR_POPUP);
	doc.set_attr(panel, "data-sidebar-anchored", "");
	panel
}

/// 子菜单里的行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarMenuSubButton {
	spec: RowSpec,
	href: Option<String>,
	size: SidebarSubSize,
}

impl SidebarMenuSubButton {
	pub fn new(text: impl Into<String>) -> Self {
		Self { spec: RowSpec { text: text.into(), ..RowSpec::default() }, ..Self::default() }
	}

	/// 有地址时是链接。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	pub fn size(mut self, size: SidebarSubSize) -> Self {
		self.size = size;
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.spec.icon = Some(icon.any());
		self
	}

	pub fn is_active(mut self, active: bool) -> Self {
		self.spec.active = active;
		self
	}

	pub fn on_click(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.spec.on_click = Some(Rc::new(f));
		self
	}

	pub fn mount(mut self, doc: &mut Document, item: NodeId) -> NodeId {
		let button = if let Some(href) = self.href.take() {
			let link = doc.mount_component::<Link>(item, Link::default().href(href));
			// 链接的激活是 `LinkOpen`;地址仍由应用处理。
			if let Some(f) = self.spec.on_click.take() {
				doc.on_action::<LinkOpen>(link, move |doc, _| {
					f(doc);
					false
				});
			}
			link
		} else {
			let button = el(doc, item, Tag::Button, "zx-sidebar-sub-button");
			doc.set_attr(button, "type", "button");
			button
		};
		doc.add_class(button, "zx-sidebar-sub-button");
		doc.set_attr(button, "data-size", self.size.as_str());
		let row = if self.size == SidebarSubSize::Sm { "sub-sm" } else { "sub" };
		doc.set_attr(item, "data-row", row);
		self.spec.apply(doc, button);
		button
	}
}

/// 行尾的数字徽标。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarMenuBadge {
	text: String,
}

impl SidebarMenuBadge {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let badge = text_el(doc, item, Tag::Span, "zx-sidebar-badge", &self.text);
		doc.set_attr(item, "data-badge", "");
		alias(doc, item, badge);
		badge
	}
}

/// 加载中的占位行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct SidebarMenuSkeleton {
	show_icon: bool,
}

impl SidebarMenuSkeleton {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn show_icon(mut self, show: bool) -> Self {
		self.show_icon = show;
		self
	}

	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let node = el(doc, item, Tag::Div, "zx-sidebar-skeleton");
		doc.set_attr(node, "aria-hidden", "true");
		if self.show_icon {
			el(doc, node, Tag::Span, "zx-sidebar-skeleton-icon");
		}
		el(doc, node, Tag::Span, "zx-sidebar-skeleton-text");
		node
	}
}

/// 子菜单。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug)]
pub struct SidebarMenuSub {
	open: bool,
}

impl Default for SidebarMenuSub {
	fn default() -> Self {
		Self { open: true }
	}
}

impl SidebarMenuSub {
	pub fn new() -> Self {
		Self::default()
	}

	/// 默认展开。
	pub fn open(mut self, open: bool) -> Self {
		self.open = open;
		self
	}

	/// 装到菜单项下,返回放子菜单项的 `ul`。
	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let sub = el(doc, item, Tag::Div, "zx-sidebar-sub");
		let content = el(doc, sub, Tag::Div, "zx-sidebar-collapse-content");
		let list = el(doc, content, Tag::Div, "zx-sidebar-sub-list");
		let ul = el(doc, list, Tag::Ul, "zx-sidebar-sub-menu");
		collapse::attach(doc, sub, Tier::Moderate, self.open);
		if let Some(menu) = menu_of(doc, sub) {
			let indicator = Indicator::attach(doc, list);
			if let Some(state) = doc.state_mut::<Menu>(menu) {
				state.levels.push((ul, indicator));
			}
		}
		ul
	}
}

/// 开合 `list` 所在的子菜单。
pub fn set_sub_open(doc: &mut Document, list: NodeId, open: bool) {
	let Some(sub) =
		doc.inclusive_ancestors(list).find(|&n| doc.has_class(n, "zx-sidebar-sub"))
	else {
		return;
	};
	if collapse::is_open(doc, sub) == open {
		return;
	}
	collapse::set_open(doc, sub, open);
	if let Some(menu) = menu_of(doc, sub) {
		schedule_rows(doc, menu);
	}
}

/* ── 页脚提示卡堆叠 ───────────────────────────────────────── */

struct Callouts {
	expandable: bool,
	hovered:    bool,
	on_dismiss: Option<Rc<dyn Fn(&mut Document, &str)>>,
	/// 首次摆放之后新加的卡片播进场。
	mounted:    bool,
	scheduled:  bool,
}

struct Callout {
	value:   String,
	body:    NodeId,
	leaving: bool,
}

/// 页脚的提示卡堆叠:最前一张完整露出,身后最多露两张;点 `.zx-sidebar-callout-close` 关掉最前一张。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SidebarCallouts {
	expandable: bool,
	on_dismiss: Option<Rc<dyn Fn(&mut Document, &str)>>,
}

impl SidebarCallouts {
	pub fn new() -> Self {
		Self::default()
	}

	/// 行式卡片悬停时展开为竖列。
	pub fn expandable(mut self, expandable: bool) -> Self {
		self.expandable = expandable;
		self
	}

	/// 卡片退场并移除后回调它的值。
	pub fn on_dismiss(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_dismiss = Some(Rc::new(f));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = el(doc, parent, Tag::Div, "zx-sidebar-callouts");
		doc.set_state(root, Callouts {
			expandable: self.expandable,
			hovered:    false,
			on_dismiss: self.on_dismiss,
			mounted:    false,
			scheduled:  false,
		});
		for (kind, hovered) in [(EventKind::PointerEnter, true), (EventKind::PointerLeave, false)] {
			doc.on(root, kind, move |doc, ev| {
				if ev.pointer.kind == PointerType::Touch {
					return;
				}
				if let Some(state) = doc.state_mut::<Callouts>(root)
					&& state.expandable
				{
					state.hovered = hovered;
					schedule_callouts(doc, root);
				}
			});
		}
		// 捕获阶段:关闭按钮是动作按钮,它会阻止冒泡。
		doc.on_capture(root, EventKind::Click, move |doc, ev| {
			let close = doc
				.inclusive_ancestors(ev.target)
				.take_while(|&n| n != root)
				.any(|n| doc.has_class(n, "zx-sidebar-callout-close"));
			if close {
				dismiss_callout(doc, root, ev.target);
			}
		});
		root
	}
}

/// 在堆叠末尾(最后面)加一张卡片,返回放内容的元素。
pub fn callout(doc: &mut Document, callouts: NodeId, value: impl Into<String>) -> NodeId {
	let card = el(doc, callouts, Tag::Div, "zx-sidebar-callout");
	let body = el(doc, card, Tag::Div, "zx-sidebar-callout-body");
	let level = theme::surface_of(doc, callouts).saturating_add(1);
	theme::set_surface(doc, card, level);
	if doc.state::<Callouts>(callouts).is_some_and(|c| c.mounted) {
		doc.set_attr(card, "data-entering", "");
	}
	doc.set_state(card, Callout { value: value.into(), body, leaving: false });
	resize::watch(doc, body, move |doc| schedule_callouts(doc, callouts));
	schedule_callouts(doc, callouts);
	body
}

fn dismiss_callout(doc: &mut Document, root: NodeId, target: NodeId) {
	let Some(card) = doc.inclusive_ancestors(target).find(|&n| doc.state::<Callout>(n).is_some())
	else {
		return;
	};
	let Some(state) = doc.state_mut::<Callout>(card) else { return };
	if state.leaving {
		return;
	}
	state.leaving = true;
	let value = state.value.clone();
	doc.set_attr(card, "data-zx-tier", Tier::Moderate.as_str());
	presence::exit(doc, card, move |doc| {
		doc.remove(card);
		schedule_callouts(doc, root);
		let report = doc.state::<Callouts>(root).and_then(|c| c.on_dismiss.clone());
		if let Some(report) = report {
			report(doc, &value);
		}
	});
	schedule_callouts(doc, root);
}

fn schedule_callouts(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<Callouts>(root) else { return };
	if state.scheduled {
		return;
	}
	state.scheduled = true;
	doc.after_layout(root, move |doc| layout_callouts(doc, root));
}

fn layout_callouts(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<Callouts>(root) else { return };
	state.scheduled = false;
	state.mounted = true;
	let expanded = state.expandable && state.hovered;
	let cards: Vec<(NodeId, NodeId)> = doc
		.children(root)
		.iter()
		.filter_map(|&n| doc.state::<Callout>(n).filter(|c| !c.leaving).map(|c| (n, c.body)))
		.collect();
	let heights: Vec<f32> = cards.iter().map(|&(_, body)| doc.box_size(body).h).collect();
	let front = heights.first().copied().unwrap_or(0.0);
	let mut offset = 0.0;
	for (index, &(card, _)) in cards.iter().enumerate() {
		let behind = !expanded && index > 0;
		let height = if behind { format!("{front}px") } else { "auto".to_owned() };
		let (y, scale, opacity) = if expanded {
			(-offset, 1.0, 1.0)
		} else if index <= 2 {
			let step = index as f32;
			(-CALLOUT_LIFT * step, 1.0 - CALLOUT_SHRINK * step, 1.0)
		} else {
			(-2.0 * CALLOUT_LIFT, 0.9, 0.0)
		};
		offset += heights[index] + CALLOUT_GAP;
		let z = (cards.len() - index).to_string();
		set_flag(doc, card, "inert", behind);
		doc
			.style(card)
			.text(Property::Height, &height)
			.text(Property::ZIndex, &z)
			.text(Property::Translate, &format!("0 {y}px"))
			.text(Property::Scale, &scale.to_string())
			.text(Property::Opacity, &opacity.to_string());
	}
	let height = if cards.is_empty() {
		0.0
	} else if expanded {
		(offset - CALLOUT_GAP).max(0.0)
	} else {
		front + CALLOUT_LIFT * (cards.len() - 1).min(2) as f32
	};
	doc.style(root).text(Property::Height, &format!("{height}px"));
}
