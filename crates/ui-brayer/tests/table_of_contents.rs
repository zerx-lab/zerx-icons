//! Table of Contents 的行为测试,场景编号见 `components/table-of-contents/craft.md`。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::{TableOfContents, TableOfContentsAnchor, TocItem, theme};

const IDS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

struct App {
	doc:      Document,
	now:      f64,
	article:  NodeId,
	nav:      NodeId,
	changes:  Rc<RefCell<Vec<String>>>,
}

impl App {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 600.0, 1.0);
		theme::install(&mut doc);
		let body = doc.body();
		let frame = div(&mut doc, body, "position: relative; width: 600px; height: 300px");
		let article = div(&mut doc, frame, "height: 100%; overflow-y: auto; padding-left: 80px");
		for id in IDS {
			let anchor = TableOfContentsAnchor::new(id).mount(&mut doc, article);
			doc.set_text(anchor, id);
			div(&mut doc, article, "height: 150px");
		}
		let slot = div(
			&mut doc,
			frame,
			"position: absolute; top: 0; bottom: 0; left: 24px; display: flex; align-items: center",
		);
		let changes: Rc<RefCell<Vec<String>>> = Rc::default();
		let seen = changes.clone();
		let nav = TableOfContents::new(IDS.map(|id| TocItem::new(id, format!("Section {id}"))))
			.on_active_change(move |_, id| seen.borrow_mut().push(id.unwrap_or("-").to_owned()))
			.mount(&mut doc, slot)
			.expect("items");
		let mut app = Self { doc, now: 0.0, article, nav, changes };
		app.run(100.0);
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

	fn links(&self) -> Vec<NodeId> {
		let mut found = Vec::new();
		let mut stack = vec![self.nav];
		while let Some(node) = stack.pop() {
			if self.doc.has_class(node, "zx-toc-link") {
				found.push(node);
			}
			stack.extend(self.doc.children(node).iter().rev());
		}
		found
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name).and_then(|v| v.text()).map(|v| v.to_string())
	}

	fn current(&self) -> Option<usize> {
		self.links().iter().position(|&l| self.attr(l, "aria-current").is_some())
	}

	fn open(&self) -> bool {
		self.attr(self.nav, "data-expanded").is_some()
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

	fn press(&mut self, x: f32, y: f32) {
		let (mods, pointer, button) =
			(Modifiers::default(), Pointer::MOUSE, PointerButton::Primary);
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

	fn center(&mut self, node: NodeId) -> (f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x + r.w / 2.0, r.y + r.h / 2.0)
	}
}

fn div(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

#[test]
fn toc_tracks_scroll_and_bottom() {
	let mut app = App::new();
	assert_eq!(app.current(), Some(0));
	// 第三节的顶边到达「容器顶 + 24」。
	let third = app.doc.get_element_by_id("c").unwrap();
	let top = app.doc.rect(third).raw().y - app.doc.rect(app.article).raw().y;
	app.doc.set_scroll(app.article, 0.0, top - 30.0);
	app.doc.scroll_to(app.article, 0.0, top - 24.0, brayer::ui::ScrollBehavior::Instant);
	app.run(64.0);
	assert_eq!(app.current(), Some(2));
	app.doc.scroll_to(app.article, 0.0, 10_000.0, brayer::ui::ScrollBehavior::Instant);
	app.run(64.0);
	assert_eq!(app.current(), Some(5), "滚到底一定是最后一项");
	assert_eq!(*app.changes.borrow(), ["c", "f"]);
}

#[test]
fn toc_hover_intent() {
	let mut app = App::new();
	let (x, y) = app.center(app.nav);
	app.pointer_to(x, y);
	app.run(50.0);
	app.pointer_to(400.0, y);
	app.run(200.0);
	assert!(!app.open(), "只是穿过页边距不打开");
	app.pointer_to(x, y);
	app.run(120.0);
	assert!(app.open());
	app.pointer_to(400.0, y);
	app.run(80.0);
	app.pointer_to(x, y);
	app.run(300.0);
	assert!(app.open(), "150ms 内回来保持打开");
	app.pointer_to(400.0, y);
	app.run(200.0);
	assert!(!app.open());
}

#[test]
fn toc_click_scrolls_selects_and_holds_closed() {
	let mut app = App::new();
	let (x, y) = app.center(app.nav);
	app.pointer_to(x, y);
	app.run(400.0);
	let target = app.links()[3];
	let (tx, ty) = app.center(target);
	app.pointer_to(tx, ty);
	app.press(tx, ty);
	assert!(!app.open(), "点链接后立即收起");
	assert_eq!(app.current(), Some(3));
	app.run(1200.0);
	assert_eq!(*app.changes.borrow(), ["d"], "滚动途中不追踪沿途章节");
	let anchor = app.doc.get_element_by_id("d").unwrap();
	let at = app.doc.rect(anchor).raw().y - app.doc.rect(app.article).raw().y;
	assert!((at - 24.0).abs() <= 1.0, "落点 24px: {at}");

	// 指针仍停在轨道上时不因悬停重新打开。
	let (x, y) = app.center(app.nav);
	app.pointer_to(x, y);
	app.run(300.0);
	assert!(!app.open());
	app.pointer_to(400.0, y);
	app.pointer_to(x, y);
	app.run(150.0);
	assert!(app.open());
}

#[test]
fn toc_keyboard() {
	let mut app = App::new();
	let links = app.links();
	app.key(Key::Tab);
	app.run(50.0);
	assert_eq!(app.doc.focused(), Some(links[0]), "article 不在前面时第一个 Tab 到首个章节");
	assert!(app.open(), "键盘焦点落到链接时展开");
	app.key(Key::Down);
	assert_eq!(app.doc.focused(), Some(links[1]));
	app.key(Key::End);
	assert_eq!(app.doc.focused(), Some(links[5]));
	app.key(Key::Down);
	assert_eq!(app.doc.focused(), Some(links[5]), "端点停住");
	app.key(Key::Escape);
	assert!(!app.open());
	assert_eq!(app.doc.focused(), Some(links[5]));
	app.key(Key::Enter);
	app.run(1200.0);
	assert_eq!(app.current(), Some(5));
	let heading = app.doc.get_element_by_id("f").unwrap();
	assert_eq!(app.doc.focused(), Some(heading), "键盘跳转后焦点交给标题");
}

#[test]
fn toc_outside_press_closes() {
	let mut app = App::new();
	let (x, y) = app.center(app.nav);
	app.press(x, y);
	assert!(app.open(), "点轨道立即展开");
	app.press(500.0, 200.0);
	assert!(!app.open());
}
