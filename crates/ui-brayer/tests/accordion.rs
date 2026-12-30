//! Accordion 的行为测试,场景见 `components/accordion/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId, Tag};
use selection_app::App;
use zerx_ui_brayer::{Accordion, AccordionItem, AccordionType, accordion};

struct Fixture {
	root:     NodeId,
	triggers: Vec<NodeId>,
	panels:   Vec<NodeId>,
	bodies:   Vec<NodeId>,
	calls:    Rc<RefCell<Vec<Vec<String>>>>,
}

/// 三项 `a`、`b`、`c`;`disabled` 指定不可开合的那一项。
fn mount(app: &mut App, config: Accordion, disabled: Option<&str>) -> Fixture {
	let calls: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let root = config
		.on_value_change(move |_, value| log.borrow_mut().push(value.to_vec()))
		.mount(&mut app.doc, host);
	let bodies = ["a", "b", "c"]
		.map(|value| {
			let body = AccordionItem::new(value, value.to_uppercase())
				.disabled(disabled == Some(value))
				.mount(&mut app.doc, root);
			app.doc.set_text(body, "Some content that takes a line or two of the panel.");
			body
		})
		.to_vec();
	app.settle();
	let triggers = app.all(root, "type", "button");
	let panels = app.roles(root, "region");
	Fixture { root, triggers, panels, bodies, calls }
}

fn expanded(app: &App, fixture: &Fixture) -> Vec<bool> {
	fixture
		.triggers
		.iter()
		.map(|&t| app.attr(t, "aria-expanded").as_deref() == Some("true"))
		.collect()
}

fn height(app: &mut App, node: NodeId) -> f32 {
	app.rect(node).3
}

#[test]
fn single_mode_keeps_one_item_open() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group(), None);
	app.click(fixture.triggers[0]);
	app.settle();
	app.click(fixture.triggers[1]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, true, false]);
	assert_eq!(height(&mut app, fixture.panels[0]), 0.0);
	assert!(height(&mut app, fixture.panels[1]) > 20.0);
	app.click(fixture.triggers[1]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, false, false]);
	assert_eq!(*fixture.calls.borrow(), [vec!["a".to_owned()], vec!["b".to_owned()], vec![]]);
}

#[test]
fn not_collapsible_keeps_the_open_item_open() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group().collapsible(false).default_value(["a"]), None);
	app.click(fixture.triggers[0]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [true, false, false]);
	assert!(fixture.calls.borrow().is_empty());
	app.click(fixture.triggers[2]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, false, true]);
}

#[test]
fn multiple_mode_opens_items_independently() {
	let mut app = App::new();
	let config = Accordion::new().kind(AccordionType::Multiple).default_value(["a", "b"]);
	let fixture = mount(&mut app, config, None);
	app.click(fixture.triggers[2]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [true, true, true]);
	app.click(fixture.triggers[0]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, true, true]);
	assert_eq!(accordion::value(&app.doc, fixture.root), ["b", "c"]);
}

#[test]
fn arrows_cycle_the_triggers_and_skip_disabled_ones() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group(), Some("b"));
	let [a, c] = [fixture.triggers[0], fixture.triggers[2]];
	app.doc.focus(a);
	app.key(Key::Down);
	assert_eq!(app.doc.focused(), Some(c));
	app.key(Key::Down);
	assert_eq!(app.doc.focused(), Some(a));
	app.key(Key::Up);
	assert_eq!(app.doc.focused(), Some(c));
	app.key(Key::Home);
	assert_eq!(app.doc.focused(), Some(a));
	app.key(Key::End);
	assert_eq!(app.doc.focused(), Some(c));
	app.key(Key::Enter);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, false, true]);
	app.key(Key::Space);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, false, false]);
}

#[test]
fn disabled_item_does_not_open() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group(), Some("b"));
	app.click(fixture.triggers[1]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, false, false]);
	assert!(fixture.calls.borrow().is_empty());
}

#[test]
fn controlled_value_only_follows_the_app() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group().value(["a"]), None);
	app.click(fixture.triggers[1]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [true, false, false]);
	assert_eq!(*fixture.calls.borrow(), [vec!["b".to_owned()]]);
	accordion::set_value(&mut app.doc, fixture.root, ["b"]);
	app.run(32.0);
	let half = height(&mut app, fixture.panels[1]);
	app.settle();
	assert_eq!(expanded(&app, &fixture), [false, true, false]);
	assert!(half > 0.0 && half < height(&mut app, fixture.panels[1]));
}

#[test]
fn closing_mid_flight_continues_from_the_current_height() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group().default_value(["a"]), None);
	// 挂载时已展开的项不播动画。
	let full = height(&mut app, fixture.panels[0]);
	assert!(full > 20.0);
	app.click(fixture.triggers[1]);
	app.run(24.0);
	let half = height(&mut app, fixture.panels[1]);
	assert!(half > 0.0 && half < full, "half open: {half} of {full}");
	app.click(fixture.triggers[1]);
	let turned = height(&mut app, fixture.panels[1]);
	assert!(turned > 0.0 && turned <= full, "no jump when turning back: {turned}");
	app.settle();
	assert_eq!(height(&mut app, fixture.panels[1]), 0.0);
}

#[test]
fn reduced_motion_sets_the_height_at_once() {
	let mut app = App::new();
	app.doc.reduced_motion = true;
	let fixture = mount(&mut app, Accordion::group(), None);
	app.click(fixture.triggers[0]);
	app.run(8.0);
	let at_once = height(&mut app, fixture.panels[0]);
	app.settle();
	assert_eq!(at_once, height(&mut app, fixture.panels[0]));
	assert!(at_once > 20.0);
}

#[test]
fn closed_content_leaves_the_tab_order() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group().default_value(["a"]), None);
	let inner = app.doc.create(Tag::Button);
	app.doc.set_text(inner, "Edit");
	app.doc.append(fixture.bodies[0], inner);
	app.settle();
	app.doc.focus(fixture.triggers[0]);
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(inner));
	app.click(fixture.triggers[0]);
	app.settle();
	app.doc.focus(fixture.triggers[0]);
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(fixture.triggers[1]));
}

#[test]
fn triggers_and_panels_point_at_each_other() {
	let mut app = App::new();
	let fixture = mount(&mut app, Accordion::group(), None);
	for (&trigger, &panel) in fixture.triggers.iter().zip(&fixture.panels) {
		assert_eq!(app.attr(trigger, "aria-controls"), app.attr(panel, "id"));
		assert_eq!(app.attr(panel, "aria-labelledby"), app.attr(trigger, "id"));
	}
}
