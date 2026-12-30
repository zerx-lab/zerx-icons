//! Select 的行为测试,场景编号见 `components/select/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, menu,
	select,
};

/// 装一个四项(第三项禁用)的 Select,返回根与 trigger。
fn mount(app: &mut App, root: Select, trigger: SelectTrigger) -> (NodeId, NodeId) {
	let host = app.host();
	mount_in(app, host, root, trigger)
}

fn mount_in(app: &mut App, host: NodeId, root: Select, trigger: SelectTrigger) -> (NodeId, NodeId) {
	let root = root.mount(&mut app.doc, host);
	let trigger = trigger.mount(&mut app.doc, root);
	SelectContent::new(|list| {
		list.item(SelectItem::new("a", "Apple"))
			.item(SelectItem::new("b", "Banana"))
			.item(SelectItem::new("c", "Cherry").disabled(true))
			.item(SelectItem::new("m", "Mango"));
	})
	.mount(&mut app.doc, root);
	app.settle();
	(root, trigger)
}

/// 记下每次 `on_value_change`。
fn recorded(select: Select) -> (Select, Rc<RefCell<Vec<String>>>) {
	let changes = Rc::new(RefCell::new(Vec::new()));
	let log = changes.clone();
	let select = select.on_value_change(move |_, value| log.borrow_mut().push(value.to_owned()));
	(select, changes)
}

fn row(app: &App, label: &str) -> NodeId {
	app.one(app.doc.body(), &format!(".zx-menu-item[aria-label='{label}']"))
}

fn focused(app: &App) -> Option<String> {
	app.attr(app.doc.focused()?, "aria-label")
}

fn text(app: &App, trigger: NodeId) -> String {
	app.doc.text_content(trigger)
}

#[test]
fn opens_on_press_at_the_picked_row_and_closes_after_confirming() {
	let mut app = App::new();
	let (select, changes) = recorded(Select::new().default_value("b"));
	let (root, trigger) = mount(&mut app, select, SelectTrigger::new());
	assert_eq!(text(&app, trigger), "Banana", "弹层没打开过也有标签");

	let (x, y) = app.center(trigger);
	app.down(x, y);
	assert!(menu::is_open(&app.doc, root), "按下当帧打开");
	assert_eq!(focused(&app).as_deref(), Some("Banana"));
	app.up(x, y);
	app.settle();

	let mango = row(&app, "Mango");
	app.click(mango);
	assert_eq!(*changes.borrow(), ["m"], "值当帧改变");
	assert_eq!(text(&app, trigger), "Mango");
	assert_eq!(app.attr(mango, "aria-selected").as_deref(), Some("true"));
	app.run(200.0);
	assert!(menu::is_open(&app.doc, root), "停一会儿再关");
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger));
}

#[test]
fn picking_the_same_value_closes_without_a_change() {
	let mut app = App::new();
	let (select, changes) = recorded(Select::new().default_value("a"));
	let (root, trigger) = mount(&mut app, select, SelectTrigger::new());
	app.click(trigger);
	app.settle();
	let apple = row(&app, "Apple");
	app.click(apple);
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert!(changes.borrow().is_empty());
}

#[test]
fn keys_open_move_without_wrapping_and_pick() {
	let mut app = App::new();
	let (root, trigger) = mount(&mut app, Select::new(), SelectTrigger::new());
	app.doc.focus(trigger);
	app.key(Key::Enter);
	assert!(menu::is_open(&app.doc, root));
	assert_eq!(focused(&app).as_deref(), Some("Apple"), "没有值时停在首行");
	app.key(Key::Up);
	assert_eq!(focused(&app).as_deref(), Some("Apple"), "首行再向上停住");
	app.key(Key::Down);
	app.key(Key::Down);
	assert_eq!(focused(&app).as_deref(), Some("Mango"), "跳过禁用项");
	app.key(Key::Down);
	assert_eq!(focused(&app).as_deref(), Some("Mango"), "末行再向下停住");
	app.key(Key::Enter);
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert_eq!(select::value(&app.doc, root), "m");
	assert_eq!(app.doc.focused(), Some(trigger));
}

#[test]
fn escape_and_tab_close_and_keep_the_value() {
	for key in [Key::Escape, Key::Tab] {
		let mut app = App::new();
		let (select, changes) = recorded(Select::new().default_value("a"));
		let (root, trigger) = mount(&mut app, select, SelectTrigger::new());
		app.doc.focus(trigger);
		app.key(Key::Down);
		app.key(Key::Down);
		app.key(key);
		app.settle();
		assert!(!menu::is_open(&app.doc, root), "{key:?}");
		assert!(changes.borrow().is_empty(), "{key:?}");
		assert_eq!(text(&app, trigger), "Apple");
	}
}

#[test]
fn typing_on_the_closed_trigger_changes_the_value() {
	let mut app = App::new();
	let (select, changes) = recorded(Select::new());
	let (root, trigger) = mount(&mut app, select, SelectTrigger::new());
	app.doc.focus(trigger);
	app.key(Key::Char('b'));
	assert!(!menu::is_open(&app.doc, root));
	assert_eq!(text(&app, trigger), "Banana");
	app.run(600.0);
	app.key(Key::Char('c'));
	assert_eq!(text(&app, trigger), "Banana", "禁用项打字也跳过");
	app.run(600.0);
	app.key(Key::Char('m'));
	assert_eq!(*changes.borrow(), ["b", "m"]);
}

#[test]
fn disabled_select_and_disabled_rows_cannot_be_picked() {
	let mut app = App::new();
	let (root, trigger) = mount(&mut app, Select::new().disabled(true), SelectTrigger::new());
	app.click(trigger);
	app.doc.focus(trigger);
	app.key(Key::Down);
	app.key(Key::Char('b'));
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert_eq!(select::value(&app.doc, root), "");

	select::set_disabled(&mut app.doc, root, false);
	app.click(trigger);
	app.settle();
	assert!(menu::is_open(&app.doc, root));
	let cherry = row(&app, "Cherry");
	app.click(cherry);
	app.settle();
	assert!(menu::is_open(&app.doc, root));
	assert_eq!(select::value(&app.doc, root), "");
}

#[test]
fn controlled_value_follows_the_owner() {
	let mut app = App::new();
	let (select, changes) = recorded(Select::new().value("a"));
	let (root, trigger) = mount(&mut app, select, SelectTrigger::new());
	app.click(trigger);
	app.settle();
	let banana = row(&app, "Banana");
	app.click(banana);
	app.settle();
	assert_eq!(*changes.borrow(), ["b"]);
	assert_eq!(text(&app, trigger), "Apple", "受控时由使用者改");

	select::set_value(&mut app.doc, root, "m");
	app.frame(8.0);
	assert_eq!(text(&app, trigger), "Mango");
	select::set_value(&mut app.doc, root, "");
	app.frame(8.0);
	assert_eq!(text(&app, trigger), "Select…");
}

#[test]
fn drag_release_picks_another_row_but_not_the_picked_one_too_soon() {
	for (target, picked) in [("Mango", "m"), ("Apple", "a")] {
		let mut app = App::new();
		let (root, trigger) = mount(&mut app, Select::new().default_value("a"), SelectTrigger::new());
		let (x, y) = app.center(trigger);
		app.down(x, y);
		// 进场结束后行才在最终位置。
		app.run(160.0);
		let target_row = row(&app, target);
		let (tx, ty) = app.center(target_row);
		app.doc.handle_input(brayer::ui::InputEvent::PointerMove {
			x:       tx,
			y:       ty,
			pointer: brayer::ui::Pointer { pressure: 0.5, ..brayer::ui::Pointer::MOUSE },
			mods:    brayer::ui::Modifiers::default(),
		});
		app.frame(8.0);
		app.up(tx, ty);
		app.settle();
		assert_eq!(select::value(&app.doc, root), picked, "{target}");
		assert_eq!(menu::is_open(&app.doc, root), picked == "a", "{target}");
	}
}

#[test]
fn error_is_announced_and_removed() {
	let mut app = App::new();
	let (root, trigger) =
		mount(&mut app, Select::new(), SelectTrigger::new().error("Choose a fruit."));
	assert_eq!(app.attr(trigger, "aria-invalid").as_deref(), Some("true"));
	assert_eq!(app.description(trigger), ["Choose a fruit."]);

	select::set_error(&mut app.doc, root, None);
	app.frame(8.0);
	assert_eq!(app.attr(trigger, "aria-invalid"), None);
	assert!(app.description(trigger).is_empty());
	assert!(app.all(app.doc.body(), "[data-part='error']").is_empty());
}

#[test]
fn field_label_and_description_belong_to_the_trigger() {
	let mut app = App::new();
	let host = app.host();
	let field = Field::new().mount(&mut app.doc, host);
	let label = FieldLabel::new("Department")
		.html_for("department")
		.mount(&mut app.doc, field);
	let (root, trigger) =
		mount_in(&mut app, field, Select::new(), SelectTrigger::new().id("department"));
	FieldDescription::new("Where you work.").mount(&mut app.doc, field);
	app.settle();

	let labelled = app.attr(trigger, "aria-labelledby").expect("trigger is named");
	assert_eq!(app.doc.get_element_by_id(&labelled), Some(label));
	assert_eq!(app.description(trigger), ["Where you work."]);
	app.click(label);
	app.settle();
	assert!(menu::is_open(&app.doc, root), "点标签等于点控件");
}
