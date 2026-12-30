use std::{cell::RefCell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size as IconSize},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonVariant, CommandMenu, CommandMenuDialog, CommandMenuFilters, CommandMenuFooter,
	CommandMenuHint, CommandMenuInput, CommandMenuItem, CommandMenuItemData, CommandMenuList,
	CommandMenuTab, CommandMenuTabs, Select, SelectContent, SelectItem, SelectTrigger,
	SelectVariant, command_menu, select,
	theme::{self, Size},
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "command-menu",
	demos: &[
		("basic", basic),
		("details", details),
		("suggestions", suggestions),
		("tabs", tabs),
		("filters", filters),
		("dialog", dialog),
		("footer-hints", footer_hints),
		("custom-rows", custom_rows),
		("playground", playground),
	],
};

/// 路径是 React 示例的 24 网格换算到 16 网格。
#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

macro_rules! icon {
	($name:literal, $path:literal) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
				$path,
				r#""/></svg>"#
			),
			size:   IconSize::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const FILE: Icon = icon!(
	"file",
	"M9 2H5.3333a1.3333 1.3333 0 0 0-1.3333 1.3333v9.3333a1.3333 1.3333 0 0 0 1.3333 \
	 1.3333h5.3333a1.3333 1.3333 0 0 0 1.3333-1.3333V5zM9 2v3H12"
);
const FOLDER: Icon = icon!(
	"folder",
	"M2 4.6667a1.3333 1.3333 0 0 1 1.3333-1.3333h2.6667l1.3333 1.3333h5.3333a1.3333 1.3333 0 0 1 \
	 1.3333 1.3333v5.3333a1.3333 1.3333 0 0 1-1.3333 1.3333H3.3333a1.3333 1.3333 0 0 \
	 1-1.3333-1.3333z"
);
const SEARCH: Icon = icon!(
	"search",
	"M7 2.6667a4.3333 4.3333 0 1 1 0 8.6667a4.3333 4.3333 0 1 1 0-8.6667zM10.1333 \
	 10.1333L13.3333 13.3333"
);
const USER: Icon = icon!(
	"user",
	"M8 3.3333a2.3333 2.3333 0 1 1 0 4.6667a2.3333 2.3333 0 1 1 0-4.6667zM3.3333 13.3333a4.6667 \
	 4.6667 0 0 1 9.3333 0"
);
const THEME: Icon = icon!(
	"theme",
	"M8 2.6667a5.3333 5.3333 0 1 1 0 10.6667a5.3333 5.3333 0 1 1 0-10.6667zM8 2.6667v10.6667"
);
const TRASH: Icon = icon!(
	"trash",
	"M3.3333 4.6667h9.3333M6.6667 4.6667V3.3333h2.6667v1.3333M4.6667 4.6667l0.6667 \
	 8.6667h5.3333l0.6667-8.6667"
);
const BRANCH: Icon = icon!(
	"branch",
	"M4.6667 3.3333v9.3333M4.6667 10a5.3333 5.3333 0 0 0 6.6667-5.3333V3.3333"
);

fn element(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

/// 上下叠放、居中。
fn column(doc: &mut Document, parent: NodeId) -> NodeId {
	element(
		doc,
		parent,
		Tag::Div,
		"display: flex; flex-direction: column; align-items: center; gap: 16px; width: 100%",
	)
}

/// 内嵌面板的外观:表面、阴影、圆角与最大高由外层给。示例画布按内容收缩,宽度写定值。
fn panel(doc: &mut Document, parent: NodeId) -> NodeId {
	let node = element(
		doc,
		parent,
		Tag::Div,
		"display: flex; flex-direction: column; width: 520px; max-width: 100%; max-height: 360px; \
		 border-radius: var(--zx-radius-container)",
	);
	theme::set_surface(doc, node, 3);
	doc.set_attr(node, "data-zx-shadow", "3");
	node
}

fn item(value: &str, label: &str, icon: Icon) -> CommandMenuItemData {
	CommandMenuItemData::new(value, label).icon(icon)
}

fn actions() -> Vec<CommandMenuItemData> {
	vec![
		item("new-file", "New file", FILE).group("Project"),
		item("new-folder", "New folder", FOLDER).group("Project"),
		item("search", "Search files", SEARCH).group("Project"),
		item("invite", "Invite teammate", USER).group("Workspace"),
		item("toggle-theme", "Toggle theme", THEME).group("Workspace"),
		item("delete", "Delete project", TRASH).group("Workspace").destructive(true),
	]
}

/// 输入行、列表与页脚。
fn standard(
	doc: &mut Document,
	parent: NodeId,
	menu: CommandMenu,
	input: CommandMenuInput,
	empty: &str,
) -> NodeId {
	let root = menu.mount(doc, parent);
	input.mount(doc, root);
	CommandMenuList::new().empty(empty).mount(doc, root);
	CommandMenuFooter::new().mount(doc, root);
	root
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	standard(
		doc,
		panel,
		CommandMenu::new(actions()),
		CommandMenuInput::new(),
		"No matching action",
	);
}

fn details(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	let items = [
		item("new", "New document", FILE)
			.description("Start from blank")
			.shortcut("mod+n"),
		item("open", "Open document", FOLDER)
			.description("Recent and shared")
			.shortcut("mod+o"),
		item("find", "Find in workspace", SEARCH)
			.description("Every page")
			.shortcut("mod+shift+f")
			.keywords(["search", "grep"]),
		item("theme", "Switch theme", THEME).keywords(["dark", "light"]),
		item("export", "Export as PDF", FILE)
			.description("Needs a paid plan")
			.disabled(true),
	];
	standard(doc, panel, CommandMenu::new(items), CommandMenuInput::new(), "No matching action");
}

fn suggestions(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	let menu = CommandMenu::new(actions())
		.suggestions(["search", "toggle-theme", "new-file"])
		.suggestions_label("Recent");
	standard(doc, panel, menu, CommandMenuInput::new(), "No matching action");
}

fn results(tab: &str) -> Vec<CommandMenuItemData> {
	[
		("roadmap", "Roadmap.md", "Files", FILE),
		("brand", "Brand assets", "Files", FOLDER),
		("notes", "Meeting notes", "Files", FILE),
		("ada", "Ada Okafor", "People", USER),
		("ben", "Ben Ruiz", "People", USER),
	]
	.into_iter()
	.filter(|(_, _, group, _)| tab == "all" || group.eq_ignore_ascii_case(tab))
	.map(|(value, label, group, icon)| item(value, label, icon).group(group))
	.collect()
}

fn tabs(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	let root = CommandMenu::new(results("all")).mount(doc, panel);
	CommandMenuInput::new()
		.placeholder("Search files and people…")
		.mount(doc, root);
	CommandMenuTabs::new([
		CommandMenuTab::new("all", "All"),
		CommandMenuTab::new("files", "Files"),
		CommandMenuTab::new("people", "People"),
	])
	.on_value_change(move |doc, tab| command_menu::set_items(doc, root, results(tab)))
	.mount(doc, root);
	CommandMenuList::new().empty("Nothing found").mount(doc, root);
	CommandMenuFooter::new().mount(doc, root);
}

/// 筛选条里的单选:无边框、宽度随内容。
fn filter_select(
	doc: &mut Document,
	parent: NodeId,
	label: &str,
	value: &str,
	options: &'static [(&str, &str)],
	on_change: impl Fn(&mut Document, &str) + 'static,
) -> NodeId {
	let root = Select::new()
		.default_value(value)
		.size(Size::Compact)
		.on_value_change(on_change)
		.mount(doc, parent);
	SelectTrigger::new()
		.variant(SelectVariant::Borderless)
		.aria_label(label)
		.mount(doc, root);
	SelectContent::new(move |list| {
		for &(value, label) in options {
			list.item(SelectItem::new(value, label));
		}
	})
	.mount(doc, root);
	root
}

/// `kind` 过滤后按最近编辑或名称排序。
fn files(kind: &str, sort: &str) -> Vec<CommandMenuItemData> {
	let mut files = [
		("roadmap", "Roadmap", "document", 2, FILE),
		("brand", "Brand assets", "folder", 9, FOLDER),
		("budget", "Budget", "document", 1, FILE),
		("archive", "Archive", "folder", 30, FOLDER),
		("onboarding", "Onboarding", "document", 5, FILE),
	];
	if sort == "recent" {
		files.sort_by_key(|file| file.3);
	} else {
		files.sort_by_key(|file| file.1);
	}
	files
		.into_iter()
		.filter(|file| kind == "any" || file.2 == kind)
		.map(|(value, label, _, _, icon)| item(value, label, icon))
		.collect()
}

fn filters(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	let state = Rc::new(RefCell::new(("any".to_owned(), "recent".to_owned())));
	let root = CommandMenu::new(files("any", "recent")).mount(doc, panel);
	CommandMenuInput::new().placeholder("Search files…").mount(doc, root);
	let bar = CommandMenuFilters::new().mount(doc, root);
	let apply = move |doc: &mut Document, state: &(String, String)| {
		command_menu::set_items(doc, root, files(&state.0, &state.1));
	};
	let kind = state.clone();
	filter_select(
		doc,
		bar,
		"Type",
		"any",
		&[("any", "Any type"), ("document", "Documents"), ("folder", "Folders")],
		move |doc, value| {
			value.clone_into(&mut kind.borrow_mut().0);
			apply(doc, &kind.borrow());
		},
	);
	filter_select(
		doc,
		bar,
		"Sort by",
		"recent",
		&[("recent", "Last edited"), ("name", "Name")],
		move |doc, value| {
			value.clone_into(&mut state.borrow_mut().1);
			apply(doc, &state.borrow());
		},
	);
	CommandMenuList::new().empty("No matching file").mount(doc, root);
	CommandMenuFooter::new().mount(doc, root);
}

fn dialog(doc: &mut Document, parent: NodeId, _props: &Value) {
	let body = Rc::new(std::cell::Cell::new(None));
	let trigger = body.clone();
	Button::new("Open command menu")
		.variant(ButtonVariant::Secondary)
		.shortcut("mod+p")
		.on_click(move |doc| {
			if let Some(body) = trigger.get() {
				command_menu::set_open(doc, body, true);
			}
		})
		.mount(doc, parent);
	let node = CommandMenuDialog::new().shortcut("mod+p").mount(doc, parent);
	body.set(Some(node));
	standard(
		doc,
		node,
		CommandMenu::new(actions()),
		CommandMenuInput::new(),
		"No matching action",
	);
}

fn footer_hints(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = column(doc, parent);
	let items = || {
		[
			item("roadmap", "Roadmap", FILE).action("Open document"),
			item("brand", "Brand assets", FOLDER).action("Open folder"),
			item("ada", "Ada Okafor", USER).action("View profile"),
		]
	};

	let first = panel(doc, column);
	let root = CommandMenu::new(items()).mount(doc, first);
	CommandMenuInput::new().placeholder("Default hints…").mount(doc, root);
	CommandMenuTabs::new([CommandMenuTab::new("all", "All"), CommandMenuTab::new("starred", "Starred")])
		.mount(doc, root);
	CommandMenuList::new().empty("Nothing found").mount(doc, root);
	CommandMenuFooter::new().mount(doc, root);

	let second = panel(doc, column);
	let root = CommandMenu::new(items()).mount(doc, second);
	CommandMenuInput::new().placeholder("Custom hints…").mount(doc, root);
	CommandMenuList::new().empty("Nothing found").mount(doc, root);
	CommandMenuFooter::new()
		.hints([
			CommandMenuHint::new("Preview", "space"),
			CommandMenuHint::new("Open in new tab", "mod+enter"),
		])
		.mount(doc, root);
}

fn custom_rows(doc: &mut Document, parent: NodeId, _props: &Value) {
	let panel = panel(doc, parent);
	let branches = [
		item("main", "main", BRANCH)
			.description("2 hours ago")
			.shortcut("mod+1"),
		item("release", "release/2.4", BRANCH)
			.description("Yesterday")
			.shortcut("mod+2"),
		item("menu", "feature/command-menu", BRANCH).description("3 days ago"),
		item("scroll", "fix/scroll-fade", BRANCH).description("Last week"),
	];
	let root = CommandMenu::new(branches).mount(doc, panel);
	CommandMenuInput::new().placeholder("Switch branch…").mount(doc, root);
	CommandMenuList::new()
		.empty("No matching branch")
		.render_item(|data| {
			let label = data.label().to_owned();
			let when = data.description_text().unwrap_or_default().to_owned();
			// 说明挪到自定义内容的行尾,默认的说明不再画。
			CommandMenuItem::of(data).content(move |doc, body| {
				let name = element(doc, body, Tag::Span, "font-family: ui-monospace, monospace");
				doc.set_text(name, &label);
				let at = element(
					doc,
					body,
					Tag::Span,
					"margin-inline-start: auto; color: var(--zx-muted-foreground)",
				);
				doc.set_text(at, &when);
			})
		})
		.mount(doc, root);
	CommandMenuFooter::new().mount(doc, root);
}

/// playground 里两份面板(内嵌与对话框)共用的状态。
#[derive(Default)]
struct Shared {
	tab:    String,
	order:  String,
	menus:  Vec<NodeId>,
	orders: Vec<NodeId>,
}

#[derive(Clone, Copy)]
struct Options {
	descriptions: bool,
	shortcuts:    bool,
	suggestions:  bool,
	tabs:         bool,
	filters:      bool,
	footer:       bool,
}

impl Options {
	fn rows(self, shared: &Shared) -> Vec<CommandMenuItemData> {
		let mut rows: Vec<_> = [
			("new-file", "New file", "In this project", Some("mod+n"), "Project", FILE),
			("search", "Search files", "By name or content", Some("mod+shift+f"), "Project", SEARCH),
			("invite", "Invite teammate", "By email", None, "Workspace", USER),
			("theme", "Toggle theme", "Light or dark", Some("mod+shift+l"), "Workspace", THEME),
		]
		.into_iter()
		.filter(|row| !self.tabs || shared.tab == "all" || row.4.eq_ignore_ascii_case(&shared.tab))
		.collect();
		if self.filters && shared.order == "name" {
			rows.sort_by_key(|row| row.1);
		}
		rows.into_iter()
			.map(|(value, label, description, shortcut, group, icon)| {
				let mut data = item(value, label, icon).group(group);
				if self.descriptions {
					data = data.description(description);
				}
				if self.shortcuts && let Some(shortcut) = shortcut {
					data = data.shortcut(shortcut);
				}
				data
			})
			.collect()
	}

	/// 状态变了:两份面板的页签、排序和行跟上。
	fn sync(self, doc: &mut Document, shared: &Rc<RefCell<Shared>>) {
		let (tab, order, menus, orders) = {
			let shared = shared.borrow();
			(shared.tab.clone(), shared.order.clone(), shared.menus.clone(), shared.orders.clone())
		};
		for select in orders {
			select::set_value(doc, select, &order);
		}
		for menu in menus {
			if self.tabs {
				command_menu::set_tab(doc, menu, &tab);
			}
			let rows = self.rows(&shared.borrow());
			command_menu::set_items(doc, menu, rows);
		}
	}

	fn menu(self, doc: &mut Document, parent: NodeId, shared: &Rc<RefCell<Shared>>) {
		let mut menu = CommandMenu::new(self.rows(&shared.borrow()));
		if self.suggestions {
			menu = menu.suggestions(["search", "theme"]);
		}
		let root = menu.mount(doc, parent);
		shared.borrow_mut().menus.push(root);
		CommandMenuInput::new().mount(doc, root);
		let mut bar = root;
		if self.tabs {
			let state = shared.clone();
			let tab = shared.borrow().tab.clone();
			bar = CommandMenuTabs::new([
				CommandMenuTab::new("all", "All"),
				CommandMenuTab::new("project", "Project"),
				CommandMenuTab::new("workspace", "Workspace"),
			])
			.value(tab)
			.on_value_change(move |doc, tab| {
				tab.clone_into(&mut state.borrow_mut().tab);
				self.sync(doc, &state);
			})
			.mount(doc, root);
		}
		if self.filters {
			let filters = CommandMenuFilters::new().mount(doc, bar);
			let state = shared.clone();
			let order = shared.borrow().order.clone();
			let select = filter_select(
				doc,
				filters,
				"Sort by",
				&order,
				&[("default", "Default order"), ("name", "Name")],
				move |doc, order| {
					order.clone_into(&mut state.borrow_mut().order);
					self.sync(doc, &state);
				},
			);
			shared.borrow_mut().orders.push(select);
		}
		CommandMenuList::new().empty("No matching action").mount(doc, root);
		if self.footer {
			CommandMenuFooter::new().mount(doc, root);
		}
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let shortcut = props
		.get("shortcut")
		.and_then(Value::as_str)
		.unwrap_or("mod+k")
		.to_owned();
	let options = Options {
		descriptions: flag("descriptions", true),
		shortcuts:    flag("shortcuts", true),
		suggestions:  flag("suggestions", true),
		tabs:         flag("tabs", true),
		filters:      flag("filters", false),
		footer:       flag("footer", true),
	};
	let shared = Rc::new(RefCell::new(Shared {
		tab: "all".to_owned(),
		order: "default".to_owned(),
		..Shared::default()
	}));
	let column = column(doc, parent);
	let inline = panel(doc, column);
	options.menu(doc, inline, &shared);
	let body = Rc::new(std::cell::Cell::new(None));
	let trigger = body.clone();
	Button::new("Open in a dialog")
		.variant(ButtonVariant::Secondary)
		.shortcut(shortcut.clone())
		.on_click(move |doc| {
			if let Some(body) = trigger.get() {
				command_menu::set_open(doc, body, true);
			}
		})
		.mount(doc, column);
	let node = CommandMenuDialog::new().shortcut(shortcut).mount(doc, column);
	body.set(Some(node));
	options.menu(doc, node, &shared);
}
