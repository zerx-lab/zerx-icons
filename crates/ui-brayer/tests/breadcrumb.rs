//! Breadcrumb 的行为测试,场景编号见 `components/breadcrumb/craft.md`。

use std::{cell::Cell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag, css::Property,
};
use zerx_ui_brayer::{
	BREADCRUMB_MENU, Breadcrumb, BreadcrumbButton, BreadcrumbItem, BreadcrumbLink,
	BreadcrumbList, BreadcrumbPage, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem,
	theme, tooltip,
};

struct App {
	doc: Document,
	now: f64,
}

impl App {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 600.0, 1.0);
		theme::install(&mut doc);
		let mut app = Self { doc, now: 0.0 };
		app.frame(0.0);
		app
	}

	fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	fn run(&mut self, ms: f64) {
		let end = self.now + ms;
		while self.now < end - 1e-6 {
			self.frame((end - self.now).min(8.0));
		}
	}

	fn div(&mut self, style: &str) -> NodeId {
		let body = self.doc.body();
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		self.doc.append(body, node);
		node
	}

	fn move_over(&mut self, node: NodeId) {
		let r = self.doc.rect(node).raw();
		self.doc.handle_input(InputEvent::PointerMove {
			x:       r.x + r.w / 2.0,
			y:       r.y + r.h / 2.0,
			pointer: Pointer::MOUSE,
			mods:    Modifiers::default(),
		});
		self.frame(8.0);
	}

	fn click(&mut self, node: NodeId) {
		self.move_over(node);
		let r = self.doc.rect(node).raw();
		let (x, y, mods, pointer) =
			(r.x + r.w / 2.0, r.y + r.h / 2.0, Modifiers::default(), Pointer::MOUSE);
		let button = PointerButton::Primary;
		self.doc.handle_input(InputEvent::PointerDown { x, y, button, clicks: 1, pointer, mods });
		self.doc.handle_input(InputEvent::PointerUp { x, y, button, pointer, mods });
		self.frame(8.0);
	}

	fn key(&mut self, key: Key) {
		let (mods, physical) = (Modifiers::default(), Physical::default());
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	/// 当前列表里每一步的文字,省略号记为 `…`。
	fn steps(&self, list: NodeId) -> Vec<String> {
		self
			.doc
			.children(list)
			.iter()
			.map(|&item| {
				let text = self.doc.text_content(item);
				if text.starts_with("More") { "…".to_owned() } else { text }
			})
			.collect()
	}
}

const PATH: [&str; 6] =
	["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];

fn rebuild(doc: &mut Document, list: NodeId, hidden: usize) {
	for child in doc.children(list).to_vec() {
		doc.remove(child);
	}
	for (index, name) in PATH.iter().enumerate() {
		if index >= 1 && index <= hidden {
			if index == 1 {
				let item = BreadcrumbItem::new().mount(doc, list);
				BreadcrumbButton::ellipsis().mount(doc, item);
			}
			continue;
		}
		let item = BreadcrumbItem::new().mount(doc, list);
		if index == PATH.len() - 1 {
			BreadcrumbPage::new(*name).mount(doc, item);
		} else {
			BreadcrumbLink::new(*name).href("#").mount(doc, item);
		}
	}
}

#[test]
fn breadcrumb_collapse_keeps_ends_and_restores() {
	let mut app = App::new();
	let host = app.div("width: 700px");
	let nav = Breadcrumb::new().mount(&mut app.doc, host);
	let target: Rc<Cell<Option<NodeId>>> = Rc::default();
	let slot = target.clone();
	let list = BreadcrumbList::new()
		.collapse(PATH.len(), move |doc, hidden| rebuild(doc, slot.get().unwrap(), hidden))
		.mount(&mut app.doc, nav);
	target.set(Some(list));
	rebuild(&mut app.doc, list, 0);
	app.run(64.0);
	assert_eq!(app.steps(list), PATH, "放得下时不折叠");

	app.doc.style(host).set(Property::Width, 360.0);
	app.run(64.0);
	let narrow = app.steps(list);
	assert_eq!(narrow.first().map(String::as_str), Some("Home"));
	assert_eq!(narrow[1], "…");
	assert_eq!(narrow.last().map(String::as_str), Some("Breadcrumb"));
	assert!(app.doc.scroll_size(list).w <= app.doc.client_size(list).w + 0.5, "整条仍是一行放得下");

	app.doc.style(host).set(Property::Width, 120.0);
	app.run(64.0);
	assert_eq!(app.steps(list), ["Home", "…", "Components", "Breadcrumb"], "最多隐藏 count - 3 步");

	app.doc.style(host).set(Property::Width, 700.0);
	app.run(64.0);
	assert_eq!(app.steps(list), PATH, "放得下立即回来");
}

#[test]
fn breadcrumb_aria_and_keyboard() {
	let mut app = App::new();
	let host = app.div("width: 700px");
	let nav = Breadcrumb::new().mount(&mut app.doc, host);
	let list = BreadcrumbList::new().mount(&mut app.doc, nav);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let followed = Rc::new(Cell::new(0));
	let seen = followed.clone();
	let home = BreadcrumbLink::new("Home")
		.href("#home")
		.on_click(move |_| seen.set(seen.get() + 1))
		.mount(&mut app.doc, item);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let button = BreadcrumbButton::ellipsis().mount(&mut app.doc, item);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let page = BreadcrumbPage::new("Here").mount(&mut app.doc, item);
	app.run(32.0);
	assert_eq!(app.attr(nav, "aria-label").as_deref(), Some("Breadcrumb"));
	assert_eq!(app.attr(page, "aria-current").as_deref(), Some("page"));
	assert_eq!(app.attr(button, "aria-label").as_deref(), Some("Show hidden steps"));

	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(home));
	app.key(Key::Enter);
	assert_eq!(followed.get(), 1);
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(button));
	app.key(Key::Tab);
	assert_ne!(app.doc.focused(), Some(page), "当前页不可聚焦");

	// 当前页也参与同一个高亮。
	app.move_over(page);
	assert!(app.attr(page, "data-highlighted").is_some());
	app.move_over(home);
	assert!(app.attr(page, "data-highlighted").is_none());
}

#[test]
fn breadcrumb_menu_hover_width_and_click() {
	let mut app = App::new();
	let host = app.div("width: 700px; padding: 40px");
	let nav = Breadcrumb::new().mount(&mut app.doc, host);
	let list = BreadcrumbList::new().mount(&mut app.doc, nav);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let root = DropdownMenu::new().mount(&mut app.doc, item);
	let trigger = BreadcrumbButton::new("Components").mount(&mut app.doc, root);
	DropdownTrigger::new().open_on_hover(true).close_delay(150.0).attach(&mut app.doc, trigger);
	let panel = DropdownContent::new(|rows| {
		rows.add(MenuItem::new("Guides"));
	})
	.mount(&mut app.doc, root);
	app.doc.add_class(panel, BREADCRUMB_MENU);
	app.run(32.0);

	app.move_over(trigger);
	app.run(400.0);
	assert_eq!(app.attr(trigger, "aria-expanded").as_deref(), Some("true"));
	let width = app.doc.box_size(panel).w;
	assert!((128.0..200.0).contains(&width), "按内容定宽,最小 8rem: {width}");
	assert!(!tooltip::is_open(&app.doc, trigger), "菜单开着时不叠气泡");

	// 点击固定打开,指针移开不关。
	app.click(trigger);
	app.run(300.0);
	app.doc.handle_input(InputEvent::PointerMove {
		x:       780.0,
		y:       580.0,
		pointer: Pointer::MOUSE,
		mods:    Modifiers::default(),
	});
	app.run(400.0);
	assert_eq!(app.attr(trigger, "aria-expanded").as_deref(), Some("true"));
}

#[test]
fn breadcrumb_tooltip_only_when_cut() {
	let mut app = App::new();
	let host = app.div("width: 700px; padding: 40px");
	let nav = Breadcrumb::new().mount(&mut app.doc, host);
	let list = BreadcrumbList::new().mount(&mut app.doc, nav);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let short = BreadcrumbLink::new("Home").href("#").mount(&mut app.doc, item);
	let item = BreadcrumbItem::new().mount(&mut app.doc, list);
	let long = BreadcrumbLink::new("Quarterly planning and roadmap review for the platform team")
		.href("#")
		.mount(&mut app.doc, item);
	app.run(32.0);
	assert!(app.doc.box_size(long).w <= 192.5, "链接最宽 12rem");

	app.move_over(short);
	app.run(600.0);
	assert!(!tooltip::is_open(&app.doc, short));
	app.move_over(long);
	app.run(600.0);
	assert!(tooltip::is_open(&app.doc, long));
}
