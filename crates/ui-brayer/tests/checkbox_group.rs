//! CheckboxGroup 的行为测试,场景见 `components/checkbox-group/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use selection_app::App;
use zerx_ui_brayer::{CheckboxGroup, checkbox_group};

type Calls = Rc<RefCell<Vec<Vec<String>>>>;

fn mount(app: &mut App, group: CheckboxGroup) -> (NodeId, Vec<NodeId>, Calls) {
	let calls: Calls = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let group = group
		.item("email", "Email")
		.item("push", "Push")
		.item("sms", "SMS")
		.on_change(move |_, value| log.borrow_mut().push(value.to_vec()))
		.mount(&mut app.doc, host);
	app.settle();
	let rows = app.roles(group, "checkbox");
	(group, rows, calls)
}

fn states(app: &App, rows: &[NodeId]) -> Vec<bool> {
	rows.iter().map(|&row| app.checked(row)).collect()
}

#[test]
fn rows_toggle_independently_in_row_order() {
	let mut app = App::new();
	let (group, rows, calls) = mount(&mut app, CheckboxGroup::new().default_value(["sms"]));
	app.click(rows[0]);
	assert_eq!(states(&app, &rows), [true, false, true]);
	assert_eq!(calls.borrow().last().unwrap(), &["email", "sms"]);
	app.click(rows[2]);
	assert_eq!(checkbox_group::value_of(&app.doc, group), ["email"]);
}

#[test]
fn keys_move_focus_and_toggle_without_moving_selection() {
	let mut app = App::new();
	let (_, rows, _) = mount(&mut app, CheckboxGroup::new());
	app.doc.focus(rows[0]);
	app.key(Key::Down);
	assert_eq!(app.doc.focused(), Some(rows[1]));
	assert_eq!(states(&app, &rows), [false; 3]);
	app.key(Key::Space);
	app.key(Key::End);
	app.key(Key::Enter);
	assert_eq!(states(&app, &rows), [false, true, true]);
	app.key(Key::Home);
	assert_eq!(app.doc.focused(), Some(rows[0]));
}

#[test]
fn controlled_value_follows_the_app() {
	let mut app = App::new();
	let (group, rows, calls) = mount(&mut app, CheckboxGroup::new().value(["push"]));
	app.click(rows[0]);
	assert_eq!(states(&app, &rows), [false, true, false]);
	assert_eq!(calls.borrow().last().unwrap(), &["email", "push"]);
	checkbox_group::set_value(&mut app.doc, group, ["sms"]);
	app.settle();
	assert_eq!(states(&app, &rows), [false, false, true]);
}
