//! 表外部件:搜索、筛选、Columns 菜单、保存的视图、选择栏。

use std::time::{Duration, SystemTime};

use nsh_core::JsonValue;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::model::{ColumnHelper, ColumnType};
use super::*;

fn rows() -> Vec<JsonValue> {
    ["Ada", "Grace", "Alan", "Edsger", "Barbara", "Donald"]
        .iter()
        .enumerate()
        .map(|(n, name)| {
            let mut row = JsonValue::Object(Default::default());
            let object = row.as_object_mut().unwrap();
            object.insert("id".into(), JsonValue::String(format!("r{}", n + 1)));
            object.insert("name".into(), JsonValue::String((*name).into()));
            object.insert("city".into(), JsonValue::String(format!("City {}", n + 1)));
            object.insert(
                "team".into(),
                JsonValue::String(if n % 2 == 0 { "Core" } else { "Design" }.into()),
            );
            row
        })
        .collect()
}

fn columns() -> Vec<DataTableColumn> {
    let text = |id: &'static str, header: &'static str| DataTableColumn {
        id: id.into(),
        header: header.into(),
        r#type: ColumnType::Text,
        ..DataTableColumn::default()
    };
    vec![
        DataTableColumn::helper_column(ColumnHelper::Select),
        text("name", "Name"),
        text("city", "City"),
        DataTableColumn {
            options: vec!["Core".into(), "Design".into()],
            r#type: ColumnType::Select,
            ..text("team", "Team")
        },
    ]
}

#[component]
fn Tools() -> impl IntoElement {
    let log = signal(String::new());
    let restore = stored(None::<DataTableViewRestore>);
    view()
        .w(px(480.0))
        .h(px(560.0))
        .child(
            data_table_provider()
                .data(rows())
                .columns(columns())
                .child(data_table_search())
                .child(data_table_filters())
                .child(data_table_filter_chips())
                .child(data_table_view_options())
                .child(data_table_views().on_delete(move |event: &DataTableViewsEvent| {
                    let DataTableViewsEvent::Delete(removed, undo) = event;
                    restore.with(|held| *held = Some(undo.clone()));
                    log.set(format!("deleted {}", removed.name));
                }))
                .child(data_table_save_view())
                .child(data_table())
                .child(
                    data_table_selection_bar()
                        .actions(vec![DataTableAction {
                            value: "archive".into(),
                            label: "Archive rows".into(),
                            ..DataTableAction::default()
                        }])
                        .on_action(move |call: &DataTableSelectionCall| {
                            log.set(format!("{} {}", call.value, call.row_ids.join(",")));
                        }),
                ),
        )
        .child(
            view()
                .focusable(true)
                .role(AccessibilityRole::Button)
                .on_press(move |_: &PressEvent| {
                    if let Some(undo) = restore.with(Option::take) {
                        undo.restore();
                    }
                })
                .child(text("Undo delete")),
        )
        .child(text(move || format!("log:{}", log.get())))
}

fn mount() -> Headless {
    start(EngineConfig::new(windowed_root::<Tools>()))
}

fn start(config: EngineConfig) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..config
    })
    .unwrap();
    settle(&mut app);
    app
}

fn settle(app: &mut Headless) {
    app.fast_forward(Duration::from_millis(600)).unwrap();
}

/// 排序一次,让状态与打开的视图不同。
fn sort_by_name(app: &mut Headless) {
    app.press("label:Name").unwrap();
    settle(app);
    app.press("Sort ascending").unwrap();
    settle(app);
}

#[test]
fn search_narrows_rows_and_escape_clears_it() {
    let mut app = mount();
    app.press("label:Search").unwrap();
    settle(&mut app);
    app.type_text("label:Search", "gra").unwrap();
    settle(&mut app);
    app.wait_for("Grace").unwrap();
    assert!(!app.shows("Ada"));

    app.press_key("escape").unwrap();
    settle(&mut app);
    app.wait_for("Ada").unwrap();
}

#[test]
fn filters_are_added_edited_hidden_and_removed() {
    let mut app = mount();
    app.press("label:Filter").unwrap();
    settle(&mut app);
    app.press("role:menuitem[Name]").unwrap();
    settle(&mut app);
    // 文本筛选自动聚焦
    app.type_text("label:Name filter text", "ra").unwrap();
    settle(&mut app);
    app.wait_for("Grace").unwrap();
    app.wait_for("Barbara").unwrap();
    assert!(!app.shows("Ada"));

    app.press("label:Filters").unwrap();
    settle(&mut app);
    assert!(!app.shows("label:Name filter text"));
    assert!(!app.shows("Ada"), "收起 chip 行不清掉筛选");
    app.press("label:Filters").unwrap();
    settle(&mut app);
    app.wait_for("label:Name filter text").unwrap();

    app.press("label:Add filter").unwrap();
    settle(&mut app);
    app.press("role:menuitem[Team]").unwrap();
    settle(&mut app);
    // options 的菜单自动打开
    app.press("role:menuitemcheckbox[Design]").unwrap();
    settle(&mut app);
    app.press_key("escape").unwrap();
    settle(&mut app);
    assert!(app.shows("Grace"));
    assert!(!app.shows("Barbara"));

    app.press("label:Remove the Team filter").unwrap();
    settle(&mut app);
    app.wait_for("Barbara").unwrap();
    app.press("label:Remove the Name filter").unwrap();
    settle(&mut app);
    app.wait_for("Ada").unwrap();
    app.wait_for("label:Filter").unwrap();
    // 加第一个筛选时菜单被换成开关,换回来时不能自己弹开
    assert!(!app.shows("role:menuitem[Name]"));
}

#[test]
fn view_options_hide_a_column() {
    let mut app = mount();
    app.wait_for("City 1").unwrap();
    app.press("label:Columns").unwrap();
    settle(&mut app);
    app.press("role:menuitemcheckbox[City]").unwrap();
    settle(&mut app);
    assert!(!app.shows("City 1"));
    app.press("role:menuitemcheckbox[City]").unwrap();
    settle(&mut app);
    app.wait_for("City 1").unwrap();
}

#[test]
fn saved_view_is_renamed_reopened_deleted_and_restored() {
    let mut app = mount();
    assert!(!app.shows("Save view"));
    assert!(!app.shows("All"));
    sort_by_name(&mut app);
    app.press("Save view").unwrap();
    settle(&mut app);
    // 刚存下就在改名,Enter 提交
    app.type_text("label:View name", "By name").unwrap();
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.wait_for("By name").unwrap();
    assert!(!app.shows("label:View name"));
    assert!(!app.shows("Save view"));

    let at = |app: &Headless, name: &str| app.screen().layout(name).unwrap().unwrap().bounds.origin.y;
    // 「全部」回到起始顺序,再开视图恢复排序
    app.press("All").unwrap();
    settle(&mut app);
    assert!(at(&app, "Grace") < at(&app, "Alan"));
    app.press("By name").unwrap();
    settle(&mut app);
    assert!(at(&app, "Alan") < at(&app, "Grace"));
    // 第一次点只打开,再点才改名;Esc 放弃
    assert!(!app.shows("label:View name"));
    app.press("By name").unwrap();
    settle(&mut app);
    app.type_text("label:View name", "Other").unwrap();
    app.press_key("escape").unwrap();
    settle(&mut app);
    app.wait_for("By name").unwrap();
    assert!(!app.shows("Other"));

    app.press("By name").unwrap();
    settle(&mut app);
    app.press("label:Delete view").unwrap();
    settle(&mut app);
    app.wait_for("text:log:deleted By name").unwrap();
    assert!(!app.shows("By name"));
    app.press("Undo delete").unwrap();
    settle(&mut app);
    app.wait_for("By name").unwrap();
    assert!(at(&app, "Alan") < at(&app, "Grace"));
}

#[component]
fn Plain() -> impl IntoElement {
    view().w(px(480.0)).child(
        data_table_provider()
            .data(rows())
            .columns(columns())
            .child(text("Above"))
            .child(data_table()),
    )
}

#[component]
fn Unsaved() -> impl IntoElement {
    view().w(px(480.0)).child(
        data_table_provider()
            .data(rows())
            .columns(columns())
            .child(text("Above"))
            .child(data_table_views())
            .child(data_table_save_view())
            .child(data_table()),
    )
}

#[test]
fn views_and_save_button_take_no_space_until_used() {
    let top = |config: EngineConfig| {
        let app = start(config);
        let layout = app.screen().layout("City").unwrap().unwrap();
        layout.bounds.origin.y
    };
    assert_eq!(
        top(EngineConfig::new(windowed_root::<Unsaved>())),
        top(EngineConfig::new(windowed_root::<Plain>()))
    );
}

#[test]
fn saved_views_move_with_alt_arrows() {
    let mut app = mount();
    sort_by_name(&mut app);
    app.press("Save view").unwrap();
    settle(&mut app);
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.press("label:City").unwrap();
    settle(&mut app);
    app.press("Sort descending").unwrap();
    settle(&mut app);
    app.press("Save view").unwrap();
    settle(&mut app);
    app.press_key("enter").unwrap();
    settle(&mut app);
    let at = |app: &Headless, name: &str| app.screen().layout(name).unwrap().unwrap().bounds.origin.x;
    assert!(at(&app, "View 1") < at(&app, "View 2"));
    // Enter 之后焦点回到标签上
    app.press_key("alt+left").unwrap();
    settle(&mut app);
    assert!(at(&app, "View 2") < at(&app, "View 1"));
}

#[test]
fn selection_bar_runs_an_action_and_clears() {
    let mut app = mount();
    assert!(!app.shows("label:Selected rows"));
    app.press("Grace").unwrap();
    app.press_key("x").unwrap();
    app.press_key("shift+down").unwrap();
    settle(&mut app);
    app.wait_for("label:2 selected").unwrap();

    app.press_key("ctrl+k").unwrap();
    settle(&mut app);
    app.wait_for("Actions for the 2 selected rows.").unwrap();
    app.press("Archive rows").unwrap();
    settle(&mut app);
    app.wait_for("text:log:archive r2,r3").unwrap();

    app.press("label:Clear selection").unwrap();
    settle(&mut app);
    assert!(!app.shows("label:Selected rows"));
}
