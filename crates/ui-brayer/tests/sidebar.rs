//! Sidebar 的行为测试,场景编号见 `components/sidebar/craft.md`。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::{
	Glyph, Sidebar, SidebarCallouts, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarInput,
	SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem,
	SidebarMenuSub, SidebarMenuSubButton, SidebarPeek, SidebarProvider, SidebarStatus,
	SidebarTrigger, sidebar, theme, use_sidebar,
};

type Log = Rc<RefCell<Vec<String>>>;

struct App {
	doc:      Document,
	now:      f64,
	root:     NodeId,
	inset:    NodeId,
	trigger:  NodeId,
	input:    NodeId,
	rows:     Vec<NodeId>,
	group:    NodeId,
	action:   NodeId,
	callouts: NodeId,
	log:      Log,
}

/// 行的下标。
const HOME: usize = 0;
const INBOX: usize = 1;
const DISABLED: usize = 2;
const DOCS: usize = 3;
const SUB_A: usize = 4;
const SUB_B: usize = 5;

fn note(log: &Log, text: impl Into<String>) -> impl Fn(&mut Document) + 'static {
	let (log, text) = (log.clone(), text.into());
	move |_| log.borrow_mut().push(text.clone())
}

impl App {
	fn new(provider: impl FnOnce(SidebarProvider) -> SidebarProvider) -> Self {
		Self::sized(800.0, provider)
	}

	fn sized(width: f32, provider: impl FnOnce(SidebarProvider) -> SidebarProvider) -> Self {
		let mut doc = Document::new();
		doc.set_viewport(width, 600.0, 1.0);
		theme::install(&mut doc);
		let body = doc.body();
		let log: Log = Rc::default();
		let seen = log.clone();
		let root = provider(SidebarProvider::new().on_open_change(move |_, open| {
			seen.borrow_mut().push(format!("open {open}"));
		}))
		.mount(&mut doc, body);
		let column = Sidebar::new().mount(&mut doc, root);
		let input = SidebarInput::new().label("Search").mount(&mut doc, column);
		let content = SidebarContent::new().mount(&mut doc, column);
		let group = SidebarGroup::new().collapsible(true).mount(&mut doc, content);
		let label = SidebarGroupLabel::new("Platform").mount(&mut doc, group);
		let menu = SidebarMenu::new().mount(&mut doc, group);
		let mut rows = Vec::new();
		let home = SidebarMenuItem::new().mount(&mut doc, menu);
		rows.push(
			SidebarMenuButton::new("Home")
				.icon(Glyph::Plus)
				.is_active(true)
				.on_click(note(&log, "home"))
				.mount(&mut doc, home),
		);
		let action = SidebarMenuAction::new(Glyph::Dots)
			.label("Options")
			.on_click(note(&log, "options"))
			.mount(&mut doc, home);
		let inbox = SidebarMenuItem::new().mount(&mut doc, menu);
		rows.push(
			SidebarMenuButton::new("Inbox").status(SidebarStatus::Unread).mount(&mut doc, inbox),
		);
		let off = SidebarMenuItem::new().mount(&mut doc, menu);
		rows.push(
			SidebarMenuButton::new("Disabled")
				.disabled(true)
				.on_click(note(&log, "disabled"))
				.mount(&mut doc, off),
		);
		let docs = SidebarMenuItem::new().mount(&mut doc, menu);
		rows.push(SidebarMenuButton::new("Docs").mount(&mut doc, docs));
		let list = SidebarMenuSub::new().mount(&mut doc, docs);
		for name in ["Install", "Deploy"] {
			let item = SidebarMenuItem::new().mount(&mut doc, list);
			rows.push(SidebarMenuSubButton::new(name).mount(&mut doc, item));
		}
		let callouts = SidebarCallouts::new()
			.on_dismiss({
				let log = log.clone();
				move |_, value| log.borrow_mut().push(format!("dismiss {value}"))
			})
			.mount(&mut doc, column);
		for value in ["one", "two"] {
			let card = sidebar::callout(&mut doc, callouts, value);
			let text = doc.create(Tag::Div);
			doc.set_style(text, "height: 40px");
			doc.append(card, text);
			let close = doc.create(Tag::Span);
			doc.add_class(close, "zx-sidebar-callout-close");
			doc.append(card, close);
			zerx_ui_brayer::SidebarGroupAction::new(Glyph::Close)
				.aria_label("Dismiss")
				.mount(&mut doc, close);
		}
		let inset = SidebarInset::new().mount(&mut doc, root);
		let trigger = SidebarTrigger::new().mount(&mut doc, inset);
		assert!(doc.has_class(label, "zx-sidebar-group-label"));
		let mut app = Self {
			doc,
			now: 0.0,
			root,
			inset,
			trigger,
			input,
			rows,
			group: label,
			action,
			callouts,
			log,
		};
		app.run(600.0);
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

	fn pointer_to(&mut self, x: f32, y: f32) {
		self.doc.handle_input(InputEvent::PointerMove {
			x,
			y,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(8.0);
	}

	fn down(&mut self, x: f32, y: f32) {
		self.pointer_to(x, y);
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

	fn key_with(&mut self, key: Key, mods: Modifiers) {
		let physical = Physical::default();
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	fn key(&mut self, key: Key) {
		self.key_with(key, Modifiers::default());
	}

	fn center(&mut self, node: NodeId) -> (f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x + r.w / 2.0, r.y + r.h / 2.0)
	}

	/// 主内容离根左缘的距离,即侧栏实际占的宽度。
	fn inset_x(&mut self) -> f32 {
		self.doc.rect(self.inset).raw().x - self.doc.rect(self.root).raw().x
	}

	fn open(&self) -> bool {
		use_sidebar(&self.doc, self.root).open
	}

	fn peeking(&self) -> bool {
		use_sidebar(&self.doc, self.root).is_peeking
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	fn find(&self, root: NodeId, class: &str) -> Option<NodeId> {
		let mut stack = vec![root];
		while let Some(node) = stack.pop() {
			if self.doc.has_class(node, class) {
				return Some(node);
			}
			stack.extend(self.doc.children(node).iter().rev());
		}
		None
	}

	fn focused_row(&self) -> Option<usize> {
		let focused = self.doc.focused()?;
		self.rows.iter().position(|&r| r == focused)
	}

	fn take_log(&self) -> Vec<String> {
		std::mem::take(&mut self.log.borrow_mut())
	}
}

#[test]
fn sidebar_trigger_reflows_inset_and_reports_changes() {
	let mut app = App::new(|p| p);
	assert_eq!(app.inset_x(), 256.0);
	app.click(app.trigger);
	app.run(800.0);
	assert_eq!(app.inset_x(), 0.0);
	app.click(app.trigger);
	app.run(800.0);
	assert_eq!(app.inset_x(), 256.0);
	assert_eq!(app.take_log(), ["open false", "open true"]);
}

#[test]
fn sidebar_controlled_open_only_reports() {
	let mut app = App::new(|p| p.open(true));
	app.click(app.trigger);
	app.run(600.0);
	assert_eq!(app.take_log(), ["open false"]);
	assert!(app.open(), "受控时由应用决定");
	assert_eq!(app.inset_x(), 256.0);
	sidebar::set_open(&mut app.doc, app.root, false);
	app.run(800.0);
	assert_eq!(app.inset_x(), 0.0);
	assert!(app.take_log().is_empty(), "应用改值不回调");
}

#[test]
fn sidebar_shortcut_guards() {
	let mut app = App::new(|p| p);
	app.key_with(Key::Char('['), Modifiers { primary: true, ..Modifiers::default() });
	app.key_with(Key::Char('['), Modifiers { alt: true, ..Modifiers::default() });
	assert!(app.open(), "带修饰键的不响应");
	app.doc.focus(app.input);
	app.key(Key::Char('['));
	assert!(app.open(), "输入框里打字不开合");
	app.doc.focus(app.trigger);
	app.key(Key::Char('['));
	assert!(!app.open());

	let mut app = App::new(|p| p.shortcut(Some("b")));
	app.key(Key::Char('['));
	assert!(app.open());
	app.key(Key::Char('B'));
	assert!(!app.open(), "不分大小写");

	let mut app = App::new(|p| p.shortcut(None));
	app.key(Key::Char('['));
	assert!(app.open());
}

#[test]
fn sidebar_shortcut_picks_one_provider() {
	let mut app = App::new(|p| p);
	let body = app.doc.body();
	let other = SidebarProvider::new().mount(&mut app.doc, body);
	Sidebar::new().mount(&mut app.doc, other);
	let inset = SidebarInset::new().mount(&mut app.doc, other);
	let trigger = SidebarTrigger::new().mount(&mut app.doc, inset);
	app.run(100.0);
	app.key(Key::Char('['));
	assert!(!app.open());
	assert!(use_sidebar(&app.doc, other).open, "没有焦点时只有最外层的第一个响应");
	app.doc.focus(trigger);
	app.key(Key::Char('['));
	assert!(!use_sidebar(&app.doc, other).open, "焦点所在的那个响应");
	assert!(!app.open());
}

#[test]
fn sidebar_rapid_toggle_ends_on_last_input() {
	let mut app = App::new(|p| p);
	for _ in 0..3 {
		app.key(Key::Char('['));
		app.run(40.0);
	}
	app.run(900.0);
	assert!(!app.open());
	assert_eq!(app.inset_x(), 0.0);
}

#[test]
fn sidebar_rail_click_vs_drag() {
	let mut app = App::new(|p| p);
	let rail = app.find(app.root, "zx-sidebar-rail").expect("rail");
	let (x, y) = app.center(rail);
	app.down(x, y);
	app.pointer_to(x + 2.0, y);
	app.up(x + 2.0, y);
	app.run(900.0);
	assert!(!app.open(), "没超过 4px 是点击");
	app.key(Key::Char('['));
	app.run(900.0);
	app.take_log();

	let (x, y) = app.center(rail);
	app.down(x, y);
	app.pointer_to(x + 40.0, y);
	app.run(32.0);
	assert_eq!(app.inset_x(), 296.0, "拖动贴着指针");
	app.pointer_to(x + 500.0, y);
	app.run(32.0);
	assert_eq!(app.inset_x(), 360.0, "夹在上限");
	app.pointer_to(x - 120.0, y);
	app.run(32.0);
	assert!(app.open(), "还没窄过阈值");
	app.pointer_to(x - 200.0, y);
	app.run(400.0);
	assert!(!app.open(), "窄过阈值预览收起");
	app.pointer_to(x - 20.0, y);
	app.run(600.0);
	assert!(app.open(), "松手前可以反悔");
	app.up(x - 20.0, y);
	app.run(600.0);
	assert!(app.open());
	assert_eq!(app.inset_x(), 236.0);
	assert_eq!(app.take_log(), ["open false", "open true"]);
}

#[test]
fn sidebar_peek_intent_delay_and_geometric_leave() {
	let mut app = App::new(|p| p.default_open(false).peek(SidebarPeek::Hover));
	let edge = app.find(app.root, "zx-sidebar-peek-edge").expect("edge");
	let (x, y) = app.center(edge);
	app.pointer_to(x, y);
	app.run(100.0);
	assert!(!app.peeking(), "停够 150ms 才打开");
	app.run(100.0);
	assert!(app.peeking());
	app.run(600.0);
	app.pointer_to(120.0, 300.0);
	app.run(500.0);
	assert!(app.peeking(), "在浮层里不收");
	app.pointer_to(600.0, 300.0);
	app.run(120.0);
	app.pointer_to(120.0, 300.0);
	app.run(400.0);
	assert!(app.peeking(), "中途回来取消收起");
	app.pointer_to(600.0, 300.0);
	app.run(400.0);
	assert!(!app.peeking());
	assert!(!app.open());
}

#[test]
fn sidebar_peek_dismiss_and_pin() {
	let mut app = App::new(|p| p.default_open(false).peek(SidebarPeek::Click));
	app.click_edge();
	assert!(app.peeking());
	assert_eq!(app.inset_x(), 0.0, "浮层不推挤主内容");
	app.key(Key::Escape);
	assert!(!app.peeking());
	app.run(600.0);
	app.click_edge();
	app.run(400.0);
	app.down(600.0, 300.0);
	app.up(600.0, 300.0);
	assert!(!app.peeking(), "在外面按下收起");
	app.run(600.0);
	app.click_edge();
	app.run(400.0);
	app.key(Key::Char('['));
	app.run(900.0);
	assert!(app.open() && !app.peeking(), "固定展开后浮层清掉");
	assert_eq!(app.inset_x(), 256.0);
}

impl App {
	fn click_edge(&mut self) {
		let edge = self.find(self.root, "zx-sidebar-peek-edge").expect("edge");
		self.click(edge);
	}
}

#[test]
fn sidebar_menu_is_one_tab_stop_and_arrows_skip_disabled() {
	let mut app = App::new(|p| p);
	for (index, &row) in app.rows.clone().iter().enumerate() {
		let stop = app.attr(row, "tabindex");
		assert_eq!(stop.as_deref(), Some(if index == HOME { "0" } else { "-1" }), "行 {index}");
	}
	app.doc.focus(app.rows[INBOX]);
	app.key(Key::Down);
	assert_eq!(app.focused_row(), Some(DOCS), "跳过禁用行");
	app.key(Key::Down);
	assert_eq!(app.focused_row(), Some(SUB_A), "子行在同一条链上");
	app.key(Key::End);
	assert_eq!(app.focused_row(), Some(SUB_B));
	app.key(Key::Down);
	assert_eq!(app.focused_row(), Some(HOME), "首尾循环");

	let list = app.doc.parent(app.rows[SUB_A]).and_then(|item| app.doc.parent(item)).unwrap();
	sidebar::set_sub_open(&mut app.doc, list, false);
	app.run(600.0);
	app.key(Key::End);
	assert_eq!(app.focused_row(), Some(DOCS), "收起的子行不可达");
}

#[test]
fn sidebar_actions_and_disabled_rows_do_not_fire_the_row() {
	let mut app = App::new(|p| p);
	app.click(app.action);
	assert_eq!(app.take_log(), ["options"]);
	app.click(app.rows[DISABLED]);
	assert!(app.take_log().is_empty());
	app.click(app.rows[HOME]);
	assert_eq!(app.take_log(), ["home"]);
}

#[test]
fn sidebar_group_collapses_and_removes_rows_from_the_chain() {
	let mut app = App::new(|p| p);
	let height = app.doc.rect(app.rows[HOME]).raw().h;
	app.click(app.group);
	app.run(800.0);
	assert_eq!(app.attr(app.group, "aria-expanded").as_deref(), Some("false"));
	app.click(app.group);
	app.run(800.0);
	assert_eq!(app.attr(app.group, "aria-expanded").as_deref(), Some("true"));
	assert_eq!(app.doc.rect(app.rows[HOME]).raw().h, height);
}

#[test]
fn sidebar_status_follows_the_current_row() {
	let mut app = App::new(|p| p);
	let row = app.rows[INBOX];
	assert!(app.find(row, "zx-sidebar-sr").is_some(), "未读给读屏文字");
	sidebar::set_status(&mut app.doc, row, SidebarStatus::Active);
	app.run(100.0);
	assert!(app.find(row, "zx-sidebar-sr").is_none());
	assert_eq!(app.attr(row, "aria-current").as_deref(), Some("page"));
	sidebar::set_status(&mut app.doc, row, SidebarStatus::Idle);
	app.run(100.0);
	let dot = app.find(row, "zx-sidebar-dot").expect("dot");
	assert_eq!(app.attr(dot, "data-dot").as_deref(), Some("ring"));
	assert_eq!(app.attr(row, "aria-current"), None);
}

#[test]
fn sidebar_drawer_focus_dismiss_and_breakpoint() {
	let mut app = App::sized(500.0, |p| p);
	assert!(use_sidebar(&app.doc, app.root).is_mobile);
	assert_eq!(app.inset_x(), 0.0);
	app.doc.focus(app.trigger);
	app.key(Key::Enter);
	app.run(600.0);
	assert!(use_sidebar(&app.doc, app.root).open_mobile);
	let drawer = app.find(app.root, "zx-sidebar-drawer").expect("drawer");
	assert_eq!(app.doc.focused(), Some(drawer), "初始焦点在面板自身");
	assert_eq!(app.doc.rect(drawer).raw().w, 288.0);
	assert!(app.find(drawer, "zx-sidebar-card").is_some(), "内容搬进抽屉");
	app.key(Key::Escape);
	app.run(600.0);
	assert!(!use_sidebar(&app.doc, app.root).open_mobile);
	assert_eq!(app.doc.focused(), Some(app.trigger), "焦点归还");
	assert!(app.find(app.root, "zx-sidebar-drawer").is_none());
	assert!(app.open(), "抽屉与桌面开合互不影响");

	app.key(Key::Enter);
	app.run(600.0);
	app.doc.set_viewport(900.0, 600.0, 1.0);
	app.run(800.0);
	assert!(!use_sidebar(&app.doc, app.root).is_mobile);
	assert!(app.find(app.root, "zx-sidebar-drawer").is_none());
	assert_eq!(app.inset_x(), 256.0);
}

#[test]
fn sidebar_callout_stack_promotes_the_next_card() {
	let mut app = App::new(|p| p);
	let height = app.doc.rect(app.callouts).raw().h;
	assert_eq!(height, 52.0, "最前一张的高加露出的 12px");
	let close = app.find(app.callouts, "zx-sidebar-callout-close").expect("close");
	let button = app.doc.children(close)[0];
	app.click(button);
	app.run(600.0);
	assert_eq!(app.take_log(), ["dismiss one"]);
	assert_eq!(app.doc.children(app.callouts).len(), 1);
	assert_eq!(app.doc.rect(app.callouts).raw().h, 40.0);
}

#[test]
#[should_panic(expected = "SidebarProvider")]
fn sidebar_use_sidebar_outside_provider_panics() {
	let doc = Document::new();
	use_sidebar(&doc, doc.body());
}
