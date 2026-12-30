//! `components/thinking-steps/craft.md` 的行为。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	ThinkingStep, ThinkingStepDetails, ThinkingStepStatus, ThinkingSteps, ThinkingStepsContent,
	ThinkingStepsHeader, thinking_steps,
};

struct Parts {
	root:    NodeId,
	header:  NodeId,
	content: NodeId,
}

fn mount(app: &mut App, steps: ThinkingSteps) -> Parts {
	let host = app.host();
	let root = steps.mount(&mut app.doc, host);
	let header = ThinkingStepsHeader::new().mount(&mut app.doc, root);
	let content = ThinkingStepsContent::new().mount(&mut app.doc, root);
	Parts { root, header, content }
}

fn step(app: &mut App, parts: &Parts, step: ThinkingStep) -> NodeId {
	let node = step.mount(&mut app.doc, parts.content);
	app.settle();
	node
}

fn expanded(app: &App, header: NodeId) -> bool {
	app.attr(header, "aria-expanded").as_deref() == Some("true")
}

#[test]
fn open_order_is_controlled_then_reader_then_running_then_default() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new().running(true));
	app.settle();
	assert!(expanded(&app, parts.header));
	// 没动过手:流结束自动收起。
	thinking_steps::set_running(&mut app.doc, parts.root, false);
	app.settle();
	assert!(!expanded(&app, parts.header));
	// 读者开合过就以他为准。
	app.click(parts.header);
	app.settle();
	assert!(expanded(&app, parts.header));
	thinking_steps::set_running(&mut app.doc, parts.root, true);
	thinking_steps::set_running(&mut app.doc, parts.root, false);
	app.settle();
	assert!(expanded(&app, parts.header));
	// 受控值压过一切。
	thinking_steps::set_open(&mut app.doc, parts.root, Some(false));
	app.settle();
	assert!(!expanded(&app, parts.header));
}

#[test]
fn controlled_header_only_reports_the_request() {
	let mut app = App::new();
	let seen = Rc::new(RefCell::new(Vec::new()));
	let log = seen.clone();
	let steps = ThinkingSteps::new()
		.open(true)
		.on_open_change(move |_, open| log.borrow_mut().push(open));
	let parts = mount(&mut app, steps);
	app.settle();
	app.click(parts.header);
	app.settle();
	assert!(expanded(&app, parts.header));
	assert_eq!(*seen.borrow(), [false]);
}

#[test]
fn keyboard_toggles_and_a_closed_panel_leaves_the_tab_order() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	let link = step(&mut app, &parts, ThinkingStep::new("Guide").href("/guide").last(true));
	let link = app.one(link, "a");
	app.doc.focus(parts.header);
	app.key(Key::Enter);
	app.settle();
	assert!(!expanded(&app, parts.header));
	app.key(Key::Tab);
	assert_ne!(app.doc.focused(), Some(link));
	app.doc.focus(parts.header);
	app.key(Key::Space);
	app.settle();
	assert!(expanded(&app, parts.header));
	app.key(Key::Tab);
	assert_eq!(app.doc.focused(), Some(link));
	let controls = app.attr(parts.header, "aria-controls").expect("set");
	assert!(app.doc.get_element_by_id(&controls).is_some());
}

#[test]
fn quick_clicks_end_at_the_last_one() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	step(&mut app, &parts, ThinkingStep::new("Done").last(true));
	let open = app.height(parts.root);
	app.click(parts.header);
	app.run(40.0);
	app.click(parts.header);
	app.run(40.0);
	app.click(parts.header);
	app.run(40.0);
	app.click(parts.header);
	app.settle();
	assert!(expanded(&app, parts.header));
	assert!((app.height(parts.root) - open).abs() < 0.5);
}

#[test]
fn pending_steps_take_no_room_until_appended() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	app.settle();
	let empty = app.height(parts.root);
	let node = step(
		&mut app,
		&parts,
		ThinkingStep::new("Later").status(ThinkingStepStatus::Pending),
	);
	assert!((app.height(parts.root) - empty).abs() < 0.5);
	thinking_steps::set_status(&mut app.doc, node, ThinkingStepStatus::Complete);
	app.run(32.0);
	let growing = app.height(node);
	app.settle();
	let full = app.height(node);
	assert!(full > 20.0, "{full}");
	assert!(growing < full, "高度应当撑开而不是跳到位:{growing} / {full}");
}

#[test]
fn steps_added_while_closed_open_with_the_panel() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new().default_open(false));
	let node = step(&mut app, &parts, ThinkingStep::new("Done").last(true));
	assert!(app.height(node) < 0.5);
	app.click(parts.header);
	app.settle();
	assert!(app.height(node) > 20.0);
}

#[test]
fn active_label_gets_an_ellipsis_and_loses_it() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	let node = step(
		&mut app,
		&parts,
		ThinkingStep::new("Fix the theme").status(ThinkingStepStatus::Active),
	);
	let label = app.one(node, "[data-part='step-label']");
	assert_eq!(app.doc.text_content(label), "Fix the theme…");
	thinking_steps::set_status(&mut app.doc, node, ThinkingStepStatus::Complete);
	assert_eq!(app.doc.text_content(label), "Fix the theme");
}

#[test]
fn only_web_addresses_and_site_paths_become_links() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	for (href, link) in [
		("https://vite.dev/guide/build", true),
		("HTTP://example.com", true),
		("/docs", true),
		("javascript:alert(1)", false),
		("data:text/html,x", false),
		("//evil.example", false),
		("/\\evil.example", false),
		("https://a\n.example", false),
	] {
		let node = step(&mut app, &parts, ThinkingStep::new("Open").href(href));
		assert_eq!(!app.all(node, "a").is_empty(), link, "{href:?}");
	}
}

#[test]
fn details_open_on_their_own_without_moving_the_root() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	let node = step(&mut app, &parts, ThinkingStep::new("Read 3 pages").last(true));
	ThinkingStepDetails::new("Opened 2 files")
		.details(["Read a.md", "Read b.md"])
		.mount(&mut app.doc, node);
	app.settle();
	let trigger = app.one(node, "[data-part='details'] > [data-part='header']");
	assert!(!expanded(&app, trigger));
	let closed = app.height(parts.root);
	app.click(trigger);
	app.settle();
	assert!(expanded(&app, trigger));
	assert!(expanded(&app, parts.header));
	assert!(app.height(parts.root) > closed + 20.0);
}

#[test]
fn rtl_puts_the_rail_on_the_right() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	app.doc.set_attr(parts.root, "dir", "rtl");
	let node = step(&mut app, &parts, ThinkingStep::new("Done").last(true));
	let rail = app.one(node, "[data-part='rail']");
	let column = app.one(node, "[data-part='column']");
	assert!(app.center(rail).0 > app.center(column).0);
}

#[test]
fn long_text_wraps_inside_the_root_width() {
	let mut app = App::new();
	let parts = mount(&mut app, ThinkingSteps::new());
	app.settle();
	let width = app.doc.rect(parts.root).raw().w;
	let node = step(&mut app, &parts, ThinkingStep::new("unbreakable".repeat(12)));
	assert!((app.doc.rect(parts.root).raw().w - width).abs() < 0.5);
	let label = app.one(node, "[data-part='step-label']");
	let rect = app.doc.rect(label).raw();
	assert!(rect.w <= width && rect.h > 30.0, "{rect:?}");
}
