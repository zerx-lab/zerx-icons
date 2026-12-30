//! `components/input/craft.md` 的行为。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, EditCommand, InputEvent, Key};
use field_stage::App;
use zerx_ui_brayer::{Input, InputType, input};

fn log() -> (Rc<RefCell<Vec<String>>>, impl Fn(&mut Document, &str) + 'static) {
	let seen = Rc::new(RefCell::new(Vec::new()));
	let sink = seen.clone();
	(seen, move |_: &mut Document, value: &str| sink.borrow_mut().push(value.to_owned()))
}

#[test]
fn typing_composing_and_undo() {
	let mut app = App::new();
	let host = app.host();
	let (seen, on_change) = log();
	let node = Input::new()
		.aria_label("Name")
		.on_value_change(on_change)
		.mount(&mut app.doc, host);
	app.settle();

	app.click(node);
	app.type_text("ab");
	assert_eq!(app.doc.input_value(node), "ab");

	// 组字过程中的文字不算提交,上屏后才是值的一部分。
	app.input(InputEvent::Preedit { text: "zhong".to_owned(), cursor: Some((5, 5)) });
	app.input(InputEvent::Preedit { text: String::new(), cursor: None });
	app.type_text("中");
	assert_eq!(app.doc.input_value(node), "ab中");
	assert_eq!(seen.borrow().last().map(String::as_str), Some("ab中"));

	app.input(InputEvent::Command(EditCommand::SelectAll));
	app.type_text("x");
	app.input(InputEvent::Command(EditCommand::Undo));
	assert_eq!(app.doc.input_value(node), "ab中");
}

#[test]
fn controlled_value_follows_the_parent() {
	let mut app = App::new();
	let host = app.host();
	let (seen, on_change) = log();
	let node = Input::new()
		.value("fixed")
		.on_value_change(on_change)
		.mount(&mut app.doc, host);
	app.settle();

	app.click(node);
	app.type_text("!");
	assert_eq!(app.doc.input_value(node), "fixed", "父级没接受的改动退回");
	assert_eq!(seen.borrow().len(), 1);

	input::set_value(&mut app.doc, node, "next");
	app.settle();
	assert_eq!(app.doc.input_value(node), "next");
	assert_eq!(seen.borrow().len(), 1, "程序改值不回调");
}

#[test]
fn disabled_and_read_only_ignore_typing() {
	let mut app = App::new();
	let host = app.host();
	let disabled = Input::new()
		.default_value("a")
		.disabled(true)
		.mount(&mut app.doc, host);
	let read_only = Input::new()
		.default_value("b")
		.read_only(true)
		.mount(&mut app.doc, host);
	app.settle();

	app.click(disabled);
	assert_ne!(app.doc.focused(), Some(disabled));
	app.type_text("x");
	assert_eq!(app.doc.input_value(disabled), "a");

	app.click(read_only);
	app.type_text("x");
	assert_eq!(app.doc.input_value(read_only), "b");
}

#[test]
fn number_steps_within_range() {
	let mut app = App::new();
	let host = app.host();
	let (seen, on_change) = log();
	let node = Input::new()
		.input_type(InputType::Number)
		.min(1.0)
		.max(3.0)
		.on_value_change(on_change)
		.mount(&mut app.doc, host);
	app.settle();
	let wrapper = app.doc.parent(node).expect("wrapper");
	let increase = app.one(wrapper, "[aria-label='Increase']");
	let decrease = app.one(wrapper, "[aria-label='Decrease']");

	app.click(node);
	app.key(Key::Up);
	assert_eq!(app.doc.input_value(node), "1", "空值走一步落到下限");
	app.click(increase);
	app.click(increase);
	app.click(increase);
	assert_eq!(app.doc.input_value(node), "3");
	assert_eq!(app.doc.focused(), Some(node), "点按钮不抢焦点");
	app.click(decrease);
	assert_eq!(app.doc.input_value(node), "2");
	assert_eq!(*seen.borrow(), ["1", "2", "3", "2"]);
}

#[test]
fn file_reports_browse_and_shows_the_name() {
	let mut app = App::new();
	let host = app.host();
	let picked = Rc::new(RefCell::new(0));
	let count = picked.clone();
	let node = Input::new()
		.input_type(InputType::File)
		.aria_label("Attachment")
		.on_browse(move |_, _| *count.borrow_mut() += 1)
		.mount(&mut app.doc, host);
	app.settle();

	app.click(node);
	app.doc.focus(node);
	app.key(Key::Enter);
	assert_eq!(*picked.borrow(), 2);

	input::set_file(&mut app.doc, node, Some("notes.pdf"));
	assert!(app.doc.text_content(node).contains("notes.pdf"));
	input::set_file(&mut app.doc, node, None);
	assert!(app.doc.text_content(node).contains("No file chosen"));
}
