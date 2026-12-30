//! `components/input-copy/craft.md` 的行为。

mod field_stage;

use std::{cell::Cell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{InputCopy, InputCopyVariant, input_copy};

fn mount(app: &mut App, copy: InputCopy) -> (NodeId, NodeId) {
	let host = app.host();
	let root = copy.mount(&mut app.doc, host);
	app.settle();
	let button = app.one(root, "button");
	(root, button)
}

#[test]
fn click_copies_and_resets_after_two_seconds() {
	let mut app = App::new();
	let count = Rc::new(Cell::new(0));
	let hits = count.clone();
	let (root, button) =
		mount(&mut app, InputCopy::new("npm i zerx").on_copy(move |_| hits.set(hits.get() + 1)));
	let name = app.attr(button, "aria-label");

	app.click(button);
	assert_eq!(app.doc.copied(), Some("npm i zerx"));
	assert!(input_copy::is_copied(&app.doc, root));
	assert_eq!(app.attr(button, "aria-label").as_deref(), Some("Copied"));

	// 再点一次重新计时。
	app.run(1500.0);
	app.click(button);
	app.run(1500.0);
	assert!(input_copy::is_copied(&app.doc, root));
	app.run(600.0);
	assert!(!input_copy::is_copied(&app.doc, root));
	assert_eq!(app.attr(button, "aria-label"), name);
	assert_eq!(count.get(), 2);
}

#[test]
fn keyboard_copies() {
	let mut app = App::new();
	let (root, button) =
		mount(&mut app, InputCopy::new("token").variant(InputCopyVariant::Button));
	app.doc.focus(button);
	app.key(Key::Enter);
	assert_eq!(app.doc.copied(), Some("token"));
	assert!(input_copy::is_copied(&app.doc, root));
}

#[test]
fn disabled_does_not_copy() {
	let mut app = App::new();
	let (root, button) = mount(&mut app, InputCopy::new("code").disabled(true));
	app.click(button);
	assert_eq!(app.doc.copied(), None);
	assert!(!input_copy::is_copied(&app.doc, root));
}

#[test]
fn label_names_the_button_and_empty_label_is_ignored() {
	let mut app = App::new();
	let (root, button) = mount(&mut app, InputCopy::new("x").label("Share link"));
	let ids = app.attr(button, "aria-labelledby").expect("labelled");
	let names: Vec<String> = ids
		.split_whitespace()
		.map(|id| {
			let node = app.doc.get_element_by_id(id).expect("exists");
			app
				.attr(node, "aria-label")
				.unwrap_or_else(|| app.doc.text_content(node))
		})
		.collect();
	assert_eq!(names, ["Copy", "Share link"]);
	assert!(app.doc.text_content(root).contains("Share link"));

	let (_, bare) = mount(&mut app, InputCopy::new("x").label(""));
	assert_eq!(app.attr(bare, "aria-labelledby"), None);
	assert_eq!(app.attr(bare, "aria-label").as_deref(), Some("Copy to clipboard"));
}
