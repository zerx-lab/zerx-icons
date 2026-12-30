//! Autocomplete 的行为测试,手感记录见 `components/autocomplete/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	Autocomplete, AutocompleteContent, AutocompleteInput, autocomplete, menu,
};

const COMMANDS: [&str; 4] = ["git commit", "git checkout", "stash git", "git fetch"];

struct Mounted {
	root:    NodeId,
	input:   NodeId,
	panel:   NodeId,
	changes: Rc<RefCell<Vec<String>>>,
}

fn mount(app: &mut App, autocomplete: Autocomplete) -> Mounted {
	let changes = Rc::new(RefCell::new(Vec::new()));
	let log = changes.clone();
	let host = app.host();
	let root = autocomplete
		.on_value_change(move |_, value| log.borrow_mut().push(value.to_owned()))
		.mount(&mut app.doc, host);
	let input = AutocompleteInput::new().clearable(true).mount(&mut app.doc, root);
	let panel = AutocompleteContent::new()
		.empty("Nothing")
		.status()
		.mount(&mut app.doc, root);
	app.settle();
	app.doc.focus(input);
	app.settle();
	Mounted { root, input, panel, changes }
}

fn rows(app: &App, m: &Mounted) -> Vec<String> {
	app.all(m.panel, ".zx-menu-item")
		.into_iter()
		.filter_map(|row| app.attr(row, "aria-label"))
		.collect()
}

fn text(app: &App, m: &Mounted) -> String {
	app.doc.input_value(m.input).to_owned()
}

/// 行内补全画出的剩余部分。
fn ghost(app: &App, m: &Mounted) -> Option<String> {
	let field = app.doc.children(m.root)[0];
	let node = app.all(field, "[data-part='ghost-rest']").first().copied()?;
	Some(app.doc.text_content(node))
}

#[test]
fn starts_with_ranks_first_and_enter_without_highlight_keeps_the_typed_text() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(COMMANDS));
	app.type_text("git");
	app.settle();
	assert!(menu::is_open(&app.doc, m.root));
	assert_eq!(rows(&app, &m), ["git commit", "git checkout", "git fetch", "stash git"]);
	assert_eq!(app.attr(m.input, "aria-activedescendant"), None, "打字后没有高亮");

	app.key(Key::Enter);
	app.settle();
	assert!(!menu::is_open(&app.doc, m.root));
	assert_eq!(text(&app, &m), "git");
}

#[test]
fn the_inline_completion_follows_the_keyboard_row_and_tab_takes_it() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(COMMANDS));
	app.type_text("git c");
	app.settle();
	assert_eq!(ghost(&app, &m).as_deref(), Some("ommit"));
	app.key(Key::Down);
	app.key(Key::Down);
	app.settle();
	assert_eq!(ghost(&app, &m).as_deref(), Some("heckout"));
	app.key(Key::Tab);
	app.settle();
	assert_eq!(text(&app, &m), "git checkout");
	assert_eq!(app.doc.focused(), Some(m.input), "Tab 采纳时焦点不走");
	assert_eq!(ghost(&app, &m), None);
	assert_eq!(m.changes.borrow().last().map(String::as_str), Some("git checkout"));
}

#[test]
fn limit_counts_the_hidden_rows_and_empty_shows_its_message() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(COMMANDS).limit(2));
	app.type_text("git");
	app.settle();
	assert_eq!(rows(&app, &m).len(), 2);
	let status = app.one(m.panel, "[data-part='status']");
	assert_eq!(app.doc.text_content(status), "2 more");

	app.type_text("zz");
	app.settle();
	assert_eq!(app.doc.text_content(app.one(m.panel, ".zx-menu-empty")), "Nothing");
}

#[test]
fn escape_closes_then_clears() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(COMMANDS));
	app.type_text("git");
	app.settle();
	app.key(Key::Escape);
	app.settle();
	assert!(!menu::is_open(&app.doc, m.root));
	assert_eq!(text(&app, &m), "git");
	app.key(Key::Escape);
	app.settle();
	assert_eq!(text(&app, &m), "");
}

#[test]
fn async_results_keep_the_previous_rows_and_never_open_an_empty_box() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(Vec::<String>::new()).unfiltered().loading(true));
	app.type_text("re");
	app.settle();
	assert!(!menu::is_open(&app.doc, m.root), "还没有结果时不打开空框");

	autocomplete::set_items(&mut app.doc, m.root, ["react", "redux"]);
	autocomplete::set_loading(&mut app.doc, m.root, false);
	app.settle();
	assert!(menu::is_open(&app.doc, m.root));

	autocomplete::set_loading(&mut app.doc, m.root, true);
	app.type_text("a");
	app.settle();
	assert_eq!(rows(&app, &m), ["react", "redux"], "下一次结果到之前保留上一次");
}

#[test]
fn an_owner_that_writes_back_and_starts_loading_at_once_sees_no_empty_box() {
	let mut app = App::new();
	let host = app.host();
	let root = Autocomplete::new(Vec::<String>::new())
		.unfiltered()
		.value("")
		.on_value_change(move |doc, query| {
			let root = doc.children(host)[0];
			autocomplete::set_value(doc, root, query);
			autocomplete::set_loading(doc, root, true);
		})
		.mount(&mut app.doc, host);
	let input = AutocompleteInput::new().mount(&mut app.doc, root);
	AutocompleteContent::new()
		.empty("Nothing")
		.mount(&mut app.doc, root);
	app.settle();
	app.doc.focus(input);
	app.type_text("re");
	app.settle();
	assert!(!menu::is_open(&app.doc, root), "首批结果到之前不弹「无结果」");
}

#[test]
fn controlled_text_reverts_unless_the_owner_writes_it_back() {
	let mut app = App::new();
	let m = mount(&mut app, Autocomplete::new(COMMANDS).value("git"));
	app.type_text("x");
	app.settle();
	assert_eq!(m.changes.borrow().last().map(String::as_str), Some("gitx"));
	assert_eq!(text(&app, &m), "git");
	autocomplete::set_value(&mut app.doc, m.root, "stash");
	assert_eq!(text(&app, &m), "stash");
}
