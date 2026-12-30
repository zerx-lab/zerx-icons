use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size as IconSize},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonSize, ButtonVariant, DIALOG_SETTINGS, DIALOG_SR_ONLY, Dialog, DialogContent,
	DialogDescription, DialogSize, DialogTitle, DialogTrigger, DropdownContent, DropdownMenu,
	DropdownSeparator, DropdownSide, DropdownTrigger, Glyph, KbdGroup, MenuItem, Select,
	SelectContent, SelectItem, SelectTrigger, Sidebar, SidebarButtonVariant, SidebarCallouts,
	SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupAction,
	SidebarGroupActions, SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu,
	SidebarMenuAction, SidebarMenuActions, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem,
	SidebarMenuSkeleton, SidebarMenuSub, SidebarMenuSubButton, SidebarPeek, SidebarProvider,
	SidebarSeparator, SidebarSide, SidebarStatus, SidebarTrigger, SidebarVariant, button, dialog,
	select, sidebar, theme, tooltip,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "sidebar",
	demos: &[
		("layout-sidebar", layout_sidebar),
		("layout-floating", layout_floating),
		("layout-inset", layout_inset),
		("nesting", nesting),
		("actions-and-badges", actions_and_badges),
		("header-footer-vertical", header_footer_vertical),
		("header-footer-horizontal", header_footer_horizontal),
		("callout-inlines", callout_inlines),
		("callout-banners", callout_banners),
		("peek-hover", peek_hover),
		("peek-click", peek_click),
		("in-dialog", in_dialog),
		("no-icon-rail", no_icon_rail),
		("alignment", alignment),
		("playground", playground),
	],
};

// 名字要和组件自带的 `sidebar.css` 区分开:`use_sheet` 按名字去重。
const SHEET: Sheet = sheet!("sidebar-demo.css", "sidebar.css");

/* ── 图标 ─────────────────────────────────────────────────── */

/// 路径是 React 示例的 24 网格换算到 16 网格。
#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

macro_rules! icon {
	($name:literal, $($path:literal),+) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round">"#,
				$(r#"<path d=""#, $path, r#""/>"#,)+
				"</svg>"
			),
			size:   IconSize::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const HOME: Icon = icon!(
	"home",
	"M2.6667 7.3333l5.3333 -4.6667l5.3333 4.6667",
	"M4 6.6667v6.6667h8V6.6667"
);
const INBOX: Icon = icon!(
	"inbox",
	"M2.6667 8.6667l2 -5.3333h6.6667l2 5.3333v4H2.6667z",
	"M2.6667 8.6667h3.3333l1 1.6667h2L10 8.6667h3.3333"
);
const CALENDAR: Icon = icon!(
	"calendar",
	"M3.3333 4h9.3333v9.3333H3.3333z",
	"M3.3333 6.6667h9.3333",
	"M6 2.6667v2.6667",
	"M10 2.6667v2.6667"
);
const CHART: Icon = icon!("chart", "M4 13.3333V8", "M8 13.3333V3.3333", "M12 13.3333v-4");
const FOLDER: Icon =
	icon!("folder", "M2.6667 4h3.3333l1.3333 1.3333h6v7.3333H2.6667z");
const BOOK: Icon = icon!(
	"book",
	"M3.3333 3.3333h3.3333a1.3333 1.3333 0 0 1 1.3333 1.3333v8a1.3333 1.3333 0 0 0 -1.3333 \
	 -1.3333H3.3333z",
	"M12.6667 3.3333H9.3333a1.3333 1.3333 0 0 0 -1.3333 1.3333v8a1.3333 1.3333 0 0 1 1.3333 \
	 -1.3333h3.3333z"
);
const USERS: Icon = icon!(
	"users",
	"M6 7.3333a2.3333 2.3333 0 1 0 0 -4.6667a2.3333 2.3333 0 0 0 0 4.6667z",
	"M2 13.3333c0 -2.3333 1.6667 -3.6667 4 -3.6667s4 1.3333 4 3.6667",
	"M10.6667 3.3333a2 2 0 0 1 0 4",
	"M12 10c1.3333 0.5333 2 1.6667 2 3.3333"
);
const CARD: Icon = icon!("card", "M2.6667 4h10.6667v8H2.6667z", "M2.6667 6.6667h10.6667");
const STAR: Icon = icon!(
	"star",
	"M8 2.6667l1.6 3.3333l3.7333 0.5333l-2.6667 2.6l0.6667 3.6667L8 11l-3.3333 1.8l0.6667 \
	 -3.6667l-2.6667 -2.6l3.7333 -0.5333z"
);

/* ── 预览框与小工具 ───────────────────────────────────────── */

fn el(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	if !class.is_empty() {
		doc.add_class(node, class);
	}
	doc.append(parent, node);
	node
}

fn text(doc: &mut Document, parent: NodeId, tag: Tag, class: &str, value: &str) -> NodeId {
	let node = el(doc, parent, tag, class);
	doc.set_text(node, value);
	node
}

fn hidden_el(doc: &mut Document, parent: NodeId, class: &str) -> NodeId {
	let node = el(doc, parent, Tag::Span, class);
	doc.set_attr(node, "aria-hidden", "true");
	node
}

/// 预览框:高度固定,永远按桌面布局。
fn frame(doc: &mut Document, parent: NodeId, provider: SidebarProvider) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	doc.set_style(parent, "width: 100%");
	let root = provider.mobile_breakpoint(0.0).mount(doc, parent);
	doc.add_class(root, "demo-sidebar");
	root
}

/// 主区:顶栏里的开关按钮加几块占位内容。返回顶栏标题。
fn page(doc: &mut Document, provider: NodeId, title: &str, note: Option<&str>) -> NodeId {
	let inset = SidebarInset::new().mount(doc, provider);
	let bar = el(doc, inset, Tag::Div, "zx-sidebar-topbar");
	SidebarTrigger::new().mount(doc, bar);
	let title = text(doc, bar, Tag::Span, "", title);
	let blocks = el(doc, inset, Tag::Div, "demo-sidebar-blocks");
	if let Some(note) = note {
		text(doc, blocks, Tag::P, "demo-sidebar-note", note);
	}
	for height in ["height: 88px", "height: 160px", "height: 120px"] {
		let block = el(doc, blocks, Tag::Div, "");
		doc.set_style(block, height);
	}
	title
}

/// 当前页:行的选中态与顶栏标题跟着它走。
#[derive(Clone, Default)]
struct Pick {
	current: Rc<RefCell<String>>,
	/// (行, 名字, 没选中时的状态点)。
	rows:    Rc<RefCell<Vec<(NodeId, String, Option<SidebarStatus>)>>>,
	title:   Rc<Cell<Option<NodeId>>>,
}

impl Pick {
	fn new(current: &str) -> Self {
		let pick = Self::default();
		current.clone_into(&mut pick.current.borrow_mut());
		pick
	}

	fn is(&self, name: &str) -> bool {
		*self.current.borrow() == name
	}

	fn click(&self, name: &str) -> impl Fn(&mut Document) + 'static {
		let (pick, name) = (self.clone(), name.to_owned());
		move |doc: &mut Document| pick.choose(doc, &name)
	}

	fn row(
		&self,
		doc: &mut Document,
		item: NodeId,
		button: SidebarMenuButton,
		name: &str,
	) -> NodeId {
		let node =
			button.is_active(self.is(name)).on_click(self.click(name)).mount(doc, item);
		self.rows.borrow_mut().push((node, name.to_owned(), None));
		node
	}

	fn choose(&self, doc: &mut Document, name: &str) {
		name.clone_into(&mut self.current.borrow_mut());
		for (row, key, status) in self.rows.borrow().iter() {
			let active = key == name;
			match status {
				Some(status) => {
					let status = if active { SidebarStatus::Active } else { *status };
					sidebar::set_status(doc, *row, status);
				},
				None => sidebar::set_active(doc, *row, active),
			}
		}
		if let Some(title) = self.title.get() {
			doc.set_text(title, name);
		}
	}

	fn page(&self, doc: &mut Document, provider: NodeId, note: Option<&str>) {
		let title = page(doc, provider, &self.current.borrow(), note);
		self.title.set(Some(title));
	}
}

fn item(doc: &mut Document, menu: NodeId) -> NodeId {
	SidebarMenuItem::new().mount(doc, menu)
}

/// 只有一行的菜单:返回菜单项。
fn single(doc: &mut Document, parent: NodeId) -> NodeId {
	let menu = SidebarMenu::new().mount(doc, parent);
	item(doc, menu)
}

fn group(doc: &mut Document, content: NodeId, label: &str, collapsible: bool) -> NodeId {
	let group = SidebarGroup::new().collapsible(collapsible).mount(doc, content);
	SidebarGroupLabel::new(label).mount(doc, group);
	group
}

/// 行尾的 24px 图标按钮。
fn icon_action(doc: &mut Document, parent: NodeId, label: &str, icon: impl IconSet) {
	SidebarGroupAction::new(icon).label(label).mount(doc, parent);
}

fn chevron(doc: &mut Document, row: NodeId, glyph: Glyph, open: Option<bool>) -> NodeId {
	let node = hidden_el(doc, row, "zx-sidebar-row-chevron");
	if open == Some(true) {
		doc.set_attr(node, "data-open", "");
	}
	glyph.mount(doc, node);
	node
}

/// 行动作的下拉菜单:返回放触发按钮的根。
fn action_menu(
	doc: &mut Document,
	parent: NodeId,
	icon: Glyph,
	label: String,
	entries: [(&'static str, &'static str); 3],
	show_on_hover: bool,
) {
	let root = DropdownMenu::new().mount(doc, parent);
	let action = SidebarMenuAction::new(icon)
		.aria_label(label)
		.show_on_hover(show_on_hover)
		.mount(doc, root);
	DropdownTrigger::new().attach(doc, action);
	let content = DropdownContent::new(move |rows| {
		for (value, label) in entries {
			rows.add(MenuItem::new(label).value(value).destructive(value == "delete"));
		}
	})
	.width(240.0)
	.side_offset(4.0);
	sidebar::popup(doc, root, content);
}

const WORKSPACES: [&str; 3] = ["Northwind", "Fabrikam", "Contoso"];

fn workspace(doc: &mut Document, parent: NodeId) {
	let wrap = el(doc, parent, Tag::Div, "zx-sidebar-workspace");
	let item = single(doc, wrap);
	let root = DropdownMenu::new().mount(doc, item);
	let name = Rc::new(Cell::new(WORKSPACES[0]));
	let button = SidebarMenuButton::new(name.get()).mount(doc, root);
	let chevron = hidden_el(doc, button, "zx-sidebar-workspace-chevron");
	Glyph::ChevronDown.mount(doc, chevron);
	DropdownTrigger::new().attach(doc, button);
	let mark = hidden_el(doc, wrap, "zx-sidebar-workspace-mark");
	doc.set_text(mark, &name.get()[..1]);
	let content = DropdownContent::new(move |rows| {
		for option in WORKSPACES {
			let name_cell = name.clone();
			rows.add(MenuItem::new(option).checked(name.get() == option).on_select(move |doc| {
				name_cell.set(option);
				sidebar::set_label(doc, button, option);
				doc.set_text(mark, &option[..1]);
			}));
		}
		rows.add(DropdownSeparator).add(MenuItem::new("New workspace").value("new"));
	});
	sidebar::popup(doc, root, content);
	let trigger = el(doc, wrap, Tag::Span, "zx-sidebar-workspace-trigger");
	SidebarTrigger::new().size(ButtonSize::IconCompact).mount(doc, trigger);
}

fn user_row(doc: &mut Document, parent: NodeId) {
	let item = single(doc, parent);
	let root = DropdownMenu::new().mount(doc, item);
	let button = SidebarMenuButton::new("Ada Lovelace").avatar("AL").mount(doc, root);
	chevron(doc, button, Glyph::ChevronsUpDown, None);
	DropdownTrigger::new().attach(doc, button);
	let content = DropdownContent::new(|rows| {
		rows.add(MenuItem::new("Account").value("account"))
			.add(MenuItem::new("Billing").value("billing"))
			.add(MenuItem::new("Notifications").value("notifications"))
			.add(DropdownSeparator)
			.add(MenuItem::new("Sign out").value("signout"));
	})
	.side(DropdownSide::Top)
	.side_offset(6.0);
	sidebar::popup(doc, root, content);
}

fn search(doc: &mut Document, parent: NodeId) {
	let wrap = el(doc, parent, Tag::Div, "zx-sidebar-search");
	Glyph::Search.mount(doc, wrap);
	SidebarInput::new().placeholder("Search").label("Search").mount(doc, wrap);
	KbdGroup::new("mod+k").mount(doc, wrap);
}

const CALLOUTS: [(&str, &str, &str); 3] = [
	("trial", "Trial ends Friday", "Add a card to keep your history."),
	("invite", "Invite your team", "Three seats are still free."),
	("update", "Version 4 is out", "Faster search and saved views."),
];

fn fill_callouts(doc: &mut Document, root: NodeId, banner: bool) {
	for (id, title, body) in CALLOUTS {
		let card = sidebar::callout(doc, root, id);
		if banner {
			let art = el(doc, card, Tag::Div, "demo-sidebar-banner");
			doc.set_attr(art, "aria-hidden", "true");
		}
		let copy = el(doc, card, Tag::Div, "demo-sidebar-callout");
		text(doc, copy, Tag::Div, "demo-sidebar-callout-title", title);
		text(doc, copy, Tag::Div, "demo-sidebar-callout-body", body);
		let close = el(doc, card, Tag::Span, "zx-sidebar-callout-close");
		icon_action(doc, close, &format!("Dismiss {title}"), Glyph::Close);
	}
}

/// 提示卡堆叠;全部关掉后过一会儿补回来。
fn callouts(doc: &mut Document, parent: NodeId, banner: bool) {
	let node: Rc<Cell<Option<NodeId>>> = Rc::default();
	let held = node.clone();
	let root = SidebarCallouts::new()
		.expandable(!banner)
		.on_dismiss(move |doc, _| {
			let Some(root) = held.get() else { return };
			if doc.children(root).is_empty() {
				doc.after_for(root, 1600.0, move |doc| fill_callouts(doc, root, banner));
			}
		})
		.mount(doc, parent);
	node.set(Some(root));
	fill_callouts(doc, root, banner);
}

/* ── 几个布局示例共用的应用侧栏 ──────────────────────────── */

const PAGES: [(&str, Icon, Option<&str>); 4] = [
	("Home", HOME, None),
	("Inbox", INBOX, Some("12")),
	("Calendar", CALENDAR, None),
	("Analytics", CHART, None),
];

const PROJECTS: [&str; 5] = [
	"Website redesign",
	"Mobile app",
	"Billing migration",
	"Customer research",
	"Quarterly planning",
];

fn app_sidebar(doc: &mut Document, provider: NodeId, variant: SidebarVariant, pick: &Pick) {
	let sidebar = Sidebar::new().variant(variant).mount(doc, provider);
	let header = SidebarHeader::new().mount(doc, sidebar);
	workspace(doc, header);
	search(doc, header);
	let content = SidebarContent::new().mount(doc, sidebar);
	let platform = group(doc, content, "Platform", false);
	let menu = SidebarMenu::new().mount(doc, platform);
	for (name, icon, badge) in PAGES {
		let item = item(doc, menu);
		pick.row(doc, item, SidebarMenuButton::new(name).icon(icon), name);
		if let Some(badge) = badge {
			SidebarMenuBadge::new(badge).mount(doc, item);
		}
	}
	let projects = group(doc, content, "Projects", true);
	SidebarGroupAction::new(Glyph::Plus).label("New project").mount(doc, projects);
	let menu = SidebarMenu::new().mount(doc, projects);
	for project in PROJECTS {
		let item = item(doc, menu);
		pick.row(doc, item, SidebarMenuButton::new(project).icon(FOLDER), project);
		action_menu(
			doc,
			item,
			Glyph::Dots,
			format!("Options for {project}"),
			[("rename", "Rename"), ("share", "Share"), ("delete", "Delete")],
			true,
		);
	}
	let footer = SidebarFooter::new().mount(doc, sidebar);
	user_row(doc, footer);
}

fn layout(
	doc: &mut Document,
	parent: NodeId,
	provider: SidebarProvider,
	variant: SidebarVariant,
	note: &str,
) {
	let root = frame(doc, parent, provider);
	let pick = Pick::new("Home");
	app_sidebar(doc, root, variant, &pick);
	// 这几个示例的标题固定是 Home。
	page(doc, root, "Home", Some(note));
}

fn layout_sidebar(doc: &mut Document, parent: NodeId, _props: &Value) {
	layout(
		doc,
		parent,
		SidebarProvider::new(),
		SidebarVariant::Sidebar,
		"The sidebar is a column with a border, and the page sits beside it.",
	);
}

fn layout_floating(doc: &mut Document, parent: NodeId, _props: &Value) {
	layout(
		doc,
		parent,
		SidebarProvider::new(),
		SidebarVariant::Floating,
		"The sidebar is a raised card floating over the page.",
	);
}

fn layout_inset(doc: &mut Document, parent: NodeId, _props: &Value) {
	layout(
		doc,
		parent,
		SidebarProvider::new(),
		SidebarVariant::Inset,
		"The content is the card; the sidebar sits directly on the page.",
	);
}

fn peek_hover(doc: &mut Document, parent: NodeId, _props: &Value) {
	layout(
		doc,
		parent,
		SidebarProvider::new().peek(SidebarPeek::Hover),
		SidebarVariant::Sidebar,
		"Drag the edge to resize. Click it or press [ to collapse, then hover the edge to float the \
		 sidebar.",
	);
}

fn peek_click(doc: &mut Document, parent: NodeId, _props: &Value) {
	layout(
		doc,
		parent,
		SidebarProvider::new().peek(SidebarPeek::Click).default_open(false),
		SidebarVariant::Sidebar,
		"Click the left edge to float the sidebar. Press Escape or click outside to put it away.",
	);
}

/* ── 子菜单 ───────────────────────────────────────────────── */

const SECTIONS: [(&str, Icon, &[&str]); 4] = [
	("Getting started", BOOK, &["Installation", "Project structure", "Deployment"]),
	("Components", FOLDER, &["Accordion", "Breadcrumb", "Sidebar", "Toolbar"]),
	("Team", USERS, &["Members", "Roles", "Audit log"]),
	("Billing", CARD, &["Plan", "Invoices", "Payment methods"]),
];

struct Nest {
	open:  &'static str,
	page:  &'static str,
	/// 每个分区的(行, chevron, 子菜单)。
	rows:  Vec<(NodeId, NodeId, NodeId)>,
	pages: Vec<(NodeId, &'static str)>,
	title: Option<NodeId>,
}

fn show_nest(doc: &mut Document, nest: &Nest) {
	for (&(name, _, pages), &(row, chevron, list)) in SECTIONS.iter().zip(&nest.rows) {
		let open = nest.open == name;
		doc.set_attr(row, "aria-expanded", if open { "true" } else { "false" });
		sidebar::set_active(doc, row, !open && pages.contains(&nest.page));
		if open {
			doc.set_attr(chevron, "data-open", "");
		} else {
			doc.remove_attr(chevron, "data-open");
		}
		sidebar::set_sub_open(doc, list, open);
	}
	for &(row, name) in &nest.pages {
		sidebar::set_active(doc, row, name == nest.page);
	}
	if let Some(title) = nest.title {
		doc.set_text(title, nest.page);
	}
}

fn nesting(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = frame(doc, parent, SidebarProvider::new());
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	workspace(doc, header);
	let content = SidebarContent::new().mount(doc, sidebar);
	let docs = group(doc, content, "Documentation", false);
	let menu = SidebarMenu::new().mount(doc, docs);
	let nest = Rc::new(RefCell::new(Nest {
		open:  SECTIONS[0].0,
		page:  SECTIONS[0].2[0],
		rows:  Vec::new(),
		pages: Vec::new(),
		title: None,
	}));
	for (name, icon, pages) in SECTIONS {
		let open = nest.borrow().open == name;
		let item = item(doc, menu);
		let state = nest.clone();
		let row = SidebarMenuButton::new(name)
			.icon(icon)
			.on_click(move |doc| {
				let mut nest = state.borrow_mut();
				nest.open = if nest.open == name { "" } else { name };
				show_nest(doc, &nest);
			})
			.mount(doc, item);
		doc.set_attr(row, "aria-expanded", if open { "true" } else { "false" });
		let mark = chevron(doc, row, Glyph::ChevronRight, Some(open));
		let list = SidebarMenuSub::new().open(open).mount(doc, item);
		nest.borrow_mut().rows.push((row, mark, list));
		for &page in pages {
			let sub = self::item(doc, list);
			let state = nest.clone();
			let row = SidebarMenuSubButton::new(page)
				.href(format!("#{}", page.to_lowercase().replace(' ', "-")))
				.is_active(nest.borrow().page == page)
				.on_click(move |doc| {
					let mut nest = state.borrow_mut();
					nest.page = page;
					show_nest(doc, &nest);
				})
				.mount(doc, sub);
			nest.borrow_mut().pages.push((row, page));
		}
	}
	let title = self::page(doc, root, SECTIONS[0].2[0], None);
	nest.borrow_mut().title = Some(title);
}

/* ── 动作与徽标 ───────────────────────────────────────────── */

const THREADS: [(&str, SidebarStatus); 4] = [
	("Release notes for 4.0", SidebarStatus::Unread),
	("Onboarding checklist", SidebarStatus::Idle),
	("Search latency regression", SidebarStatus::Unread),
	("Design review", SidebarStatus::Idle),
];

const QUEUES: [(&str, Icon, &str); 3] =
	[("Assigned to me", INBOX, "4"), ("Mentions", USERS, "18"), ("Starred", STAR, "2")];

fn actions_and_badges(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = frame(doc, parent, SidebarProvider::new());
	let pick = Pick::new("Release notes for 4.0");
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	workspace(doc, header);
	let content = SidebarContent::new().mount(doc, sidebar);
	let queues = group(doc, content, "Queues", false);
	SidebarGroupAction::new(Glyph::Search).label("Search queues").mount(doc, queues);
	let menu = SidebarMenu::new().mount(doc, queues);
	for (name, icon, count) in QUEUES {
		let item = item(doc, menu);
		pick.row(doc, item, SidebarMenuButton::new(name).icon(icon), name);
		SidebarMenuBadge::new(count).mount(doc, item);
	}
	let threads = group(doc, content, "Threads", true);
	let cluster = SidebarGroupActions::new().mount(doc, threads);
	icon_action(doc, cluster, "Filter threads", Glyph::Filter);
	icon_action(doc, cluster, "New thread", Glyph::Plus);
	let menu = SidebarMenu::new().mount(doc, threads);
	for (name, status) in THREADS {
		let item = item(doc, menu);
		let shown = if pick.is(name) { SidebarStatus::Active } else { status };
		let row = SidebarMenuButton::new(name)
			.status(shown)
			.on_click(pick.click(name))
			.mount(doc, item);
		pick.rows.borrow_mut().push((row, name.to_owned(), Some(status)));
		let cluster = SidebarMenuActions::new().show_on_hover(true).mount(doc, item);
		SidebarMenuAction::new(Glyph::Pin).label("Pin").mount(doc, cluster);
		SidebarMenuAction::new(Glyph::Check).label("Resolve").mount(doc, cluster);
		action_menu(
			doc,
			cluster,
			Glyph::Dots,
			format!("More for {name}"),
			[("rename", "Rename"), ("mute", "Mute thread"), ("delete", "Delete")],
			false,
		);
	}
	pick.page(doc, root, None);
}

/* ── 头尾与提示卡 ─────────────────────────────────────────── */

const DOCUMENTS: [&str; 4] =
	["Product brief", "Research notes", "Launch plan", "Meeting minutes"];

fn documents(doc: &mut Document, content: NodeId) {
	let group = group(doc, content, "Documents", false);
	let menu = SidebarMenu::new().mount(doc, group);
	for (index, name) in DOCUMENTS.into_iter().enumerate() {
		let item = item(doc, menu);
		SidebarMenuButton::new(name).icon(BOOK).is_active(index == 0).mount(doc, item);
	}
}

fn header_footer_vertical(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = frame(doc, parent, SidebarProvider::new());
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	workspace(doc, header);
	search(doc, header);
	let create = single(doc, header);
	SidebarMenuButton::new("New document")
		.variant(SidebarButtonVariant::Outline)
		.icon(Glyph::Plus)
		.mount(doc, create);
	let content = SidebarContent::new().mount(doc, sidebar);
	documents(doc, content);
	SidebarSeparator::new().mount(doc, sidebar);
	let footer = SidebarFooter::new().mount(doc, sidebar);
	let invite = single(doc, footer);
	SidebarMenuButton::new("Invite people").icon(USERS).mount(doc, invite);
	user_row(doc, footer);
	page(doc, root, "Product brief", None);
}

fn header_footer_horizontal(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = frame(doc, parent, SidebarProvider::new());
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	let bar = el(doc, header, Tag::Div, "zx-sidebar-bar");
	workspace(doc, bar);
	icon_action(doc, bar, "Search", Glyph::Search);
	icon_action(doc, bar, "New document", Glyph::Plus);
	let content = SidebarContent::new().mount(doc, sidebar);
	documents(doc, content);
	let footer = SidebarFooter::new().mount(doc, sidebar);
	callouts(doc, footer, false);
	let bar = el(doc, footer, Tag::Div, "zx-sidebar-bar");
	user_row(doc, bar);
	let cluster = SidebarGroupActions::new().mount(doc, bar);
	icon_action(doc, cluster, "Invite people", USERS);
	icon_action(doc, cluster, "Favorites", STAR);
	page(doc, root, "Product brief", None);
}

fn callout_demo(
	doc: &mut Document,
	parent: NodeId,
	second: (&str, Icon),
	banner: bool,
	note: &str,
) {
	let root = frame(doc, parent, SidebarProvider::new());
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	workspace(doc, header);
	let content = SidebarContent::new().mount(doc, sidebar);
	let platform = group(doc, content, "Platform", false);
	let menu = SidebarMenu::new().mount(doc, platform);
	let home = item(doc, menu);
	SidebarMenuButton::new("Home").icon(HOME).is_active(true).mount(doc, home);
	let other = item(doc, menu);
	SidebarMenuButton::new(second.0).icon(second.1).mount(doc, other);
	let footer = SidebarFooter::new().mount(doc, sidebar);
	callouts(doc, footer, banner);
	user_row(doc, footer);
	page(doc, root, "Home", Some(note));
}

fn callout_inlines(doc: &mut Document, parent: NodeId, _props: &Value) {
	callout_demo(
		doc,
		parent,
		("Analytics", CHART),
		false,
		"Hover the pile to fan it out. Dismiss a card and the next one moves up.",
	);
}

fn callout_banners(doc: &mut Document, parent: NodeId, _props: &Value) {
	callout_demo(
		doc,
		parent,
		("Calendar", CALENDAR),
		true,
		"Dismiss a banner to promote the one behind it.",
	);
}

/* ── 对话框里的分区导航 ───────────────────────────────────── */

struct Settings {
	name: &'static str,
	icon: Icon,
	rows: [(&'static str, &'static str); 2],
}

const SETTINGS: [Settings; 3] = [
	Settings {
		name: "Profile",
		icon: USERS,
		rows: [("Display name", "Ada Lovelace"), ("Email", "ada@northwind.dev")],
	},
	Settings {
		name: "Schedule",
		icon: CALENDAR,
		rows: [("Time zone", "Europe/London"), ("Week starts", "Monday")],
	},
	Settings {
		name: "Billing",
		icon: CARD,
		rows: [("Plan", "Team, 12 seats"), ("Next invoice", "1 February")],
	},
];

fn in_dialog(doc: &mut Document, parent: NodeId, _props: &Value) {
	theme::use_sheet(doc, &SHEET);
	let root = Dialog::new().mount(doc, parent);
	let trigger = Button::new("Open settings").variant(ButtonVariant::Secondary).mount(doc, root);
	DialogTrigger::attach(doc, trigger);
	let content =
		DialogContent::new().size(DialogSize::Xl).class(DIALOG_SETTINGS).mount(doc, root);

	let aside = el(doc, content, Tag::Div, "zx-dialog-settings-aside");
	let aside_header = el(doc, aside, Tag::Div, "zx-dialog-settings-aside-header");
	DialogTitle::new("Settings").mount(doc, aside_header);
	let description = DialogDescription::new("Account settings for this workspace.")
		.mount(doc, aside_header);
	doc.add_class(description, DIALOG_SR_ONLY);
	let provider = SidebarProvider::new()
		.shortcut(None)
		.mobile_breakpoint(0.0)
		.width("13rem")
		.mount(doc, aside);
	doc.add_class(provider, "demo-sidebar-settings");
	let sidebar = Sidebar::new()
		.collapsible(SidebarCollapsible::None)
		.bordered(false)
		.mount(doc, provider);
	let nav = SidebarContent::new().mount(doc, sidebar);
	let group = SidebarGroup::new().mount(doc, nav);
	let menu = SidebarMenu::new().mount(doc, group);

	let main = el(doc, content, Tag::Div, "zx-dialog-settings-main");
	let top = el(doc, main, Tag::Div, "zx-dialog-settings-header");
	let narrow = el(doc, top, Tag::Div, "zx-dialog-settings-narrow");
	text(doc, narrow, Tag::H2, "", "Settings");
	let picker = Select::new().default_value(SETTINGS[0].name).mount(doc, narrow);
	SelectTrigger::new().aria_label("Section").mount(doc, picker);
	SelectContent::new(|list| {
		for section in &SETTINGS {
			list.item(SelectItem::new(section.name, section.name));
		}
	})
	.mount(doc, picker);
	let heading = text(doc, top, Tag::H3, "zx-dialog-settings-heading", SETTINGS[0].name);
	let scroll = dialog::scroll_area(doc, main);

	let tabs: Vec<(NodeId, NodeId)> = SETTINGS
		.iter()
		.enumerate()
		.map(|(index, section)| {
			let item = item(doc, menu);
			let row = SidebarMenuButton::new(section.name)
				.icon(section.icon)
				.is_active(index == 0)
				.mount(doc, item);
			let rows = el(doc, scroll, Tag::Div, "");
			for (label, value) in section.rows {
				let line = el(doc, rows, Tag::Div, "zx-dialog-settings-row");
				let copy = el(doc, line, Tag::Div, "zx-dialog-settings-row-text");
				text(doc, copy, Tag::Div, "", label);
				text(doc, copy, Tag::Div, "zx-dialog-settings-description", value);
				Button::new("Change").variant(ButtonVariant::Secondary).mount(doc, line);
			}
			(row, rows)
		})
		.collect();
	let tabs = Rc::new(tabs);
	let show: Rc<dyn Fn(&mut Document, usize)> = Rc::new({
		let tabs = tabs.clone();
		move |doc: &mut Document, current: usize| {
			for (index, &(row, rows)) in tabs.iter().enumerate() {
				sidebar::set_active(doc, row, index == current);
				if index == current {
					doc.remove_attr(rows, "hidden");
				} else {
					doc.set_attr(rows, "hidden", true);
				}
			}
			doc.set_text(heading, SETTINGS[current].name);
			select::set_value(doc, picker, SETTINGS[current].name);
		}
	});
	for (index, &(row, rows)) in tabs.iter().enumerate() {
		if index > 0 {
			doc.set_attr(rows, "hidden", true);
		}
		let show = show.clone();
		doc.on(row, EventKind::Click, move |doc, _| show(doc, index));
	}
	doc.on_action::<brayer::base::SelectChange>(picker, move |doc, change| {
		if let Some(index) = SETTINGS.iter().position(|s| s.name == change.value) {
			show(doc, index);
		}
		true
	});
}

/* ── 图标栏对照 ───────────────────────────────────────────── */

const ITEMS: [(&str, Icon); 5] = [
	("Home", HOME),
	("Inbox", INBOX),
	("Analytics", CHART),
	("Documents", BOOK),
	("Billing", CARD),
];

/// 前五步在图标栏上逐个找,后四步直接浮出完整侧栏。
const STEPS: usize = 9;
const STEP: f64 = 900.0;

struct Compare {
	buttons:  Vec<NodeId>,
	rows:     Vec<NodeId>,
	provider: NodeId,
}

fn show_step(doc: &mut Document, compare: &Compare, step: usize) {
	for (index, &node) in compare.buttons.iter().enumerate() {
		button::set_active(doc, node, index == step);
		tooltip::set_open(doc, node, Some(index == step));
	}
	let hunting = step < ITEMS.len();
	sidebar::set_open(doc, compare.provider, !hunting);
	if let Some(&billing) = compare.rows.last() {
		sidebar::set_active(doc, billing, !hunting);
	}
}

fn tick(doc: &mut Document, root: NodeId, compare: Rc<Compare>, step: usize) {
	doc.after_for(root, STEP, move |doc| {
		let next = (step + 1) % STEPS;
		show_step(doc, &compare, next);
		tick(doc, root, compare, next);
	});
}

fn no_icon_rail(doc: &mut Document, parent: NodeId, _props: &Value) {
	theme::use_sheet(doc, &SHEET);
	doc.set_style(parent, "width: 100%");
	let root = el(doc, parent, Tag::Div, "demo-sidebar-compare");

	let left = el(doc, root, Tag::Div, "");
	text(doc, left, Tag::P, "", "Icon rail: hover each icon until you find Billing.");
	let shell = el(doc, left, Tag::Div, "demo-sidebar-box");
	let nav = el(doc, shell, Tag::Nav, "demo-sidebar-rail");
	let buttons: Vec<NodeId> = ITEMS
		.iter()
		.enumerate()
		.map(|(index, &(name, icon))| {
			let node = Button::icon(icon)
				.variant(ButtonVariant::Ghost)
				.size(ButtonSize::Icon)
				.label(name)
				.active(index == 0)
				.mount(doc, nav);
			tooltip::Tooltip::new(name)
				.side(tooltip::TooltipSide::Right)
				.open(index == 0)
				.attach(doc, node);
			node
		})
		.collect();

	let right = el(doc, root, Tag::Div, "");
	text(doc, right, Tag::P, "", "Peek: every name is there at once.");
	let shell = el(doc, right, Tag::Div, "demo-sidebar-box");
	let provider = frame(
		doc,
		shell,
		SidebarProvider::new().open(false).shortcut(None).width("11rem"),
	);
	doc.add_class(provider, "demo-sidebar-short");
	let sidebar =
		Sidebar::new().variant(SidebarVariant::Floating).rail(false).mount(doc, provider);
	let content = SidebarContent::new().mount(doc, sidebar);
	let group = SidebarGroup::new().mount(doc, content);
	let menu = SidebarMenu::new().mount(doc, group);
	let rows: Vec<NodeId> = ITEMS
		.iter()
		.map(|&(name, icon)| {
			let item = item(doc, menu);
			SidebarMenuButton::new(name).icon(icon).mount(doc, item)
		})
		.collect();
	SidebarInset::new().mount(doc, provider);
	tick(doc, root, Rc::new(Compare { buttons, rows, provider }), 0);
}

/* ── 对齐 ─────────────────────────────────────────────────── */

fn alignment(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = frame(doc, parent, SidebarProvider::new());
	let sidebar = Sidebar::new().mount(doc, root);
	let header = SidebarHeader::new().mount(doc, sidebar);
	let bar = el(doc, header, Tag::Div, "zx-sidebar-bar");
	workspace(doc, bar);
	icon_action(doc, bar, "Search", Glyph::Search);
	icon_action(doc, bar, "New page", Glyph::Plus);
	let content = SidebarContent::new().mount(doc, sidebar);

	let one = group(doc, content, "One action", true);
	SidebarGroupAction::new(Glyph::Plus).label("New page").mount(doc, one);
	let menu = SidebarMenu::new().mount(doc, one);
	let row = item(doc, menu);
	SidebarMenuButton::new("Count").icon(INBOX).mount(doc, row);
	SidebarMenuBadge::new("24").mount(doc, row);
	let row = item(doc, menu);
	SidebarMenuButton::new("Action").icon(FOLDER).mount(doc, row);
	SidebarMenuAction::new(Glyph::Dots).label("Options").mount(doc, row);
	let row = item(doc, menu);
	let parent_row = SidebarMenuButton::new("Children").icon(BOOK).mount(doc, row);
	doc.set_attr(parent_row, "aria-expanded", "true");
	chevron(doc, parent_row, Glyph::ChevronRight, Some(true));
	let list = SidebarMenuSub::new().mount(doc, row);
	let sub = item(doc, list);
	SidebarMenuSubButton::new("Sub page with count").is_active(true).mount(doc, sub);
	SidebarMenuBadge::new("3").mount(doc, sub);
	let sub = item(doc, list);
	SidebarMenuSubButton::new("Sub page with action").mount(doc, sub);
	SidebarMenuAction::new(Glyph::Pin).label("Pin").mount(doc, sub);

	let three = group(doc, content, "Three actions", true);
	let cluster = SidebarGroupActions::new().mount(doc, three);
	icon_action(doc, cluster, "Filter", Glyph::Filter);
	icon_action(doc, cluster, "Display options", Glyph::Sliders);
	icon_action(doc, cluster, "Add", Glyph::Plus);
	let menu = SidebarMenu::new().mount(doc, three);
	let row = item(doc, menu);
	SidebarMenuButton::new("Count and action").icon(STAR).mount(doc, row);
	SidebarMenuAction::new(Glyph::Dots).label("Options").mount(doc, row);
	SidebarMenuBadge::new("7").mount(doc, row);
	let row = item(doc, menu);
	SidebarMenuButton::new("Three actions").icon(USERS).mount(doc, row);
	let cluster = SidebarMenuActions::new().mount(doc, row);
	SidebarMenuAction::new(Glyph::Pin).label("Pin").mount(doc, cluster);
	SidebarMenuAction::new(Glyph::Filter).label("Filter").mount(doc, cluster);
	SidebarMenuAction::new(Glyph::Dots).label("Options").mount(doc, cluster);

	let footer = SidebarFooter::new().mount(doc, sidebar);
	let bar = el(doc, footer, Tag::Div, "zx-sidebar-bar");
	user_row(doc, bar);
	icon_action(doc, bar, "Preferences", Glyph::Sliders);
	page(
		doc,
		root,
		"Alignment",
		Some("Every trailing icon, from the header to the footer, lands on the same columns."),
	);
}

/* ── Playground ───────────────────────────────────────────── */

const ACTIONS: [(&str, Glyph); 3] =
	[("Pin", Glyph::Pin), ("Filter", Glyph::Filter), ("More", Glyph::Dots)];

const PLAY: [(&str, [(&str, Icon, SidebarStatus); 3]); 2] = [
	("Workspace", [
		("Home", HOME, SidebarStatus::Idle),
		("Inbox", INBOX, SidebarStatus::Unread),
		("Analytics", CHART, SidebarStatus::Idle),
	]),
	("Projects", [
		("Website redesign", FOLDER, SidebarStatus::Unread),
		("Billing migration", FOLDER, SidebarStatus::Idle),
		("Customer research", FOLDER, SidebarStatus::Idle),
	]),
];

fn row_actions(doc: &mut Document, item: NodeId, count: usize) {
	let parent = match count {
		0 => return,
		1 => item,
		_ => SidebarMenuActions::new().mount(doc, item),
	};
	for (label, glyph) in &ACTIONS[..count] {
		SidebarMenuAction::new(*glyph).label(*label).mount(doc, parent);
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let choice = |key: &str, fallback: &'static str| -> String {
		props.get(key).and_then(Value::as_str).unwrap_or(fallback).to_owned()
	};
	let count = |key: &str, fallback: usize| -> usize {
		props.get(key).and_then(Value::as_str).and_then(|v| v.parse().ok()).unwrap_or(fallback)
	};
	let on = |key: &str, fallback: bool| props.get(key).and_then(Value::as_bool).unwrap_or(fallback);
	let variant =
		SidebarVariant::parse(&choice("variant", "inset")).unwrap_or(SidebarVariant::Inset);
	let side = SidebarSide::parse(&choice("side", "left")).unwrap_or_default();
	let peek = SidebarPeek::parse(&choice("peek", "none")).unwrap_or_default();
	let state = choice("state", "opened");
	let loading = state == "loading";
	let header_primary = choice("headerPrimary", "dropdown");
	let header_stack = choice("headerStack", "vertical");
	let header_actions = count("headerActions", 1).min(2);
	let collapsible = on("sectionsCollapsible", true);
	let section_actions = count("sectionActions", 1).min(3);
	let plain_menu = choice("level1", "threads") == "menu";
	let children = on("level1Children", false);
	let level1_actions = count("level1Actions", 1).min(3);
	let level1_badges = on("level1Badges", false);
	let level2_icon = on("level2Icon", true);
	let level2_actions = count("level2Actions", 1).min(3);
	let level2_badges = on("level2Badges", true);
	let footer_user = choice("footerPrimary", "dropdown") == "dropdown";
	let footer_stack = choice("footerStack", "horizontal");
	let footer_actions = count("footerActions", 2).min(2);
	let callout = choice("footerCallout", "none");

	let root = frame(
		doc,
		parent,
		SidebarProvider::new().peek(peek).default_open(state != "closed"),
	);
	let pick = Pick::new("Home");
	let sidebar = Sidebar::new().side(side).variant(variant).mount(doc, root);

	let header = SidebarHeader::new().mount(doc, sidebar);
	let primary = |doc: &mut Document, parent: NodeId| match header_primary.as_str() {
		"dropdown" => workspace(doc, parent),
		"logo" => {
			let wrap = el(doc, parent, Tag::Div, "zx-sidebar-workspace");
			text(doc, wrap, Tag::Div, "demo-sidebar-logo", "Northwind");
			let mark = hidden_el(doc, wrap, "zx-sidebar-workspace-mark");
			doc.set_text(mark, "N");
		},
		_ => {},
	};
	let header_buttons = &[("Search", Glyph::Search), ("New page", Glyph::Plus)][..header_actions];
	let buttons = |doc: &mut Document, parent: NodeId, list: &[(&str, Glyph)]| {
		let cluster = SidebarGroupActions::new().mount(doc, parent);
		for &(label, glyph) in list {
			icon_action(doc, cluster, label, glyph);
		}
	};
	if header_stack == "horizontal" {
		let bar = el(doc, header, Tag::Div, "zx-sidebar-bar");
		if header_primary == "none" {
			el(doc, bar, Tag::Span, "");
		} else {
			primary(doc, bar);
		}
		buttons(doc, bar, header_buttons);
	} else {
		primary(doc, header);
		if !header_buttons.is_empty() {
			buttons(doc, header, header_buttons);
		}
	}

	let content = SidebarContent::new().mount(doc, sidebar);
	for (section, rows) in PLAY {
		let group = group(doc, content, section, collapsible);
		if section_actions == 1 {
			SidebarGroupAction::new(Glyph::Plus).label("Add").mount(doc, group);
		} else if section_actions > 1 {
			let cluster = SidebarGroupActions::new().mount(doc, group);
			for (label, glyph) in &ACTIONS[..section_actions] {
				icon_action(doc, cluster, label, *glyph);
			}
		}
		let menu = SidebarMenu::new().mount(doc, group);
		for (index, (name, icon, status)) in rows.into_iter().enumerate() {
			let item = item(doc, menu);
			if loading {
				SidebarMenuSkeleton::new().show_icon(plain_menu).mount(doc, item);
				continue;
			}
			let row = if plain_menu {
				pick.row(doc, item, SidebarMenuButton::new(name).icon(icon), name)
			} else {
				let row = SidebarMenuButton::new(name)
					.status(status)
					.is_active(pick.is(name))
					.on_click(pick.click(name))
					.mount(doc, item);
				pick.rows.borrow_mut().push((row, name.to_owned(), None));
				row
			};
			let parent_row = children && index == 0;
			if parent_row {
				chevron(doc, row, Glyph::ChevronRight, Some(true));
			}
			if level1_badges {
				SidebarMenuBadge::new((index * 3 + 2).to_string()).mount(doc, item);
			}
			row_actions(doc, item, level1_actions);
			if !parent_row {
				continue;
			}
			let list = SidebarMenuSub::new().mount(doc, item);
			for (child, leaf) in ["Overview", "Activity"].into_iter().enumerate() {
				let sub = self::item(doc, list);
				let key = format!("{name}/{leaf}");
				let mut button = SidebarMenuSubButton::new(leaf)
					.is_active(pick.is(&key))
					.on_click(pick.click(&key));
				if level2_icon {
					button = button.icon(BOOK);
				}
				let node = button.mount(doc, sub);
				pick.rows.borrow_mut().push((node, key, None));
				if level2_badges {
					SidebarMenuBadge::new((child + 1).to_string()).mount(doc, sub);
				}
				row_actions(doc, sub, level2_actions);
			}
		}
	}

	let footer = SidebarFooter::new().mount(doc, sidebar);
	if callout != "none" {
		callouts(doc, footer, callout == "banner");
	}
	let footer_buttons = &[("Invite people", USERS), ("Favorites", STAR)][..footer_actions];
	let actions = |doc: &mut Document, parent: NodeId| {
		let cluster = SidebarGroupActions::new().mount(doc, parent);
		for &(label, icon) in footer_buttons {
			icon_action(doc, cluster, label, icon);
		}
	};
	if footer_stack == "horizontal" {
		let bar = el(doc, footer, Tag::Div, "zx-sidebar-bar");
		if footer_user {
			user_row(doc, bar);
		} else {
			el(doc, bar, Tag::Span, "");
		}
		actions(doc, bar);
	} else {
		if !footer_buttons.is_empty() {
			actions(doc, footer);
		}
		if footer_user {
			user_row(doc, footer);
		}
	}
	pick.page(doc, root, None);
}
