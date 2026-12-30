//! Dialog 的行为测试,场景编号见 `components/dialog/craft.md`。时间全部由这里的时钟推进。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, EventKind, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton,
	PointerType, Tag,
};
use zerx_ui_brayer::{
	Button, DIALOG_SCROLLABLE, DIALOG_SETTINGS, Dialog, DialogClose, DialogContent,
	DialogDescription, DialogFooter, DialogHeader, DialogPosition, DialogSize, DialogTitle,
	DialogTrigger, dialog, kbd, theme,
};

const TOUCH: Pointer = Pointer { kind: PointerType::Touch, id: 7, ..Pointer::MOUSE };

struct App {
	doc: Document,
	now: f64,
}

impl App {
	fn new(width: f32, height: f32) -> Self {
		let mut doc = Document::new();
		doc.set_viewport(width, height, 1.0);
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

	fn div(&mut self, parent: NodeId, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		self.doc.append(parent, node);
		node
	}

	fn tap(&mut self, pointer: Pointer, x: f32, y: f32) {
		let mods = Modifiers::default();
		if pointer.kind != PointerType::Touch {
			self.doc.handle_input(InputEvent::PointerMove { x, y, pointer, mods });
		}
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
		self.frame(8.0);
	}

	fn tap_node(&mut self, pointer: Pointer, node: NodeId) {
		let rect = self.doc.rect(node).raw();
		self.tap(pointer, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
	}

	fn click(&mut self, node: NodeId) {
		self.tap_node(Pointer::MOUSE, node);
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

	fn shown(&self, node: NodeId) -> bool {
		self.doc.attr(node, "hidden").is_none()
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	/// 面板此刻画出来的缩放。
	fn scale(&mut self, node: NodeId) -> f32 {
		self.doc.rect(node).raw().w / self.doc.box_size(node).w
	}

	fn focus_within(&self, node: NodeId) -> bool {
		self.doc.focused().is_some_and(|f| self.doc.inclusive_ancestors(f).any(|n| n == node))
	}
}

struct Fixture {
	dialog:  NodeId,
	trigger: NodeId,
	root:    NodeId,
	scrim:   NodeId,
	panel:   NodeId,
	body:    NodeId,
}

fn mount(app: &mut App, parent: NodeId, root: Dialog, content: DialogContent) -> Fixture {
	let doc = &mut app.doc;
	let dialog = root.mount(doc, parent);
	let trigger = Button::new("Open dialog").mount(doc, dialog);
	DialogTrigger::attach(doc, trigger);
	let body = content.mount(doc, dialog);
	let panel = doc.parent(body).expect("panel");
	let root = doc.parent(panel).expect("root");
	let scrim = doc.children(root)[0];
	app.frame(16.0);
	Fixture { dialog, trigger, root, scrim, panel, body }
}

fn basic(app: &mut App, root: Dialog, content: DialogContent) -> Fixture {
	let parent = app.doc.body();
	mount(app, parent, root, content)
}

/// 在内容里放标题和 Cancel。
fn fill(app: &mut App, fixture: &Fixture) -> (NodeId, NodeId) {
	let doc = &mut app.doc;
	let header = DialogHeader::new().mount(doc, fixture.body);
	DialogTitle::new("Create project").mount(doc, header);
	DialogDescription::new("A project keeps related files together.").mount(doc, header);
	let footer = DialogFooter::new().mount(doc, fixture.body);
	let cancel = DialogClose::new("Cancel").mount(doc, footer);
	app.frame(16.0);
	(header, cancel)
}

fn log() -> (Rc<RefCell<Vec<bool>>>, impl Fn(&mut Document, bool) + 'static) {
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	(log, move |_: &mut Document, open| sink.borrow_mut().push(open))
}

fn open(app: &mut App, fixture: &Fixture) {
	app.click(fixture.trigger);
	app.settle();
	assert!(dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_dismiss_paths() {
	let mut app = App::new(800.0, 600.0);
	let (changes, on_change) = log();
	let fixture = basic(&mut app, Dialog::new().on_open_change(on_change), DialogContent::new());
	let (_, cancel) = fill(&mut app, &fixture);
	let close = *app.doc.children(fixture.panel).last().expect("close button");

	for way in ["escape", "backdrop", "close", "cancel"] {
		changes.borrow_mut().clear();
		open(&mut app, &fixture);
		match way {
			"escape" => app.key(Key::Escape),
			"backdrop" => app.tap(Pointer::MOUSE, 10.0, 10.0),
			"close" => app.click(close),
			_ => app.click(cancel),
		}
		app.settle();
		assert!(!dialog::is_open(&app.doc, fixture.dialog), "{way}");
		assert!(!app.shown(fixture.root), "{way}");
		assert_eq!(*changes.borrow(), [true, false], "{way}");
	}
}

#[test]
fn dialog_touch_backdrop_dismiss() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	open(&mut app, &fixture);
	app.tap(TOUCH, 10.0, 10.0);
	app.settle();
	assert!(!dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_initial_focus() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	let (_, cancel) = fill(&mut app, &fixture);
	open(&mut app, &fixture);
	assert_eq!(app.doc.focused(), Some(cancel));

	let mut app = App::new(800.0, 600.0);
	let fixture =
		basic(&mut app, Dialog::new(), DialogContent::new().show_close_button(false));
	open(&mut app, &fixture);
	assert_eq!(app.doc.focused(), Some(fixture.panel));
}

#[test]
fn dialog_touch_open_focuses_panel() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	app.tap_node(TOUCH, fixture.trigger);
	app.settle();
	assert_eq!(app.doc.focused(), Some(fixture.panel));
}

#[test]
fn dialog_keyboard_only() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(fixture.trigger));
	app.key(Key::Enter);
	app.settle();
	assert!(app.focus_within(fixture.panel));
	for _ in 0..5 {
		app.key(Key::Tab);
		assert!(app.focus_within(fixture.panel), "Tab left the panel");
	}
	for _ in 0..5 {
		app.key_with(Key::Tab, Modifiers { shift: true, ..Modifiers::default() });
		assert!(app.focus_within(fixture.panel), "Shift+Tab left the panel");
	}
	app.key(Key::Escape);
	assert_eq!(app.doc.focused(), Some(fixture.trigger));
}

#[test]
fn dialog_controlled_close_plays_exit() {
	let mut app = App::new(800.0, 600.0);
	let (changes, on_change) = log();
	let root = Dialog::new().open(false).on_open_change(on_change);
	let fixture = basic(&mut app, root, DialogContent::new());
	fill(&mut app, &fixture);
	app.click(fixture.trigger);
	// 受控:只报告,不自己打开。
	assert!(!dialog::is_open(&app.doc, fixture.dialog));
	dialog::set_open(&mut app.doc, fixture.dialog, true);
	app.settle();
	app.key(Key::Escape);
	assert!(dialog::is_open(&app.doc, fixture.dialog));
	assert_eq!(*changes.borrow(), [true, false]);

	dialog::set_open(&mut app.doc, fixture.dialog, false);
	app.run(48.0);
	assert!(app.shown(fixture.panel), "exit was skipped");
	let scale = app.scale(fixture.panel);
	assert!((0.969..0.999).contains(&scale), "scale {scale}");
	app.run(400.0);
	assert!(!app.shown(fixture.root));
}

#[test]
fn dialog_enter_grows_from_097() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	app.click(fixture.trigger);
	let first = app.scale(fixture.panel);
	assert!((0.969..0.99).contains(&first), "first frame {first}");
	app.settle();
	assert!((app.scale(fixture.panel) - 1.0).abs() < 0.001);
}

#[test]
fn dialog_reopen_mid_exit_continuous() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	open(&mut app, &fixture);
	dialog::set_open(&mut app.doc, fixture.dialog, false);
	app.run(56.0);
	let leaving = app.scale(fixture.panel);
	dialog::set_open(&mut app.doc, fixture.dialog, true);
	let mut last = leaving;
	for _ in 0..40 {
		app.frame(8.0);
		let scale = app.scale(fixture.panel);
		assert!((scale - last).abs() < 0.008, "jumped from {last} to {scale}");
		last = scale;
	}
	app.settle();
	assert!(app.shown(fixture.panel));
	assert!((app.scale(fixture.panel) - 1.0).abs() < 0.001);
}

#[test]
fn dialog_rapid_toggle() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	let (_, cancel) = fill(&mut app, &fixture);
	for open in [true, false, true, false, true] {
		dialog::set_open(&mut app.doc, fixture.dialog, open);
		app.frame(20.0);
	}
	app.settle();
	assert!(app.shown(fixture.panel));
	assert_eq!(app.doc.top_layer(), Some(fixture.root));
	assert_eq!(app.doc.focused(), Some(cancel));

	dialog::set_open(&mut app.doc, fixture.dialog, false);
	app.settle();
	assert!(!app.shown(fixture.root));
	assert_eq!(app.doc.top_layer(), None);
}

/// 页面上、对话框之外的一个按钮,记录点击次数。
fn outside_button(app: &mut App) -> (NodeId, Rc<RefCell<u32>>) {
	let count = Rc::new(RefCell::new(0));
	let sink = count.clone();
	let body = app.doc.body();
	let node = Button::new("Outside")
		.on_click(move |_| *sink.borrow_mut() += 1)
		.mount(&mut app.doc, body);
	app.frame(16.0);
	(node, count)
}

#[test]
fn dialog_exit_does_not_block_input() {
	let mut app = App::new(800.0, 600.0);
	let (outside, count) = outside_button(&mut app);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	open(&mut app, &fixture);
	app.key(Key::Escape);
	assert!(app.shown(fixture.panel));
	app.click(outside);
	assert_eq!(*count.borrow(), 1);
}

#[test]
fn dialog_non_modal_leaves_page_live() {
	let mut app = App::new(800.0, 600.0);
	let (outside, count) = outside_button(&mut app);
	let fixture = basic(&mut app, Dialog::new().modal(false), DialogContent::new());
	fill(&mut app, &fixture);
	open(&mut app, &fixture);
	app.click(outside);
	assert_eq!(*count.borrow(), 1);
	assert!(!dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_unmount_releases_lock() {
	let mut app = App::new(800.0, 600.0);
	let (outside, count) = outside_button(&mut app);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	open(&mut app, &fixture);
	app.doc.remove(fixture.dialog);
	app.settle();
	assert_eq!(app.doc.top_layer(), None);
	app.click(outside);
	assert_eq!(*count.borrow(), 1);
}

#[test]
fn dialog_nested_closes_top_only() {
	let mut app = App::new(800.0, 600.0);
	let outer = basic(&mut app, Dialog::new(), DialogContent::new().size(DialogSize::Lg));
	fill(&mut app, &outer);
	let inner = mount(&mut app, outer.body, Dialog::new(), DialogContent::new());
	fill(&mut app, &inner);
	open(&mut app, &outer);
	open(&mut app, &inner);

	app.key(Key::Escape);
	app.settle();
	assert!(!dialog::is_open(&app.doc, inner.dialog));
	assert!(dialog::is_open(&app.doc, outer.dialog));

	open(&mut app, &inner);
	// 内层面板外按下只关内层。
	app.tap(Pointer::MOUSE, 10.0, 10.0);
	app.settle();
	assert!(!dialog::is_open(&app.doc, inner.dialog));
	assert!(dialog::is_open(&app.doc, outer.dialog));
}

#[test]
fn dialog_disabled_trigger() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	zerx_ui_brayer::button::set_disabled(&mut app.doc, fixture.trigger, true);
	app.frame(16.0);
	app.click(fixture.trigger);
	app.settle();
	assert!(!dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_aria_relations() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	let (header, _) = fill(&mut app, &fixture);
	let [title, description] = [0, 1].map(|i| app.doc.children(header)[i]);
	let close = *app.doc.children(fixture.panel).last().expect("close button");

	assert_eq!(app.attr(fixture.panel, "role").as_deref(), Some("dialog"));
	assert_eq!(app.attr(fixture.panel, "aria-labelledby"), app.attr(title, "id"));
	assert_eq!(app.attr(fixture.panel, "aria-describedby"), app.attr(description, "id"));
	assert_eq!(app.attr(close, "aria-label").as_deref(), Some("Close"));
	assert_eq!(app.attr(fixture.trigger, "aria-controls"), app.attr(fixture.panel, "id"));
	assert_eq!(app.attr(fixture.trigger, "aria-expanded").as_deref(), Some("false"));
	open(&mut app, &fixture);
	assert_eq!(app.attr(fixture.trigger, "aria-expanded").as_deref(), Some("true"));
}

#[test]
fn dialog_reduced_motion_no_scale() {
	let mut app = App::new(800.0, 600.0);
	app.doc.set_reduced_motion(true);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	fill(&mut app, &fixture);
	app.click(fixture.trigger);
	for _ in 0..10 {
		app.frame(8.0);
		assert!((app.scale(fixture.panel) - 1.0).abs() < 0.001);
	}
	app.settle();
	app.key(Key::Escape);
	app.run(32.0);
	assert!(app.shown(fixture.panel), "fade was skipped");
	assert!((app.scale(fixture.panel) - 1.0).abs() < 0.001);
	app.run(400.0);
	assert!(!app.shown(fixture.root));
}

#[test]
fn dialog_width_by_size_and_density() {
	for (density, widths) in
		[(theme::Size::Default, [400.0, 540.0, 880.0]), (theme::Size::Compact, [360.0, 480.0, 800.0])]
	{
		for (size, width) in
			[DialogSize::Sm, DialogSize::Lg, DialogSize::Xl].into_iter().zip(widths)
		{
			let mut app = App::new(1200.0, 800.0);
			theme::set_size(&mut app.doc, density);
			let fixture =
				basic(&mut app, Dialog::new().default_open(true), DialogContent::new().size(size));
			app.settle();
			assert_eq!(app.doc.box_size(fixture.panel).w, width);
		}
	}
	// 窄屏左右各留 16px。
	let mut app = App::new(360.0, 640.0);
	let fixture = basic(&mut app, Dialog::new().default_open(true), DialogContent::new());
	app.settle();
	assert_eq!(app.doc.box_size(fixture.panel).w, 328.0);
}

#[test]
fn dialog_position_top_edge_stable() {
	let mut app = App::new(800.0, 600.0);
	let content = DialogContent::new().position(DialogPosition::Top);
	let fixture = basic(&mut app, Dialog::new().default_open(true), content);
	app.settle();
	let before = app.doc.rect(fixture.panel).raw();
	assert!((before.y - 72.0).abs() < 0.5, "top {}", before.y);
	app.div(fixture.body, "height: 120px");
	app.frame(16.0);
	let after = app.doc.rect(fixture.panel).raw();
	assert_eq!(after.y, before.y);
	assert_eq!(after.h, before.h + 120.0);
}

#[test]
fn dialog_close_button_geometry() {
	for dir in ["ltr", "rtl"] {
		let mut app = App::new(800.0, 600.0);
		let root = app.doc.root();
		app.doc.set_attr(root, "dir", dir);
		let fixture = basic(&mut app, Dialog::new().default_open(true), DialogContent::new());
		app.settle();
		let panel = app.doc.rect(fixture.panel).raw();
		let close = *app.doc.children(fixture.panel).last().expect("close button");
		let close = app.doc.rect(close).raw();
		assert_eq!((close.w, close.h), (28.0, 28.0));
		assert!((close.y - panel.y - 12.0).abs() < 0.5);
		let edge = if dir == "rtl" {
			close.x - panel.x
		} else {
			panel.x + panel.w - close.x - close.w
		};
		assert!((edge - 12.0).abs() < 0.5, "{dir}: {edge}");
	}
}

#[test]
fn dialog_contained_non_modal() {
	let mut app = App::new(800.0, 600.0);
	let body = app.doc.body();
	let stage =
		app.div(body, "position: relative; overflow: hidden; width: 420px; height: 320px; margin: 20px");
	let root = Dialog::new().default_open(true).modal(false);
	let fixture = mount(&mut app, stage, root, DialogContent::new().contained(true));
	app.settle();
	assert_eq!(app.doc.rect(fixture.scrim).raw(), app.doc.rect(stage).raw());
	assert_eq!(app.doc.top_layer(), None);
	app.key(Key::Escape);
	app.settle();
	assert!(!dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_form_submit_shortcut() {
	let mut app = App::new(800.0, 600.0);
	let fixture = basic(&mut app, Dialog::new(), DialogContent::new());
	let form = app.div(fixture.body, "display: flex; flex-direction: column");
	let textarea = app.doc.create(Tag::Textarea);
	app.doc.append(form, textarea);
	let submits = Rc::new(RefCell::new(0));
	let (sink, shortcut) = (submits.clone(), kbd::parse_shortcut("mod+enter").expect("shortcut"));
	app.doc.on(form, EventKind::KeyDown, move |_, event| {
		if shortcut.matches(event) {
			event.prevent();
			*sink.borrow_mut() += 1;
		}
	});
	open(&mut app, &fixture);
	assert_eq!(app.doc.focused(), Some(textarea));

	app.key(Key::Enter);
	assert_eq!(*submits.borrow(), 0);
	app.key_with(Key::Enter, Modifiers { primary: true, ..Modifiers::default() });
	assert_eq!(*submits.borrow(), 1);
	assert!(dialog::is_open(&app.doc, fixture.dialog));
}

#[test]
fn dialog_form_fields_scroll() {
	let mut app = App::new(800.0, 500.0);
	let content = DialogContent::new().class(DIALOG_SCROLLABLE);
	let fixture = basic(&mut app, Dialog::new().default_open(true), content);
	let header = DialogHeader::new().mount(&mut app.doc, fixture.body);
	DialogTitle::new("New item").mount(&mut app.doc, header);
	let form = app.div(fixture.body, "");
	app.doc.add_class(form, "zx-dialog-form");
	let fields = dialog::scroll_area(&mut app.doc, form);
	let first = app.div(fields, "height: 48px");
	for _ in 0..20 {
		app.div(fields, "height: 48px");
	}
	let footer = DialogFooter::new().mount(&mut app.doc, fixture.body);
	app.settle();

	assert!(app.doc.box_size(fixture.panel).h <= 436.0);
	let area = app.doc.parent(fields).expect("scroll area");
	assert!(app.doc.max_scroll(area).y > 0.0);
	let before = [header, footer, first].map(|n| app.doc.rect(n).raw().y);
	app.doc.set_scroll(area, 0.0, 100.0);
	app.frame(16.0);
	let after = [header, footer, first].map(|n| app.doc.rect(n).raw().y);
	assert_eq!(after, [before[0], before[1], before[2] - 100.0]);
}

#[test]
fn dialog_settings_narrow() {
	for (width, narrow_screen) in [(1000.0, false), (500.0, true)] {
		let mut app = App::new(width, 700.0);
		let content = DialogContent::new().size(DialogSize::Xl).class(DIALOG_SETTINGS);
		let fixture = basic(&mut app, Dialog::new().default_open(true), content);
		let aside = app.div(fixture.body, "");
		app.doc.add_class(aside, "zx-dialog-settings-aside");
		let narrow = app.doc.create(Tag::Div);
		app.doc.add_class(narrow, "zx-dialog-settings-narrow");
		app.doc.set_text(narrow, "Settings");
		app.doc.append(fixture.body, narrow);
		app.settle();
		assert_eq!(app.doc.box_size(aside).w > 0.0, !narrow_screen);
		assert_eq!(app.doc.box_size(narrow).h > 0.0, narrow_screen);
		assert_eq!(app.doc.box_size(fixture.panel).h, 636.0);
	}
}
