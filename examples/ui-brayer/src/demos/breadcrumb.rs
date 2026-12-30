use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, EventKind, Key, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	BREADCRUMB_MENU, Breadcrumb, BreadcrumbButton, BreadcrumbItem, BreadcrumbLink,
	BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button, ButtonSize, ButtonVariant,
	DropdownContent, DropdownMenu, DropdownTrigger, MenuItem, Rows, Tooltip, TooltipSide,
	breadcrumb, button, tooltip,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "breadcrumb",
	demos: &[
		("basic", basic),
		("step-dropdown", step_dropdown),
		("open-on-click", open_on_click),
		("collapsed", collapsed),
		("collapse-on-overflow", collapse_on_overflow),
		("expand-in-place", expand_in_place),
		("with-icons", with_icons),
		("long-step", long_step),
		("custom-separator", custom_separator),
		("framework-links", framework_links),
		("playground", playground),
	],
};

#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

/// 路径是 Web 版 24 网格图形按 2/3 换算到 16 网格的结果。
macro_rules! icon {
	($name:literal, $path:literal) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
				$path,
				r#""/></svg>"#
			),
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const HOME: Icon = icon!("home", "M2.667 7.333l5.333-4.667 5.333 4.667M4 6.667v6.667h8V6.667");
const FOLDER: Icon = icon!(
	"folder",
	"M2.667 4.667a1.333 1.333 0 0 1 1.333-1.333h2.667l1.333 1.333h4a1.333 1.333 0 0 1 1.333 1.333v5.333a1.333 1.333 0 0 1-1.333 1.333H4a1.333 1.333 0 0 1-1.333-1.333z"
);
const FILE: Icon = icon!(
	"file",
	"M9 2H5.333a1.333 1.333 0 0 0-1.333 1.333v9.333a1.333 1.333 0 0 0 1.333 1.333h5.333a1.333 1.333 0 0 0 1.333-1.333V5zM9 2v3H12"
);

const HIDDEN: [&str; 3] = ["Workspace", "Projects", "Design system"];
const SECTIONS: [&str; 4] = ["Components", "Guides", "Design tokens", "Changelog"];
const STEPS: [&str; 6] =
	["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const SIBLINGS: [&str; 3] = ["Components", "Guides", "Design tokens"];
const LONG: &str = "Quarterly planning and roadmap review for the platform team";

fn div(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

/// 一条面包屑的 `<nav>` 与 `<ol>`。
fn trail(doc: &mut Document, parent: NodeId, root: Breadcrumb, list: BreadcrumbList) -> (NodeId, NodeId) {
	let nav = root.mount(doc, parent);
	let ol = list.mount(doc, nav);
	(nav, ol)
}

fn plain(doc: &mut Document, parent: NodeId) -> NodeId {
	trail(doc, parent, Breadcrumb::new(), BreadcrumbList::new()).1
}

fn link(doc: &mut Document, list: NodeId, text: &str, href: &str) -> NodeId {
	let item = BreadcrumbItem::new().mount(doc, list);
	BreadcrumbLink::new(text).href(href).mount(doc, item)
}

fn page(doc: &mut Document, list: NodeId, text: &str) {
	let item = BreadcrumbItem::new().mount(doc, list);
	BreadcrumbPage::new(text).mount(doc, item);
}

/// 步骤里的菜单根。
fn menu_step(doc: &mut Document, list: NodeId, menu: DropdownMenu) -> NodeId {
	let item = BreadcrumbItem::new().mount(doc, list);
	menu.mount(doc, item)
}

fn content(doc: &mut Document, root: NodeId, render: impl Fn(&mut Rows) + 'static) {
	let panel = DropdownContent::new(render).mount(doc, root);
	doc.add_class(panel, BREADCRUMB_MENU);
}

fn names_menu(doc: &mut Document, root: NodeId, names: Vec<String>) {
	content(doc, root, move |rows| {
		for name in &names {
			rows.add(MenuItem::new(name.as_str()));
		}
	});
}

/// 在同级分区间切换的菜单:选中后换掉触发器的文字。
fn choice_menu(
	doc: &mut Document,
	root: NodeId,
	trigger: NodeId,
	current: Rc<RefCell<String>>,
	options: &'static [&'static str],
) {
	content(doc, root, move |rows| {
		for &name in options {
			let current = current.clone();
			let item = MenuItem::new(name).checked(*current.borrow() == name);
			rows.add(item.on_select(move |doc| {
				name.clone_into(&mut current.borrow_mut());
				breadcrumb::set_text(doc, trigger, name);
			}));
		}
	});
}

/// 代表藏起来的步骤的省略号菜单;返回菜单根与按钮。
fn hidden_menu(
	doc: &mut Document,
	list: NodeId,
	menu: DropdownMenu,
	names: Vec<String>,
	hover: bool,
) -> (NodeId, NodeId) {
	let root = menu_step(doc, list, menu);
	let trigger = BreadcrumbButton::ellipsis()
		.label(format!("Show {} hidden steps", names.len()))
		.mount(doc, root);
	let mut options = DropdownTrigger::new();
	if hover {
		options = options.open_on_hover(true).close_delay(150.0);
	}
	options.attach(doc, trigger);
	names_menu(doc, root, names);
	(root, trigger)
}

/// 仅点击打开的省略号菜单:气泡说明藏了几步,菜单打开时收起。
fn counted_menu(doc: &mut Document, list: NodeId, names: Vec<String>) {
	let trigger_slot: Rc<Cell<Option<NodeId>>> = Rc::default();
	let slot = trigger_slot.clone();
	let menu = DropdownMenu::new().on_open_change(move |doc, open| {
		if let Some(trigger) = slot.get() {
			tooltip::set_open(doc, trigger, open.then_some(false));
		}
	});
	let count = names.len();
	let (_, trigger) = hidden_menu(doc, list, menu, names, false);
	trigger_slot.set(Some(trigger));
	Tooltip::new(format!("{count} hidden steps")).side(TooltipSide::Bottom).attach(doc, trigger);
}

fn clear(doc: &mut Document, node: NodeId) {
	for child in doc.children(node).to_vec() {
		doc.remove(child);
	}
}

fn owned(names: &[&str]) -> Vec<String> {
	names.iter().map(|&name| name.to_owned()).collect()
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#home");
	link(doc, list, "Docs", "#docs");
	page(doc, list, "Breadcrumb");
}

fn step_dropdown(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#home");
	let root = menu_step(doc, list, DropdownMenu::new());
	let trigger = BreadcrumbButton::new("Components").mount(doc, root);
	DropdownTrigger::new().open_on_hover(true).close_delay(150.0).attach(doc, trigger);
	choice_menu(doc, root, trigger, Rc::new(RefCell::new("Components".to_owned())), &SECTIONS);
	page(doc, list, "Breadcrumb");
}

fn open_on_click(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#home");
	counted_menu(doc, list, owned(&HIDDEN));
	let root = menu_step(doc, list, DropdownMenu::new());
	let trigger = BreadcrumbButton::new("Components").mount(doc, root);
	DropdownTrigger::new().attach(doc, trigger);
	choice_menu(doc, root, trigger, Rc::new(RefCell::new("Components".to_owned())), &SIBLINGS);
	page(doc, list, "Breadcrumb");
}

fn collapsed(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#home");
	hidden_menu(doc, list, DropdownMenu::new(), owned(&HIDDEN), true);
	link(doc, list, "Components", "#components");
	page(doc, list, "Breadcrumb");
}

const MIN_WIDTH: f32 = 200.0;
const MAX_WIDTH: f32 = 560.0;

/// 按藏起的步数重建列表。
fn overflow_steps(doc: &mut Document, list: NodeId, hidden: usize) {
	clear(doc, list);
	link(doc, list, STEPS[0], "#home");
	if hidden > 0 {
		hidden_menu(doc, list, DropdownMenu::new(), owned(&STEPS[1..=hidden]), true);
	}
	for name in &STEPS[hidden + 1..STEPS.len() - 1] {
		link(doc, list, name, &format!("#{name}"));
	}
	page(doc, list, "Breadcrumb");
}

fn collapse_on_overflow(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = div(
		doc,
		parent,
		"position: relative; width: 420px; max-width: 100%; padding: 12px 20px 12px 12px; \
		 border: 1px dashed var(--zx-border); border-radius: var(--zx-radius-container)",
	);
	let target: Rc<Cell<Option<NodeId>>> = Rc::default();
	let slot = target.clone();
	let list = BreadcrumbList::new().collapse(STEPS.len(), move |doc, hidden| {
		if let Some(list) = slot.get() {
			overflow_steps(doc, list, hidden);
		}
	});
	let (_, list) = trail(doc, frame, Breadcrumb::new(), list);
	target.set(Some(list));
	overflow_steps(doc, list, 0);

	let handle = div(
		doc,
		frame,
		"position: absolute; top: 0; bottom: 0; right: -6px; width: 12px; cursor: col-resize; \
		 touch-action: none; display: flex; align-items: center; justify-content: center",
	);
	doc.set_attr(handle, "role", "separator");
	doc.set_attr(handle, "aria-orientation", "vertical");
	doc.set_attr(handle, "aria-label", "Resize frame");
	doc.set_attr(handle, "aria-valuemin", "200");
	doc.set_attr(handle, "aria-valuemax", "560");
	doc.set_attr(handle, "aria-valuenow", "420");
	doc.set_attr(handle, "tabindex", "0");
	div(doc, handle, "width: 4px; height: 24px; border-radius: 2px; background: var(--zx-neutral)");

	let width = Rc::new(Cell::new(420.0_f32));
	let resize = {
		let width = width.clone();
		move |doc: &mut Document, next: f32| {
			let next = next.clamp(MIN_WIDTH, MAX_WIDTH);
			width.set(next);
			doc.style(frame).set(brayer::ui::css::Property::Width, next);
			doc.set_attr(handle, "aria-valuenow", format!("{next}"));
		}
	};
	let dragging = Rc::new(Cell::new(false));
	let held = dragging.clone();
	doc.on(handle, EventKind::PointerDown, move |doc, _| {
		held.set(true);
		doc.set_pointer_capture(handle);
	});
	let held = dragging.clone();
	let drag = resize.clone();
	doc.on(handle, EventKind::PointerMove, move |doc, ev| {
		if held.get() {
			let left = doc.rect(frame).raw().x;
			drag(doc, ev.x - left);
		}
	});
	doc.on(handle, EventKind::PointerUp, move |_, _| dragging.set(false));
	doc.on(handle, EventKind::KeyDown, move |doc, ev| {
		let step = match ev.key {
			Some(Key::Left) => -16.0,
			Some(Key::Right) => 16.0,
			_ => return,
		};
		ev.prevent();
		resize(doc, width.get() + step);
	});
}

fn in_place_steps(doc: &mut Document, list: NodeId, collapse: NodeId, expanded: bool) {
	clear(doc, list);
	link(doc, list, "Home", "#home");
	if expanded {
		let mut first = None;
		for name in HIDDEN {
			let node = link(doc, list, name, &format!("#{name}"));
			first.get_or_insert(node);
		}
		// 展开后焦点交给第一个露出来的链接。
		if let Some(first) = first {
			doc.focus(first);
		}
	} else {
		let item = BreadcrumbItem::new().mount(doc, list);
		BreadcrumbButton::ellipsis()
			.label("Show 3 hidden steps")
			.on_click(move |doc| in_place_steps(doc, list, collapse, true))
			.mount(doc, item);
	}
	link(doc, list, "Components", "#components");
	page(doc, list, "Breadcrumb");
	button::set_disabled(doc, collapse, !expanded);
}

fn expand_in_place(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column =
		div(doc, parent, "display: flex; flex-direction: column; align-items: center; gap: 12px");
	let list = plain(doc, column);
	let collapse = Button::new("Collapse path")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.mount(doc, column);
	doc.on(collapse, EventKind::Click, move |doc, _| in_place_steps(doc, list, collapse, false));
	in_place_steps(doc, list, collapse, false);
}

fn with_icons(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	let home = BreadcrumbItem::new().mount(doc, list);
	BreadcrumbLink::new("").href("#home").icon(HOME).label("Home").mount(doc, home);
	let projects = BreadcrumbItem::new().mount(doc, list);
	BreadcrumbLink::new("Projects").href("#projects").icon(FOLDER).mount(doc, projects);
	let roadmap = BreadcrumbItem::new().mount(doc, list);
	BreadcrumbPage::new("Roadmap").icon(FILE).mount(doc, roadmap);
}

fn long_step(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#home");
	link(doc, list, LONG, "#review");
	page(doc, list, "Notes");
}

fn custom_separator(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = Breadcrumb::new().separator(BreadcrumbSeparator::Text("/".to_owned()));
	let (_, list) = trail(doc, parent, root, BreadcrumbList::new());
	link(doc, list, "Home", "#home");
	link(doc, list, "Library", "#library");
	page(doc, list, "Typography");
}

fn framework_links(doc: &mut Document, parent: NodeId, _props: &Value) {
	let list = plain(doc, parent);
	link(doc, list, "Home", "#/");
	link(doc, list, "Settings", "#/settings");
	page(doc, list, "Members");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Collapse {
	Never,
	Overflow,
	Always,
}

struct Play {
	list:       NodeId,
	path:       Vec<String>,
	collapse:   Collapse,
	expand:     bool,
	icons:      bool,
	dropdown:   bool,
	hover:      bool,
	measured:   Cell<usize>,
	expanded:   Cell<bool>,
	sibling:    Rc<RefCell<String>>,
}

impl Play {
	fn hidden(&self) -> usize {
		if self.expanded.get() || self.collapse == Collapse::Never {
			0
		} else if self.collapse == Collapse::Always {
			self.path.len().saturating_sub(3)
		} else {
			self.measured.get()
		}
	}
}

fn play_steps(doc: &mut Document, play: &Rc<Play>) {
	let list = play.list;
	clear(doc, list);
	let count = play.path.len();
	let hidden = play.hidden();
	let icon = play.icons.then_some(FOLDER);
	let step_link = |doc: &mut Document, name: &str, href: String| {
		let item = BreadcrumbItem::new().mount(doc, list);
		let mut link = BreadcrumbLink::new(name).href(href);
		if let Some(icon) = icon {
			link = link.icon(icon);
		}
		link.mount(doc, item);
	};
	step_link(doc, &play.path[0], "#home".to_owned());
	if hidden > 0 {
		let names = play.path[1..=hidden].to_vec();
		if play.expand {
			let item = BreadcrumbItem::new().mount(doc, list);
			let owner = play.clone();
			BreadcrumbButton::ellipsis()
				.label(format!("Show {hidden} hidden steps"))
				.on_click(move |doc| {
					owner.expanded.set(true);
					play_steps(doc, &owner);
				})
				.mount(doc, item);
		} else if play.hover {
			hidden_menu(doc, list, DropdownMenu::new(), names, true);
		} else {
			counted_menu(doc, list, names);
		}
	}
	let middle = &play.path[(hidden + 1).min(count - 1)..count - 1];
	for (index, name) in middle.iter().enumerate() {
		if play.dropdown && index + 1 == middle.len() {
			let shown = if name == "Components" { play.sibling.borrow().clone() } else { name.clone() };
			let root = menu_step(doc, list, DropdownMenu::new());
			let mut trigger = BreadcrumbButton::new(shown);
			if let Some(icon) = icon {
				trigger = trigger.icon(icon);
			}
			let trigger = trigger.mount(doc, root);
			DropdownTrigger::new().open_on_hover(play.hover).close_delay(150.0).attach(doc, trigger);
			choice_menu(doc, root, trigger, play.sibling.clone(), &SIBLINGS);
		} else {
			step_link(doc, name, format!("#{name}"));
		}
	}
	let item = BreadcrumbItem::new().mount(doc, list);
	let mut current = BreadcrumbPage::new(play.path[count - 1].clone());
	if let Some(icon) = icon {
		current = current.icon(icon);
	}
	current.mount(doc, item);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let flag = |key: &str, default: bool| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let count = text("steps").and_then(|v| v.parse().ok()).unwrap_or(6).clamp(2, 6);
	let collapse = match text("collapse") {
		Some("never") => Collapse::Never,
		Some("always") => Collapse::Always,
		_ => Collapse::Overflow,
	};
	// 首页加上最后 count - 1 步。
	let mut path = vec![STEPS[0].to_owned()];
	path.extend(owned(&STEPS[STEPS.len() - count + 1..]));
	if flag("longName", false) && count > 2 {
		LONG.clone_into(&mut path[count - 2]);
	}

	let host = div(doc, parent, "width: 360px; max-width: 100%");
	let mut root = Breadcrumb::new();
	if text("separator") == Some("slash") {
		root = root.separator(BreadcrumbSeparator::Text("/".to_owned()));
	}
	let shared: Rc<RefCell<Option<Rc<Play>>>> = Rc::default();
	let mut list = BreadcrumbList::new();
	if collapse == Collapse::Overflow {
		let shared = shared.clone();
		list = list.collapse(count, move |doc, hidden| {
			let play = shared.borrow().clone();
			if let Some(play) = play {
				play.measured.set(hidden);
				if !play.expanded.get() {
					play_steps(doc, &play);
				}
			}
		});
	}
	let (_, list) = trail(doc, host, root, list);
	let play = Rc::new(Play {
		list,
		path,
		collapse,
		expand: text("reveal") == Some("expand"),
		icons: flag("icons", false),
		dropdown: flag("stepDropdown", true),
		hover: flag("openOnHover", true),
		measured: Cell::new(0),
		expanded: Cell::new(false),
		sibling: Rc::new(RefCell::new("Components".to_owned())),
	});
	play_steps(doc, &play);
	*shared.borrow_mut() = Some(play);
}
