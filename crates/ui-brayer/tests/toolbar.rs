//! Toolbar 的行为测试,场景编号见 `components/toolbar/craft.md`。

use std::{cell::RefCell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{
		Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
	},
};
use zerx_ui_brayer::{
	DropdownContent, DropdownMenu, DropdownTrigger, MenuItem, Toolbar, ToolbarButton,
	ToolbarGroup, ToolbarGroupType, ToolbarOrientation, ToolbarSeparator, ToolbarToggle,
	theme, toolbar,
};

#[derive(Clone, Copy)]
struct Dot;

static DOT: IconData = IconData {
	name:   "dot",
	source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M8 8h.01"/></svg>"#,
	size:   Size::new(16.0, 16.0),
	style:  IconStyle::Stroke,
};

impl IconSet for Dot {
	fn data(self) -> &'static IconData {
		&DOT
	}
}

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

	fn stage(&mut self) -> NodeId {
		let body = self.doc.body();
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, "display: flex; padding: 100px");
		self.doc.append(body, node);
		node
	}

	fn key(&mut self, key: Key) {
		let (mods, physical) = (Modifiers::default(), Physical::default());
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	fn click(&mut self, node: NodeId) {
		let r = self.doc.rect(node).raw();
		let (x, y, mods, pointer) =
			(r.x + r.w / 2.0, r.y + r.h / 2.0, Modifiers::default(), Pointer::MOUSE);
		self.doc.handle_input(InputEvent::PointerMove { x, y, pointer, mods });
		self.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: PointerButton::Primary,
			clicks: 1,
			pointer,
			mods,
		});
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer,
			mods,
		});
		self.frame(16.0);
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	fn stops(&self, items: &[NodeId]) -> Vec<usize> {
		(0..items.len()).filter(|&i| self.attr(items[i], "tabindex").as_deref() == Some("0")).collect()
	}

	fn focus(&mut self, node: NodeId) {
		self.doc.focus(node);
		self.frame(8.0);
	}

	fn press(&mut self, key: Key) -> NodeId {
		self.key(key);
		self.doc.focused().expect("focus stays in the toolbar")
	}
}

fn buttons(app: &mut App, bar: NodeId, names: &[&str]) -> Vec<NodeId> {
	names.iter().map(|&n| ToolbarButton::new(n).mount(&mut app.doc, bar)).collect()
}

#[test]
fn toolbar_single_tab_stop_and_disabled() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Edit").mount(&mut app.doc, stage);
	let a = ToolbarButton::new("A").disabled(true).mount(&mut app.doc, bar);
	let b = ToolbarButton::new("B").mount(&mut app.doc, bar);
	ToolbarSeparator::new().mount(&mut app.doc, bar);
	let c = ToolbarButton::new("C").mount(&mut app.doc, bar);
	app.frame(16.0);
	let items = [a, b, c];
	assert_eq!(app.stops(&items), [1]);

	app.focus(c);
	assert_eq!(app.stops(&items), [2]);
	// 停靠项被禁用:停靠点移到第一个可用项。
	toolbar::set_disabled(&mut app.doc, c, true);
	assert_eq!(app.stops(&items), [1]);
	toolbar::set_disabled(&mut app.doc, b, true);
	assert_eq!(app.stops(&items), [0usize; 0]);
}

#[test]
fn toolbar_arrow_home_end_loop() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Edit").mount(&mut app.doc, stage);
	let a = ToolbarButton::new("A").mount(&mut app.doc, bar);
	let skipped = ToolbarButton::new("S").disabled(true).mount(&mut app.doc, bar);
	let b = ToolbarButton::new("B").mount(&mut app.doc, bar);
	let c = ToolbarButton::new("C").mount(&mut app.doc, bar);
	app.frame(16.0);
	app.focus(a);
	assert_eq!(app.press(Key::Right), b, "跳过禁用项");
	assert_ne!(b, skipped);
	assert_eq!(app.press(Key::End), c);
	assert_eq!(app.press(Key::Right), a, "首尾相接");
	assert_eq!(app.press(Key::Left), c);
	assert_eq!(app.press(Key::Home), a);
	// 纵向的键在横向工具栏里不动。
	assert_eq!(app.press(Key::Down), a);

	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Edit")
		.orientation(ToolbarOrientation::Vertical)
		.loop_focus(false)
		.mount(&mut app.doc, stage);
	let items = buttons(&mut app, bar, &["A", "B"]);
	app.frame(16.0);
	app.focus(items[0]);
	assert_eq!(app.press(Key::Up), items[0], "不循环时停在端点");
	assert_eq!(app.press(Key::Down), items[1]);
	assert_eq!(app.press(Key::Down), items[1]);
}

#[test]
fn toolbar_rtl_arrows() {
	let mut app = App::new();
	let stage = app.stage();
	app.doc.set_attr(stage, "dir", "rtl");
	let bar = Toolbar::new("Edit").mount(&mut app.doc, stage);
	let items = buttons(&mut app, bar, &["A", "B", "C"]);
	app.frame(16.0);
	app.focus(items[0]);
	assert_eq!(app.press(Key::Left), items[1]);
	assert_eq!(app.press(Key::Right), items[0]);
}

#[test]
fn toolbar_field_and_nested_keep_their_keys() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Edit").mount(&mut app.doc, stage);
	let a = ToolbarButton::new("A").mount(&mut app.doc, bar);
	let field = app.doc.create(Tag::Input);
	app.doc.append(bar, field);
	let inner = Toolbar::new("Inner").mount(&mut app.doc, bar);
	let nested = buttons(&mut app, inner, &["X", "Y"]);
	app.frame(16.0);
	app.focus(field);
	app.key(Key::Left);
	assert_eq!(app.doc.focused(), Some(field));
	app.focus(nested[0]);
	assert_eq!(app.press(Key::Right), nested[1]);
	assert_eq!(app.press(Key::Right), nested[0], "嵌套的工具栏各管各的项");
	// 任何元素都可以加入焦点环。
	let link = app.doc.create(Tag::Button);
	app.doc.append(bar, link);
	toolbar::add_item(&mut app.doc, link);
	app.frame(16.0);
	app.focus(a);
	assert_eq!(app.press(Key::Right), link);
}

#[test]
fn toolbar_toggle_and_groups() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Format").mount(&mut app.doc, stage);
	let asked: Rc<RefCell<Vec<bool>>> = Rc::default();
	let seen = asked.clone();
	let bold = ToolbarToggle::icon("Bold", Dot).mount(&mut app.doc, bar);
	let fixed = ToolbarToggle::new("Fixed")
		.pressed(true)
		.on_pressed_change(move |_, next| seen.borrow_mut().push(next))
		.mount(&mut app.doc, bar);
	let blocked = ToolbarToggle::new("Blocked")
		.on_click(|_, ev| ev.prevent())
		.mount(&mut app.doc, bar);

	let changes: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
	let seen = changes.clone();
	let single = ToolbarGroup::new()
		.kind(ToolbarGroupType::Single)
		.default_value(["left"])
		.on_change(move |_, value| seen.borrow_mut().push(value.to_vec()))
		.mount(&mut app.doc, bar);
	let left = ToolbarToggle::new("Left").value("left").mount(&mut app.doc, single);
	let right = ToolbarToggle::new("Right").value("right").mount(&mut app.doc, single);
	let many =
		ToolbarGroup::new().kind(ToolbarGroupType::Multiple).mount(&mut app.doc, bar);
	let x = ToolbarToggle::new("X").value("x").mount(&mut app.doc, many);
	let y = ToolbarToggle::new("Y").value("y").mount(&mut app.doc, many);
	app.frame(16.0);

	app.click(bold);
	assert_eq!(app.attr(bold, "aria-pressed").as_deref(), Some("true"));
	app.click(bold);
	assert_eq!(app.attr(bold, "aria-pressed").as_deref(), Some("false"));

	app.click(fixed);
	assert_eq!(app.attr(fixed, "aria-pressed").as_deref(), Some("true"), "受控时只回报");
	assert_eq!(*asked.borrow(), [false]);

	app.click(blocked);
	assert!(!toolbar::is_pressed(&app.doc, blocked));

	assert_eq!(app.attr(left, "role").as_deref(), Some("radio"));
	app.click(left);
	assert_eq!(app.attr(left, "aria-checked").as_deref(), Some("true"), "单选组不会清空");
	assert!(changes.borrow().is_empty());
	app.click(right);
	assert_eq!(toolbar::group_value(&app.doc, single), ["right"]);
	assert_eq!(app.attr(left, "aria-checked").as_deref(), Some("false"));

	app.click(x);
	app.click(y);
	app.click(x);
	assert_eq!(toolbar::group_value(&app.doc, many), ["y"]);
}

#[test]
fn toolbar_keyboard_press() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Edit").mount(&mut app.doc, stage);
	let count = Rc::new(RefCell::new(0));
	let seen = count.clone();
	let a = ToolbarButton::new("A")
		.on_click(move |_| *seen.borrow_mut() += 1)
		.mount(&mut app.doc, bar);
	app.frame(16.0);
	app.focus(a);
	app.key(Key::Enter);
	app.key(Key::Space);
	assert_eq!(*count.borrow(), 2);
}

#[test]
fn toolbar_dropdown_trigger_item() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Document").mount(&mut app.doc, stage);
	let a = ToolbarButton::new("Undo").mount(&mut app.doc, bar);
	let menu = DropdownMenu::new().mount(&mut app.doc, bar);
	let export = ToolbarButton::new("Export").mount(&mut app.doc, menu);
	DropdownTrigger::new().attach(&mut app.doc, export);
	DropdownContent::new(|rows| {
		rows.add(MenuItem::new("PDF"));
	})
	.mount(&mut app.doc, menu);
	app.frame(16.0);
	app.focus(a);
	assert_eq!(app.press(Key::Right), export);
	assert_eq!(app.stops(&[a, export]), [1]);
	app.key(Key::Enter);
	app.frame(300.0);
	assert_eq!(app.attr(export, "aria-expanded").as_deref(), Some("true"));
	app.key(Key::Escape);
	app.frame(300.0);
	assert_eq!(app.doc.focused(), Some(export), "关闭后焦点回到触发项");
}

#[test]
fn toolbar_one_highlight_and_pressed_skips_hover() {
	let mut app = App::new();
	let stage = app.stage();
	let bar = Toolbar::new("Format").mount(&mut app.doc, stage);
	let a = ToolbarToggle::new("A").mount(&mut app.doc, bar);
	let pressed = ToolbarToggle::new("B").default_pressed(true).mount(&mut app.doc, bar);
	let c = ToolbarButton::new("C").mount(&mut app.doc, bar);
	app.frame(16.0);
	for node in [a, pressed, c, a, c] {
		let r = app.doc.rect(node).raw();
		app.doc.handle_input(InputEvent::PointerMove {
			x:       r.x + r.w / 2.0,
			y:       r.y + r.h / 2.0,
			pointer: Pointer::MOUSE,
			mods:    Modifiers::default(),
		});
		app.frame(8.0);
		let lit: Vec<NodeId> = [a, pressed, c]
			.into_iter()
			.filter(|&n| app.attr(n, "data-highlighted").is_some())
			.collect();
		assert_eq!(lit, if node == pressed { vec![] } else { vec![node] });
	}
}
