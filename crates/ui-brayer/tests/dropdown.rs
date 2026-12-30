//! Dropdown 的行为测试,场景编号见 `components/dropdown/craft.md`。时间全部由这里的时钟推进。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::{
	Button, DropdownContent, DropdownMenu, DropdownSearch, DropdownSub, DropdownSubContent,
	DropdownSubTrigger, DropdownTrigger, MenuItem, Rows, can_create, dropdown, filter_by_query,
	theme,
};

struct App {
	doc: Document,
	now: f64,
}

impl App {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 640.0, 1.0);
		theme::install(&mut doc);
		let mut app = Self { doc, now: 0.0 };
		app.frame(0.0);
		app
	}

	/// 走一帧,顺序同窗口的 `update`。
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

	fn settle(&mut self) {
		self.run(600.0);
	}

	/// 装一个弹出菜单,返回根与 trigger。
	fn menu(&mut self, content: DropdownContent) -> (NodeId, NodeId) {
		let host = self.doc.create(Tag::Div);
		self.doc.set_style(host, "padding: 16px; width: 120px");
		let body = self.doc.body();
		self.doc.append(body, host);
		let root = DropdownMenu::new().mount(&mut self.doc, host);
		let trigger = Button::new("Open").mount(&mut self.doc, root);
		DropdownTrigger::new().attach(&mut self.doc, trigger);
		content.mount(&mut self.doc, root);
		self.settle();
		(root, trigger)
	}

	fn center(&mut self, node: NodeId) -> (f32, f32) {
		let rect = self.doc.rect(node).raw();
		(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
	}

	fn move_to(&mut self, x: f32, y: f32) {
		let mods = Modifiers::default();
		self.doc.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods });
		self.frame(8.0);
	}

	fn down(&mut self, x: f32, y: f32) {
		self.move_to(x, y);
		self.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: PointerButton::Primary,
			clicks: 1,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(8.0);
	}

	fn up(&mut self, x: f32, y: f32) {
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(8.0);
	}

	fn click(&mut self, node: NodeId) {
		let (x, y) = self.center(node);
		self.down(x, y);
		self.up(x, y);
	}

	fn key(&mut self, key: Key) {
		let mods = Modifiers::default();
		let physical = Physical::default();
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	/// 按可访问名称找行。
	fn row(&self, label: &str) -> Option<NodeId> {
		let mut stack = vec![self.doc.root()];
		while let Some(node) = stack.pop() {
			if self.attr(node, "aria-label").as_deref() == Some(label)
				&& self.attr(node, "role").is_some_and(|r| r.starts_with("menuitem"))
			{
				return Some(node);
			}
			stack.extend_from_slice(self.doc.children(node));
		}
		None
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text().map(|t| t.into_owned()))
	}

	fn focused_label(&self) -> Option<String> {
		self.doc.focused().and_then(|node| self.attr(node, "aria-label"))
	}
}

fn actions(rows: &mut Rows) {
	rows.add(MenuItem::new("Edit"))
		.add(MenuItem::new("Move").disabled(true))
		.add(MenuItem::new("Archive"))
		.add(MenuItem::new("Delete"));
}

#[test]
fn open_on_pointerdown_and_keys() {
	let mut app = App::new();
	let (root, trigger) = app.menu(DropdownContent::new(actions));

	let (x, y) = app.center(trigger);
	app.down(x, y);
	assert!(dropdown::is_open(&app.doc, root), "按下当帧打开");
	assert_eq!(app.focused_label().as_deref(), Some("Edit"));
	app.up(x, y);
	assert!(dropdown::is_open(&app.doc, root));

	app.key(Key::Escape);
	app.settle();
	assert!(!dropdown::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger), "焦点回到 trigger");

	app.key(Key::Up);
	app.settle();
	assert_eq!(app.focused_label().as_deref(), Some("Delete"));
}

#[test]
fn highlight_skips_disabled_and_wraps() {
	let mut app = App::new();
	let (_, trigger) = app.menu(DropdownContent::new(actions));
	app.doc.focus(trigger);
	app.key(Key::Down);
	app.key(Key::Down);
	assert_eq!(app.focused_label().as_deref(), Some("Archive"));
	app.key(Key::Down);
	app.key(Key::Down);
	assert_eq!(app.focused_label().as_deref(), Some("Edit"));
}

#[test]
fn press_drag_release_selects_only_after_200ms() {
	for (held, open) in [(120.0, true), (260.0, false)] {
		let mut app = App::new();
		let picked = Rc::new(RefCell::new(0));
		let count = picked.clone();
		let (root, trigger) = app.menu(DropdownContent::new(move |rows| {
			let count = count.clone();
			rows.add(MenuItem::new("Edit").on_select(move |_| *count.borrow_mut() += 1));
		}));
		let (x, y) = app.center(trigger);
		app.down(x, y);
		app.run(held);
		let row = app.row("Edit").unwrap();
		let (x, y) = app.center(row);
		app.move_to(x, y);
		app.up(x, y);
		app.settle();
		assert_eq!(*picked.borrow(), i32::from(!open), "按住 {held}ms");
		assert_eq!(dropdown::is_open(&app.doc, root), open);
	}
}

#[test]
fn pointer_moving_over_the_closing_panel_leaves_focus_on_the_trigger() {
	let mut app = App::new();
	let (root, trigger) = app.menu(DropdownContent::new(actions));
	app.click(trigger);
	app.settle();
	let row = app.row("Archive").unwrap();
	let (x, y) = app.center(row);
	app.move_to(x, y);
	app.down(x, y);
	app.up(x, y);
	app.move_to(x + 1.0, y);
	app.settle();
	assert!(!dropdown::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger));
}

#[test]
fn shield_click_dismisses_without_reaching_the_page() {
	let mut app = App::new();
	let (root, trigger) = app.menu(DropdownContent::new(actions));
	app.click(trigger);
	app.settle();
	app.down(700.0, 600.0);
	app.up(700.0, 600.0);
	assert!(!dropdown::is_open(&app.doc, root));
	assert_ne!(app.doc.focused(), Some(trigger), "点外部关闭时焦点不抢回来");
}

#[test]
fn submenu_opens_after_rest_and_closes_one_level_at_a_time() {
	let mut app = App::new();
	let (root, trigger) = app.menu(DropdownContent::new(|rows| {
		rows.add(MenuItem::new("New file")).add(DropdownSub::new(
			DropdownSubTrigger::new("Share"),
			DropdownSubContent::new(|rows| {
				rows.add(MenuItem::new("Copy link"));
			}),
		));
	}));
	app.click(trigger);
	app.settle();
	let share = app.row("Share").unwrap();
	let (x, y) = app.center(share);
	app.move_to(x, y);
	app.run(60.0);
	assert_eq!(app.attr(share, "aria-expanded").as_deref(), Some("false"));
	app.run(80.0);
	assert_eq!(app.attr(share, "aria-expanded").as_deref(), Some("true"));
	assert_eq!(app.focused_label().as_deref(), Some("Share"), "悬停打开时焦点留在父菜单");

	app.key(Key::Right);
	assert_eq!(app.focused_label().as_deref(), Some("Copy link"));
	app.key(Key::Escape);
	assert!(dropdown::is_open(&app.doc, root), "Escape 只关子菜单");
	assert_eq!(app.focused_label().as_deref(), Some("Share"));
}

#[test]
fn search_enter_picks_nothing_and_query_filters() {
	let mut app = App::new();
	let picked = Rc::new(RefCell::new(0));
	let count = picked.clone();
	let (root, trigger) = app.menu(DropdownContent::new(move |rows| {
		rows.add(DropdownSearch::new());
		for name in filter_by_query(&["Japan", "Kenya"], rows.query(), |n| n) {
			let count = count.clone();
			rows.add(MenuItem::new(*name).on_select(move |_| *count.borrow_mut() += 1));
		}
	}));
	app.click(trigger);
	app.settle();
	app.key(Key::Enter);
	assert_eq!(*picked.borrow(), 0);
	assert!(dropdown::is_open(&app.doc, root));

	app.doc.handle_input(InputEvent::Text("ken".into()));
	app.settle();
	assert!(app.row("Japan").is_none());
	assert!(app.row("Kenya").is_some());
}

#[test]
fn typeahead_resets_after_500ms() {
	let mut app = App::new();
	let (_, trigger) = app.menu(DropdownContent::new(|rows| {
		for label in ["Edit", "Archive", "Delete", "Duplicate"] {
			rows.add(MenuItem::new(label));
		}
	}));
	app.doc.focus(trigger);
	app.key(Key::Down);
	app.key(Key::Char('d'));
	app.key(Key::Char('u'));
	assert_eq!(app.focused_label().as_deref(), Some("Duplicate"));
	app.run(600.0);
	app.key(Key::Char('a'));
	assert_eq!(app.focused_label().as_deref(), Some("Archive"));
}

#[test]
fn create_offered_only_without_an_exact_match() {
	assert!(can_create("ops", ["Design"]));
	assert!(!can_create("  design ", ["Design"]));
	assert!(!can_create("   ", ["Design"]));
}
