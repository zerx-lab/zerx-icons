//! `components/card/craft.md` 的行为,裸 `Document` 加它自己的时钟。

use std::{cell::Cell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, PointerType,
	Tag,
};
use zerx_ui_brayer::{
	Card, CardButton, CardFooter, CardGroup, CardHeader, CardImage, CardOrientation, CardTitle,
	card, theme,
};

const TOUCH: Pointer = Pointer { kind: PointerType::Touch, id: 7, ..Pointer::MOUSE };

struct Stage {
	doc: Document,
	now: f64,
}

type Count = Rc<Cell<u32>>;

fn counter() -> (Count, impl Fn(&mut Document) + 'static) {
	let count = Count::default();
	let own = count.clone();
	(count, move |_: &mut Document| own.set(own.get() + 1))
}

impl Stage {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(700.0, 800.0, 1.0);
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

	fn settle(&mut self) {
		for _ in 0..40 {
			self.frame(16.0);
		}
	}

	/// 页面左上角一个定宽容器。
	fn host(&mut self, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		let body = self.doc.body();
		self.doc.append(body, node);
		node
	}

	fn titled(&mut self, parent: NodeId, card: Card, title: &str) -> NodeId {
		let node = card.mount(&mut self.doc, parent);
		let header = CardHeader::new().mount(&mut self.doc, node);
		CardTitle::new(title).mount(&mut self.doc, header);
		node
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

	fn center(&mut self, node: NodeId) -> (f32, f32) {
		let (x, y, w, h) = self.rect(node);
		(x + w / 2.0, y + h / 2.0)
	}

	fn move_to(&mut self, x: f32, y: f32, pointer: Pointer) {
		self
			.doc
			.handle_input(InputEvent::PointerMove { x, y, pointer, mods: Modifiers::default() });
		self.frame(16.0);
	}

	fn click_at(&mut self, x: f32, y: f32) {
		self.move_to(x, y, Pointer::MOUSE);
		self.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: PointerButton::Primary,
			clicks: 1,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(16.0);
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer: Pointer::MOUSE,
			mods: Modifiers::default(),
		});
		self.frame(16.0);
	}

	fn key(&mut self, key: Key) {
		let (code, unshifted) = key.us_physical();
		self.doc.handle_input(InputEvent::KeyDown {
			key,
			mods: Modifiers::default(),
			repeat: false,
			physical: Physical { code, unshifted },
		});
		let (code, unshifted) = key.us_physical();
		self.doc.handle_input(InputEvent::KeyUp {
			key,
			mods: Modifiers::default(),
			physical: Physical { code, unshifted },
		});
		self.frame(16.0);
	}

	fn has(&self, node: NodeId, name: &str) -> bool {
		self.doc.attr(node, name).and_then(|v| v.text()).is_some()
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name)?.text().map(|v| v.into_owned())
	}

	fn opacity(&self, node: NodeId) -> f32 {
		self
			.doc
			.node(node)
			.style()
			.computed
			.number(brayer::ui::css::Property::Opacity)
			.expect("opacity is a number")
	}
}

#[test]
fn card_overlay_and_footer_buttons_click_apart_and_tab_in_order() {
	let mut stage = Stage::new();
	let host = stage.host("width: 320px");
	let (opened, open) = counter();
	let (started, start) = counter();
	let (dismissed, dismiss) = counter();
	let node = stage.titled(
		host,
		Card::new().on_click(open).dismissible(true).on_dismiss(dismiss),
		"Spring motion",
	);
	let footer = CardFooter::new().mount(&mut stage.doc, node);
	let button = CardButton::new("Start")
		.on_click(start)
		.mount(&mut stage.doc, footer);
	stage.settle();
	let overlay = stage.part(node, "overlay").expect("clickable");
	let close = stage.part(node, "dismiss").expect("dismissible");
	assert!(stage.attr(overlay, "aria-labelledby").is_some(), "named by the title");

	let title = stage.part(node, "title").expect("title");
	let (x, y) = stage.center(title);
	stage.click_at(x, y);
	assert_eq!((opened.get(), started.get()), (1, 0), "the text clicks through");
	let (x, y) = stage.center(button);
	stage.click_at(x, y);
	assert_eq!((opened.get(), started.get()), (1, 1), "a button does not open the card");

	stage.doc.blur();
	let order = stage.doc.tab_stops(stage.doc.root());
	assert_eq!(order, [overlay, button, close]);
	stage.doc.focus(overlay);
	stage.key(Key::Enter);
	stage.key(Key::Space);
	assert_eq!(opened.get(), 3);

	stage.doc.focus(close);
	stage.key(Key::Enter);
	assert_eq!(dismissed.get(), 1);
	assert!(stage.doc.contains(node), "removing the card is up to the caller");
}

#[test]
fn card_dismiss_hidden_until_hover_and_does_not_swallow_clicks() {
	let mut stage = Stage::new();
	let host = stage.host("width: 320px; padding: 20px");
	let (opened, open) = counter();
	let (dismissed, dismiss) = counter();
	let node = stage.titled(
		host,
		Card::new().on_click(open).dismissible(true).on_dismiss(dismiss),
		"Spring motion",
	);
	stage.settle();
	let close = stage.part(node, "dismiss").expect("dismiss");
	assert_eq!(stage.opacity(close), 0.0);

	// 触摸落在看不见的 ✕ 上:点的是卡片。
	let (x, y) = stage.center(close);
	stage.doc.handle_input(InputEvent::PointerDown {
		x,
		y,
		button: PointerButton::Primary,
		clicks: 1,
		pointer: TOUCH,
		mods: Modifiers::default(),
	});
	stage.doc.handle_input(InputEvent::PointerUp {
		x,
		y,
		button: PointerButton::Primary,
		pointer: TOUCH,
		mods: Modifiers::default(),
	});
	stage.settle();
	assert_eq!((opened.get(), dismissed.get()), (1, 0));

	stage.doc.blur();
	stage.move_to(x, y, Pointer::MOUSE);
	stage.settle();
	assert_eq!(stage.opacity(close), 1.0, "hover reveals it");
	stage.click_at(x, y);
	assert_eq!((opened.get(), dismissed.get()), (1, 1));
}

#[test]
fn card_disabled_cannot_be_clicked_focused_or_lit() {
	let mut stage = Stage::new();
	let host = stage.host("width: 320px");
	let group = CardGroup::new().mount(&mut stage.doc, host);
	let (opened, open) = counter();
	let node = stage.titled(group, Card::new().on_click(open).disabled(true), "Off");
	stage.settle();
	assert_eq!(stage.part(node, "overlay"), None);
	assert!(stage.doc.tab_stops(stage.doc.root()).is_empty());
	let (x, y) = stage.center(node);
	stage.click_at(x, y);
	assert_eq!(opened.get(), 0);
	assert!(!stage.has(node, "data-highlighted"));
}

#[test]
fn card_highlight_follows_pointer_over_clickable_cards_only() {
	let mut stage = Stage::new();
	let host = stage.host("width: 400px");
	let group = CardGroup::new().columns(2).mount(&mut stage.doc, host);
	let first = stage.titled(group, Card::new().on_click(|_| {}), "One");
	let plain = stage.titled(group, Card::new(), "Two");
	let third = stage.titled(group, Card::new().on_click(|_| {}).selected(true), "Three");
	stage.settle();

	// 键盘焦点不点亮。
	let overlay = stage.part(first, "overlay").expect("overlay");
	stage.doc.focus(overlay);
	stage.settle();
	assert!(!stage.has(first, "data-highlighted"));

	let (x, y) = stage.center(first);
	stage.move_to(x, y, Pointer::MOUSE);
	assert!(stage.has(first, "data-highlighted"));
	let (x, y) = stage.center(plain);
	stage.move_to(x, y, Pointer::MOUSE);
	assert!(!stage.has(first, "data-highlighted") && !stage.has(plain, "data-highlighted"));
	// 选中的卡照样悬停。
	let (x, y) = stage.center(third);
	stage.move_to(x, y, Pointer::MOUSE);
	assert!(stage.has(third, "data-highlighted"));

	stage.move_to(600.0, 700.0, Pointer::MOUSE);
	let (x, y) = stage.center(first);
	stage.move_to(x, y, TOUCH);
	assert!(!stage.has(first, "data-highlighted"), "touch never hovers");
}

#[test]
fn card_dividers_hide_around_lit_and_selected() {
	let mut stage = Stage::new();
	let host = stage.host("width: 400px");
	let group = CardGroup::new().columns(2).mount(&mut stage.doc, host);
	let cards: Vec<NodeId> = (0..5)
		.map(|i| stage.titled(group, Card::new().on_click(|_| {}), &format!("Card {i}")))
		.collect();
	stage.settle();
	let lines = |stage: &Stage| -> Vec<(bool, bool)> {
		cards
			.iter()
			.map(|&c| (stage.has(c, "data-divider-bottom"), stage.has(c, "data-divider-end")))
			.collect()
	};
	// 非末行画下线,非末列画右线;最后一行只有一张,右边是空位。
	let at_rest = [(true, true), (true, false), (true, true), (true, false), (false, false)];
	assert_eq!(lines(&stage), at_rest);

	card::set_selected(&mut stage.doc, cards[3], true);
	stage.settle();
	assert_eq!(lines(&stage), [
		(true, true),
		(false, false),
		(true, false),
		(false, false),
		(false, false),
	]);
	card::set_selected(&mut stage.doc, cards[3], false);
	stage.settle();

	let (x, y) = stage.center(cards[0]);
	stage.move_to(x, y, Pointer::MOUSE);
	assert_eq!(lines(&stage)[0], (false, false));
	stage.move_to(600.0, 700.0, Pointer::MOUSE);
	assert_eq!(lines(&stage), at_rest);

	// 删掉一张后按新的位置重画。
	stage.doc.remove(cards[4]);
	stage.settle();
	assert_eq!(lines(&stage)[2], (false, true));
}

#[test]
fn card_selection_keeps_layout_and_announces_pressed() {
	let mut stage = Stage::new();
	let host = stage.host("width: 400px");
	let group = CardGroup::new()
		.orientation(CardOrientation::Inline)
		.mount(&mut stage.doc, host);
	let node = stage.titled(group, Card::new().label("Pick").on_click(|_| {}), "Pick me");
	stage.settle();
	let title = stage.part(node, "title").expect("title");
	let overlay = stage.part(node, "overlay").expect("overlay");
	let before = stage.rect(title);
	assert_eq!(stage.attr(overlay, "aria-pressed"), None);

	card::set_selected(&mut stage.doc, node, true);
	stage.settle();
	assert_eq!(stage.attr(overlay, "aria-pressed").as_deref(), Some("true"));
	assert_eq!(stage.rect(title), before, "the bold title takes no extra room");
}

#[test]
fn card_image_places_and_mirrors() {
	let mut stage = Stage::new();
	for (dir, image_left) in [("ltr", true), ("rtl", false)] {
		let host = stage.host("width: 400px");
		stage.doc.set_attr(host, "dir", dir);
		let stacked = Card::new().mount(&mut stage.doc, host);
		let banner = CardImage::new("data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'/>")
			.mount(&mut stage.doc, stacked);
		let group = CardGroup::new()
			.orientation(CardOrientation::Inline)
			.mount(&mut stage.doc, host);
		let row = Card::new().mount(&mut stage.doc, group);
		let square = CardImage::new("x.png").mount(&mut stage.doc, row);
		let header = CardHeader::new().mount(&mut stage.doc, row);
		CardTitle::new("Beside").mount(&mut stage.doc, header);
		stage.settle();

		let (_, _, w, h) = stage.rect(banner);
		assert!((h - w * 9.0 / 16.0).abs() < 1.0, "16:9, got {w}x{h}");
		let (ix, _, iw, ih) = stage.rect(square);
		assert_eq!((iw, ih), (160.0, 160.0));
		assert_eq!(ix < stage.rect(header).0, image_left, "{dir}");
		stage.doc.remove(host);
	}
}
