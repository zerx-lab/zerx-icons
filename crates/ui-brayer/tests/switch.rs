//! Switch 的行为测试,场景见 `components/switch/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use selection_app::App;
use zerx_ui_brayer::{Switch, switch};

fn mount(app: &mut App, control: Switch) -> (NodeId, Rc<RefCell<Vec<bool>>>) {
	let calls: Rc<RefCell<Vec<bool>>> = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let node = control
		.on_change(move |_, on| log.borrow_mut().push(on))
		.mount(&mut app.doc, host);
	app.settle();
	(node, calls)
}

/// 按住轨道横向拖 `dx` 后松手。
fn drag(app: &mut App, node: NodeId, dx: f32) {
	let track = app.all(node, "data-part", "track")[0];
	let (x, y) = app.center(track);
	app.down(x, y);
	app.move_to(x + dx / 2.0, y);
	app.move_to(x + dx, y);
	app.up(x + dx, y);
	app.settle();
}

#[test]
fn click_space_and_enter_toggle() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Switch::new("Sync"));
	app.click(node);
	assert!(app.checked(node));
	app.doc.focus(node);
	app.key(Key::Space);
	app.key(Key::Enter);
	assert_eq!(*calls.borrow(), [true, false, true]);
}

#[test]
fn drag_past_the_middle_toggles_once_and_a_short_one_does_not() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Switch::new("Sync"));
	drag(&mut app, node, 30.0);
	assert!(app.checked(node));
	drag(&mut app, node, -4.0);
	assert!(app.checked(node));
	drag(&mut app, node, -30.0);
	assert!(!app.checked(node));
	assert_eq!(*calls.borrow(), [true, false]);
}

#[test]
fn rtl_drags_toward_the_left_to_turn_on() {
	let mut app = App::new();
	app.doc.set_attr(app.host, "dir", "rtl");
	let (node, _) = mount(&mut app, Switch::new("Sync"));
	drag(&mut app, node, -30.0);
	assert!(app.checked(node));
}

#[test]
fn disabled_ignores_pointer_and_drag() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Switch::new("Sync").disabled(true));
	app.click(node);
	drag(&mut app, node, 30.0);
	assert!(!app.checked(node));
	assert!(calls.borrow().is_empty());
}

#[test]
fn controlled_value_follows_the_app() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Switch::new("Sync").checked(false));
	app.click(node);
	assert!(!app.checked(node));
	assert_eq!(*calls.borrow(), [true]);
	switch::set_checked(&mut app.doc, node, true);
	app.settle();
	assert!(app.checked(node));
}
