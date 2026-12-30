use super::*;

fn row(fields: &[(&str, JsonValue)]) -> Rc<JsonValue> {
    Rc::new(JsonValue::Object(
        fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    ))
}

fn s(text: &str) -> JsonValue {
    JsonValue::String(text.into())
}

fn n(number: i64) -> JsonValue {
    JsonValue::from(number)
}

fn column(id: &str) -> Column {
    Column {
        id: id.to_string().into(),
        ..Column::default()
    }
}

fn people() -> Vec<Rc<JsonValue>> {
    [
        ("a", "item 10", 3, "2026-03-01"),
        ("b", "Item 2", 0, ""),
        ("c", "item 1", 12, "2026-01-15T09:00:00Z"),
    ]
    .into_iter()
    .map(|(id, name, age, day)| {
        row(&[
            ("id", s(id)),
            ("name", s(name)),
            ("age", if age == 0 { JsonValue::Null } else { n(age) }),
            ("day", s(day)),
        ])
    })
    .collect()
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|node| &*node.id).collect()
}

fn sorted(column_id: &str, desc: bool) -> Vec<Node> {
    let columns = [column("name"), column("age")];
    shape_nodes(
        &build_nodes(&people(), "id", ""),
        None,
        &[SortRule {
            id: column_id.to_string().into(),
            desc,
        }],
        &columns,
    )
}

#[test]
fn text_sorts_in_natural_order_and_empty_values_stay_last_both_ways() {
    assert_eq!(ids(&sorted("name", false)), ["c", "b", "a"]);
    assert_eq!(ids(&sorted("age", false)), ["a", "c", "b"]);
    assert_eq!(ids(&sorted("age", true)), ["c", "a", "b"]);
}

#[test]
fn shift_click_cycles_one_column_and_keeps_the_others() {
    let start = [SortRule {
        id: "a".into(),
        desc: false,
    }];
    let added = cycle_sort(&start, "b");
    assert_eq!(added.len(), 2);
    let flipped = cycle_sort(&added, "b");
    assert!(flipped[1].desc);
    assert_eq!(cycle_sort(&flipped, "b"), start);
}

#[test]
fn filters_follow_each_operator() {
    let text = |op: &str, query: &str| FilterValue {
        kind: FilterKind::Text,
        op: op.to_string().into(),
        query: query.to_string().into(),
        ..FilterValue::default()
    };
    assert!(matches_filter(&s("Ada Lovelace"), &text("", " love ")));
    assert!(!matches_filter(&s("Ada"), &text("is not", "ada")));
    assert!(matches_filter(&s(""), &text("is empty", "ignored")));
    assert!(matches_filter(&s("x"), &text("contains", "  ")));
    let options = |op: &str, values: &[&str]| FilterValue {
        kind: FilterKind::Options,
        op: op.to_string().into(),
        values: values.iter().map(|v| v.to_string().into()).collect(),
        ..FilterValue::default()
    };
    let tags = JsonValue::Array(vec![s("bug"), s("docs")]);
    assert!(matches_filter(&tags, &options("", &["docs"])));
    assert!(!matches_filter(&tags, &options("is not", &["docs"])));
    assert!(matches_filter(&tags, &options("is not", &[])));
    let range = FilterValue {
        kind: FilterKind::Number,
        min: Some(900.0),
        ..FilterValue::default()
    };
    assert!(matches_filter(&n(900), &range));
    assert!(!matches_filter(&JsonValue::Null, &range));
}

#[test]
fn date_filters_compare_calendar_days() {
    let date = |op: &str, from: Option<&str>, to: Option<&str>| FilterValue {
        kind: FilterKind::Date,
        op: op.to_string().into(),
        from: from.map(|v| v.to_string().into()),
        to: to.map(|v| v.to_string().into()),
        ..FilterValue::default()
    };
    let day = s("2026-01-15T23:00:00Z");
    assert!(matches_filter(&day, &date("", Some("2026-01-15"), Some("2026-01-15"))));
    assert!(!matches_filter(&day, &date("before", Some("2026-01-15"), None)));
    assert!(!matches_filter(&day, &date("after", Some("2026-01-15"), None)));
    assert!(matches_filter(&day, &date("", None, None)));
    assert!(!matches_filter(&s("soon"), &date("after", Some("2026-01-01"), None)));
    assert_eq!(write_date(&day, Some("2026-02-01")), s("2026-02-01T23:00:00Z"));
}

#[test]
fn filter_kind_is_inferred_from_the_values() {
    let kind = |id: &str, values: &[JsonValue]| {
        let rows: Vec<Rc<JsonValue>> = values.iter().map(|v| row(&[(id, v.clone())])).collect();
        filter_kind(&column(id), rows.iter().map(|r| &**r))
    };
    assert_eq!(kind("a", &[n(1), JsonValue::Null]), FilterKind::Number);
    assert_eq!(kind("a", &[s("2026-01-01")]), FilterKind::Date);
    assert_eq!(kind("a", &[s("x"), s("x"), s("y")]), FilterKind::Options);
    assert_eq!(kind("a", &[s("x"), s("y")]), FilterKind::Text);
}

fn tree() -> Vec<Node> {
    let child = |id: &str, name: &str| (*row(&[("id", s(id)), ("name", s(name))])).clone();
    let data = vec![
        row(&[
            ("id", s("p")),
            ("name", s("parent")),
            (
                "children",
                JsonValue::Array(vec![child("p1", "zeta"), child("p2", "alpha")]),
            ),
        ]),
        row(&[("id", s("q")), ("name", s("other"))]),
    ];
    build_nodes(&data, "id", "children")
}

#[test]
fn searching_a_child_keeps_its_parent_and_only_the_match() {
    let columns = [column("name")];
    let matches = |row: &JsonValue| matches_search(row, &columns, "ALPHA", None);
    let shaped = shape_nodes(&tree(), Some(&matches), &[], &columns);
    assert_eq!(ids(&shaped), ["p"]);
    assert_eq!(ids(&shaped[0].children), ["p2"]);
}

#[test]
fn selecting_every_child_selects_the_parent() {
    let nodes = tree();
    let none = Default::default();
    let one = select_ids(&nodes, &none, &["p1".into()], true);
    assert!(!one.contains("p"));
    let both = select_ids(&nodes, &one, &["p2".into()], true);
    assert!(both.contains("p"));
    assert_eq!(ids(&selected_top(&nodes, &both)), ["p"]);
    let cleared = select_ids(&nodes, &both, &["p".into()], false);
    assert!(cleared.is_empty());
}

#[test]
fn keyboard_move_gathers_the_selection_past_its_neighbour() {
    let list: Vec<SharedString> = ["a", "b", "c", "d"].iter().map(|&v| v.into()).collect();
    let moving: Vec<SharedString> = vec!["b".into(), "d".into()];
    assert_eq!(keyboard_move(&list, &moving, false), Some(("a".into(), false)));
    assert_eq!(keyboard_move(&list, &moving, true), None);
    let rows: Vec<Rc<JsonValue>> = list.iter().map(|id| row(&[("id", s(id))])).collect();
    let moved = move_rows(&rows, "id", &moving, "a", false);
    let order: Vec<String> = moved.iter().map(|r| value_text(value_of(r, "id"))).collect();
    assert_eq!(order, ["b", "d", "a", "c"]);
}

#[test]
fn helpers_stay_at_the_ends_and_the_frozen_count_survives_a_move() {
    let columns = [
        column("name"),
        Column::helper(ColumnHelper::Actions),
        column("role"),
        Column::helper(ColumnHelper::Select),
    ];
    let order = order_columns(&columns, &["role".into()]);
    let visible: Vec<&Column> = order.iter().map(|&i| &columns[i]).collect();
    let names: Vec<&str> = visible.iter().map(|c| &*c.id).collect();
    assert_eq!(names, ["__select", "role", "name", "__actions"]);
    let before = Pinning {
        left: vec!["__select".into(), "name".into()],
        right: vec!["__actions".into()],
    };
    let after = repin_after_move(&before, visible.iter().copied());
    assert_eq!(after.left, ["__select", "role"]);
}

#[test]
fn widths_shrink_toward_the_head_in_proportion_and_respect_fixed_columns() {
    let measure = |content: f32, width: Option<f32>| ColumnMeasure {
        head: 50.0,
        content,
        width,
        resizable: true,
        ..ColumnMeasure::default()
    };
    let wide = fit_column_widths(&[measure(400.0, None), measure(80.0, None)], 1000.0);
    assert_eq!(wide, [CONTENT_CAP, 80.0]);
    let narrow = fit_column_widths(
        &[measure(150.0, None), measure(250.0, None), measure(0.0, Some(100.0))],
        340.0,
    );
    assert_eq!(narrow[2], 100.0);
    assert_eq!(narrow[0] + narrow[1], 240.0);
    assert!(narrow[0] >= 50.0 && narrow[0] < narrow[1]);
}

#[test]
fn edits_within_a_second_undo_as_one_step() {
    let at = |v: i64| Rc::new(vec![row(&[("v", n(v))])]);
    let mut history = History::default();
    let key = Some("edit:a:v".to_string());
    history.record(at(0), at(1), key.clone(), 0.0);
    history.record(at(1), at(2), key.clone(), 900.0);
    history.record(at(2), at(3), key, 2500.0);
    assert_eq!(history.undo(), Some(at(2)));
    assert_eq!(history.undo(), Some(at(0)));
    assert_eq!(history.undo(), None);
    assert_eq!(history.redo(), Some(at(2)));
}

#[test]
fn row_count_text_prefers_the_selection() {
    assert_eq!(row_count_text(3, 10, 35, 4), "3 of 35 rows selected");
    assert_eq!(row_count_text(0, 10, 35, 4), "10 / 35 rows");
    assert_eq!(row_count_text(0, 1, 1, 1), "1 row");
}
