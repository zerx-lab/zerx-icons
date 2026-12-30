//! `components/thinking-indicator/craft.md` 的行为。

mod field_stage;

use brayer::ui::NodeId;
use field_stage::App;
use zerx_ui_brayer::ThinkingIndicator;

fn mount(app: &mut App) -> NodeId {
	let host = app.host();
	let root = ThinkingIndicator::new().mount(&mut app.doc, host);
	app.settle();
	root
}

fn word(app: &mut App, root: NodeId) -> String {
	let active = app.one(root, "[data-part='word'][data-state='active']");
	app.doc.text_content(active)
}

#[test]
fn cycles_words_every_four_seconds_and_wraps() {
	let mut app = App::new();
	let root = mount(&mut app);
	assert_eq!(word(&mut app, root), "Thinking");
	for expected in ["Pondering", "Planning", "Refining", "Thinking"] {
		app.run(4000.0);
		assert_eq!(word(&mut app, root), expected);
	}
}

#[test]
fn reduced_motion_keeps_the_first_word() {
	let mut app = App::new();
	app.doc.reduced_motion = true;
	let root = mount(&mut app);
	app.run(9000.0);
	assert_eq!(word(&mut app, root), "Thinking");
}
