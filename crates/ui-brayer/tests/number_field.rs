//! `components/number-field/craft.md` 的行为。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, Modifiers, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	NumberField, NumberFormat,
	number_field::{self, ParsedNumber, format_number, parse_number},
};

struct Fixture {
	app:   App,
	root:  NodeId,
	input: NodeId,
	seen:  Rc<RefCell<Vec<Option<f64>>>>,
}

fn mount(field: NumberField) -> Fixture {
	let mut app = App::new();
	let host = app.host();
	let seen = Rc::new(RefCell::new(Vec::new()));
	let sink = seen.clone();
	let root = field
		.on_value_change(move |_, value| sink.borrow_mut().push(value))
		.mount(&mut app.doc, host);
	app.settle();
	let input = app.one(root, "[role='spinbutton']");
	Fixture { app, root, input, seen }
}

impl Fixture {
	fn value(&self) -> Option<f64> {
		number_field::value(&self.app.doc, self.root)
	}

	fn text(&self) -> String {
		self.app.doc.input_value(self.input).to_owned()
	}

	fn button(&self, name: &str) -> NodeId {
		self.app.one(self.root, &format!("[aria-label='{name}']"))
	}

	/// 整段换成 `text`,还没提交。
	fn retype(&mut self, text: &str) {
		self.app.doc.focus(self.input);
		self.app.doc.select_input(self.input);
		self.app.type_text(text);
	}
}

fn shift() -> Modifiers {
	Modifiers { shift: true, ..Modifiers::default() }
}

fn alt() -> Modifiers {
	Modifiers { alt: true, ..Modifiers::default() }
}

#[test]
fn parse_and_format_follow_en_us() {
	assert_eq!(parse_number("  ", false), ParsedNumber::Empty);
	assert_eq!(parse_number("$1,234.50", false), ParsedNumber::Value(1234.5));
	assert_eq!(parse_number("−5 ms", false), ParsedNumber::Value(-5.0));
	assert_eq!(parse_number("50%", true), ParsedNumber::Value(0.5));
	assert_eq!(parse_number("1.2.3", false), ParsedNumber::Invalid);
	assert_eq!(parse_number(".", false), ParsedNumber::Invalid);

	assert_eq!(format_number(Some(24.0), NumberFormat::Usd), "$24.00");
	assert_eq!(format_number(Some(0.25), NumberFormat::Percent), "25%");
	assert_eq!(format_number(Some(200.0), NumberFormat::Unit("ms")), "200 ms");
	assert_eq!(format_number(Some(-1234.5678), NumberFormat::Decimal), "-1,234.568");
	assert_eq!(format_number(None, NumberFormat::Usd), "");
}

#[test]
fn keys_step_on_the_grid() {
	let mut f = mount(NumberField::new().default_value(12.0).step(5.0));
	f.app.doc.focus(f.input);
	f.app.key(Key::Up);
	assert_eq!(f.value(), Some(15.0));
	f.app.key(Key::Down);
	f.app.key(Key::Down);
	assert_eq!(f.value(), Some(5.0));
	f.app.key_with(Key::Up, shift());
	assert_eq!(f.value(), Some(50.0), "大步是 step × 10");
	f.app.key_with(Key::Up, alt());
	assert_eq!(f.value(), Some(50.5), "小步是 step / 10");
	f.app.key(Key::PageDown);
	assert_eq!(f.value(), Some(50.0));
	assert_eq!(f.text(), "50");
}

#[test]
fn bounds_clamp_and_disable_the_buttons() {
	let mut f = mount(NumberField::new().default_value(3.0).min(1.0).max(5.0));
	let (less, more) = (f.button("Decrease"), f.button("Increase"));
	f.app.doc.focus(f.input);
	f.app.key(Key::End);
	assert_eq!(f.value(), Some(5.0));
	assert!(f.app.attr(more, "disabled").is_some());
	f.app.key(Key::Up);
	assert_eq!(*f.seen.borrow(), [Some(5.0)], "夹紧后没变不回调");
	f.app.key(Key::Home);
	assert_eq!(f.value(), Some(1.0));
	assert!(f.app.attr(less, "disabled").is_some());
	assert!(f.app.attr(more, "disabled").is_none());
}

#[test]
fn holding_a_button_repeats_until_released() {
	let mut f = mount(NumberField::new().default_value(0.0));
	f.app.doc.focus(f.input);
	let more = f.button("Increase");
	let (x, y) = f.app.center(more);
	f.app.down(x, y);
	assert_eq!(f.value(), Some(1.0), "按下当时走一步");
	assert_eq!(f.app.doc.focused(), Some(f.input), "焦点留在原处");
	f.app.run(300.0);
	assert_eq!(f.value(), Some(1.0), "400ms 内不连发");
	f.app.run(400.0);
	let held = f.value().expect("value");
	assert!(held > 3.0, "{held}");
	f.app.up(x, y);
	let released = f.value();
	f.app.run(500.0);
	assert_eq!(f.value(), released);
}

#[test]
fn draft_commits_on_enter_and_blur() {
	let mut f = mount(NumberField::new().default_value(10.0).min(0.0).max(100.0));
	f.retype("250");
	assert_eq!(f.value(), Some(10.0), "打字时不提交");
	assert!(f.seen.borrow().is_empty());
	f.app.key(Key::Enter);
	assert_eq!(f.value(), Some(100.0));
	assert_eq!(f.text(), "100");

	f.retype("nonsense");
	f.app.doc.blur();
	f.app.settle();
	assert_eq!(f.value(), Some(100.0));
	assert_eq!(f.text(), "100", "读不懂回到原值");

	f.retype("7");
	f.app.key(Key::Escape);
	assert_eq!(f.text(), "100", "Escape 丢弃草稿");

	f.retype("");
	f.app.input(brayer::ui::InputEvent::Command(brayer::ui::EditCommand::DeleteBackward));
	f.app.key(Key::Enter);
	assert_eq!(f.value(), None);
	assert_eq!(f.text(), "");
}

#[test]
fn step_starts_from_the_draft() {
	let mut f = mount(NumberField::new().default_value(1.0));
	f.retype("41");
	f.app.key(Key::Up);
	assert_eq!(f.value(), Some(42.0));
}

#[test]
fn controlled_value_is_the_base() {
	let mut f = mount(NumberField::new().value(Some(8.0)).step(2.0));
	f.app.doc.focus(f.input);
	f.app.key(Key::Up);
	f.app.key(Key::Up);
	assert_eq!(*f.seen.borrow(), [Some(10.0), Some(10.0)], "父级没接受的值不当基准");
	assert_eq!(f.text(), "8");
	number_field::set_value(&mut f.app.doc, f.root, Some(10.0));
	assert_eq!(f.text(), "10");
}

#[test]
fn disabled_and_read_only_do_not_change() {
	for field in [NumberField::new().disabled(true), NumberField::new().read_only(true)] {
		let mut f = mount(field.default_value(4.0));
		let more = f.button("Increase");
		f.app.click(more);
		f.app.doc.focus(f.input);
		f.app.key(Key::Up);
		f.app.type_text("9");
		assert_eq!(f.value(), Some(4.0));
		assert_eq!(f.text(), "4");
		assert!(f.seen.borrow().is_empty());
	}
}

#[test]
fn dragging_the_label_scrubs() {
	let mut f = mount(
		NumberField::new()
			.default_value(200.0)
			.step(10.0)
			.scrub_label("Duration"),
	);
	let label = f.app.one(f.root, "label");
	let (x, y) = f.app.center(label);
	f.app.down(x, y);
	// 每 4px 一步,一次移动可走多步。
	f.app.move_to(x + 9.0, y);
	assert_eq!(f.value(), Some(220.0));
	f.app.move_to(x + 12.0, y);
	assert_eq!(f.value(), Some(230.0), "上次剩下的 1px 攒着");
	f.app.move_to(x + 4.0, y);
	assert_eq!(f.value(), Some(210.0));
	f.app.up(x + 4.0, y);
	assert_ne!(f.app.doc.focused(), Some(f.input), "拖过之后不聚焦输入框");

	f.app.click(label);
	assert_eq!(f.app.doc.focused(), Some(f.input), "单击标签聚焦输入框");
}
