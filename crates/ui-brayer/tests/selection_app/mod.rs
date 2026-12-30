//! 选择类组件测试共用的驱动:指针、键盘与时间都从这里给。

#![allow(dead_code)]

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::theme;

pub struct App {
	pub doc:  Document,
	pub host: NodeId,
	now:      f64,
}

impl App {
	pub fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 640.0, 1.0);
		theme::install(&mut doc);
		let host = doc.create(Tag::Div);
		doc.set_style(host, "padding: 48px; width: 384px");
		let body = doc.body();
		doc.append(body, host);
		Self { doc, host, now: 0.0 }
	}

	/// 走一帧,顺序同窗口的 `update`。
	fn frame(&mut self, dt: f64) {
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
		self.run(600.0);
	}

	/// 节点在窗口里的 `(x, y, 宽, 高)`。
	pub fn rect(&mut self, node: NodeId) -> (f32, f32, f32, f32) {
		let rect = self.doc.rect(node).raw();
		(rect.x, rect.y, rect.w, rect.h)
	}

	pub fn center(&mut self, node: NodeId) -> (f32, f32) {
		let (x, y, w, h) = self.rect(node);
		(x + w / 2.0, y + h / 2.0)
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

	pub fn key_with(&mut self, key: Key, mods: Modifiers) {
		let physical = Physical::default();
		self.doc.handle_input(InputEvent::KeyDown { key, mods, repeat: false, physical });
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical });
		self.frame(8.0);
	}

	pub fn key(&mut self, key: Key) {
		self.key_with(key, Modifiers::default());
	}

	pub fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text().map(|t| t.into_owned()))
	}

	/// 按文档顺序找所有带该属性值的节点。
	pub fn all(&self, root: NodeId, name: &str, value: &str) -> Vec<NodeId> {
		let mut found = Vec::new();
		let mut stack = vec![root];
		while let Some(node) = stack.pop() {
			if self.attr(node, name).as_deref() == Some(value) {
				found.push(node);
			}
			stack.extend(self.doc.children(node).iter().rev());
		}
		found
	}

	pub fn roles(&self, root: NodeId, role: &str) -> Vec<NodeId> {
		self.all(root, "role", role)
	}

	pub fn checked(&self, node: NodeId) -> bool {
		self.attr(node, "aria-checked").as_deref() == Some("true")
	}
}
