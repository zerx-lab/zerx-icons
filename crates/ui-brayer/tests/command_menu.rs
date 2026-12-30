//! CommandMenu 的行为测试,手感记录见 `components/command-menu/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{InputEvent, Key, Modifiers, NodeId, Tag};
use field_stage::App;
use zerx_ui_brayer::{
	CommandMenu, CommandMenuDialog, CommandMenuFooter, CommandMenuInput, CommandMenuItem,
	CommandMenuItemData, CommandMenuList, CommandMenuTab, CommandMenuTabs, command_menu,
};

type Log = Rc<RefCell<Vec<String>>>;

fn item(value: &str, label: &str) -> CommandMenuItemData {
	CommandMenuItemData::new(value, label)
}

fn actions() -> Vec<CommandMenuItemData> {
	vec![
		item("new-file", "New file").group("Project").description("In this project"),
		item("invite", "Invite teammate").group("Workspace").action("Send invite"),
		item("export", "Export").group("Project").disabled(true),
		item("search", "Search files").group("Project").keywords(["grep"]),
		item("theme", "Toggle theme").group("Workspace"),
	]
}

struct Mounted {
	root:  NodeId,
	input: NodeId,
}

fn parts(app: &mut App, root: NodeId, footer: bool) -> Mounted {
	let input = CommandMenuInput::new().mount(&mut app.doc, root);
	CommandMenuList::new().empty("No matching action").mount(&mut app.doc, root);
	if footer {
		CommandMenuFooter::new().mount(&mut app.doc, root);
	}
	app.settle();
	Mounted { root, input }
}

fn panel(app: &mut App) -> NodeId {
	let node = app.host();
	app.doc.set_style(node, "display: flex; flex-direction: column; width: 320px; max-height: 360px");
	node
}

fn mount(app: &mut App, menu: CommandMenu) -> Mounted {
	let host = panel(app);
	let root = menu.mount(&mut app.doc, host);
	let m = parts(app, root, true);
	app.doc.focus(m.input);
	app.settle();
	m
}

fn text_of(app: &App, root: NodeId, selector: &str) -> Vec<String> {
	app.all(root, selector).into_iter().map(|n| app.doc.text_content(n)).collect()
}

fn rows(app: &App, m: &Mounted) -> Vec<String> {
	app.all(m.root, ".zx-menu-item")
		.into_iter()
		.filter_map(|row| app.attr(row, "aria-label"))
		.collect()
}

fn row(app: &App, m: &Mounted, label: &str) -> NodeId {
	app.one(m.root, &format!(".zx-menu-item[aria-label='{label}']"))
}

/// `aria-activedescendant` 指向的行,它同时必须是画着高亮的那一行。
fn highlighted(app: &App, m: &Mounted) -> Option<String> {
	let id = app.attr(m.input, "aria-activedescendant")?;
	let row = app.all(m.root, &format!("[id='{id}']")).first().copied()?;
	assert_eq!(app.all(m.root, ".zx-menu-item[data-highlighted]"), [row]);
	app.attr(row, "aria-label")
}

fn action(app: &App, m: &Mounted) -> Vec<String> {
	text_of(app, m.root, "[data-part='action-label']")
}

fn key(app: &mut App, k: Key) {
	app.key(k);
	app.settle();
}

fn type_text(app: &mut App, text: &str) {
	app.type_text(text);
	app.settle();
}

fn primary() -> Modifiers {
	Modifiers { primary: true, ..Modifiers::default() }
}

#[test]
fn filter_needs_every_word_and_groups_keep_first_appearance_order() {
	let mut app = App::new();
	let m = mount(&mut app, CommandMenu::new(actions()));
	assert_eq!(text_of(&app, m.root, ".zx-menu-label"), ["Project", "Workspace"]);
	assert_eq!(rows(&app, &m), [
		"New file",
		"Export",
		"Search files",
		"Invite teammate",
		"Toggle theme",
	]);

	// 说明与关键词都参与匹配,每个词都要命中。
	type_text(&mut app, "file project");
	assert_eq!(rows(&app, &m), ["New file"]);
	app.doc.set_input_value(m.input, "");
	type_text(&mut app, "GREP");
	assert_eq!(rows(&app, &m), ["Search files"]);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Search files"));
}

#[test]
fn suggestions_lead_only_while_the_query_is_empty() {
	let mut app = App::new();
	let m = mount(
		&mut app,
		CommandMenu::new(actions())
			.suggestions(["theme", "search"])
			.suggestions_label("Recent"),
	);
	assert_eq!(rows(&app, &m)[..3], ["Toggle theme", "Search files", "New file"]);
	assert_eq!(rows(&app, &m).len(), 5, "建议项从原组移除");
	assert_eq!(text_of(&app, m.root, ".zx-menu-label")[0], "Recent");

	type_text(&mut app, "e");
	assert_eq!(text_of(&app, m.root, ".zx-menu-label"), ["Project", "Workspace"]);
}

#[test]
fn arrows_wrap_past_disabled_rows_and_home_end_need_an_empty_query() {
	let mut app = App::new();
	let m = mount(&mut app, CommandMenu::new(actions()));
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));
	key(&mut app, Key::Down);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Search files"));
	key(&mut app, Key::Up);
	key(&mut app, Key::Up);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Toggle theme"));
	key(&mut app, Key::Down);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));
	key(&mut app, Key::End);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Toggle theme"));
	key(&mut app, Key::Home);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));

	type_text(&mut app, "e");
	key(&mut app, Key::End);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));
	assert_eq!(app.doc.focused(), Some(m.input));
}

#[test]
fn enter_and_click_run_the_row_then_the_root_and_keep_focus() {
	let mut app = App::new();
	let log = Log::default();
	let (own, root) = (log.clone(), log.clone());
	let m = mount(
		&mut app,
		CommandMenu::new([
			item("a", "Alpha").on_select(move |_| own.borrow_mut().push("row".into())),
			item("b", "Beta"),
			item("c", "Gamma").disabled(true),
		])
		.on_select(move |_, item| root.borrow_mut().push(item.value().to_owned())),
	);
	key(&mut app, Key::Enter);
	assert_eq!(*log.borrow(), ["row", "a"]);

	log.borrow_mut().clear();
	app.click(row(&app, &m, "Beta"));
	app.settle();
	assert_eq!(*log.borrow(), ["b"]);
	assert_eq!(app.doc.focused(), Some(m.input));

	log.borrow_mut().clear();
	app.click(row(&app, &m, "Gamma"));
	app.settle();
	assert!(log.borrow().is_empty());
}

#[test]
fn custom_rows_fall_back_to_the_data_callback_and_action() {
	let mut app = App::new();
	let log = Log::default();
	let own = log.clone();
	let host = panel(&mut app);
	let root = CommandMenu::new([item("main", "main")
		.action("Switch")
		.on_select(move |_| own.borrow_mut().push("data".into()))])
	.mount(&mut app.doc, host);
	let input = CommandMenuInput::new().mount(&mut app.doc, root);
	CommandMenuList::new()
		.render_item(|item| CommandMenuItem::new(item.value(), "Branch main"))
		.mount(&mut app.doc, root);
	CommandMenuFooter::new().mount(&mut app.doc, root);
	app.doc.focus(input);
	app.settle();
	let m = Mounted { root, input };
	assert_eq!(action(&app, &m), ["Switch"]);
	key(&mut app, Key::Enter);
	assert_eq!(*log.borrow(), ["data"]);
}

#[test]
fn pointer_moves_the_one_highlight_and_leaving_keeps_it_for_enter() {
	let mut app = App::new();
	let log = Log::default();
	let root = log.clone();
	let m = mount(
		&mut app,
		CommandMenu::new(actions())
			.on_select(move |_, item| root.borrow_mut().push(item.value().to_owned())),
	);
	assert_eq!(action(&app, &m), ["New file"]);
	// 快速扫过几行,只剩最后一行亮着。
	for label in ["Search files", "Toggle theme", "Invite teammate"] {
		let target = row(&app, &m, label);
		let (x, y) = app.center(target);
		app.move_to(x, y);
	}
	app.settle();
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Invite teammate"));
	assert_eq!(action(&app, &m), ["Send invite"]);

	app.move_to(700.0, 600.0);
	app.settle();
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Invite teammate"));
	key(&mut app, Key::Enter);
	assert_eq!(*log.borrow(), ["invite"]);
}

#[test]
fn a_new_row_set_resets_the_highlight_but_equal_items_do_not() {
	let mut app = App::new();
	let m = mount(&mut app, CommandMenu::new(actions()));
	key(&mut app, Key::Down);
	command_menu::set_items(&mut app.doc, m.root, actions());
	app.settle();
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Search files"));

	command_menu::set_items(&mut app.doc, m.root, [item("x", "Xylophone"), item("y", "Yak")]);
	app.settle();
	assert_eq!(highlighted(&app, &m).as_deref(), Some("Xylophone"));
}

#[test]
fn no_match_keeps_the_list_height_and_escape_clears_only_a_non_empty_query() {
	let mut app = App::new();
	let changes = Log::default();
	let log = changes.clone();
	let m = mount(
		&mut app,
		CommandMenu::new(actions())
			.on_query_change(move |_, query| log.borrow_mut().push(query.to_owned())),
	);
	let full = app.height(m.root);
	type_text(&mut app, "f");
	let filtered = app.height(m.root);
	assert!(filtered < full, "面板高度跟着行数走:{filtered} < {full}");

	type_text(&mut app, "zzz");
	assert!(rows(&app, &m).is_empty());
	assert_eq!(app.attr(m.input, "aria-activedescendant"), None);
	assert!(action(&app, &m).is_empty());
	assert_eq!(app.height(m.root), filtered);

	key(&mut app, Key::Escape);
	assert_eq!(app.doc.input_value(m.input), "");
	assert_eq!(changes.borrow().last().map(String::as_str), Some(""));
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));
	let count = changes.borrow().len();
	key(&mut app, Key::Escape);
	assert_eq!(changes.borrow().len(), count);
}

#[test]
fn composing_text_neither_filters_nor_runs_a_row() {
	let mut app = App::new();
	let log = Log::default();
	let root = log.clone();
	let m = mount(
		&mut app,
		CommandMenu::new(actions())
			.on_select(move |_, item| root.borrow_mut().push(item.value().to_owned())),
	);
	app.input(InputEvent::Preedit { text: "zz".into(), cursor: None });
	app.settle();
	assert_eq!(rows(&app, &m).len(), 5);
	key(&mut app, Key::Enter);
	assert!(log.borrow().is_empty());
}

#[test]
fn keyboard_centers_the_target_row_and_returns_to_the_top() {
	let mut app = App::new();
	app.doc.reduced_motion = true;
	let items = (0..30).map(|i| item(&format!("{i}"), &format!("Row {i}")));
	let m = mount(&mut app, CommandMenu::new(items));
	let list = app.one(m.root, ".zx-menu-list");
	for _ in 0..12 {
		key(&mut app, Key::Down);
	}
	let target = row(&app, &m, "Row 12");
	let (row_y, list_y) = (app.center(target).1, app.center(list).1);
	assert!((row_y - list_y).abs() <= 1.0, "目标行居中:{row_y} 对 {list_y}");
	for _ in 0..12 {
		key(&mut app, Key::Up);
	}
	assert_eq!(app.doc.node(list).scroll.y, 0.0);
}

fn tabbed(app: &mut App, log: &Log) -> Mounted {
	let host = panel(app);
	let root = CommandMenu::new(actions()).mount(&mut app.doc, host);
	let input = CommandMenuInput::new().mount(&mut app.doc, root);
	let log = log.clone();
	CommandMenuTabs::new([CommandMenuTab::new("all", "All"), CommandMenuTab::new("files", "Files")])
		.on_value_change(move |doc, tab| {
			log.borrow_mut().push(tab.to_owned());
			let items = actions();
			let count = if tab == "all" { items.len() } else { 1 };
			command_menu::set_items(doc, root, items.into_iter().take(count));
		})
		.mount(&mut app.doc, root);
	CommandMenuList::new().mount(&mut app.doc, root);
	CommandMenuFooter::new().mount(&mut app.doc, root);
	app.doc.focus(input);
	app.settle();
	Mounted { root, input }
}

#[test]
fn horizontal_arrows_and_clicks_switch_tabs_without_leaving_the_input() {
	let mut app = App::new();
	let log = Log::default();
	let m = tabbed(&mut app, &log);
	assert_eq!(text_of(&app, m.root, "[data-part='hint']").len(), 2);
	type_text(&mut app, "e");
	key(&mut app, Key::Right);
	assert_eq!(rows(&app, &m), ["New file"]);
	key(&mut app, Key::Right);
	key(&mut app, Key::Left);
	assert_eq!(*log.borrow(), ["files", "all", "files"]);
	// 切页签不移动光标。
	assert_eq!(app.doc.input_value(m.input), "e");

	let all = app.all(m.root, "[role='tab']")[0];
	app.click(all);
	app.settle();
	assert_eq!(log.borrow().last().map(String::as_str), Some("all"));
	assert_eq!(app.doc.focused(), Some(m.input));
}

fn dialog(app: &mut App, spec: CommandMenuDialog, menu: CommandMenu) -> (NodeId, Mounted) {
	let host = app.host();
	let body = spec.mount(&mut app.doc, host);
	let root = menu.mount(&mut app.doc, body);
	let m = parts(app, root, true);
	(body, m)
}

fn button(app: &mut App) -> NodeId {
	let node = app.doc.create(Tag::Button);
	app.doc.set_text(node, "Open");
	let body = app.doc.body();
	app.doc.append(body, node);
	app.doc.focus(node);
	app.settle();
	node
}

fn toggle(app: &mut App) {
	app.key_with(Key::Char('k'), primary());
	app.settle();
}

#[test]
fn shortcut_toggles_the_dialog_and_focus_goes_to_the_input_and_back() {
	let mut app = App::new();
	let opener = button(&mut app);
	let (body, m) = dialog(&mut app, CommandMenuDialog::new(), CommandMenu::new(actions()));
	assert!(!command_menu::is_open(&app.doc, body));
	toggle(&mut app);
	assert!(command_menu::is_open(&app.doc, body));
	assert_eq!(app.doc.focused(), Some(m.input));
	assert!(text_of(&app, m.root, "[data-part='hint']").iter().any(|h| h.starts_with("Close")));
	toggle(&mut app);
	assert!(!command_menu::is_open(&app.doc, body));
	assert_eq!(app.doc.focused(), Some(opener));

	toggle(&mut app);
	type_text(&mut app, "file");
	key(&mut app, Key::Escape);
	assert!(!command_menu::is_open(&app.doc, body), "Escape 直接关闭,不只清查询");
	assert_eq!(app.doc.focused(), Some(opener));
}

#[test]
fn reopening_during_the_exit_starts_from_a_clean_menu() {
	let mut app = App::new();
	button(&mut app);
	let (body, m) = dialog(&mut app, CommandMenuDialog::new(), CommandMenu::new(actions()));
	toggle(&mut app);
	type_text(&mut app, "the");
	app.key_with(Key::Char('k'), primary());
	app.key_with(Key::Char('k'), primary());
	app.settle();
	assert!(command_menu::is_open(&app.doc, body));
	assert_eq!(app.doc.input_value(m.input), "");
	assert_eq!(rows(&app, &m).len(), 5);
	assert_eq!(highlighted(&app, &m).as_deref(), Some("New file"));
}

#[test]
fn picking_a_row_closes_the_dialog_unless_told_not_to() {
	for close in [true, false] {
		let mut app = App::new();
		let (body, _) = dialog(
			&mut app,
			CommandMenuDialog::new(),
			CommandMenu::new(actions()).close_on_select(close),
		);
		command_menu::set_open(&mut app.doc, body, true);
		app.settle();
		key(&mut app, Key::Enter);
		assert_eq!(command_menu::is_open(&app.doc, body), !close);
	}
}

#[test]
fn controlled_dialog_only_reports() {
	let mut app = App::new();
	let log = Log::default();
	let report = log.clone();
	let (body, _) = dialog(
		&mut app,
		CommandMenuDialog::new()
			.open(false)
			.on_open_change(move |_, open| report.borrow_mut().push(open.to_string())),
		CommandMenu::new(actions()),
	);
	toggle(&mut app);
	assert!(!command_menu::is_open(&app.doc, body));
	assert_eq!(*log.borrow(), ["true"]);
}

#[test]
fn one_shortcut_reaches_one_dialog_and_the_open_one_wins() {
	let mut app = App::new();
	let (first, _) = dialog(&mut app, CommandMenuDialog::new(), CommandMenu::new(actions()));
	let (second, _) = dialog(&mut app, CommandMenuDialog::new(), CommandMenu::new(actions()));
	toggle(&mut app);
	assert!(command_menu::is_open(&app.doc, second), "后挂载的响应");
	assert!(!command_menu::is_open(&app.doc, first));
	toggle(&mut app);
	assert!(!command_menu::is_open(&app.doc, second));

	command_menu::set_open(&mut app.doc, first, true);
	app.settle();
	toggle(&mut app);
	assert!(!command_menu::is_open(&app.doc, first));
	assert!(!command_menu::is_open(&app.doc, second));
}
