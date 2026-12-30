use std::rc::Rc;

use super::*;

struct Person {
    name: &'static str,
    age: f64,
    team: &'static str,
}

fn columns() -> Vec<Column> {
    let column = |id: &str, value: fn(&Person) -> Value| {
        let mut column = Column::new(id);
        column.value = Some(Rc::new(move |row: &dyn Any| {
            value(row.downcast_ref::<Person>().unwrap())
        }));
        column
    };
    vec![
        column("name", |p| p.name.into()),
        column("age", |p| p.age.into()),
        column("team", |p| p.team.into()),
    ]
}

fn people() -> Vec<RowData> {
    [("Ada", 36.0, "Core"), ("Grace", 45.0, "Design"), ("Alan", 41.0, "Core")]
        .into_iter()
        .map(|(name, age, team)| Rc::new(Person { name, age, team }) as RowData)
        .collect()
}

fn names(nodes: &[Node]) -> Vec<&'static str> {
    nodes
        .iter()
        .map(|node| node.row.downcast_ref::<Person>().unwrap().name)
        .collect()
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

#[test]
fn filters_combine_with_search_then_sort_numerically() {
    let columns = columns();
    let nodes = build_nodes(&people(), None, None);
    let filters = [DataTableFilter::new("team", DataTableFilterValue::Options {
        values: ids(&["Core"]),
        op:     OptionsFilterOp::Is,
    })];
    let search = DataTableSearchValue::from("a");
    let matches = |row: &dyn Any| {
        matches_search(row, &columns, &search) && matches_filters(row, &columns, &filters)
    };
    let sorting = [DataTableSort { id: "age".into(), desc: true }];
    let shaped = shape_nodes(&nodes, Some(&matches), &sorting, &columns);
    assert_eq!(names(&shaped), ["Alan", "Ada"]);
}

#[test]
fn empty_filter_values_hide_nothing() {
    let columns = columns();
    let nodes = build_nodes(&people(), None, None);
    let filters = [DataTableFilter::new("age", DataTableFilterValue::Number { min: None, max: None })];
    let matches = |row: &dyn Any| matches_filters(row, &columns, &filters);
    assert_eq!(shape_nodes(&nodes, Some(&matches), &[], &columns).len(), 3);
}

#[test]
fn header_shift_click_cycles_one_column_and_keeps_the_others() {
    let one = cycle_sort(&[], "age");
    assert_eq!(one, [DataTableSort { id: "age".into(), desc: false }]);
    let both = cycle_sort(&one, "name");
    let flipped = cycle_sort(&both, "age");
    assert_eq!(flipped[0], DataTableSort { id: "age".into(), desc: true });
    assert_eq!(cycle_sort(&flipped, "age"), [DataTableSort { id: "name".into(), desc: false }]);
}

#[test]
fn keyboard_move_keeps_selected_block_together() {
    let order = ids(&["a", "b", "c", "d"]);
    let moving = ids(&["a", "c"]);
    assert_eq!(keyboard_move(&order, &moving, true), Some(("d".into(), Place::After)));
    assert_eq!(keyboard_move(&order, &ids(&["a"]), false), None);
    let (target, place) = keyboard_move(&order, &ids(&["c"]), false).unwrap();
    assert_eq!((target.as_str(), place), ("b", Place::Before));
}

#[test]
fn move_rows_ignores_a_target_inside_the_moved_set() {
    let data = vec![1, 2, 3, 4];
    let id = |n: &i32| n.to_string();
    let moving = ids(&["1", "2"]);
    assert_eq!(move_rows(&data, id, &moving, "4", Place::After), [3, 4, 1, 2]);
    assert_eq!(move_rows(&data, id, &moving, "2", Place::After), [1, 2, 3, 4]);
}

#[test]
fn paging_helpers_keep_the_first_row_in_view() {
    assert_eq!(page_after_resize(3, 10, 20), 1);
    assert_eq!(row_count_text(2, 10, 24, 3), "2 of 24 rows selected");
    assert_eq!(row_count_text(0, 10, 24, 3), "10 / 24 rows");
    assert_eq!(row_count_text(0, 1, 1, 1), "1 row");
    assert_eq!(page_size_choices(&[20, 10], 15), [10, 15, 20]);
}

#[test]
fn undo_merges_quick_edits_and_new_edits_drop_redo() {
    let mut state = UndoState::new(vec![0]);
    state.record("edit", Some("k".into()), vec![1], 0.0, 100);
    state.record("edit", Some("k".into()), vec![2], 500.0, 100);
    assert_eq!(state.step_count(), 1);
    assert!(state.undo());
    assert_eq!(state.rows, [0]);
    state.record("edit", Some("k".into()), vec![3], 600.0, 100);
    assert!(!state.redo());
    assert_eq!(state.rows, [3]);
}
