//! `components/input-group/craft.md` 的行为。

mod field_stage;

use field_stage::App;
use zerx_ui_brayer::{Glyph, InputField, InputGroup, input_group};

#[test]
fn the_whole_box_and_the_label_focus_the_input() {
	let mut app = App::new();
	let host = app.host();
	let group = InputGroup::new().mount(&mut app.doc, host);
	let search = InputField::new("Search")
		.icon(Glyph::Search)
		.mount(&mut app.doc, group);
	let other = InputField::new("Name").mount(&mut app.doc, group);
	app.settle();

	let control = app.doc.parent(search).expect("control");
	let icon = app.one(control, "[data-part='input-field-icon']");
	app.click(icon);
	assert_eq!(app.doc.focused(), Some(search));

	let field = app.doc.parent(app.doc.parent(other).expect("control")).expect("field");
	let label = app.one(field, "label");
	app.click(label);
	assert_eq!(app.doc.focused(), Some(other));
	app.type_text("Ada");
	assert_eq!(app.doc.input_value(other), "Ada");
}

#[test]
fn error_marks_and_describes_the_field() {
	let mut app = App::new();
	let host = app.host();
	let group = InputGroup::new().mount(&mut app.doc, host);
	let email = InputField::new("Email")
		.error("Please enter a valid email address.")
		.mount(&mut app.doc, group);
	app.settle();
	assert_eq!(app.attr(email, "aria-invalid").as_deref(), Some("true"));
	assert_eq!(app.description(email), ["Please enter a valid email address."]);

	input_group::set_error(&mut app.doc, email, "Required");
	app.settle();
	assert_eq!(app.description(email), ["Required"], "旧的错误不留下");

	input_group::set_error(&mut app.doc, email, "");
	app.settle();
	assert_eq!(app.attr(email, "aria-invalid"), None);
	assert_eq!(app.attr(email, "aria-describedby"), None);
}

#[test]
fn disabled_field_cannot_be_focused_or_typed_in() {
	let mut app = App::new();
	let host = app.host();
	let group = InputGroup::new().mount(&mut app.doc, host);
	let node = InputField::new("Email")
		.disabled(true)
		.mount(&mut app.doc, group);
	app.settle();
	app.click(node);
	assert_ne!(app.doc.focused(), Some(node));
	app.type_text("x");
	assert_eq!(app.doc.input_value(node), "");
}
