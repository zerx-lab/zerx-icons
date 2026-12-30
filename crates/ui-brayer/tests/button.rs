//! `components/button/craft.md` 的行为,裸 `Document` 加它自己的时钟。

use std::{cell::Cell, rc::Rc};

use brayer::{
	base::LinkOpen,
	ui::{
		Document, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton, PointerType,
		Tag,
		css::{Length, Property, Value},
	},
};
use zerx_ui_brayer::{Button, ButtonSize, ButtonVariant, Glyph, button, theme};

const TOUCH: Pointer = Pointer { kind: PointerType::Touch, id: 7, ..Pointer::MOUSE };

struct Stage {
	doc: Document,
	now: f64,
}

impl Stage {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(600.0, 600.0, 1.0);
		theme::install(&mut doc);
		Self { doc, now: 0.0 }
	}

	/// 走一帧,顺序同窗口的 `update`。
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
		self.run(600.0);
	}

	fn div(&mut self, parent: NodeId, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		self.doc.append(parent, node);
		node
	}

	/// 装在一个左上角的弹性行里,按钮按内容定宽。
	fn mount(&mut self, button: Button) -> NodeId {
		let body = self.doc.body();
		let row = self.div(body, "display: flex; align-items: flex-start; padding: 20px");
		self.mount_in(row, button)
	}

	fn mount_in(&mut self, parent: NodeId, button: Button) -> NodeId {
		let node = button.mount(&mut self.doc, parent);
		self.settle();
		node
	}

	fn part(&self, root: NodeId, name: &str) -> NodeId {
		self
			.doc
			.query_all_in(root, &format!("[data-part='{name}']"))
			.expect("selector parses")
			.first()
			.copied()
			.unwrap_or_else(|| panic!("no part {name}"))
	}

	fn has_part(&self, root: NodeId, name: &str) -> bool {
		!self
			.doc
			.query_all_in(root, &format!("[data-part='{name}']"))
			.expect("selector parses")
			.is_empty()
	}

	/// `(x, y, 宽, 高)`。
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
	}

	fn down_at(&mut self, x: f32, y: f32, pointer: Pointer) {
		self.move_to(x, y, pointer);
		self.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: PointerButton::Primary,
			clicks: 1,
			pointer,
			mods: Modifiers::default(),
		});
		self.frame(0.0);
	}

	fn up_at(&mut self, x: f32, y: f32, pointer: Pointer) {
		self.doc.handle_input(InputEvent::PointerUp {
			x,
			y,
			button: PointerButton::Primary,
			pointer,
			mods: Modifiers::default(),
		});
		self.frame(0.0);
	}

	fn down(&mut self, node: NodeId) {
		let (x, y) = self.center(node);
		self.down_at(x, y, Pointer::MOUSE);
	}

	fn up(&mut self, node: NodeId) {
		let (x, y) = self.center(node);
		self.up_at(x, y, Pointer::MOUSE);
	}

	fn key_down(&mut self, key: Key) {
		let (code, unshifted) = key.us_physical();
		self.doc.handle_input(InputEvent::KeyDown {
			key,
			mods: Modifiers::default(),
			repeat: false,
			physical: Physical { code, unshifted },
		});
		self.frame(0.0);
	}

	fn key_up(&mut self, key: Key) {
		let (code, unshifted) = key.us_physical();
		self.doc.handle_input(InputEvent::KeyUp {
			key,
			mods: Modifiers::default(),
			physical: Physical { code, unshifted },
		});
		self.frame(0.0);
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self.doc.attr(node, name)?.text().map(|v| v.into_owned())
	}

	fn pressed(&self, node: NodeId) -> bool {
		self.attr(node, "data-pressed").is_some()
	}

	fn px(&self, node: NodeId, property: Property) -> f32 {
		self.doc.node(node).style().computed.px(property, 0.0)
	}

	fn opacity(&self, node: NodeId) -> f32 {
		self
			.doc
			.node(node)
			.style()
			.computed
			.number(Property::Opacity)
			.expect("opacity is a number")
	}

	fn stroke(&self, node: NodeId) -> f32 {
		match self.doc.node(node).style().computed.get(Property::StrokeWidth) {
			Value::Number(n) => *n,
			Value::Length(Length::Px(n)) => *n,
			other => panic!("stroke-width: {other:?}"),
		}
	}

	fn background(&self, root: NodeId) -> impl PartialEq + std::fmt::Debug + use<> {
		let surface = self.part(root, "surface");
		self
			.doc
			.node(surface)
			.style()
			.computed
			.color(Property::BackgroundColor)
	}

	/// surface 阴影的扩展半径:(外扩, 内扩)。
	fn spreads(&self, root: NodeId) -> (f32, f32) {
		let surface = self.part(root, "surface");
		let Value::Shadows(list) = self.doc.node(surface).style().computed.get(Property::BoxShadow)
		else {
			panic!("surface has no box-shadow");
		};
		let spread = |inset: bool| {
			list
				.iter()
				.find(|s| s.inset == inset)
				.map_or(0.0, |s| match s.spread {
					Length::Px(v) => v,
					_ => 0.0,
				})
		};
		(spread(false), spread(true))
	}

	/// `node` 上动 `property` 的动画时长。
	fn duration(&self, node: NodeId, property: Property) -> Option<f64> {
		self
			.doc
			.animations()
			.into_iter()
			.find(|a| a.node == node && a.properties.contains(&property))
			.map(|a| a.timing.duration)
	}

	/// 数点击次数的按钮。
	fn counted(&mut self, button: Button) -> (NodeId, Rc<Cell<u32>>) {
		let clicks = Rc::new(Cell::new(0));
		let count = clicks.clone();
		let node = self.mount(button.on_click(move |_| count.set(count.get() + 1)));
		(node, clicks)
	}
}

#[test]
fn button_size_and_variant_metrics() {
	let mut stage = Stage::new();
	for (size, height, pad, gap, font) in
		[(ButtonSize::Default, 36.0, 16.0, 6.0, 13.0), (ButtonSize::Compact, 28.0, 12.0, 4.0, 12.0)]
	{
		let node = stage.mount(Button::new("Save").size(size));
		assert_eq!(stage.rect(node).3, height);
		assert_eq!(stage.px(node, Property::PaddingLeft), pad);
		assert_eq!(stage.px(node, Property::PaddingRight), pad);
		assert_eq!(stage.px(node, Property::ColumnGap), gap);
		assert_eq!(stage.px(node, Property::FontSize), font);
	}
	for (size, side, icon) in
		[(ButtonSize::Icon, 36.0, 16.0), (ButtonSize::IconCompact, 28.0, 14.0)]
	{
		let node = stage.mount(Button::icon(Glyph::Plus).size(size).label("Add"));
		let (_, _, w, h) = stage.rect(node);
		assert_eq!((w, h), (side, side));
		let slot = stage.part(node, "icon");
		let svg = stage.doc.children(slot)[0];
		assert_eq!(stage.rect(svg).2, icon);
	}

	// 没给尺寸时跟随外层。
	let body = stage.doc.body();
	let compact = stage.div(body, "display: flex");
	stage.doc.set_attr(compact, "data-zx-size", "compact");
	let node = stage.mount_in(compact, Button::new("Save"));
	assert_eq!(stage.rect(node).3, 28.0);

	// 变体只差颜色。
	let primary = stage.mount(Button::new("Save"));
	let ghost = stage.mount(Button::new("Save").variant(ButtonVariant::Ghost));
	assert_ne!(stage.background(primary), stage.background(ghost));
	assert_eq!(stage.rect(primary).2, stage.rect(ghost).2);
}

#[test]
fn button_press_shrinks_surface_1px_each_side() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Save"));
	let surface = stage.part(node, "surface");
	let label = stage.part(node, "label");

	let (x, y, w, h) = stage.rect(node);
	assert_eq!(stage.rect(surface), (x + 1.0, y + 1.0, w - 2.0, h - 2.0));
	assert_eq!(stage.spreads(node), (1.0, 0.0), "the shadow fills the inset back");
	let text = stage.rect(label);

	stage.down(node);
	stage.run(200.0);
	assert_eq!(stage.spreads(node), (0.0, 0.0), "each edge is now 1px further in");
	assert_eq!(stage.rect(node), (x, y, w, h), "the hit box stays");
	assert_eq!(stage.rect(label), text, "content does not move");
}

#[test]
fn button_tertiary_ring_moves_inward() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Save").variant(ButtonVariant::Tertiary));
	assert_eq!(stage.spreads(node), (1.0, 0.0));
	stage.down(node);
	stage.run(200.0);
	assert_eq!(stage.spreads(node), (0.0, 1.0));
}

#[test]
fn button_press_release_timing() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Save"));
	let surface = stage.part(node, "surface");

	stage.down(node);
	assert_eq!(stage.duration(surface, Property::BoxShadow), Some(80.0));
	stage.run(30.0);
	let (mid, _) = stage.spreads(node);
	assert!(mid > 0.0 && mid < 1.0, "still travelling in: {mid}");
	stage.run(60.0);
	assert_eq!(stage.spreads(node).0, 0.0);

	stage.up(node);
	assert_eq!(stage.duration(surface, Property::BoxShadow), Some(180.0));
	stage.run(100.0);
	let (back, _) = stage.spreads(node);
	assert!(back > 0.0 && back < 1.0, "release is slower than press: {back}");
	stage.run(100.0);
	assert_eq!(stage.spreads(node).0, 1.0);
}

#[test]
fn button_secondary_tint_on_tinted_surface() {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	let plain = stage.div(body, "display: flex");
	let tinted = stage.div(body, "display: flex; background-color: red");
	let a = stage.mount_in(plain, Button::new("Save").variant(ButtonVariant::Secondary));
	let b = stage.mount_in(tinted, Button::new("Save").variant(ButtonVariant::Secondary));
	assert_eq!(stage.background(a), stage.background(b), "the tint does not depend on the host");
}

#[test]
fn button_icon_side_padding_and_hover_stroke() {
	let mut stage = Stage::new();
	let leading = stage.mount(Button::new("Add item").leading_icon(Glyph::Plus));
	assert_eq!(stage.px(leading, Property::PaddingLeft), 12.0);
	assert_eq!(stage.px(leading, Property::PaddingRight), 16.0);
	let trailing = stage.mount(
		Button::new("Continue")
			.size(ButtonSize::Compact)
			.trailing_icon(Glyph::ArrowRight),
	);
	assert_eq!(stage.px(trailing, Property::PaddingLeft), 12.0);
	assert_eq!(stage.px(trailing, Property::PaddingRight), 8.0);

	let slot = stage.part(leading, "leading-icon");
	let svg = stage.doc.children(slot)[0];
	assert_eq!(stage.stroke(svg), 1.0);
	let label = stage.part(leading, "label");
	let text = stage.rect(label);
	let (x, y) = stage.center(leading);
	stage.move_to(x, y, Pointer::MOUSE);
	stage.frame(0.0);
	assert_eq!(stage.duration(svg, Property::StrokeWidth), Some(80.0));
	stage.run(200.0);
	assert!((stage.stroke(svg) - 1.3333).abs() < 1e-3);
	assert_eq!(stage.rect(label), text, "text does not get bolder");
}

#[test]
fn button_label_nowrap_and_full_width() {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	let narrow = stage.div(body, "display: flex; width: 60px");
	let long = stage.mount_in(narrow, Button::new("A rather long label that cannot wrap"));
	let (_, _, w, h) = stage.rect(long);
	assert!(w > 60.0, "the label is the minimum width: {w}");
	assert_eq!(h, 36.0);

	let wide = stage.div(body, "width: 400px");
	let node = stage.mount_in(wide, Button::new("Save"));
	stage.doc.set_style(node, "width: 100%");
	stage.settle();
	assert_eq!(stage.rect(node).2, 400.0);
	let label = stage.part(node, "label");
	assert!((stage.center(label).0 - stage.center(node).0).abs() <= 0.5);
	stage.down(node);
	stage.run(200.0);
	let surface = stage.part(node, "surface");
	assert_eq!(stage.rect(surface).2, 398.0);
	assert_eq!(stage.spreads(node).0, 0.0, "1px per side whatever the width");
}

#[test]
fn button_shortcut_caps_and_aria_keyshortcuts() {
	let mut stage = Stage::new();
	let primary = stage.mount(Button::new("Insert").shortcut("⌘↵"));
	assert_eq!(stage.attr(primary, "aria-keyshortcuts").as_deref(), Some("Meta+Enter"));
	assert_eq!(stage.px(primary, Property::PaddingRight), 12.0);
	let group = stage.part(primary, "shortcut");
	assert_eq!(stage.attr(group, "aria-hidden").as_deref(), Some("true"));
	let caps = stage.doc.children(group).to_vec();
	let texts: Vec<_> = caps.iter().map(|&c| stage.doc.text_content(c)).collect();
	assert_eq!(texts, ["⌘", "↵"]);
	assert_eq!(stage.attr(caps[0], "data-tone").as_deref(), Some("inverted"));
	let (first, second) = (stage.rect(caps[0]), stage.rect(caps[1]));
	assert_eq!(second.0 - (first.0 + first.2), 2.0);

	// 尾部图标在前,键帽在后;非 primary 用默认色调。
	let both = stage.mount(
		Button::new("Save")
			.variant(ButtonVariant::Tertiary)
			.trailing_icon(Glyph::ArrowRight)
			.shortcut(["Ctrl", "S"]),
	);
	assert_eq!(stage.attr(both, "aria-keyshortcuts").as_deref(), Some("Control+S"));
	let icon = stage.part(both, "trailing-icon");
	let group = stage.part(both, "shortcut");
	assert!(stage.rect(icon).0 < stage.rect(group).0);
	let cap = stage.doc.children(group)[0];
	assert_eq!(stage.attr(cap, "data-tone").as_deref(), Some("default"));

	let square = stage.mount(Button::icon(Glyph::Plus).label("Add").shortcut("⌘K"));
	assert!(!stage.has_part(square, "shortcut"));
	assert_eq!(stage.attr(square, "aria-keyshortcuts"), None);
	assert_eq!(stage.attr(square, "aria-label").as_deref(), Some("Add"));
}

#[test]
fn button_loading_keeps_width() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Publish").leading_icon(Glyph::Plus));
	let width = stage.rect(node).2;
	button::set_loading(&mut stage.doc, node, true);
	stage.settle();
	assert_eq!(stage.rect(node).2, width);
	let label = stage.part(node, "label");
	let icon = stage.part(node, "leading-icon");
	assert_eq!((stage.opacity(label), stage.opacity(icon)), (0.0, 0.0));
	let spinner = stage.part(node, "spinner");
	assert_eq!(stage.attr(spinner, "aria-hidden").as_deref(), Some("true"));
	// spinner 铺满 content 并居中;有前置图标时两侧 padding 不等,content 本身不在按钮正中。
	let content = stage.part(node, "content");
	let glyph = stage.doc.children(spinner)[0];
	assert!((stage.center(glyph).0 - stage.center(content).0).abs() <= 0.5);

	button::set_loading(&mut stage.doc, node, false);
	stage.settle();
	assert!(!stage.has_part(node, "spinner"));
	assert_eq!(stage.opacity(label), 1.0);
}

#[test]
fn button_loading_is_busy_disabled_not_dimmed() {
	let mut stage = Stage::new();
	let (node, clicks) = stage.counted(Button::new("Publish").loading(true));
	assert_eq!(stage.attr(node, "aria-busy").as_deref(), Some("true"));
	assert!(stage.attr(node, "disabled").is_some());
	assert_eq!(stage.opacity(node), 1.0);
	stage.down(node);
	assert!(!stage.pressed(node));
	stage.up(node);
	stage.key_down(Key::Tab);
	stage.key_up(Key::Tab);
	assert_eq!(stage.doc.focused(), None, "not in the tab order");
	assert_eq!(clicks.get(), 0);

	button::set_loading(&mut stage.doc, node, false);
	stage.settle();
	assert_eq!(stage.attr(node, "aria-busy"), None);
	stage.key_down(Key::Tab);
	stage.key_up(Key::Tab);
	assert_eq!(stage.doc.focused(), Some(node));
}

#[test]
fn button_held_when_active_or_popup_expanded() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Open"));
	let rest = stage.background(node);
	stage.down(node);
	stage.run(200.0);
	let down = stage.background(node);
	stage.up(node);
	stage.move_to(500.0, 500.0, Pointer::MOUSE);
	stage.settle();
	assert_ne!(rest, down);
	assert_eq!(stage.background(node), rest);

	button::set_active(&mut stage.doc, node, true);
	stage.settle();
	assert_eq!(stage.background(node), down);
	assert_eq!(stage.spreads(node).0, 1.0, "held keeps the resting size");
	stage.down(node);
	stage.run(200.0);
	assert_eq!(stage.spreads(node).0, 0.0, "a real press still shrinks");
	stage.up(node);
	stage.move_to(500.0, 500.0, Pointer::MOUSE);
	button::set_active(&mut stage.doc, node, false);
	stage.settle();

	for (popup, held) in [("menu", true), ("dialog", false)] {
		stage.doc.set_attr(node, "aria-haspopup", popup);
		stage.doc.set_attr(node, "aria-expanded", "true");
		stage.settle();
		assert_eq!(stage.background(node) == down, held, "aria-haspopup={popup}");
	}
}

#[test]
fn button_element_semantics() {
	let mut stage = Stage::new();
	let plain = stage.mount(Button::new("Save"));
	assert_eq!(stage.doc.node(plain).tag(), Some(Tag::Button));
	assert_eq!(stage.attr(plain, "type").as_deref(), Some("button"));
	let (x, y, w, h) = stage.rect(plain);
	// 命中区域是根盒子:1px 内缩的边上按下也算。
	stage.down_at(x + 0.5, y + h / 2.0, Pointer::MOUSE);
	assert!(stage.pressed(plain));
	stage.up_at(x + w - 0.5, y + h / 2.0, Pointer::MOUSE);

	let opened = Rc::new(std::cell::RefCell::new(Vec::new()));
	let log = opened.clone();
	let body = stage.doc.body();
	stage.doc.on_action::<LinkOpen>(body, move |_, open| {
		log.borrow_mut().push(open.href.clone());
		true
	});
	let (link, clicks) =
		stage.counted(Button::new("Docs").href("https://example.com").external(true));
	assert_eq!(stage.doc.node(link).tag(), Some(Tag::A));
	assert_eq!(stage.attr(link, "role").as_deref(), Some("link"));
	assert_eq!(stage.attr(link, "type"), None);
	assert_eq!(stage.attr(link, "target").as_deref(), Some("_blank"));
	assert_eq!(stage.attr(link, "rel").as_deref(), Some("noopener noreferrer"));
	stage.doc.focus(link);
	stage.key_down(Key::Space);
	assert!(!stage.pressed(link));
	stage.key_up(Key::Space);
	assert_eq!(clicks.get(), 0, "space does not follow a link");
	stage.key_down(Key::Enter);
	stage.key_up(Key::Enter);
	assert_eq!(clicks.get(), 1);
	assert_eq!(*opened.borrow(), ["https://example.com"]);

	button::set_disabled(&mut stage.doc, link, true);
	stage.settle();
	assert_eq!(stage.attr(link, "href"), None);
	assert_eq!(stage.attr(link, "aria-disabled").as_deref(), Some("true"));
	stage.down(link);
	stage.up(link);
	assert_eq!(clicks.get(), 1);
}

#[test]
fn button_keyboard_press_feedback_matches_pointer() {
	let mut stage = Stage::new();
	let (node, clicks) = stage.counted(Button::new("Save"));
	stage.key_down(Key::Tab);
	stage.key_up(Key::Tab);
	assert_eq!(stage.doc.focused(), Some(node));

	stage.key_down(Key::Space);
	stage.run(200.0);
	assert_eq!(stage.spreads(node).0, 0.0);
	assert_eq!(clicks.get(), 0, "space clicks on release");
	stage.key_up(Key::Space);
	stage.run(300.0);
	assert_eq!((clicks.get(), stage.spreads(node).0), (1, 1.0));

	stage.key_down(Key::Enter);
	assert_eq!(clicks.get(), 2, "enter clicks on press");
	stage.run(200.0);
	assert_eq!(stage.spreads(node).0, 0.0, "held while the key is down");
	stage.key_up(Key::Enter);
	assert!(!stage.pressed(node));
}

#[test]
fn button_release_outside_no_click() {
	let mut stage = Stage::new();
	let (node, clicks) = stage.counted(Button::new("Save"));
	stage.down(node);
	stage.move_to(500.0, 500.0, Pointer::MOUSE);
	assert!(!stage.pressed(node), "leaving lifts the press");
	stage.up_at(500.0, 500.0, Pointer::MOUSE);
	assert_eq!(clicks.get(), 0);

	stage.down(node);
	stage.move_to(500.0, 500.0, Pointer::MOUSE);
	let (x, y) = stage.center(node);
	stage.move_to(x, y, Pointer::MOUSE);
	assert!(stage.pressed(node), "coming back restores it");
	stage.up(node);
	assert_eq!(clicks.get(), 1);
}

#[test]
fn button_rapid_press_interruptible() {
	let mut stage = Stage::new();
	let (node, clicks) = stage.counted(Button::new("Save"));
	stage.down(node);
	stage.run(100.0);
	stage.up(node);
	stage.run(60.0);
	let (returning, _) = stage.spreads(node);
	assert!(returning > 0.0 && returning < 1.0);
	stage.down(node);
	let (restart, _) = stage.spreads(node);
	assert!((restart - returning).abs() < 0.05, "continues from {returning}, got {restart}");
	stage.run(100.0);
	assert_eq!(stage.spreads(node).0, 0.0);
	stage.up(node);
	assert_eq!(clicks.get(), 2);
}

#[test]
fn button_touch_no_hover() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Save"));
	let rest = stage.background(node);
	let (x, y) = stage.center(node);
	stage.down_at(x, y, TOUCH);
	assert!(stage.pressed(node), "touch still presses");
	stage.up_at(x, y, TOUCH);
	stage.settle();
	assert_eq!(stage.background(node), rest);
}

#[test]
fn button_disabled_not_focusable() {
	let mut stage = Stage::new();
	let (node, clicks) = stage.counted(Button::new("Unavailable").disabled(true));
	let rest = stage.background(node);
	assert_eq!(stage.opacity(node), 0.5);
	let (x, y) = stage.center(node);
	stage.move_to(x, y, Pointer::MOUSE);
	stage.settle();
	assert_eq!(stage.background(node), rest, "no hover");
	stage.down(node);
	assert!(!stage.pressed(node));
	stage.up(node);
	stage.key_down(Key::Tab);
	stage.key_up(Key::Tab);
	assert_eq!(stage.doc.focused(), None);
	assert_eq!(clicks.get(), 0);
}

#[test]
fn button_rtl_mirrors_padding() {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	let rtl = stage.div(body, "display: flex");
	stage.doc.set_attr(rtl, "dir", "rtl");
	let node = stage.mount_in(rtl, Button::new("Add").leading_icon(Glyph::Plus));
	assert_eq!(stage.px(node, Property::PaddingRight), 12.0);
	assert_eq!(stage.px(node, Property::PaddingLeft), 16.0);
	let icon = stage.part(node, "leading-icon");
	let label = stage.part(node, "label");
	assert!(stage.rect(icon).0 > stage.rect(label).0, "leading is on the right");
	let keys = stage.mount_in(rtl, Button::new("Find").shortcut("⌘K"));
	let group = stage.part(keys, "shortcut");
	let caps = stage.doc.children(group).to_vec();
	assert!(stage.rect(caps[0]).0 < stage.rect(caps[1]).0, "key order stays");

	// 嵌套的 dir="ltr" 恢复从左到右。
	let ltr = stage.div(rtl, "display: flex");
	stage.doc.set_attr(ltr, "dir", "ltr");
	let node = stage.mount_in(ltr, Button::new("Add").leading_icon(Glyph::Plus));
	assert_eq!(stage.px(node, Property::PaddingLeft), 12.0);
	assert_eq!(stage.px(node, Property::PaddingRight), 16.0);
	let icon = stage.part(node, "leading-icon");
	let label = stage.part(node, "label");
	assert!(stage.rect(icon).0 < stage.rect(label).0, "leading is on the left");
}

#[test]
fn button_reduced_motion_snaps_press_slows_spinner() {
	let mut stage = Stage::new();
	stage.doc.set_reduced_motion(true);
	let node = stage.mount(Button::new("Save"));
	let surface = stage.part(node, "surface");
	stage.down(node);
	assert_eq!(stage.duration(surface, Property::BoxShadow), None);
	assert_eq!(stage.spreads(node).0, 0.0);
	stage.up(node);
	assert_eq!(stage.spreads(node).0, 1.0);

	// 只能核对时长:框架在减少动态效果时把关键帧里的旋转与虚线停在起点(见实现说明)。
	let busy = stage.mount(Button::new("Save").loading(true));
	let spinner = stage.part(busy, "spinner");
	let turn = stage.doc.query_all_in(spinner, "g").expect("selector parses")[0];
	assert_eq!(stage.duration(turn, Property::Rotate), Some(2000.0));
}

#[test]
fn button_hidden_attribute_hides_it() {
	let mut stage = Stage::new();
	let node = stage.mount(Button::new("Save view"));
	assert!(stage.rect(node).2 > 0.0);
	stage.doc.set_attr(node, "hidden", true);
	stage.settle();
	assert_eq!((stage.rect(node).2, stage.rect(node).3), (0.0, 0.0));
	stage.doc.remove_attr(node, "hidden");
	stage.settle();
	assert!(stage.rect(node).2 > 0.0);
}
