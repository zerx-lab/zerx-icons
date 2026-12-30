//! `components/banner/craft.md` 的行为,裸 `Document` 加它自己的时钟。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, Tag,
};
use zerx_ui_brayer::{
	Banner, BannerAction, BannerActions, BannerDescription, BannerTitle, BannerVariant,
	Confirmation, ConfirmationState, banner, theme,
};

struct Stage {
	doc: Document,
	now: f64,
}

impl Stage {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(700.0, 600.0, 1.0);
		theme::install(&mut doc);
		let body = doc.body();
		doc.set_style(body, "margin: 0");
		Self { doc, now: 0.0 }
	}

	fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	/// 按 120Hz 走过 `ms`。
	fn run(&mut self, ms: f64) {
		let end = self.now + ms;
		while self.now < end - 1e-6 {
			self.frame((end - self.now).min(1000.0 / 120.0));
		}
	}

	fn settle(&mut self) {
		self.frame(0.0);
		self.run(900.0);
	}

	fn div(&mut self, parent: NodeId, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		self.doc.append(parent, node);
		node
	}

	fn host(&mut self, style: &str) -> NodeId {
		let body = self.doc.body();
		self.div(body, style)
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

	fn hidden(&self, node: NodeId) -> bool {
		self.doc.attr(node, "hidden").and_then(|v| v.text()).is_some()
	}

	fn button(&mut self, parent: NodeId, text: &str) -> NodeId {
		zerx_ui_brayer::Button::new(text).mount(&mut self.doc, parent)
	}

	/// 页面上一列:横幅、后面的内容,列内有 gap。
	fn column(&mut self, banner: Banner) -> (NodeId, NodeId) {
		let column = self.host("display: flex; flex-direction: column; gap: 12px; width: 560px");
		let node = banner.mount(&mut self.doc, column);
		BannerTitle::new("Scheduled maintenance").mount(&mut self.doc, node);
		let after = self.div(column, "height: 40px");
		self.settle();
		(node, after)
	}
}

#[test]
fn banner_close_moves_content_up_smoothly_and_reopens() {
	for variant in [BannerVariant::Inline, BannerVariant::Fixed] {
		let mut stage = Stage::new();
		let (node, after) = stage.column(Banner::new().variant(variant));
		let full = stage.rect(node).3;
		let open_at = stage.rect(after).1;
		assert_eq!(open_at, full + 12.0, "opens in place on first render");

		banner::set_open(&mut stage.doc, node, false);
		stage.frame(0.0);
		let mut last = open_at;
		let mut sizes = Vec::new();
		for _ in 0..40 {
			stage.frame(1000.0 / 120.0);
			let at = stage.rect(after).1;
			assert!(at <= last + 0.5, "{variant:?} only moves up: {last} -> {at}");
			assert!(last - at < 12.0, "{variant:?} no jump: {last} -> {at}");
			last = at;
			sizes.push(stage.rect(node).3);
		}
		assert!(sizes.iter().any(|&h| h > 1.0 && h < full - 1.0), "{variant:?} {sizes:?}");
		stage.settle();
		assert!(stage.hidden(node), "leaves the layout when the exit ends");
		assert_eq!(stage.rect(after).1, 0.0, "the flex gap goes with it");

		banner::set_open(&mut stage.doc, node, true);
		stage.frame(0.0);
		stage.frame(16.0);
		assert!(stage.rect(after).1 < open_at / 2.0, "grows from nothing");
		stage.settle();
		assert_eq!(stage.rect(after).1, open_at);
	}
}

#[test]
fn banner_interrupted_and_rapid_toggles_end_where_the_last_one_said() {
	let mut stage = Stage::new();
	let (node, after) = stage.column(Banner::new());
	let open_at = stage.rect(after).1;

	banner::set_open(&mut stage.doc, node, false);
	stage.run(80.0);
	let half = stage.rect(after).1;
	banner::set_open(&mut stage.doc, node, true);
	stage.frame(0.0);
	assert!((stage.rect(after).1 - half).abs() < 6.0, "continues from where it was");
	stage.settle();
	assert_eq!(stage.rect(after).1, open_at);
	assert!(!stage.hidden(node));

	for open in [false, true, false] {
		banner::set_open(&mut stage.doc, node, open);
		stage.run(20.0);
	}
	stage.settle();
	assert!(stage.hidden(node));
}

#[test]
fn banner_dismiss_controlled_and_uncontrolled() {
	for controlled in [false, true] {
		let mut stage = Stage::new();
		let log = Rc::new(RefCell::new(Vec::new()));
		let (dismissed, changed) = (log.clone(), log.clone());
		let mut props = Banner::new()
			.dismissible(true)
			.on_dismiss(move |_| dismissed.borrow_mut().push("dismiss"))
			.on_open_change(move |_, open| {
				assert!(!open);
				changed.borrow_mut().push("change");
			});
		if controlled {
			props = props.open(true);
		}
		let (node, _) = stage.column(props);
		let close = stage.part(node, "dismiss").expect("close button");
		stage.click(close);
		stage.settle();
		assert_eq!(*log.borrow(), ["dismiss", "change"]);
		assert_eq!(banner::is_open(&stage.doc, node), controlled);
		assert_eq!(stage.hidden(node), !controlled);
	}
}

#[test]
fn banner_dismiss_moves_focus_to_what_follows() {
	let mut stage = Stage::new();
	let host = stage.host("width: 560px");
	let before = stage.button(host, "Before");
	let node = Banner::new().dismissible(true).mount(&mut stage.doc, host);
	BannerTitle::new("Heads up").mount(&mut stage.doc, node);
	let next = stage.button(host, "Next");
	stage.settle();
	let close = stage.part(node, "dismiss").expect("close button");

	stage.doc.focus(close);
	stage.enter();
	assert_eq!(stage.doc.focused(), Some(next));
	stage.settle();

	stage.doc.remove(next);
	banner::set_open(&mut stage.doc, node, true);
	stage.settle();
	stage.doc.focus(close);
	stage.enter();
	assert_eq!(stage.doc.focused(), Some(before), "or back when nothing follows");
}

#[test]
fn banner_actions_move_below_when_described_or_narrow() {
	let mut stage = Stage::new();
	for (width, described, below) in [(560, false, false), (560, true, true), (320, false, true)] {
		let host = stage.host(&format!("width: {width}px"));
		let node = Banner::new().dismissible(true).mount(&mut stage.doc, host);
		let title = BannerTitle::new("Title").mount(&mut stage.doc, node);
		if described {
			BannerDescription::new("More").mount(&mut stage.doc, node);
		}
		let actions = BannerActions::new().mount(&mut stage.doc, node);
		let primary = BannerAction::new("Go")
			.variant(zerx_ui_brayer::ButtonVariant::Primary)
			.mount(&mut stage.doc, actions);
		let secondary = BannerAction::new("Share").mount(&mut stage.doc, actions);
		stage.settle();

		assert_eq!(stage.rect(actions).1 > stage.rect(title).1 + 10.0, below, "{width} {described}");
		// 同行时最强的贴末端,换到下方后排在最前;Tab 顺序都按书写。
		assert_eq!(stage.rect(primary).0 < stage.rect(secondary).0, below);
		let close = stage.part(node, "dismiss").expect("close button");
		assert_eq!(stage.doc.tab_stops(node), [primary, secondary, close]);
		stage.doc.remove(host);
	}
}

#[test]
fn confirmation_answer_keeps_height_and_announces() {
	let mut stage = Stage::new();
	let host = stage.host("width: 480px");
	let answers = Rc::new(RefCell::new(Vec::new()));
	let approved = answers.clone();
	let node = Confirmation::new("Run cargo build?")
		.description("Compiles the whole workspace.")
		.on_approve(move |_| approved.borrow_mut().push("approve"))
		.mount(&mut stage.doc, host);
	stage.settle();
	let height = stage.rect(node).3;
	let announce = stage.part(node, "announce").expect("live region exists up front");
	assert_eq!(stage.doc.text_content(announce), "");
	let actions = stage.part(node, "actions").expect("actions");
	let approve = stage.doc.tab_stops(actions)[0];
	stage.click(approve);
	assert_eq!(*answers.borrow(), ["approve"]);

	banner::set_confirmation_state(&mut stage.doc, node, ConfirmationState::Approved);
	stage.settle();
	assert!(stage.doc.tab_stops(node).is_empty(), "the buttons are gone");
	assert_eq!(stage.doc.text_content(announce), "Approved");
	assert_eq!(stage.rect(node).3, height);

	banner::set_confirmation_state(&mut stage.doc, node, ConfirmationState::Requested);
	stage.settle();
	assert_eq!(stage.doc.tab_stops(node).len(), 2);
	assert_eq!(stage.doc.text_content(announce), "");
}

#[test]
fn banner_starts_closed_without_space_and_reduced_motion_is_instant() {
	let mut stage = Stage::new();
	stage.doc.reduced_motion = true;
	let (node, after) = stage.column(Banner::new().default_open(false));
	assert!(stage.hidden(node));
	assert_eq!(stage.rect(after).1, 0.0);

	banner::set_open(&mut stage.doc, node, true);
	stage.frame(0.0);
	let at = stage.rect(after).1;
	assert!(at > 40.0, "the row is in place at once: {at}");
	stage.settle();
	assert_eq!(stage.rect(after).1, at);

	banner::set_open(&mut stage.doc, node, false);
	stage.run(200.0);
	assert!(stage.hidden(node));
}
