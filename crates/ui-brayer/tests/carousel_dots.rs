//! `components/carousel-dots/craft.md` 的行为,裸 `Document` 加它自己的时钟。

use std::{cell::RefCell, rc::Rc, time::Duration};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::{Autoplay, CarouselDots, carousel_dots, theme};

struct Stage {
	doc: Document,
	now: f64,
}

type Log = Rc<RefCell<Vec<usize>>>;

impl Stage {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(400.0, 300.0, 1.0);
		theme::install(&mut doc);
		Self { doc, now: 0.0 }
	}

	fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	/// 按每帧 20ms 走过 `ms`。
	fn run(&mut self, ms: f64) {
		let end = self.now + ms;
		while self.now < end - 1e-6 {
			self.frame((end - self.now).min(20.0));
		}
	}

	fn mount(&mut self, dots: CarouselDots) -> (NodeId, Log) {
		let log = Log::default();
		let own = log.clone();
		let row = self.doc.create(Tag::Div);
		self.doc.set_style(row, "display: flex; padding: 20px");
		let body = self.doc.body();
		self.doc.append(body, row);
		let node = dots
			.on_value_change(move |_, index| own.borrow_mut().push(index))
			.mount(&mut self.doc, row);
		self.frame(0.0);
		(node, log)
	}

	fn dots(&self, root: NodeId) -> Vec<NodeId> {
		self
			.doc
			.query_all_in(root, "[data-part='dot']")
			.expect("selector parses")
			.to_vec()
	}

	fn part(&self, root: NodeId, name: &str) -> Option<NodeId> {
		self
			.doc
			.query_all_in(root, &format!("[data-part='{name}']"))
			.expect("selector parses")
			.first()
			.copied()
	}

	fn rect(&mut self, node: NodeId) -> (f32, f32, f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x, r.y, r.w, r.h)
	}

	/// 填充条露在当前胶囊里的那一段:(起点, 终点),相对胶囊左缘。
	fn shown(&mut self, root: NodeId) -> (f32, f32) {
		let fill = self.part(root, "fill").expect("fill");
		let track = self.doc.parent(fill).expect("track");
		let (x, _, w, _) = self.rect(track);
		let (fx, _, fw, _) = self.rect(fill);
		((fx - x).max(0.0).round(), (fx + fw - x).min(w).round())
	}

	fn click(&mut self, node: NodeId) {
		let (x, y, w, h) = self.rect(node);
		let (x, y) = (x + w / 2.0, y + h / 2.0);
		let mods = Modifiers::default();
		self
			.doc
			.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods });
		self.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: PointerButton::Primary,
			clicks: 1,
			pointer: Pointer::MOUSE,
			mods,
		});
		self.frame(0.0);
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer: Pointer::MOUSE,
			mods,
		});
		self.frame(0.0);
	}

	fn enter(&mut self) {
		let (code, unshifted) = Key::Enter.us_physical();
		self.doc.handle_input(InputEvent::KeyDown {
			key:      Key::Enter,
			mods:     Modifiers::default(),
			repeat:   false,
			physical: Physical { code, unshifted },
		});
		self.doc.handle_input(InputEvent::KeyUp {
			key:      Key::Enter,
			mods:     Modifiers::default(),
			physical: Physical { code, unshifted },
		});
		self.frame(0.0);
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name)?.text().map(|v| v.into_owned())
	}

	/// 带 `aria-current` 的点。
	fn current(&self, root: NodeId) -> Vec<usize> {
		self
			.dots(root)
			.iter()
			.enumerate()
			.filter(|&(_, &dot)| self.attr(dot, "aria-current").is_some())
			.map(|(i, _)| i)
			.collect()
	}
}

#[test]
fn carousel_dots_click_and_keyboard_select() {
	for controlled in [false, true] {
		let mut stage = Stage::new();
		let mut props = CarouselDots::new(4);
		if controlled {
			props = props.value(0);
		}
		let (node, log) = stage.mount(props);
		let dots = stage.dots(node);
		assert_eq!(stage.attr(dots[1], "aria-label").as_deref(), Some("Go to slide 2"));
		assert_eq!(stage.doc.tab_stops(node), dots);

		stage.click(dots[2]);
		stage.doc.focus(dots[3]);
		stage.enter();
		// 点当前点也回调。
		stage.click(dots[3]);
		assert_eq!(*log.borrow(), [2, 3, 3]);
		assert_eq!(stage.current(node), [if controlled { 0 } else { 3 }]);

		carousel_dots::set_value(&mut stage.doc, node, 1);
		stage.run(400.0);
		assert_eq!(stage.current(node), [1]);
		let widths: Vec<f32> = dots.iter().map(|&d| stage.rect(d).2).collect();
		assert_eq!(widths, [18.0, 36.0, 18.0, 18.0]);
	}
}

#[test]
fn carousel_dots_autoplay_advances_pauses_and_stops() {
	let mut stage = Stage::new();
	let autoplay = Autoplay { duration: Duration::from_millis(1000), looping: false, paused: false };
	let (node, log) = stage.mount(CarouselDots::new(3).autoplay(autoplay));
	assert_eq!(stage.shown(node), (0.0, 6.0), "starts as one dot inside the pill");

	stage.run(500.0);
	let half = stage.shown(node).1;
	assert!(half > 12.0 && half < 18.0, "{half}");
	carousel_dots::set_paused(&mut stage.doc, node, true);
	stage.run(2000.0);
	assert_eq!(stage.shown(node).1, half, "paused holds");
	carousel_dots::set_paused(&mut stage.doc, node, false);
	// 卡顿的一帧不计时。
	stage.frame(5000.0);
	assert!(log.borrow().is_empty());

	stage.run(600.0);
	assert_eq!(*log.borrow(), [1]);
	assert_eq!(stage.current(node), [1]);
	stage.run(3000.0);
	assert_eq!(*log.borrow(), [1, 2]);
	assert_eq!(stage.shown(node), (0.0, 24.0), "the last slide stays full");
}

#[test]
fn carousel_dots_autoplay_asks_a_controlling_owner_once_per_slide() {
	let mut stage = Stage::new();
	let autoplay = Autoplay { duration: Duration::from_millis(200), ..Autoplay::default() };
	let (node, log) = stage.mount(CarouselDots::new(2).value(1).autoplay(autoplay));
	stage.run(1000.0);
	assert_eq!(*log.borrow(), [0]);
	carousel_dots::set_value(&mut stage.doc, node, 0);
	stage.run(1000.0);
	assert_eq!(*log.borrow(), [0, 1]);
}

#[test]
fn carousel_dots_reduced_motion_never_turns_the_page() {
	let mut stage = Stage::new();
	stage.doc.reduced_motion = true;
	let (node, log) = stage.mount(CarouselDots::new(3).autoplay(Autoplay::default()));
	stage.run(8000.0);
	assert!(log.borrow().is_empty());
	assert_eq!(stage.shown(node), (0.0, 6.0));
}

#[test]
fn carousel_dots_progress_fills_from_the_start_edge() {
	let mut stage = Stage::new();
	for (dir, empty, full) in [("ltr", (0.0, 6.0), (0.0, 24.0)), ("rtl", (18.0, 24.0), (0.0, 24.0))] {
		let (node, log) = stage.mount(CarouselDots::new(3).progress(-1.0).autoplay(Autoplay::default()));
		let row = stage.doc.parent(node).expect("row");
		stage.doc.set_attr(row, "dir", dir);
		stage.run(400.0);
		assert_eq!(stage.shown(node), empty, "{dir}");
		carousel_dots::set_progress(&mut stage.doc, node, Some(2.0));
		stage.run(4000.0);
		assert_eq!(stage.shown(node), full, "{dir}");
		assert!(log.borrow().is_empty(), "outside progress stops the clock");
		let dots = stage.dots(node);
		assert_eq!(stage.rect(dots[0]).0 < stage.rect(dots[1]).0, dir == "ltr");
		stage.doc.remove(row);
	}
}

#[test]
fn carousel_dots_edge_counts_and_highlight() {
	let mut stage = Stage::new();
	let (empty, _) = stage.mount(CarouselDots::new(0).autoplay(Autoplay::default()));
	assert!(stage.dots(empty).is_empty());
	let (outside, log) = stage.mount(CarouselDots::new(2).value(5).autoplay(Autoplay::default()));
	stage.run(8000.0);
	assert!(stage.current(outside).is_empty() && log.borrow().is_empty());

	// 按钮之间无缝,指针横穿时高亮从不熄灭。
	let dots = stage.dots(outside);
	let (x, y, _, h) = stage.rect(dots[0]);
	for step in 1..35 {
		stage.doc.handle_input(InputEvent::PointerMove {
			x:       x + step as f32,
			y:       y + h / 2.0,
			pointer: Pointer::MOUSE,
			mods:    Modifiers::default(),
		});
		stage.frame(8.0);
		assert!(
			dots.iter().any(|&d| stage.attr(d, "data-highlighted").is_some()),
			"dark at {step}"
		);
	}
}
