use std::rc::Rc;

use super::*;
use crate::data_table::{DataTableColumn, select_column};

#[derive(Clone, Debug, PartialEq)]
struct Item {
	id:       &'static str,
	name:     &'static str,
	amount:   Option<f64>,
	tags:     &'static [&'static str],
	children: Vec<Item>,
}

const fn item(id: &'static str, name: &'static str, amount: Option<f64>) -> Item {
	Item { id, name, amount, tags: &[], children: Vec::new() }
}

fn columns() -> Vec<Column> {
	vec![
		select_column::<Item>().inner,
		DataTableColumn::new("name").value(|i: &Item| i.name).inner,
		DataTableColumn::new("amount")
			.kind(ColumnType::Number)
			.value(|i: &Item| i.amount)
			.inner,
	]
}

fn rows(items: &[Item]) -> Vec<RowData> {
	items.iter().map(|item| Rc::new(item.clone()) as RowData).collect()
}

fn names(nodes: &[Node]) -> Vec<&'static str> {
	nodes.iter().map(|n| n.row.downcast_ref::<Item>().unwrap().name).collect()
}

fn ids(list: &[&str]) -> Vec<String> {
	list.iter().map(|&id| id.to_owned()).collect()
}

#[test]
fn strings_sort_by_natural_order_ignoring_case() {
	let mut list = ["item 10", "Item 2", "item 1", "-x", "apple"];
	list.sort_by(|a, b| natural_compare(a, b));
	assert_eq!(list, ["-x", "apple", "item 1", "Item 2", "item 10"]);
}

#[test]
fn empty_values_stay_last_in_both_directions() {
	let data = rows(&[item("a", "a", None), item("b", "b", Some(2.0)), item("c", "c", Some(9.0))]);
	let nodes = build_nodes(&data, None, None);
	for (desc, expected) in [(false, ["b", "c", "a"]), (true, ["c", "b", "a"])] {
		let sorting = [DataTableSort { id: "amount".to_owned(), desc }];
		let sorted = shape_nodes(&nodes, None, &sorting, &columns());
		assert_eq!(names(&sorted), expected);
	}
}

#[test]
fn shift_click_cycles_one_column_and_keeps_the_others() {
	let first = cycle_sort(&[DataTableSort::asc("name")], "amount");
	assert_eq!(first, [DataTableSort::asc("name"), DataTableSort::asc("amount")]);
	let second = cycle_sort(&first, "amount");
	assert_eq!(second[1], DataTableSort::desc("amount"));
	assert_eq!(cycle_sort(&second, "amount"), [DataTableSort::asc("name")]);
}

#[test]
fn a_matching_parent_keeps_all_children_and_a_matching_child_keeps_its_parent() {
	let tree = [
		Item { children: vec![item("a1", "plain", None)], ..item("a", "match me", None) },
		Item {
			children: vec![item("b1", "match too", None), item("b2", "plain", None)],
			..item("b", "parent", None)
		},
		item("c", "plain", None),
	];
	let sub: SubRowsFn = Rc::new(|row| {
		rows(&row.downcast_ref::<Item>().unwrap().children)
	});
	let nodes = build_nodes(&rows(&tree), None, Some(&sub));
	let search = DataTableSearchValue::from("match");
	let columns = columns();
	let matches = |row: &dyn std::any::Any| matches_search(row, &columns, &search);
	let kept = shape_nodes(&nodes, Some(&matches), &[], &columns);
	assert_eq!(names(&kept), ["match me", "parent"]);
	assert_eq!(names(&kept[0].children), ["plain"]);
	assert_eq!(names(&kept[1].children), ["match too"]);
}

#[test]
fn filters_treat_empty_values_and_open_ranges() {
	let number = DataTableFilterValue::Number { min: Some(900.0), max: None };
	assert!(matches_filter(&Value::Number(900.0), &number));
	assert!(!matches_filter(&Value::Number(899.0), &number));
	assert!(!matches_filter(&Value::Empty, &number));

	let not = DataTableFilterValue::Options {
		values: ids(&["bug"]),
		op:     OptionsFilterOp::IsNot,
	};
	assert!(!matches_filter(&Value::List(ids(&["bug", "docs"])), &not));
	assert!(matches_filter(&Value::Empty, &not));
	// 没选任何值时不过滤。
	let none = DataTableFilterValue::Options { values: Vec::new(), op: OptionsFilterOp::IsNot };
	assert!(matches_filter(&Value::Text("bug".to_owned()), &none));

	let between = DataTableFilterValue::Date {
		op:   DateFilterOp::Between,
		from: Some("2026-01-01".to_owned()),
		to:   Some("2026-01-31".to_owned()),
	};
	assert!(matches_filter(&Value::Text("2026-01-31T23:00:00".to_owned()), &between));
	assert!(!matches_filter(&Value::Text("2026-02-01".to_owned()), &between));
	assert!(!matches_filter(&Value::Text("not a date".to_owned()), &between));
}

#[test]
fn paging_keeps_the_top_row_and_counts_rows() {
	assert_eq!(page_count(0, 10), 1);
	assert_eq!(page_count(11, 10), 2);
	// 第 3 页(从第 21 行起)改成每页 5 行后仍从第 21 行起。
	assert_eq!(page_after_resize(2, 10, 5), 4);
	assert_eq!(row_count_text(0, 10, 12, 2), "10 / 12 rows");
	assert_eq!(row_count_text(3, 10, 12, 2), "3 of 12 rows selected");
	assert_eq!(row_count_text(0, 1, 1, 1), "1 row");
}

#[test]
fn moved_rows_keep_their_order_and_close_the_gap() {
	let data = ["a", "b", "c", "d", "e"];
	let moved = move_rows(&data, |r| (*r).to_owned(), &ids(&["d", "b"]), "e", Place::After);
	assert_eq!(moved, ["a", "c", "e", "b", "d"]);
	// 目标在移动集合里时什么都不做。
	assert_eq!(move_rows(&data, |r| (*r).to_owned(), &ids(&["b"]), "b", Place::Before), data);
	let order = ids(&data);
	assert_eq!(
		keyboard_move(&order, &ids(&["b", "d"]), true),
		Some(("e".to_owned(), Place::After))
	);
	assert_eq!(keyboard_move(&order, &ids(&["a", "c"]), false), None);
}

#[test]
fn helper_columns_stay_at_the_ends_when_reordered() {
	let order = ids(&["amount", "__select", "name"]);
	let ordered: Vec<String> =
		order_columns(&columns(), &order).into_iter().map(|c| c.id).collect();
	assert_eq!(ordered, ["__select", "amount", "name"]);
	let pinning = DataTablePinning { left: ids(&["__select", "name"]), right: Vec::new() };
	let next = repin_after_move(&pinning, &order_columns(&columns(), &order));
	assert_eq!(next.left, ["__select", "amount"]);
	assert_eq!(move_id(&ids(&["a", "b", "c"]), "a", None), ["b", "c", "a"]);
	assert_eq!(move_id(&ids(&["a", "b", "c"]), "c", Some("a")), ["c", "a", "b"]);
}

#[test]
fn narrow_containers_shrink_only_flexible_columns() {
	let flexible = ColumnMeasure { head: 40.0, content: 200.0, resizable: true, ..Default::default() };
	let fixed = ColumnMeasure { width: Some(100.0), ..flexible };
	assert_eq!(fit_column_widths(&[flexible, fixed], 400.0), [200.0, 100.0]);
	assert_eq!(fit_column_widths(&[flexible, fixed], 220.0), [120.0, 100.0]);
	// 压到表头宽为止,之后横向滚动。
	assert_eq!(fit_column_widths(&[flexible, fixed], 80.0), [40.0, 100.0]);
}

#[test]
fn edits_within_a_second_are_one_undo_step() {
	let mut undo = UndoState::new(vec![1]);
	let key = || Some("edit:a".to_owned());
	undo.record("Edited", key(), vec![2], 0.0, 10);
	undo.record("Edited", key(), vec![3], 900.0, 10);
	undo.record("Edited", key(), vec![4], 2500.0, 10);
	assert_eq!(undo.step_count(), 2);
	assert!(undo.undo());
	assert_eq!(undo.rows, [3]);
	assert!(undo.undo());
	assert_eq!(undo.rows, [1]);
	assert!(!undo.undo());
	assert!(undo.redo());
	assert_eq!(undo.rows, [3]);
	// 新改动清空重做。
	undo.record("Added", None, vec![9], 3000.0, 10);
	assert!(!undo.redo());
}

#[test]
fn undo_history_drops_the_oldest_steps_past_the_limit() {
	let mut undo = UndoState::new(vec![0]);
	for step in 1..=5 {
		undo.record("Edited", None, vec![step], f64::from(step) * 2000.0, 3);
	}
	assert_eq!(undo.step_count(), 5);
	assert!(undo.undo_to(0));
	assert_eq!(undo.rows, [2]);
}

#[test]
fn a_view_only_cares_which_columns_are_hidden() {
	let saved = DataTableViewState::default();
	let mut current = saved.clone();
	current.column_visibility.insert("name".to_owned(), true);
	assert!(current.same(&saved));
	current.column_visibility.insert("name".to_owned(), false);
	assert!(!current.same(&saved));
	let views = [DataTableView { id: "v".to_owned(), name: "View 2".to_owned(), state: saved }];
	assert_eq!(next_view_name(&views), "View 3");
}
