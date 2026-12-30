use std::time::{Duration, SystemTime};

use nsh_core::JsonValue;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::model::{ColumnType, SortRule};
use super::*;

const SETTLE: Duration = Duration::from_millis(600);

fn rows(count: usize) -> Vec<JsonValue> {
    (1..=count)
        .map(|n| {
            let mut row = JsonValue::Object(Default::default());
            let object = row.as_object_mut().unwrap();
            object.insert("id".into(), JsonValue::String(format!("r{n}")));
            object.insert("name".into(), JsonValue::String(format!("Name {n}")));
            object.insert("amount".into(), JsonValue::from((n * 37 % 100) as u64));
            row
        })
        .collect()
}

fn column(id: &'static str, header: &'static str, kind: ColumnType) -> DataTableColumn {
    DataTableColumn {
        id: id.into(),
        header: header.into(),
        r#type: kind,
        ..DataTableColumn::default()
    }
}

fn columns() -> Vec<DataTableColumn> {
    vec![
        DataTableColumn::helper_column(model::ColumnHelper::Select),
        column("name", "Name", ColumnType::Text),
        column("amount", "Amount", ColumnType::Number),
    ]
}

#[component]
fn Selection() -> impl IntoElement {
    let picked = signal(SharedString::default());
    view()
        .w(px(360.0))
        .child(
            data_table_provider()
                .data(rows(23))
                .columns(columns())
                .on_row_selection_change(move |ids: &Vec<SharedString>| {
                    picked.set(ids.join(",").into());
                })
                .child(data_table())
                .child(data_table_pagination()),
        )
        .child(text(move || format!("picked:{}", picked.get())))
}

#[component]
fn Sorted() -> impl IntoElement {
    view().w(px(360.0)).child(
        data_table_provider()
            .data(rows(5))
            .columns(columns())
            .default_sorting(vec![SortRule {
                id: "amount".into(),
                desc: true,
            }])
            .child(data_table()),
    )
}

fn mount<V: Component>() -> Headless
where
    V::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<V>())
    })
    .unwrap();
    settle(&mut app);
    app
}

fn settle(app: &mut Headless) {
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn pages_and_keeps_selection_across_pages() {
    let mut app = mount::<Selection>();
    app.wait_for("Name 1").unwrap();
    // 不放分页部件时的默认值也是 10
    app.wait_for("10 / 23 rows").unwrap();
    assert!(!app.shows("Name 11"));

    app.press("label:Next page").unwrap();
    settle(&mut app);
    app.wait_for("Name 11").unwrap();
    app.wait_for("Page 2 of 3").unwrap();

    app.press("label:Select all rows").unwrap();
    settle(&mut app);
    app.wait_for("23 of 23 rows selected").unwrap();
    app.press("label:Previous page").unwrap();
    settle(&mut app);
    app.wait_for("23 of 23 rows selected").unwrap();
}

#[test]
fn keyboard_toggles_and_extends_selection() {
    let mut app = mount::<Selection>();
    app.press("Name 2").unwrap();
    app.press_key("x").unwrap();
    settle(&mut app);
    app.wait_for("text:picked:r2").unwrap();
    app.press_key("shift+down").unwrap();
    app.press_key("shift+down").unwrap();
    settle(&mut app);
    app.wait_for("text:picked:r2,r3,r4").unwrap();
    app.press_key("shift+up").unwrap();
    settle(&mut app);
    app.wait_for("text:picked:r2,r3").unwrap();
    app.press_key("escape").unwrap();
    settle(&mut app);
    app.wait_for("text:picked:").unwrap();
    app.wait_for("10 / 23 rows").unwrap();
}

#[test]
fn header_menu_sorts_and_returns_to_first_page() {
    let mut app = mount::<Selection>();
    app.press("label:Next page").unwrap();
    settle(&mut app);
    app.press("label:Amount").unwrap();
    settle(&mut app);
    app.press("Sort ascending").unwrap();
    settle(&mut app);
    app.wait_for("Page 1 of 3").unwrap();
    // amount = n * 37 % 100,最小的是第 19 行(3),其次第 11 行(7)
    let first = app.screen().layout("Name 19").unwrap().unwrap().bounds;
    let second = app.screen().layout("Name 11").unwrap().unwrap().bounds;
    assert!(first.origin.y < second.origin.y);
}

#[test]
fn default_sorting_orders_rows() {
    let app = mount::<Sorted>();
    // 37, 74, 11, 48, 85 → 降序:5, 2, 4, 1, 3
    let at = |name: &str| app.screen().layout(name).unwrap().unwrap().bounds.origin.y.0;
    assert!(at("Name 5") < at("Name 2"));
    assert!(at("Name 2") < at("Name 4"));
    assert!(at("Name 4") < at("Name 1"));
    assert!(at("Name 1") < at("Name 3"));
}
