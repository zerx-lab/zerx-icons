//! `components/kbd/craft.md` 的行为,裸 `Document` 加它自己的时钟。

use std::{cell::Cell, rc::Rc};

use brayer::{
	kit::shortcut_keymap,
	ui::{
		Code, Document, Event, EventKind, Held, InputEvent, Key, Modifiers, NodeId, Physical, Tag,
		css::{Length, Property, Value},
	},
};
use zerx_ui_brayer::{
	Kbd, KbdGroup, KbdTone, KeyboardShortcut, Keys, ShortcutPlatform,
	kbd::{group_caps, is_mac, parse_shortcut},
	theme,
};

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

	fn settle(&mut self) {
		self.now += 16.0;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	fn element(&mut self, parent: NodeId, tag: Tag, style: &str) -> NodeId {
		let node = self.doc.create(tag);
		self.doc.set_style(node, style);
		self.doc.append(parent, node);
		node
	}

	fn div(&mut self) -> NodeId {
		let body = self.doc.body();
		self.element(body, Tag::Div, "display: flex")
	}

	/// `(x, 宽, 高)`。
	fn rect(&mut self, node: NodeId) -> (f32, f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x, r.w, r.h)
	}

	fn px(&self, node: NodeId, property: Property) -> f32 {
		self.doc.node(node).style().computed.px(property, 0.0)
	}

	fn caps(&self, group: NodeId) -> Vec<String> {
		self
			.doc
			.children(group)
			.iter()
			.map(|&cap| self.doc.text_content(cap))
			.collect()
	}

	fn key(&mut self, key: Key, mods: Modifiers, repeat: bool) {
		self.doc.handle_input(InputEvent::KeyDown {
			key,
			mods,
			repeat,
			physical: Physical::default(),
		});
		self.doc.handle_input(InputEvent::KeyUp { key, mods, physical: Physical::default() });
		self.settle();
	}

	/// 登记监听,返回触发次数。
	fn listen(&mut self, shortcut: &str) -> Rc<Cell<u32>> {
		let owner = self.div();
		let (count, listener) = counter(shortcut);
		listener.attach(&mut self.doc, owner);
		count
	}
}

fn counter(shortcut: &str) -> (Rc<Cell<u32>>, KeyboardShortcut) {
	let count = Rc::new(Cell::new(0));
	let hits = count.clone();
	let listener = KeyboardShortcut::new(shortcut, move |_| hits.set(hits.get() + 1));
	(count, listener)
}

fn primary() -> Modifiers {
	Modifiers { primary: true, ..Modifiers::default() }
}

/// 按物理修饰键构造,结果不依赖宿主平台。
fn held(held: Held) -> Modifiers {
	held.modifiers(shortcut_keymap())
}

fn event(key: Key, mods: Modifiers, physical: Physical) -> Event {
	let mut event = Event::new(EventKind::KeyDown, NodeId::default());
	event.key = Some(key);
	event.mods = mods;
	event.physical = physical;
	event
}

fn matches(shortcut: &str, key: Key, mods: Modifiers) -> bool {
	parse_shortcut(shortcut)
		.expect("has a key")
		.matches(&event(key, mods, Physical::default()))
}

#[test]
fn kbd_cap_metrics_and_font() {
	let mut stage = Stage::new();
	let row = stage.div();
	let letter = Kbd::new("K").mount(&mut stage.doc, row);
	let symbol = Kbd::new("⌘").mount(&mut stage.doc, row);
	stage.doc.set_attr(row, "data-zx-size", "compact");
	stage.settle();

	for cap in [letter, symbol] {
		assert_eq!(stage.doc.node(cap).tag(), Some(Tag::Kbd));
		assert_eq!(stage.rect(cap).2, 18.0);
		assert!(stage.rect(cap).1 >= 18.0);
		assert_eq!(stage.px(cap, Property::PaddingLeft), 4.0);
		let radius = stage.doc.node(cap).style().computed.get(Property::BorderTopLeftRadius);
		assert!(
			matches!(radius, Value::Radius(Length::Px(r), _) | Value::Length(Length::Px(r)) if *r == 2.0),
			"{radius:?}"
		);
		assert_eq!(stage.px(cap, Property::FontSize), 11.0);
	}
	let family = |node| {
		stage
			.doc
			.node(node)
			.style()
			.computed
			.get(Property::FontFamily)
			.clone()
	};
	assert_ne!(family(letter), family(symbol), "symbols use the sans font");
}

#[test]
fn shortcut_parse_and_match() {
	let parsed = parse_shortcut(" Mod + Shift + P ").expect("has a key");
	assert!(parsed.primary && parsed.shift && parsed.key == "p");
	assert_eq!(parse_shortcut("mod++").expect("plus").key, "+");
	assert_eq!(parse_shortcut("command+return").expect("aliases").key, "enter");
	assert_eq!(parse_shortcut("opt+up").expect("aliases").key, "arrowup");
	assert_eq!(parse_shortcut("shift"), None);

	let meta = held(Held { meta: true, ..Held::default() });
	let ctrl = held(Held { ctrl: true, ..Held::default() });
	assert!(matches("mod+k", Key::Char('k'), meta));
	assert!(matches("mod+k", Key::Char('k'), ctrl));
	assert!(matches("ctrl+k", Key::Char('k'), ctrl));
	assert!(!matches("ctrl+k", Key::Char('k'), meta));
	assert!(!matches("k", Key::Char('k'), ctrl));
	assert!(!matches("mod+k", Key::Char('k'), held(Held { meta: true, alt: true, ..Held::default() })));
	assert!(!matches("mod+shift+p", Key::Char('p'), meta));
	// 没声明 shift 时不管它:上档符号本身带着 Shift。
	assert!(matches("?", Key::Char('?'), held(Held { shift: true, ..Held::default() })));
	assert!(matches("esc", Key::Escape, Modifiers::default()));
}

#[test]
fn shortcut_non_latin_and_dvorak() {
	let key_k = Physical { code: Code::KeyK, unshifted: None };
	let shortcut = |s| parse_shortcut(s).expect("has a key");
	// 俄文布局:字符不是拉丁字母,按物理位置认。
	assert!(shortcut("mod+k").matches(&event(Key::Char('л'), primary(), key_k)));
	// Dvorak:拉丁字母以字符为准。
	let dvorak = event(Key::Char('t'), primary(), key_k);
	assert!(!shortcut("mod+k").matches(&dvorak));
	assert!(shortcut("mod+t").matches(&dvorak));
	// ⌥ 会改变字符,按物理位置认。
	let alt = Modifiers { alt: true, ..Modifiers::default() };
	assert!(shortcut("alt+k").matches(&event(Key::Char('˚'), alt, key_k)));
}

#[test]
fn shortcut_format_mac_and_other() {
	let caps = |keys: &str, mac| group_caps(&Keys::from(keys), mac);
	assert_eq!(caps("mod+shift+p", true), ["⌘", "⇧", "P"]);
	assert_eq!(caps("mod+shift+p", false), ["Ctrl", "Shift", "P"]);
	assert_eq!(caps("meta+alt+del", false), ["Win", "Alt", "Del"]);
	assert_eq!(caps("alt+↑", true), ["⌥", "↑"]);
	assert_eq!(caps("enter+space+f1", false), ["Enter", "Space", "F1"]);
	// 画好的写法原样拆开。
	assert_eq!(caps("⌘K", false), ["⌘", "K"]);
	assert_eq!(
		group_caps(&Keys::Caps(vec!["Page Up".into(), String::new()]), true),
		["Page Up"]
	);
}

#[test]
fn kbd_platform_server_value() {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	for (mac, expected) in [(true, ["⌘", "K"]), (false, ["Ctrl", "K"])] {
		let scope = ShortcutPlatform::new().mac(mac).mount(&mut stage.doc, body);
		let group = KbdGroup::new("mod+k").mount(&mut stage.doc, scope);
		assert_eq!(stage.caps(group), expected);
		assert_eq!(is_mac(&stage.doc, group), mac);
	}
	let group = KbdGroup::new("mod+k")
		.tone(KbdTone::Inverted)
		.mount(&mut stage.doc, body);
	let expected = group_caps(&Keys::from("mod+k"), is_mac(&stage.doc, body));
	assert_eq!(stage.caps(group), expected);
	let cap = stage.doc.children(group)[0];
	let tone = stage.doc.attr(cap, "data-tone").and_then(|v| v.text());
	assert_eq!(tone.as_deref(), Some("inverted"));
}

#[test]
fn shortcut_listener_repeat_prevented_disabled() {
	let mut stage = Stage::new();
	let owner = stage.div();
	let (count, listener) = counter("mod+k");
	let listener = listener.attach(&mut stage.doc, owner);
	let (repeats, repeating) = counter("mod+j");
	repeating.repeat(true).attach(&mut stage.doc, owner);
	stage.settle();

	stage.key(Key::Char('k'), primary(), false);
	stage.key(Key::Char('k'), primary(), true);
	assert_eq!(count.get(), 1, "auto-repeat is ignored");
	stage.key(Key::Char('j'), primary(), true);
	assert_eq!(repeats.get(), 1);

	let button = stage.element(owner, Tag::Button, "");
	stage.doc.on(button, EventKind::KeyDown, |_, event| event.prevent());
	stage.doc.focus(button);
	stage.key(Key::Char('k'), primary(), false);
	assert_eq!(count.get(), 1, "a handled key is left alone");
	stage.doc.blur();

	listener.set_enabled(&mut stage.doc, false);
	stage.key(Key::Char('k'), primary(), false);
	listener.set_enabled(&mut stage.doc, true);
	listener.set_shortcut(&mut stage.doc, None);
	stage.key(Key::Char('k'), primary(), false);
	assert_eq!(count.get(), 1);
	listener.set_shortcut(&mut stage.doc, Some("mod+u"));
	stage.key(Key::Char('u'), primary(), false);
	assert_eq!(count.get(), 2);

	stage.doc.remove(owner);
	stage.key(Key::Char('u'), primary(), false);
	assert_eq!(count.get(), 2, "removed with its owner");
}

#[test]
fn shortcut_bare_key_ignored_in_fields() {
	let mut stage = Stage::new();
	let slash = stage.listen("/");
	let modified = stage.listen("mod+k");
	let body = stage.doc.body();
	let input = stage.element(body, Tag::Input, "");
	stage.settle();

	stage.key(Key::Char('/'), Modifiers::default(), false);
	assert_eq!(slash.get(), 1);
	stage.doc.focus(input);
	stage.key(Key::Char('/'), Modifiers::default(), false);
	stage.key(Key::Char('k'), primary(), false);
	assert_eq!((slash.get(), modified.get()), (1, 1));
}

#[test]
fn shortcut_scope_and_keyboard_scope_region() {
	let mut stage = Stage::new();
	let owner = stage.div();
	let scope = stage.div();
	let inside = stage.element(scope, Tag::Button, "");
	let region = stage.div();
	stage.doc.set_attr(region, "data-keyboard-scope", true);
	let embedded = stage.element(region, Tag::Button, "");
	let (scoped, listener) = counter("mod+k");
	listener.scope(scope).attach(&mut stage.doc, owner);
	let (global, listener) = counter("mod+j");
	listener.attach(&mut stage.doc, owner);
	stage.settle();

	stage.key(Key::Char('k'), primary(), false);
	assert_eq!(scoped.get(), 0, "focus is outside the scope");
	stage.doc.focus(inside);
	stage.key(Key::Char('k'), primary(), false);
	stage.key(Key::Char('j'), primary(), false);
	assert_eq!((scoped.get(), global.get()), (1, 1));
	stage.doc.focus(embedded);
	stage.key(Key::Char('j'), primary(), false);
	assert_eq!(global.get(), 1, "the region keeps its keys");
}

#[test]
fn kbd_inline_and_long_key() {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	let text = stage.element(body, Tag::P, "margin: 0; font-size: 14px; line-height: 24px");
	stage.doc.append_text(text, "Open search with ");
	let group = KbdGroup::new("mod+k").mount(&mut stage.doc, text);
	stage.settle();
	assert_eq!(stage.rect(text).2, 24.0, "caps do not stretch the line");
	assert_eq!(stage.rect(group).2, 18.0);

	let row = stage.div();
	let long = Kbd::new("Backspace").mount(&mut stage.doc, row);
	stage.settle();
	let (_, width, height) = stage.rect(long);
	assert!(width > 40.0, "grows with its name: {width}");
	assert_eq!(height, 18.0);
}

#[test]
fn kbd_group_stays_ltr() {
	let mut stage = Stage::new();
	let row = stage.div();
	stage.doc.set_attr(row, "dir", "rtl");
	let group = KbdGroup::new(["⌘", "K"]).mount(&mut stage.doc, row);
	stage.settle();
	let caps = stage.doc.children(group).to_vec();
	let (first, width, _) = stage.rect(caps[0]);
	assert_eq!(stage.rect(caps[1]).0 - (first + width), 2.0);
}
