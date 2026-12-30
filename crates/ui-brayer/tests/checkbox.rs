//! Checkbox 的行为测试,场景编号见 `components/checkbox/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use selection_app::App;
use zerx_ui_brayer::{Checkbox, Field, FieldLabel, checkbox, field::FieldOrientation};

fn recording(app: &mut App, checkbox: Checkbox) -> (NodeId, Rc<RefCell<Vec<bool>>>) {
	let calls: Rc<RefCell<Vec<bool>>> = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let node = checkbox
		.on_change(move |_, on| log.borrow_mut().push(on))
		.mount(&mut app.doc, host);
	app.settle();
	(node, calls)
}

#[test]
fn click_and_space_toggle_and_enter_does_not() {
	let mut app = App::new();
	let (node, calls) = recording(&mut app, Checkbox::new().label("Remember"));
	app.click(node);
	assert!(app.checked(node));
	app.doc.focus(node);
	app.key(Key::Space);
	assert!(!app.checked(node));
	app.key(Key::Enter);
	assert!(!app.checked(node));
	assert_eq!(*calls.borrow(), [true, false]);
}

#[test]
fn controlled_value_changes_only_when_written_back() {
	let mut app = App::new();
	let (node, calls) = recording(&mut app, Checkbox::new().checked(false));
	app.click(node);
	assert!(!app.checked(node));
	assert_eq!(*calls.borrow(), [true]);
	checkbox::set_checked(&mut app.doc, node, true);
	app.settle();
	assert!(app.checked(node));
}

#[test]
fn indeterminate_reads_as_mixed_and_asks_for_checked() {
	let mut app = App::new();
	let (node, calls) = recording(&mut app, Checkbox::new().indeterminate(true));
	assert_eq!(app.attr(node, "aria-checked").as_deref(), Some("mixed"));
	app.click(node);
	assert_eq!(*calls.borrow(), [true]);
}

#[test]
fn disabled_ignores_pointer() {
	let mut app = App::new();
	let (node, calls) = recording(&mut app, Checkbox::new().disabled(true));
	app.click(node);
	assert!(!app.checked(node));
	assert!(calls.borrow().is_empty());
}

#[test]
fn clicking_the_field_label_toggles() {
	let mut app = App::new();
	let host = app.host;
	let field = Field::new().orientation(FieldOrientation::Horizontal).mount(&mut app.doc, host);
	let node = Checkbox::new().id("remember").mount(&mut app.doc, field);
	let label = FieldLabel::new("Remember this device")
		.html_for("remember")
		.mount(&mut app.doc, field);
	app.settle();
	app.click(label);
	assert!(app.checked(node));
}
