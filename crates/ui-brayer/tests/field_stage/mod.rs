//! 输入类组件测试的公共台子:裸 `Document` 加它自己的时钟,事件走真实的命中测试。

#![allow(dead_code, reason = "每个测试文件只用到一部分")]

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::theme;

pub struct App {
	pub doc: Document,
	now:     f64,
}

impl App {
	pub fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 640.0, 1.0);
		theme::install(&mut doc);
		let mut app = Self { doc, now: 0.0 };
		app.frame(0.0);
		app
	}

	/// 走一帧,顺序同窗口的 `update`。
	pub fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	pub fn run(&mut self, ms: f64) {
		let end = self.now + ms;
		while self.now < end - 1e-6 {
			self.frame((end - self.now).min(8.0));
		}
	}

	pub fn settle(&mut self) {
		self.run(400.0);
	}

	/// 装示例用的容器。
	pub fn host(&mut self) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, "padding: 16px; width: 320px");
		let body = self.doc.body();
		self.doc.append(body, node);
		node
	}

	pub fn center(&mut self, node: NodeId) -> (f32, f32) {
		let rect = self.doc.rect(node).raw();
		(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
	}

	pub fn height(&mut self, node: NodeId) -> f32 {
		self.doc.rect(node).raw().h
	}

	pub fn move_to(&mut self, x: f32, y: f32) {
		let mods = Modifiers::default();
		self.doc.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods });
		self.frame(8.0);
	}

	pub fn down(&mut self, x: f32, y: f32) {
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

	pub fn up(&mut self, x: f32, y: f32) {
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(8.0);
	}

	pub fn click(&mut self, node: NodeId) {
		let (x, y) = self.center(node);
		self.down(x, y);
		self.up(x, y);
	}

	pub fn key(&mut self, key: Key) {
		self.key_with(key, Modifiers::default());
	}

	pub fn key_with(&mut self, key: Key, mods: Modifiers) {
		let physical = Physical::default();
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	/// 给聚焦的文本框提交一段文字。
	pub fn type_text(&mut self, text: &str) {
		self.doc.handle_input(InputEvent::Text(text.to_owned()));
		self.frame(8.0);
	}

	pub fn input(&mut self, event: InputEvent) {
		self.doc.handle_input(event);
		self.frame(8.0);
	}

	pub fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self
			.doc
			.attr(node, name)
			.and_then(|v| v.text().map(|t| t.into_owned()))
	}

	pub fn all(&self, root: NodeId, selector: &str) -> Vec<NodeId> {
		self.doc.query_all_in(root, selector).expect("selector parses")
	}

	pub fn one(&self, root: NodeId, selector: &str) -> NodeId {
		let found = self.all(root, selector);
		assert_eq!(found.len(), 1, "{selector}");
		found[0]
	}

	/// `aria-describedby` 指向的各元素的文字。
	pub fn description(&self, node: NodeId) -> Vec<String> {
		self
			.attr(node, "aria-describedby")
			.unwrap_or_default()
			.split_whitespace()
			.map(|id| {
				let target = self.doc.get_element_by_id(id).expect("described element exists");
				self.doc.text_content(target)
			})
			.collect()
	}
}
