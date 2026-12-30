//! RadioGroup 的行为测试,场景见 `components/radio-group/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use selection_app::App;
use zerx_ui_brayer::{RadioGroup, radio_group};

type Calls = Rc<RefCell<Vec<String>>>;

fn mount(app: &mut App, group: RadioGroup) -> (NodeId, Vec<NodeId>, Calls) {
	let calls: Calls = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let group = group
		.item("daily", "Daily")
		.item("weekly", "Weekly")
		.item("monthly", "Monthly")
		.on_change(move |_, value| log.borrow_mut().push(value.to_owned()))
		.mount(&mut app.doc, host);
	app.settle();
	let rows = app.roles(group, "radio");
	(group, rows, calls)
}

fn states(app: &App, rows: &[NodeId]) -> Vec<bool> {
	rows.iter().map(|&row| app.checked(row)).collect()
}

#[test]
fn click_selects_and_clicking_again_keeps_it() {
	let mut app = App::new();
	let (group, rows, calls) = mount(&mut app, RadioGroup::new().default_value("daily"));
	app.click(rows[1]);
	app.click(rows[1]);
	assert_eq!(states(&app, &rows), [false, true, false]);
	assert_eq!(radio_group::value_of(&app.doc, group), "weekly");
	assert_eq!(*calls.borrow(), ["weekly"]);
}

#[test]
fn arrows_select_and_wrap() {
	let mut app = App::new();
	let (group, rows, _) = mount(&mut app, RadioGroup::new().default_value("daily"));
	app.doc.focus(rows[0]);
	app.key(Key::Up);
	assert_eq!(app.doc.focused(), Some(rows[2]));
	assert_eq!(radio_group::value_of(&app.doc, group), "monthly");
	app.key(Key::Down);
	assert_eq!(radio_group::value_of(&app.doc, group), "daily");
}

#[test]
fn horizontal_arrows_follow_rtl() {
	let mut app = App::new();
	app.doc.set_attr(app.host, "dir", "rtl");
	let (group, rows, _) = mount(&mut app, RadioGroup::new().default_value("daily"));
	app.doc.focus(rows[0]);
	app.key(Key::Left);
	assert_eq!(radio_group::value_of(&app.doc, group), "weekly");
}

#[test]
fn controlled_value_follows_the_app() {
	let mut app = App::new();
	let (group, rows, calls) = mount(&mut app, RadioGroup::new().value("daily"));
	app.click(rows[2]);
	assert_eq!(states(&app, &rows), [true, false, false]);
	assert_eq!(*calls.borrow(), ["monthly"]);
	radio_group::set_value(&mut app.doc, group, "monthly");
	app.settle();
	assert_eq!(states(&app, &rows), [false, false, true]);
}
