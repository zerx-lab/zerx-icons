//! DataTable 的行为测试,场景见 `components/data-table/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Document, InputEvent, Key, Modifiers, NodeId, Pointer, PointerButton, Tag,
};
use selection_app::App;
use zerx_ui_brayer::{
	ColumnType, CommandMenuItemData, DataTable, DataTableCellEdit, DataTableColumn,
	DataTableFilter, DataTableFilterValue, DataTableOptions, DataTableRowMove,
	DataTableSelectionBar, DataTableSort, DataTableState, DataTableViewState, DataTableViews,
	DataTableViewsOptions, DataTableView, DataTableViewsState, OptionsFilterOp, UndoableRows,
	Value, move_rows, row_actions_column, select_column, RowAction, BadgeColor, DataTableOption,
};

#[derive(Clone, Debug, PartialEq)]
struct Person {
	id:       String,
	name:     String,
	age:      Option<f64>,
	children: Vec<Person>,
}

fn person(id: &str, name: &str, age: f64) -> Person {
	Person { id: id.to_owned(), name: name.to_owned(), age: Some(age), children: Vec::new() }
}

fn people() -> Vec<Person> {
	vec![person("a", "Cara", 30.0), person("b", "Abe", 50.0), person("c", "Bo", 40.0)]
}

fn name_column() -> DataTableColumn<Person> {
	DataTableColumn::new("name").header("Name").value(|p: &Person| p.name.clone())
}

fn age_column() -> DataTableColumn<Person> {
	DataTableColumn::new("age")
		.header("Age")
		.kind(ColumnType::Number)
		.value(|p: &Person| p.age)
}

fn options(data: Vec<Person>) -> DataTableOptions<Person> {
	DataTableOptions::new(data, [select_column(), name_column(), age_column()])
		.get_row_id(|p, _| p.id.clone())
}

struct Fixture {
	app:   App,
	table: DataTableState<Person>,
	root:  NodeId,
}

fn mount(
	options: DataTableOptions<Person>,
	build: impl FnOnce(DataTable<Person>) -> DataTable<Person>,
) -> Fixture {
	let mut app = App::new();
	app.doc.set_style(app.host, "width: 600px; padding: 16px");
	let table = DataTableState::new(options);
	let host = app.host;
	let root = build(DataTable::new(&table)).mount(&mut app.doc, host);
	app.settle();
	Fixture { app, table, root }
}

impl Fixture {
	fn row(&self, id: &str) -> NodeId {
		self.app.all(self.root, "data-row-id", id)[0]
	}

	fn cell(&self, id: &str, column: usize) -> NodeId {
		self.app.doc.children(self.row(id))[column]
	}

	fn focused_row(&self) -> Option<String> {
		let focused = self.app.doc.focused()?;
		self.app
			.doc
			.inclusive_ancestors(focused)
			.find_map(|n| self.app.attr(n, "data-row-id"))
	}

	fn focus_row(&mut self, id: &str) {
		let row = self.row(id);
		self.app.doc.focus(row);
		self.app.settle();
	}

	fn key(&mut self, key: Key) {
		self.app.key(key);
		self.app.settle();
	}

	fn key_with(&mut self, key: Key, mods: Modifiers) {
		self.app.key_with(key, mods);
		self.app.settle();
	}

	fn type_text(&mut self, text: &str) {
		self.app.doc.handle_input(InputEvent::Text(text.into()));
		self.app.settle();
	}

	fn selection(&self) -> Vec<String> {
		let mut ids = self.table.row_selection();
		ids.sort();
		ids
	}
}

fn find(doc: &Document, from: NodeId, matches: &dyn Fn(NodeId) -> bool) -> Option<NodeId> {
	if matches(from) {
		return Some(from);
	}
	doc.children(from).iter().find_map(|&child| find(doc, child, matches))
}

fn tag(app: &App, from: NodeId, tag: Tag) -> NodeId {
	find(&app.doc, from, &|n| app.doc.node(n).tag() == Some(tag)).expect("node with tag")
}

fn shift() -> Modifiers {
	Modifiers { shift: true, ..Modifiers::default() }
}

fn primary() -> Modifiers {
	Modifiers { primary: true, ..Modifiers::default() }
}

fn alt() -> Modifiers {
	Modifiers { alt: true, ..Modifiers::default() }
}

fn history(count: &Rc<RefCell<(u32, u32)>>) -> Fixture {
	let (undo, redo) = (Rc::clone(count), Rc::clone(count));
	mount(options(people()), move |t| {
		t.on_undo(move |_| undo.borrow_mut().0 += 1).on_redo(move |_| redo.borrow_mut().1 += 1)
	})
}

fn control() -> Modifiers {
	Modifiers { secondary: true, ..Modifiers::default() }
}

#[test]
fn control_works_like_command_for_selecting_all_undo_and_redo() {
	let count = Rc::default();
	let mut f = history(&count);
	f.focus_row("a");
	f.key_with(Key::Char('a'), control());
	assert_eq!(f.selection(), ["a", "b", "c"]);
	f.key_with(Key::Char('z'), control());
	f.key_with(Key::Char('y'), control());
	assert_eq!(*count.borrow(), (1, 1));
}

#[test]
fn the_last_used_table_undoes_after_focus_returns_to_the_page() {
	let count = Rc::default();
	let mut f = history(&count);
	f.focus_row("a");
	f.app.doc.blur();
	f.app.move_to(790.0, 630.0);
	f.key_with(Key::Char('z'), primary());
	assert_eq!(*count.borrow(), (1, 0));
}

#[test]
fn command_a_selects_all_while_the_pointer_is_over_the_table() {
	let mut f = mount(options(people()), |t| t);
	let head = f.app.all(f.root, "data-column", "name")[0];
	let (x, y) = f.app.center(head);
	f.app.move_to(x, y);
	f.key_with(Key::Char('a'), primary());
	assert_eq!(f.selection(), ["a", "b", "c"]);
}

#[test]
fn row_keys_follow_the_pointer_only_after_it_moves() {
	let mut f = mount(options(people()), |t| t);
	f.focus_row("a");
	let cell = f.cell("c", 1);
	let (x, y) = f.app.center(cell);
	f.app.move_to(x, y);
	f.key(Key::Char('x'));
	assert_eq!(f.selection(), ["c"]);
	assert_eq!(f.focused_row().as_deref(), Some("c"));
	// 指针停着不动:键盘走开后不被拉回去。
	f.key(Key::Up);
	f.key(Key::Char('x'));
	assert_eq!(f.selection(), ["b", "c"]);
}

#[test]
fn shift_clicking_heads_sorts_by_several_columns() {
	let mut f = mount(options(people()), |t| t);
	let head = f.app.all(f.root, "data-column", "name")[0];
	let (x, y) = f.app.center(head);
	f.app.move_to(x, y);
	let mods = shift();
	f.app.doc.handle_input(InputEvent::PointerDown {
		x,
		y,
		button: PointerButton::Primary,
		clicks: 1,
		pointer: Pointer::MOUSE,
		mods,
	});
	f.app.doc.handle_input(InputEvent::PointerUp {
		x,
		y,
		button: PointerButton::Primary,
		pointer: Pointer::MOUSE,
		mods,
	});
	f.app.settle();
	assert_eq!(f.table.sorting(), [DataTableSort::asc("name")]);
	assert_eq!(f.table.row_ids(), ["b", "c", "a"]);
}

#[test]
fn a_row_with_a_taller_cell_centers_the_other_cells() {
	let status = DataTableColumn::new("status")
		.header("Status")
		.kind(ColumnType::Select)
		.options([DataTableOption::new("paid").label("Paid").color(BadgeColor::Green)])
		.value(|_: &Person| "paid".to_owned());
	let mut f = mount(
		DataTableOptions::new(people(), [name_column(), status]).get_row_id(|p, _| p.id.clone()),
		|t| t,
	);
	let (name, badge) = (f.cell("a", 0), f.cell("a", 1));
	let (name, badge) = (f.app.doc.children(name)[0], f.app.doc.children(badge)[0]);
	let (name, badge) = (f.app.center(name), f.app.center(badge));
	assert_eq!(name.1, badge.1);
}

#[test]
fn page_holds_on_data_change_and_resets_on_a_new_query() {
	let data: Vec<Person> =
		(0..25).map(|i| person(&format!("p{i}"), &format!("Person {i}"), f64::from(i))).collect();
	let mut f = mount(options(data.clone()), |t| t);
	f.table.set_page_index(&mut f.app.doc, 1);
	f.app.settle();
	assert_eq!(f.table.row_ids()[0], "p10");
	f.table.set_data(&mut f.app.doc, data.into_iter().skip(1));
	f.app.settle();
	assert_eq!(f.table.row_ids()[0], "p11");
	assert_eq!(f.app.all(f.root, "data-row-id", "p11").len(), 1);
	f.table.set_sorting(&mut f.app.doc, vec![DataTableSort::desc("age")]);
	f.app.settle();
	assert_eq!(f.table.row_ids()[0], "p24");
}

#[test]
fn keyboard_moves_between_rows_and_selects() {
	let mut f = mount(options(people()), |t| t);
	f.focus_row("a");
	f.key(Key::Down);
	assert_eq!(f.focused_row().as_deref(), Some("b"));
	f.key(Key::Space);
	assert_eq!(f.selection(), ["b"]);
	f.key_with(Key::Down, shift());
	assert_eq!(f.selection(), ["b", "c"]);
	f.key_with(Key::Char('a'), primary());
	assert_eq!(f.selection(), ["a", "b", "c"]);
	f.key(Key::Escape);
	assert!(f.selection().is_empty());
}

fn selection_bar(f: &mut Fixture, ran: Rc<RefCell<Vec<String>>>) -> NodeId {
	let host = f.app.host;
	let bar = DataTableSelectionBar::new(&f.table)
		.actions(move |rows| {
			let ids: Vec<String> = rows.iter().map(|p| p.id.clone()).collect();
			let ran = ran.clone();
			vec![CommandMenuItemData::new("archive", "Archive").on_select(move |_| {
				ran.borrow_mut().extend(ids.clone());
			})]
		})
		.mount(&mut f.app.doc, host);
	f.app.settle();
	bar
}

fn toolbar(f: &Fixture, bar: NodeId) -> Option<NodeId> {
	f.app.all(bar, "role", "toolbar").first().copied()
}

#[test]
fn selection_bar_counts_rows_and_escape_clears_them() {
	let mut f = mount(options(people()), |t| t);
	let bar = selection_bar(&mut f, Rc::default());
	assert!(toolbar(&f, bar).is_none());
	f.table.set_row_selection(&mut f.app.doc, vec!["a".to_owned(), "b".to_owned()]);
	f.app.settle();
	let tools = toolbar(&f, bar).expect("bar is shown");
	let live = f.app.all(tools, "data-part", "sr")[0];
	assert_eq!(f.app.doc.text_content(live), "2 selected");
	let clear = find(&f.app.doc, tools, &|n| {
		f.app.attr(n, "aria-label").as_deref() == Some("Clear selection")
	})
	.expect("clear button");
	f.app.doc.focus(clear);
	f.key(Key::Escape);
	assert!(f.selection().is_empty());
	assert!(toolbar(&f, bar).is_none());
}

#[test]
fn actions_open_with_the_shortcut_only_while_rows_are_selected() {
	let mut f = mount(options(people()), |t| t);
	let ran: Rc<RefCell<Vec<String>>> = Rc::default();
	selection_bar(&mut f, ran.clone());
	f.focus_row("a");
	f.key_with(Key::Char('k'), primary());
	f.key(Key::Enter);
	assert!(ran.borrow().is_empty());
	f.app.key_with(Key::Escape, Modifiers::default());
	f.focus_row("c");
	f.key(Key::Space);
	assert_eq!(f.selection(), ["c"]);
	f.key_with(Key::Char('k'), primary());
	f.key(Key::Enter);
	assert_eq!(*ran.borrow(), ["c"]);
}

fn editable(data: Vec<Person>, edits: Rc<RefCell<Vec<(String, String, Value)>>>) -> Fixture {
	let columns = [name_column().editable(true), age_column().editable(true)];
	let data = UndoableRows::new(data, |p| p.id.clone());
	let options = DataTableOptions::new(data.rows(), columns)
		.get_row_id(|p, _| p.id.clone())
		.default_sorting(vec![DataTableSort::asc("name")]);
	let edit = data.clone();
	let (undo, bind) = (data.clone(), data);
	let f = mount(options, move |t| {
		t.on_cell_edit(move |doc, change: DataTableCellEdit<Person>| {
			edits.borrow_mut().push((
				change.row_id.clone(),
				change.column_id.clone(),
				change.value.clone(),
			));
			edit.edit(doc, &change.row_id, &change.column_id, |row| match change.column_id.as_str() {
				"name" => row.name = change.value.text(),
				_ => row.age = change.value.as_number(),
			});
		})
		.on_undo(move |doc| undo.undo(doc))
	});
	bind.bind(&f.table);
	f
}

#[test]
fn editing_keeps_the_row_in_place_until_focus_leaves() {
	let edits = Rc::default();
	let mut f = editable(people(), Rc::clone(&edits));
	let field = tag(&f.app, f.cell("b", 0), Tag::Textarea);
	f.app.doc.focus(field);
	f.app.settle();
	let end = f.app.doc.input_value(field).len();
	f.app.doc.select_input_range(field, 0, end);
	f.type_text("Zed");
	// 排序中:正在编辑的行不跳走。
	assert_eq!(f.app.doc.input_value(field), "Zed");
	let body = f.app.doc.parent(f.row("b")).unwrap();
	assert_eq!(f.app.doc.children(body)[0], f.row("b"));
	f.key(Key::Enter);
	// 行不进 Tab 顺序时 `Enter` 只让输入框失焦;之后行归到排序后的位置。
	assert_ne!(f.app.doc.focused(), Some(field));
	f.app.settle();
	assert_eq!(f.app.doc.children(body)[2], f.row("b"));
	// 焦点在页面上时,快捷键作用于指针下的表格。
	let (x, y) = f.app.center(f.row("b"));
	f.app.move_to(x, y);
	f.key_with(Key::Char('z'), primary());
	assert_eq!(f.table.row("b").unwrap().name, "Abe");
}

#[test]
fn pressing_anywhere_in_a_text_cell_edits_it_and_long_text_floats_out() {
	let mut f = editable(people(), Rc::default());
	let cell = f.cell("b", 0);
	let field = tag(&f.app, cell, Tag::Textarea);
	let frame = f.app.doc.parent(field).unwrap();
	// 按在格内边距上。
	let (x, y, width, height) = f.app.rect(cell);
	f.app.down(x + 2.0, y + height / 2.0);
	f.app.up(x + 2.0, y + height / 2.0);
	f.app.settle();
	assert_eq!(f.app.doc.focused(), Some(field));
	assert_eq!(f.app.attr(frame, "data-raised"), None);
	f.type_text(&" and a much longer tail".repeat(8));
	f.app.settle();
	assert_eq!(f.app.attr(frame, "data-raised").as_deref(), Some(""));
	assert!(f.app.rect(frame).2 > width, "浮起后比单元格宽");
	f.key(Key::Enter);
	f.app.settle();
	assert_eq!(f.app.attr(frame, "data-raised"), None);
}

#[test]
fn a_select_cell_stays_open_after_a_click_on_its_control_or_padding() {
	let columns = [DataTableColumn::new("status")
		.header("Status")
		.kind(ColumnType::Select)
		.options([DataTableOption::new("p").label("In progress"), DataTableOption::new("d").label("Done")])
		.value(|_: &Person| "p")
		.editable(true)];
	let mut f = mount(DataTableOptions::new(people(), columns).get_row_id(|p, _| p.id.clone()), |t| {
		t.on_cell_edit(|_, _| {})
	});
	let cell = f.cell("a", 0);
	let trigger = tag(&f.app, cell, Tag::Button);
	for padding in [false, true] {
		let (x, y) = if padding {
			let (x, y, _, height) = f.app.rect(cell);
			(x + 2.0, y + height / 2.0)
		} else {
			f.app.center(trigger)
		};
		f.app.move_to(x, y);
		f.app.down(x, y);
		f.app.up(x, y);
		f.app.settle();
		assert_eq!(f.app.attr(trigger, "aria-expanded").as_deref(), Some("true"), "padding={padding}");
		f.key(Key::Escape);
		f.app.settle();
	}
}

#[test]
fn a_number_cell_accepts_a_typed_value_with_enter() {
	let edits: Rc<RefCell<Vec<(String, String, Value)>>> = Rc::default();
	let mut f = editable(people(), Rc::clone(&edits));
	let input = tag(&f.app, f.cell("a", 1), Tag::Input);
	f.app.doc.focus(input);
	f.app.settle();
	let end = f.app.doc.input_value(input).len();
	f.app.doc.select_input_range(input, 0, end);
	f.type_text("7");
	f.key(Key::Enter);
	assert_eq!(f.table.row("a").unwrap().age, Some(7.0));
	assert_eq!(f.app.doc.input_value(input), "7");
	// 弹层关掉后再按 `Esc` 只结束编辑,值保留。
	f.app.doc.focus(input);
	f.key(Key::Escape);
	f.app.settle();
	f.key(Key::Escape);
	f.app.settle();
	assert_eq!(f.table.row("a").unwrap().age, Some(7.0));
	assert_ne!(f.app.doc.focused(), Some(input));
}

#[test]
fn editors_fit_narrow_cells_and_line_up_with_their_heads() {
	let columns = [
		DataTableColumn::new("status")
			.header("Status")
			.kind(ColumnType::Select)
			.options([DataTableOption::new("p").label("In progress").color(BadgeColor::Blue)])
			.value(|_: &Person| "p")
			.width(82.0)
			.editable(true),
		DataTableColumn::new("due")
			.header("Due")
			.kind(ColumnType::Date)
			.value(|_: &Person| "2023-02-14")
			.editable(true),
		name_column(),
	];
	let mut f = mount(
		DataTableOptions::new(people(), columns).get_row_id(|p, _| p.id.clone()),
		|t| t.on_cell_edit(|_, _| {}),
	);
	let one = |f: &Fixture, from: NodeId, selector: &str| {
		f.app.doc.query_all_in(from, selector).expect("selector parses")[0]
	};
	// 长标签缩在单元格里,由 badge 自己出省略号。
	let label = one(&f, f.cell("a", 0), "[data-part='label']");
	let cell = f.app.rect(f.cell("a", 0));
	let text = f.app.rect(label);
	assert!(text.0 + text.2 <= cell.0 + cell.2 - 12.0, "{text:?} in {cell:?}");
	let head = one(&f, f.root, "th[data-column='due'] [data-part='head-content']");
	let date = one(&f, f.cell("a", 1), ".zx-dp-value");
	assert_eq!(f.app.rect(date).0, f.app.rect(head).0);
	// 列压窄时日期控件不缩:量列宽时带着分隔空格,整段仍在单元格里。
	let segment = f.app.rect(one(&f, f.cell("a", 1), ".zx-dp-segment"));
	let cell = f.app.rect(f.cell("a", 1));
	assert!(segment.0 + segment.2 <= cell.0 + cell.2, "{segment:?} in {cell:?}");
}

#[test]
fn a_search_without_matches_keeps_the_column_widths() {
	let mut f = mount(options(people()), |t| t);
	let widths = |f: &mut Fixture| -> Vec<f32> {
		let heads = f.app.doc.query_all_in(f.root, "th").expect("selector parses");
		heads.into_iter().map(|th| f.app.rect(th).2).collect()
	};
	let before = widths(&mut f);
	let search = zerx_ui_brayer::DataTableSearchValue { column: None, query: "zzz".to_owned() };
	f.table.set_search(&mut f.app.doc, search);
	f.app.settle();
	assert_eq!(widths(&mut f), before);
}

#[test]
fn alt_arrows_move_the_row_and_sorting_asks_first() {
	let handle_options = |data: Vec<Person>| {
		DataTableOptions::new(data, [
			zerx_ui_brayer::row_handle_column(),
			name_column(),
		])
		.get_row_id(|p: &Person, _| p.id.clone())
	};
	let moved: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
	let data = UndoableRows::new(people(), |p| p.id.clone());
	let (apply, log) = (data.clone(), moved.clone());
	let mut f = mount(handle_options(data.rows()), move |t| {
		t.on_row_reorder(move |doc, change: DataTableRowMove<Person>| {
			log.borrow_mut().push(change.row_ids.clone());
			apply.apply(
				doc,
				"Moved rows",
				|rows| {
					move_rows(&rows, |p| p.id.clone(), &change.row_ids, &change.target_id, change.place)
				},
				None,
			);
		})
	});
	data.bind(&f.table);
	f.focus_row("a");
	f.key_with(Key::Down, alt());
	assert_eq!(f.table.row_ids(), ["b", "a", "c"]);
	assert_eq!(f.focused_row().as_deref(), Some("a"));
	f.table.set_sorting(&mut f.app.doc, vec![DataTableSort::asc("name")]);
	f.app.settle();
	f.focus_row("a");
	f.key_with(Key::Down, alt());
	assert_eq!(moved.borrow().len(), 1);
	assert_eq!(f.table.sorting(), [DataTableSort::asc("name")]);
}

#[test]
fn right_and_left_open_and_close_sub_rows() {
	let mut data = people();
	data[0].children = vec![person("a1", "Child", 3.0)];
	let mut f = mount(options(data).get_sub_rows(|p| p.children.clone()), |t| t);
	f.focus_row("a");
	f.key(Key::Right);
	assert_eq!(f.table.row_ids(), ["a", "a1", "b", "c"]);
	f.key(Key::Right);
	assert_eq!(f.focused_row().as_deref(), Some("a1"));
	f.key(Key::Left);
	assert_eq!(f.focused_row().as_deref(), Some("a"));
	f.key(Key::Left);
	assert_eq!(f.table.row_ids(), ["a", "b", "c"]);
}

#[test]
fn expanding_from_an_editable_cell_shows_the_sub_rows_at_once() {
	let mut data = people();
	data[0].children = vec![person("a1", "Child", 3.0)];
	let mut f = mount(
		DataTableOptions::new(data, [name_column().editable(true), age_column()])
			.get_row_id(|p, _| p.id.clone())
			.get_sub_rows(|p| p.children.clone()),
		|t| t.on_cell_edit(|_, _| {}),
	);
	let expander = find(&f.app.doc, f.root, &|n| {
		f.app.attr(n, "data-part").as_deref() == Some("expander")
	})
	.expect("expander");
	f.app.click(expander);
	f.app.settle();
	// 展开按钮在可编辑单元格里,它拿到焦点不能冻结行序。
	assert_eq!(f.app.all(f.root, "data-row-id", "a1").len(), 1);
	// 子行的编辑框拿到焦点不能撑宽列。
	let cell = f.cell("a1", 0);
	let width = f.app.rect(cell).2;
	let field = find(&f.app.doc, cell, &|n| f.app.doc.node(n).tag() == Some(Tag::Textarea))
		.expect("textarea");
	f.app.doc.focus(field);
	f.app.settle();
	assert_eq!(f.app.rect(cell).2, width);
	// 子行删光后父行不再有展开按钮。
	f.app.doc.blur();
	f.table.set_data(&mut f.app.doc, people());
	f.app.settle();
	let expander = find(&f.app.doc, f.root, &|n| {
		f.app.attr(n, "data-part").as_deref() == Some("expander")
	});
	assert_eq!(expander, None);
}

#[test]
fn shift_f10_opens_the_row_menu() {
	let ran: Rc<RefCell<Vec<String>>> = Rc::default();
	let log = ran.clone();
	let columns = [
		name_column(),
		row_actions_column(move |p: &Person| {
			let (id, log) = (p.id.clone(), log.clone());
			vec![RowAction::new("Archive", move |_| log.borrow_mut().push(id.clone()))]
		}),
	];
	let mut f = mount(
		DataTableOptions::new(people(), columns).get_row_id(|p, _| p.id.clone()),
		|t| t.on_row_click(|_, _| {}),
	);
	f.focus_row("b");
	f.key_with(Key::F(10), shift());
	f.key(Key::Enter);
	assert_eq!(*ran.borrow(), ["b"]);
	// 菜单关闭后焦点回到行上。
	assert_eq!(f.focused_row().as_deref(), Some("b"));
}

#[test]
fn alt_arrows_move_a_view_tab_twice_because_focus_follows_it() {
	let mut f = mount(options(people()), |t| t);
	let view = |id: &str| DataTableView {
		id:    id.to_owned(),
		name:  id.to_owned(),
		state: DataTableViewState::default(),
	};
	let views = DataTableViewsState::new(
		&f.table,
		DataTableViewsOptions::new().default_views(vec![view("one"), view("two"), view("three")]),
	);
	let host = f.app.host;
	let tabs = DataTableViews::new(&views).mount(&mut f.app.doc, host);
	f.app.settle();
	let tab = f.app.all(tabs, "data-reorder-id", "three")[0];
	f.app.doc.focus(tab);
	f.key_with(Key::Left, alt());
	f.key_with(Key::Left, alt());
	let order: Vec<String> = views.views().into_iter().map(|v| v.id).collect();
	assert_eq!(order, ["three", "one", "two"]);
}

#[test]
fn a_saved_view_applies_its_filters_and_turns_dirty_after_a_change() {
	let mut f = mount(options(people()), |t| t);
	let view = DataTableView {
		id:    "old".to_owned(),
		name:  "Over 35".to_owned(),
		state: DataTableViewState {
			column_filters: vec![DataTableFilter::new("age", DataTableFilterValue::Number {
				min: Some(35.0),
				max: None,
			})],
			..DataTableViewState::default()
		},
	};
	let views = DataTableViewsState::new(
		&f.table,
		DataTableViewsOptions::new().default_views(vec![view]),
	);
	let host = f.app.host;
	let tabs = DataTableViews::new(&views).mount(&mut f.app.doc, host);
	f.app.settle();
	let tab = f.app.all(tabs, "role", "tab")[1];
	f.app.click(tab);
	f.app.settle();
	assert_eq!(f.table.row_ids(), ["b", "c"]);
	assert!(!views.dirty());
	f.table.set_column_filters(&mut f.app.doc, vec![DataTableFilter::new(
		"name",
		DataTableFilterValue::Options { values: vec!["Bo".to_owned()], op: OptionsFilterOp::Is },
	)]);
	f.app.settle();
	assert!(views.dirty());
	views.save(&mut f.app.doc);
	f.app.settle();
	assert_eq!(views.views().len(), 2);
	assert!(!views.dirty());
}

#[test]
fn loading_hides_rows_until_it_ends() {
	let mut f = mount(options(Vec::new()), |t| t.loading(true).loading_rows(4));
	let body_rows = |f: &Fixture| {
		f.app.all(f.root, "data-part", "row").len()
	};
	// 表头行加 4 条占位行。
	assert_eq!(body_rows(&f), 5);
	f.table.set_data(&mut f.app.doc, people());
	zerx_ui_brayer::data_table::set_loading(&mut f.app.doc, f.root, false);
	f.app.settle();
	assert_eq!(f.app.all(f.root, "data-row-id", "a").len(), 1);
	assert_eq!(body_rows(&f), 4);
}

fn reorderable() -> Fixture {
	mount(options(people()), |t| t.reorder_columns(true))
}

fn head_order(f: &Fixture) -> Vec<String> {
	let head = f.app.all(f.root, "data-column", "name")[0];
	let row = f.app.doc.inclusive_ancestors(head).nth(1).unwrap();
	f.app.doc.children(row).iter().filter_map(|&th| f.app.attr(th, "data-column")).collect()
}

fn head_button(f: &Fixture, column: &str) -> NodeId {
	let th = f.app.all(f.root, "data-column", column)[0];
	tag(&f.app, th, Tag::Button)
}

#[test]
fn alt_arrows_move_a_column_twice_because_focus_follows_it() {
	let mut f = reorderable();
	let head = head_button(&f, "name");
	f.app.doc.focus(head);
	f.key_with(Key::Right, alt());
	assert_eq!(head_order(&f), ["__select", "age", "name"]);
	assert_eq!(f.app.doc.focused(), Some(head_button(&f, "name")));
	f.key_with(Key::Left, alt());
	assert_eq!(head_order(&f), ["__select", "name", "age"]);
}

#[test]
fn dragging_a_head_dims_the_column_and_shows_only_its_title() {
	let mut f = reorderable();
	let head = f.app.all(f.root, "data-column", "name")[0];
	let (x, y) = f.app.center(head);
	f.app.down(x, y);
	f.app.move_to(x + 40.0, y);
	let ghost = find(&f.app.doc, f.root, &|n| f.app.doc.node(n).has_class("zx-data-table-ghost".into()))
		.expect("ghost");
	assert_eq!(f.app.doc.text_content(ghost).trim(), "Name");
	assert!(f.app.attr(f.cell("a", 1), "data-reorder-source").is_some());
	f.app.up(x + 40.0, y);
	f.app.settle();
	assert!(f.app.attr(f.cell("a", 1), "data-reorder-source").is_none());
}

#[test]
fn a_dragged_row_copy_keeps_every_cell_in_place_and_escape_drops_it() {
	let moves: Rc<RefCell<u32>> = Rc::default();
	let count = Rc::clone(&moves);
	let columns = [zerx_ui_brayer::row_handle_column(), name_column(), age_column()];
	let options = DataTableOptions::new(people(), columns).get_row_id(|p, _| p.id.clone());
	let mut f = mount(options, move |t| t.on_row_reorder(move |_, _: DataTableRowMove<Person>| *count.borrow_mut() += 1));
	let text = |f: &Fixture, node: NodeId| f.app.doc.text_content(node).trim().to_owned();
	let name = f.cell("c", 1);
	let (name_x, _, name_w, _) = f.app.rect(name);
	let handle = tag(&f.app, f.cell("c", 0), Tag::Button);
	let (x, y) = f.app.center(handle);
	f.app.down(x, y);
	f.app.move_to(x, y - 60.0);
	let ghost = find(&f.app.doc, f.root, &|n| {
		f.app.doc.node(n).has_class("zx-data-table-row-ghost".into())
	})
	.expect("ghost");
	let cells = f.app.all(ghost, "data-part", "ghost-cell");
	assert_eq!(cells.len(), 3);
	assert_eq!((text(&f, cells[1]), text(&f, cells[2])), ("Bo".to_owned(), "40".to_owned()));
	let (copy_x, _, copy_w, _) = f.app.rect(cells[1]);
	assert!((copy_x - name_x).abs() < 0.5 && (copy_w - name_w).abs() < 0.5);
	f.key(Key::Escape);
	assert!(!f.app.doc.contains(ghost));
	assert!(f.app.attr(f.row("c"), "data-dragging").is_none());
	f.app.up(x, y - 60.0);
	assert_eq!(*moves.borrow(), 0);
}

#[test]
fn the_highlight_stays_on_the_row_moved_by_keyboard() {
	let data = UndoableRows::new(people(), |p| p.id.clone());
	let columns = [zerx_ui_brayer::row_handle_column(), name_column(), age_column()];
	let options = DataTableOptions::new(data.rows(), columns).get_row_id(|p, _| p.id.clone());
	let moved = data.clone();
	let mut f = mount(options, move |t| {
		t.on_row_reorder(move |doc, change: DataTableRowMove<Person>| {
			moved.apply(doc, "Moved", |rows| {
				move_rows(&rows, |p| p.id.clone(), &change.row_ids, &change.target_id, change.place)
			}, None);
		})
	});
	data.bind(&f.table);
	let cell = f.cell("b", 1);
	let (x, y) = f.app.center(cell);
	f.app.move_to(x, y);
	f.table.set_row_selection(&mut f.app.doc, vec!["c".to_owned()]);
	f.app.settle();
	f.key_with(Key::Up, alt());
	assert_eq!(f.table.row_ids(), ["a", "c", "b"]);
	// 指针停在 `b` 原来的位置;高亮跟着滑走的 `b`,不留在原处。
	let row_top = f.app.rect(f.row("b")).1;
	let fill = find(&f.app.doc, f.root, &|n| {
		f.app.doc.node(n).has_class("zx-highlight".into()) && f.app.attr(n, "data-state").as_deref() == Some("on")
	})
	.expect("highlight");
	assert!((f.app.rect(fill).1 - row_top).abs() < 1.0);
}

#[test]
fn typing_in_a_crowded_tags_cell_keeps_the_field_in_view() {
	let column = DataTableColumn::new("tags")
		.header("Tags")
		.kind(ColumnType::Tags)
		.width(90.0)
		.editable(true)
		.value(|_: &Person| Value::List(vec!["documentation".to_owned(), "infrastructure".to_owned()]));
	let options = DataTableOptions::new(people(), [column, name_column()])
		.get_row_id(|p, _| p.id.clone());
	let mut f = mount(options, |t| t.on_cell_edit(|_, _: DataTableCellEdit<Person>| {}));
	let cell = f.cell("a", 0);
	let field = tag(&f.app, cell, Tag::Input);
	f.app.doc.focus(field);
	f.app.settle();
	f.type_text("bu");
	let (cell_x, _, cell_w, _) = f.app.rect(cell);
	let (x, _, w, _) = f.app.rect(field);
	assert!(x >= cell_x && x + w <= cell_x + cell_w + 0.5, "{x} {w} in {cell_x} {cell_w}");
}
