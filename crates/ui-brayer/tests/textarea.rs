//! `components/textarea/craft.md` 的行为。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{Textarea, input};

fn lines(app: &mut App, node: NodeId, count: usize) -> f32 {
	input::set_value(&mut app.doc, node, &vec!["line"; count].join("\n"));
	app.settle();
	app.height(node)
}

#[test]
fn enter_adds_a_line() {
	let mut app = App::new();
	let host = app.host();
	let seen = Rc::new(RefCell::new(String::new()));
	let sink = seen.clone();
	let node = Textarea::new()
		.aria_label("Message")
		.on_value_change(move |_: &mut Document, value: &str| value.clone_into(&mut sink.borrow_mut()))
		.mount(&mut app.doc, host);
	app.settle();

	app.click(node);
	app.type_text("a");
	app.key(Key::Enter);
	app.type_text("b");
	assert_eq!(app.doc.input_value(node), "a\nb");
	assert_eq!(*seen.borrow(), "a\nb");
}

#[test]
fn height_follows_content_between_three_and_ten_lines() {
	let mut app = App::new();
	let host = app.host();
	let node = Textarea::new().mount(&mut app.doc, host);
	app.settle();

	let empty = app.height(node);
	assert_eq!(lines(&mut app, node, 3), empty, "三行以内不变高");
	let five = lines(&mut app, node, 5);
	assert!(five > empty, "{five} > {empty}");
	let ten = lines(&mut app, node, 10);
	assert!(ten > five, "{ten} > {five}");
	assert_eq!(lines(&mut app, node, 30), ten, "十行后内部滚动");
}

#[test]
fn disabled_and_read_only_ignore_typing() {
	let mut app = App::new();
	let host = app.host();
	let disabled = Textarea::new().disabled(true).mount(&mut app.doc, host);
	let read_only = Textarea::new()
		.default_value("kept")
		.read_only(true)
		.mount(&mut app.doc, host);
	app.settle();

	app.click(disabled);
	app.type_text("x");
	assert_eq!(app.doc.input_value(disabled), "");
	app.click(read_only);
	app.type_text("x");
	assert_eq!(app.doc.input_value(read_only), "kept");
}

#[test]
fn controlled_value_stays_until_accepted() {
	let mut app = App::new();
	let host = app.host();
	let node = Textarea::new().value("v1").mount(&mut app.doc, host);
	app.settle();
	app.click(node);
	app.type_text("x");
	assert_eq!(app.doc.input_value(node), "v1");
	input::set_value(&mut app.doc, node, "v2");
	assert_eq!(app.doc.input_value(node), "v2");
}
