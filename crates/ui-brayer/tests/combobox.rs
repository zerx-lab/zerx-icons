//! Combobox 的行为测试,手感记录见 `components/combobox/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	Combobox, ComboboxChips, ComboboxContent, ComboboxInput, combobox, menu,
};

const FRUIT: [&str; 4] = ["Apple", "Banana", "Cherry", "Mango"];

struct Mounted {
	root:    NodeId,
	input:   NodeId,
	panel:   NodeId,
	changes: Rc<RefCell<Vec<Vec<String>>>>,
}

fn mount(app: &mut App, combobox: Combobox, multiple: bool) -> Mounted {
	let changes = Rc::new(RefCell::new(Vec::new()));
	let log = changes.clone();
	let host = app.host();
	let root = combobox
		.multiple(multiple)
		.on_value_change(move |_, value| log.borrow_mut().push(value.to_vec()))
		.mount(&mut app.doc, host);
	let input = if multiple {
		ComboboxChips::new().mount(&mut app.doc, root)
	} else {
		ComboboxInput::new().clearable(true).mount(&mut app.doc, root)
	};
	let panel = ComboboxContent::new()
		.empty("Nothing")
		.all_selected("All picked")
		.mount(&mut app.doc, root);
	app.settle();
	Mounted { root, input, panel, changes }
}

/// 面板里各行的标签,按显示顺序。
fn rows(app: &App, m: &Mounted) -> Vec<String> {
	app.all(m.panel, ".zx-menu-item")
		.into_iter()
		.filter_map(|row| app.attr(row, "aria-label"))
		.collect()
}

fn row(app: &App, m: &Mounted, label: &str) -> NodeId {
	app.one(m.panel, &format!(".zx-menu-item[aria-label='{label}']"))
}

/// `aria-activedescendant` 指向的行的标签。
fn highlighted(app: &App, m: &Mounted) -> Option<String> {
	let id = app.attr(m.input, "aria-activedescendant")?;
	let row = app.all(m.panel, &format!("[id='{id}']")).first().copied()?;
	app.attr(row, "aria-label")
}

fn chips(app: &App, m: &Mounted) -> Vec<String> {
	let field = app.doc.children(m.root)[0];
	app.all(field, "[data-part='chip']")
		.into_iter()
		.filter_map(|chip| app.attr(chip, "aria-label"))
		.collect()
}

fn text(app: &App, m: &Mounted) -> String {
	app.doc.input_value(m.input).to_owned()
}

fn focus(app: &mut App, m: &Mounted) {
	app.doc.focus(m.input);
	app.settle();
}

#[test]
fn typing_filters_and_enter_picks_the_first_match() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT), false);
	focus(&mut app, &m);
	app.type_text("an");
	app.settle();
	assert!(menu::is_open(&app.doc, m.root), "打字即打开");
	assert_eq!(rows(&app, &m), ["Banana", "Mango"]);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Banana"), "首个匹配行高亮");
	assert_eq!(app.doc.focused(), Some(m.input), "焦点留在输入框");

	app.key(Key::Down);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Mango"));
	app.key(Key::Enter);
	app.settle();
	assert_eq!(*m.changes.borrow(), [vec!["Mango".to_owned()]]);
	assert_eq!(text(&app, &m), "Mango");
	assert!(!menu::is_open(&app.doc, m.root));
	assert_eq!(app.doc.focused(), Some(m.input));
}

#[test]
fn closing_without_a_pick_restores_the_label_and_escape_then_clears() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT).default_value(["Cherry"]), false);
	assert_eq!(text(&app, &m), "Cherry");
	focus(&mut app, &m);
	app.doc.set_input_value(m.input, "");
	app.type_text("zz");
	app.settle();
	assert_eq!(rows(&app, &m), Vec::<String>::new());
	assert_eq!(app.doc.text_content(app.one(m.panel, ".zx-menu-empty")), "Nothing");

	app.key(Key::Escape);
	app.settle();
	assert!(!menu::is_open(&app.doc, m.root));
	assert_eq!(text(&app, &m), "Cherry", "查询丢弃,框里回到选中项");
	assert!(m.changes.borrow().is_empty());

	app.key(Key::Escape);
	app.settle();
	assert_eq!(text(&app, &m), "");
	assert_eq!(*m.changes.borrow(), [Vec::<String>::new()]);
}

#[test]
fn reopening_shows_every_row_again_even_during_the_exit() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT), false);
	focus(&mut app, &m);
	app.type_text("man");
	app.settle();
	app.key(Key::Escape);
	app.run(16.0);
	app.key(Key::Down);
	app.settle();
	assert!(menu::is_open(&app.doc, m.root));
	assert_eq!(rows(&app, &m), FRUIT, "上一次的查询不残留");
}

#[test]
fn multiple_toggles_chips_and_backspace_removes_the_last() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT).default_value(["Apple"]), true);
	assert_eq!(chips(&app, &m), ["Apple"]);
	focus(&mut app, &m);
	app.key(Key::Down);
	app.settle();
	let banana = row(&app, &m, "Banana");
	app.click(banana);
	app.settle();
	assert_eq!(chips(&app, &m), ["Apple", "Banana"]);
	assert!(menu::is_open(&app.doc, m.root), "没在过滤时选完不关");
	assert_eq!(app.doc.focused(), Some(m.input));

	app.key(Key::Backspace);
	app.settle();
	assert_eq!(chips(&app, &m), ["Apple"]);
	assert_eq!(combobox::value(&app.doc, m.root), ["Apple"]);

	// 过滤状态下选一项就关。
	app.type_text("man");
	app.settle();
	app.key(Key::Enter);
	app.settle();
	assert_eq!(chips(&app, &m), ["Apple", "Mango"]);
	assert!(!menu::is_open(&app.doc, m.root));
	assert_eq!(text(&app, &m), "");
}

#[test]
fn left_arrow_walks_chips_and_delete_moves_focus_on() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT).default_value(["Apple", "Banana"]), true);
	focus(&mut app, &m);
	app.key(Key::Left);
	let field = app.doc.children(m.root)[0];
	let nodes = app.all(field, "[data-part='chip']");
	assert_eq!(app.doc.focused(), Some(nodes[1]));
	app.key(Key::Left);
	assert_eq!(app.doc.focused(), Some(nodes[0]));
	app.key(Key::Delete);
	app.settle();
	assert_eq!(chips(&app, &m), ["Banana"]);
	let nodes = app.all(field, "[data-part='chip']");
	assert_eq!(app.doc.focused(), Some(nodes[0]), "焦点给同位置的下一个");
	app.key(Key::Right);
	assert_eq!(app.doc.focused(), Some(m.input));
}

#[test]
fn hidden_picked_rows_leave_the_list_and_say_so_when_none_is_left() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(["Ada", "Ben"]).hide_selected(true), true);
	focus(&mut app, &m);
	app.key(Key::Down);
	app.settle();
	app.key(Key::Enter);
	app.settle();
	assert_eq!(rows(&app, &m), ["Ben"]);
	app.key(Key::Down);
	app.key(Key::Enter);
	app.settle();
	assert_eq!(rows(&app, &m), Vec::<String>::new());
	assert_eq!(app.doc.text_content(app.one(m.panel, ".zx-menu-empty")), "All picked");
}

#[test]
fn creates_an_item_only_when_no_label_matches_exactly() {
	let mut app = App::new();
	let m = mount(
		&mut app,
		Combobox::new(["Bug", "Docs"]).on_create(|_, query| Some(query.into())),
		true,
	);
	focus(&mut app, &m);
	app.type_text("bug");
	app.settle();
	assert_eq!(rows(&app, &m), ["Bug"], "大小写不同也算同名");
	app.doc.set_input_value(m.input, "");
	app.type_text("Do");
	app.settle();
	assert_eq!(rows(&app, &m), ["Docs", "Create “Do”"]);
	app.key(Key::Down);
	app.key(Key::Enter);
	app.settle();
	assert_eq!(chips(&app, &m), ["Do"]);
	assert!(!menu::is_open(&app.doc, m.root));
}

#[test]
fn controlled_value_only_reports_until_the_owner_writes_it_back() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT).value(["Apple"]), false);
	focus(&mut app, &m);
	app.key(Key::Down);
	app.settle();
	let banana = row(&app, &m, "Banana");
	app.click(banana);
	app.settle();
	assert_eq!(*m.changes.borrow(), [vec!["Banana".to_owned()]]);
	assert_eq!(text(&app, &m), "Apple");
	combobox::set_value(&mut app.doc, m.root, ["Banana"]);
	assert_eq!(text(&app, &m), "Banana");
}

#[test]
fn disabled_field_neither_opens_nor_takes_keys() {
	let mut app = App::new();
	let m = mount(&mut app, Combobox::new(FRUIT).disabled(true), false);
	app.doc.focus(m.input);
	app.key(Key::Down);
	app.settle();
	assert!(!menu::is_open(&app.doc, m.root));
}
