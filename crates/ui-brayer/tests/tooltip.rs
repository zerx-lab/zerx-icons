//! Tooltip 的行为测试,场景编号见 `components/tooltip/craft.md`。时间全部由这里的时钟推进。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, PointerType,
	Tag, gfx,
};
use zerx_ui_brayer::{
	Button, Dialog, DialogContent, FollowCursor, Tooltip, TooltipGroup, TooltipProvider,
	TooltipSide, button, dialog, theme, tooltip,
};

const TOUCH: Pointer = Pointer { kind: PointerType::Touch, id: 7, ..Pointer::MOUSE };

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

	fn div(&mut self, parent: NodeId, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		self.doc.append(parent, node);
		node
	}

	/// 离窗口边缘够远的一排。
	fn stage(&mut self) -> NodeId {
		let body = self.doc.body();
		self.div(body, "display: flex; gap: 8px; padding: 200px")
	}

	fn button(&mut self, parent: NodeId, text: &str) -> NodeId {
		Button::new(text).mount(&mut self.doc, parent)
	}

	/// 带 tooltip 的按钮。
	fn trigger(&mut self, parent: NodeId, text: &str, tooltip: Tooltip) -> NodeId {
		let node = self.button(parent, text);
		tooltip.attach(&mut self.doc, node);
		self.frame(16.0);
		node
	}

	fn rect(&mut self, node: NodeId) -> gfx::Rect {
		self.doc.rect(node).raw()
	}

	fn pointer_to(&mut self, x: f32, y: f32) {
		let mods = Modifiers::default();
		self.doc.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods });
	}

	fn move_to(&mut self, x: f32, y: f32) {
		self.pointer_to(x, y);
		self.frame(8.0);
	}

	fn hover(&mut self, node: NodeId) {
		let r = self.rect(node);
		self.move_to(r.x + r.w / 2.0, r.y + r.h / 2.0);
	}

	fn leave(&mut self) {
		self.pointer_to(780.0, 580.0);
		self.move_to(781.0, 581.0);
	}

	fn tap(&mut self, pointer: Pointer, node: NodeId) {
		let r = self.rect(node);
		let (x, y, mods) = (r.x + r.w / 2.0, r.y + r.h / 2.0, Modifiers::default());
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

	fn key(&mut self, key: Key) {
		let (mods, physical) = (Modifiers::default(), Physical::default());
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	fn bubbles(&self) -> Vec<NodeId> {
		let body = self.doc.body();
		self
			.doc
			.children(body)
			.iter()
			.copied()
			.filter(|&n| self.doc.has_class(n, "zx-tooltip"))
			.collect()
	}

	fn bubble(&self) -> NodeId {
		let bubbles = self.bubbles();
		assert_eq!(bubbles.len(), 1, "expected one bubble");
		bubbles[0]
	}

	/// 气泡的跟随层、盒子与背景块。
	fn parts(&self, bubble: NodeId) -> (NodeId, NodeId, NodeId) {
		let follow = self.doc.children(bubble)[0];
		let surface = self.doc.children(follow)[0];
		(follow, surface, self.doc.children(surface)[0])
	}

	/// 定位完成、可以看见的气泡。
	fn visible(&self) -> Vec<NodeId> {
		self
			.bubbles()
			.into_iter()
			.filter(|&b| !self.doc.has_class(self.parts(b).1, "zx-tooltip-waiting"))
			.collect()
	}

	/// 逐帧走到 `trigger` 的气泡定位完成,返回它。
	fn placed(&mut self, trigger: NodeId) -> NodeId {
		for _ in 0..80 {
			let described = self.attr(trigger, "aria-describedby");
			if let Some(bubble) =
				self.visible().into_iter().find(|&b| self.attr(b, "id") == described)
			{
				return bubble;
			}
			self.frame(4.0);
		}
		panic!("bubble never appeared");
	}

	fn is_open(&self, trigger: NodeId) -> bool {
		tooltip::is_open(&self.doc, trigger)
	}
}

#[test]
fn tooltip_open_delay() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	app.doc.set_attr(save, "aria-describedby", "hint");
	app.hover(save);
	app.run(150.0);
	assert!(app.bubbles().is_empty());
	app.run(100.0);
	let bubble = app.bubble();
	assert_eq!(app.doc.text_content(bubble), "Save changes");
	assert_eq!(app.attr(bubble, "role").as_deref(), Some("tooltip"));
	let id = app.attr(bubble, "id").expect("id");
	assert_eq!(app.attr(save, "aria-describedby"), Some(format!("hint {id}")));
	app.leave();
	app.run(400.0);
	assert_eq!(app.attr(save, "aria-describedby").as_deref(), Some("hint"));
}

#[test]
fn tooltip_side_offset_flip() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(400.0);
	let (t, bubble) = (app.rect(save), app.bubble());
	let b = app.rect(bubble);
	assert_eq!(b.h, 24.0);
	assert!((t.y - (b.y + b.h) - 8.0).abs() < 0.6, "gap {}", t.y - b.y - b.h);
	assert!((b.x + b.w / 2.0 - (t.x + t.w / 2.0)).abs() < 1.0);

	// 贴着窗口上沿时翻到下面。
	let mut app = App::new();
	let body = app.doc.body();
	let save = app.trigger(body, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(400.0);
	let (t, bubble) = (app.rect(save), app.bubble());
	let b = app.rect(bubble);
	assert!(b.y >= t.y + t.h + 7.0, "not flipped: {} / {}", b.y, t.y + t.h);
}

#[test]
fn tooltip_close_paths() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	for way in ["leave", "press", "escape"] {
		app.leave();
		app.hover(save);
		app.run(400.0);
		assert!(app.is_open(save), "{way}");
		match way {
			"leave" => app.leave(),
			"press" => app.tap(Pointer::MOUSE, save),
			_ => app.key(Key::Escape),
		}
		app.run(400.0);
		assert!(app.bubbles().is_empty(), "{way}");
		assert_eq!(app.attr(save, "aria-describedby"), None, "{way}");
	}
}

#[test]
fn tooltip_skip_delay_window() {
	for shared in [true, false] {
		let mut app = App::new();
		let stage = app.stage();
		let parent = if shared {
			TooltipProvider::new().mount(&mut app.doc, stage)
		} else {
			stage
		};
		let first = app.trigger(parent, "First", Tooltip::new("First"));
		let second = app.trigger(parent, "Second", Tooltip::new("Second"));
		app.hover(first);
		app.run(400.0);
		app.leave();
		app.run(100.0);
		app.hover(second);
		assert_eq!(app.is_open(second), shared);

		// 超过 300ms 重新等。
		app.leave();
		app.run(500.0);
		app.hover(first);
		assert!(!app.is_open(first));
	}
}

#[test]
fn tooltip_focus_visible_opens_instantly() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	let other = app.button(stage, "Other");
	app.key(Key::Tab);
	assert!(app.is_open(save));
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(other));
	assert!(!app.is_open(save));

	app.tap(Pointer::MOUSE, save);
	app.run(400.0);
	assert!(!app.is_open(save));
}

#[test]
fn tooltip_touch_does_not_open() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	app.tap(TOUCH, save);
	app.run(600.0);
	assert!(app.bubbles().is_empty());
}

#[test]
fn tooltip_disabled_trigger() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	button::set_disabled(&mut app.doc, save, true);
	app.frame(16.0);
	app.hover(save);
	app.run(600.0);
	assert!(app.bubbles().is_empty());
}

#[test]
fn tooltip_controlled_open() {
	let mut app = App::new();
	let stage = app.stage();
	let asked = Rc::new(RefCell::new(Vec::new()));
	let sink = asked.clone();
	let spec = Tooltip::new("Pinned")
		.open(true)
		.on_open_change(move |_, open| sink.borrow_mut().push(open));
	let save = app.trigger(stage, "Save", spec);
	app.run(200.0);
	app.bubble();

	tooltip::set_open(&mut app.doc, save, Some(false));
	app.run(400.0);
	assert!(app.bubbles().is_empty());
	app.hover(save);
	app.run(400.0);
	assert!(app.bubbles().is_empty());
	assert_eq!(*asked.borrow(), [true]);
}

#[test]
fn tooltip_hoverable_toggle() {
	for hoverable in [true, false] {
		let mut app = App::new();
		let stage = app.stage();
		let save = app.trigger(stage, "Save", Tooltip::new("Save changes").hoverable(hoverable));
		app.hover(save);
		app.run(400.0);
		let (t, bubble) = (app.rect(save), app.bubble());
		let b = app.rect(bubble);
		// 穿过 8px 的缝走到气泡上。
		app.move_to(t.x + t.w / 2.0, t.y - 4.0);
		app.move_to(b.x + b.w / 2.0, b.y + b.h / 2.0);
		app.run(400.0);
		assert_eq!(app.is_open(save), hoverable);
		app.leave();
		app.run(400.0);
		assert!(!app.is_open(save));
	}
}

#[test]
fn tooltip_follow_cursor_axis() {
	let mut app = App::new();
	let stage = app.stage();
	let wide =
		app.trigger(stage, "Wide", Tooltip::new("Follows").follow_cursor(FollowCursor::X));
	app.doc.set_style(wide, "width: 300px; height: 40px");
	app.frame(16.0);
	let t = app.rect(wide);
	app.move_to(t.x + 60.0, t.y + 10.0);
	app.run(400.0);
	let (follow, ..) = app.parts(app.bubble());
	let before = app.rect(follow);
	assert!((before.x + before.w / 2.0 - (t.x + 60.0)).abs() < 1.0);
	app.move_to(t.x + 240.0, t.y + 30.0);
	let after = app.rect(follow);
	assert!((after.x + after.w / 2.0 - (t.x + 240.0)).abs() < 1.0, "not immediate");
	assert_eq!(after.y, before.y);
}

/// 从触发器方向长出时,定位后的第一帧还偏着几个像素。
fn entry_offset(reduced: bool) -> f32 {
	let mut app = App::new();
	app.doc.set_reduced_motion(reduced);
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(184.0);
	let bubble = app.placed(save);
	let surface = app.parts(bubble).1;
	let first = app.rect(surface).y;
	app.run(400.0);
	first - app.rect(surface).y
}

#[test]
fn tooltip_enter_offset_by_side() {
	let offset = entry_offset(false);
	assert!((1.0..=4.01).contains(&offset), "offset {offset}");
}

#[test]
fn tooltip_reduced_motion() {
	assert!(entry_offset(true).abs() < 0.01);
}

#[test]
fn tooltip_reenter_mid_exit_continuous() {
	let mut app = App::new();
	let stage = app.stage();
	let provider = TooltipProvider::new().mount(&mut app.doc, stage);
	let save = app.trigger(provider, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(400.0);
	let bubble = app.bubble();
	app.leave();
	app.run(16.0);
	app.hover(save);
	assert_eq!(app.bubble(), bubble);
	app.run(400.0);
	assert_eq!(app.bubble(), bubble);
	assert!(app.is_open(save));
}

#[test]
fn tooltip_shortcut_keeps_height() {
	let mut app = App::new();
	let stage = app.stage();
	let search = app.trigger(stage, "Search", Tooltip::new("Search").shortcut("mod+k"));
	app.hover(search);
	app.run(400.0);
	let bubble = app.bubble();
	assert_eq!(app.rect(bubble).h, 24.0);
	assert!(app.attr(search, "aria-keyshortcuts").is_some_and(|v| v.ends_with("+K")));
}

#[test]
fn tooltip_follows_on_scroll() {
	let mut app = App::new();
	let body = app.doc.body();
	let scroller = app.div(body, "height: 300px; overflow-y: auto");
	let content = app.div(scroller, "padding: 100px; height: 900px");
	let save = app.trigger(content, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(400.0);
	let bubble = app.bubble();
	let before = app.rect(bubble).y;
	app.doc.set_scroll(scroller, 0.0, 10.0);
	app.run(32.0);
	assert!(app.is_open(save));
	assert!((app.rect(bubble).y - (before - 10.0)).abs() < 0.6);
}

#[test]
fn tooltip_unmounts_with_trigger() {
	let mut app = App::new();
	let stage = app.stage();
	let save = app.trigger(stage, "Save", Tooltip::new("Save changes"));
	app.hover(save);
	app.run(400.0);
	app.doc.remove(save);
	app.run(400.0);
	assert!(app.bubbles().is_empty());
}

/// 一排四个共用气泡的按钮。
fn group(app: &mut App, parent: NodeId, side: TooltipSide, style: &str) -> [NodeId; 4] {
	let group = TooltipGroup::new().mount(&mut app.doc, parent);
	let row = app.div(group, style);
	["Copy", "Edit", "Search", "Delete"]
		.map(|label| app.trigger(row, label, Tooltip::new(label).side(side)))
}

const ROW: &str = "display: flex; gap: 4px";

#[test]
fn tooltip_group_glides() {
	let mut app = App::new();
	let stage = app.stage();
	let [copy, edit, ..] = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(copy);
	app.run(400.0);
	let bubble = app.bubble();
	let from = app.rect(bubble);

	app.hover(edit);
	let bubble = app.placed(edit);
	let shape = app.parts(bubble).2;
	// 从旧气泡的位置出发,不从 (0,0) 飞来,也不瞬移。
	assert!((app.rect(shape).x - from.x).abs() < 6.0);
	app.run(400.0);
	assert_eq!(app.bubble(), bubble);
	let (to, drawn) = (app.rect(bubble), app.rect(shape));
	assert!(to.x > from.x + 20.0);
	assert!((drawn.x - to.x).abs() < 0.6 && (drawn.w - to.w).abs() < 0.6);
}

#[test]
fn tooltip_group_glide_continuous_mid_flight() {
	let mut app = App::new();
	let stage = app.stage();
	let [copy, edit, search, _] = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(copy);
	app.run(400.0);
	app.hover(edit);
	let bubble = app.placed(edit);
	let edit_x = app.rect(bubble).x;
	app.run(16.0);
	let shape = app.parts(bubble).2;
	let midway = app.rect(shape).x;
	assert!(midway < edit_x - 1.0, "not mid-flight: {midway} / {edit_x}");
	app.hover(search);
	let bubble = app.placed(search);
	let shape = app.parts(bubble).2;
	let resumed = app.rect(shape).x;
	// 接着当时画到的位置走,不退回起点,也不跳到新目标。
	assert!(
		(midway - 1.0..=edit_x + 1.0).contains(&resumed),
		"jumped from {midway} to {resumed}"
	);
}

#[test]
fn tooltip_group_vertical() {
	let mut app = App::new();
	let stage = app.stage();
	let column = "display: inline-flex; flex-direction: column; gap: 4px";
	let [copy, edit, ..] = group(&mut app, stage, TooltipSide::Right, column);
	app.hover(copy);
	app.run(400.0);
	app.hover(edit);
	app.run(400.0);
	let (t, bubble) = (app.rect(edit), app.bubble());
	let b = app.rect(bubble);
	assert!((b.x - (t.x + t.w) - 8.0).abs() < 0.6);
	assert!((b.y + b.h / 2.0 - (t.y + t.h / 2.0)).abs() < 1.0);
}

#[test]
fn tooltip_group_hold_150() {
	let mut app = App::new();
	let stage = app.stage();
	let [copy, ..] = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(copy);
	app.run(400.0);
	app.leave();
	app.run(100.0);
	let surface = app.parts(app.bubble()).1;
	assert!(!app.doc.has_class(surface, "closing"));
	app.run(300.0);
	assert!(app.bubbles().is_empty());
}

#[test]
fn tooltip_group_pointer_through() {
	let mut app = App::new();
	let stage = app.stage();
	let [copy, ..] = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(copy);
	app.run(400.0);
	let bubble = app.bubble();
	let b = app.rect(bubble);
	app.move_to(b.x + b.w / 2.0, b.y + b.h / 2.0);
	app.run(400.0);
	assert!(app.bubbles().is_empty());
}

#[test]
fn tooltip_sweep_single_bubble() {
	let mut app = App::new();
	let stage = app.stage();
	let triggers = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(triggers[0]);
	app.run(400.0);
	for &trigger in &triggers[1..] {
		app.hover(trigger);
		assert!(app.visible().len() <= 1);
		app.frame(8.0);
		assert!(app.visible().len() <= 1);
	}
	app.run(400.0);
	let bubble = app.bubble();
	assert_eq!(app.attr(triggers[3], "aria-describedby"), app.attr(bubble, "id"));
}

#[test]
fn tooltip_groups_independent() {
	let mut app = App::new();
	let stage = app.stage();
	let [first, ..] = group(&mut app, stage, TooltipSide::Top, ROW);
	let [second, ..] = group(&mut app, stage, TooltipSide::Top, ROW);
	app.hover(first);
	app.run(400.0);
	app.leave();
	app.run(50.0);
	app.hover(second);
	assert!(!app.is_open(second));
	app.run(250.0);
	assert!(app.is_open(second));
}

#[test]
fn tooltip_escape_leaves_dialog_open() {
	let mut app = App::new();
	let body = app.doc.body();
	let root = Dialog::new().default_open(true).mount(&mut app.doc, body);
	let content = DialogContent::new().mount(&mut app.doc, root);
	let save = app.trigger(content, "Save", Tooltip::new("Save changes"));
	app.run(600.0);
	app.hover(save);
	app.run(400.0);
	assert!(app.is_open(save));
	app.key(Key::Escape);
	app.run(400.0);
	assert!(!app.is_open(save));
	assert!(dialog::is_open(&app.doc, root));
	app.key(Key::Escape);
	assert!(!dialog::is_open(&app.doc, root));
}
