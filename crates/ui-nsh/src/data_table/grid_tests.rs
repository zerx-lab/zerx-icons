//! 表内交互:调宽、换列、移行、就地编辑、子行和拖选。

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use nsh_core::JsonValue;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::model::{ColumnHelper, ColumnType, SortRule};
use super::*;

const SETTLE: Duration = Duration::from_millis(600);

fn record(fields: &[(&str, &str)]) -> JsonValue {
    let mut row = JsonValue::Object(Default::default());
    let object = row.as_object_mut().unwrap();
    for (key, value) in fields {
        object.insert((*key).into(), JsonValue::String((*value).into()));
    }
    row
}

fn rows() -> Vec<JsonValue> {
    [
        ("r1", "Alpha", "todo"),
        ("r2", "Bravo", "todo"),
        ("r3", "Charlie", "done"),
        ("r4", "Delta", "done"),
    ]
    .iter()
    .map(|(id, name, status)| record(&[("id", id), ("name", name), ("status", status)]))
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
    let mut name = column("name", "Name", ColumnType::Text);
    name.editable = true;
    let mut status = column("status", "Status", ColumnType::Select);
    status.editable = true;
    status.options = vec!["todo".into(), "done".into()];
    vec![name, status]
}

fn movable_columns() -> Vec<DataTableColumn> {
    // 可编辑单元格按下就进编辑器,移行用只读列
    let mut all = vec![
        DataTableColumn::helper_column(ColumnHelper::Handle),
        DataTableColumn::helper_column(ColumnHelper::Select),
    ];
    all.extend(columns().into_iter().map(|mut column| {
        column.editable = false;
        column
    }));
    all
}

#[component]
fn Grid() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .w(px(480.0))
        .child(
            data_table_provider().data(rows()).columns(columns()).child(
                data_table()
                    .resize_columns(true)
                    .reorder_columns(true)
                    .on_cell_edit(move |edit: &DataTableCellEdit| {
                        log.set(format!("{}.{}={}", edit.row_id, edit.column_id, edit.value));
                    }),
            ),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[component]
fn Movable() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .w(px(480.0))
        .child(
            data_table_provider()
                .data(rows())
                .columns(movable_columns())
                .child(data_table().on_row_reorder(move |moved: &DataTableRowMove| {
                    let ids = moved.row_ids.join(",");
                    log.set(format!("{ids} {} {}", moved.place, moved.target_id));
                })),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[component]
fn Typed() -> impl IntoElement {
    let log = signal(String::new());
    let mut points = column("points", "Points", ColumnType::Number);
    points.editable = true;
    let mut tags = column("tags", "Tags", ColumnType::Tags);
    tags.editable = true;
    tags.creatable = true;
    tags.options = vec!["bug".into()];
    let row = nsh_core::JsonValue::from_iter([
        ("id".to_string(), nsh_core::JsonValue::from("r1")),
        ("points".to_string(), nsh_core::JsonValue::from(3)),
        ("tags".to_string(), nsh_core::JsonValue::from(Vec::<&str>::new())),
    ]);
    view()
        .w(px(480.0))
        .child(
            data_table_provider()
                .data(vec![row])
                .columns(vec![points, tags])
                .child(data_table().on_cell_edit(move |edit: &DataTableCellEdit| {
                    log.set(format!("{}={}", edit.column_id, edit.value));
                })),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[test]
fn number_and_tags_editors_take_typed_values() {
    let mut app = mount::<Typed>();
    app.type_text("label:Points", "5").unwrap();
    settle(&mut app);
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.wait_for("text:log:points=35").unwrap();

    app.type_text("label:Tags", "urgent").unwrap();
    settle(&mut app);
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.wait_for("text:log:tags=[\"urgent\"]").unwrap();
}

#[test]
fn escape_closes_the_editor_popup_and_keeps_the_value() {
    let mut app = mount::<Typed>();
    app.type_text("label:Points", "7").unwrap();
    settle(&mut app);
    app.press_key("escape").unwrap();
    settle(&mut app);
    app.press_key("escape").unwrap();
    settle(&mut app);
    app.wait_for("text:log:").unwrap();
    assert!(!app.screen().shows("Use 37"));
    assert_eq!(app.screen().input_text("label:Points").unwrap(), Some("3"));
}

#[component]
fn Paged() -> impl IntoElement {
    let data: Vec<JsonValue> = (0..12)
        .map(|at| record(&[("id", &format!("r{at}")), ("name", &format!("Row {at}"))]))
        .collect();
    view().w(px(480.0)).child(
        data_table_provider()
            .data(data)
            .columns(vec![
                column("name", "Name", ColumnType::Text),
                column("status", "Status", ColumnType::Text),
            ])
            .child(data_table())
            .child(data_table_pagination()),
    )
}

#[test]
fn columns_keep_filling_the_table_after_the_page_size_changes() {
    // 任务里的 panic 在无头引擎里只记日志,网页版则整个应用停住、表格停在重量中途
    static PANICKED: AtomicBool = AtomicBool::new(false);
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        PANICKED.store(true, Ordering::Relaxed);
        report(info);
    }));
    let mut app = mount::<Paged>();
    let at = |app: &Headless| {
        app.screen()
            .layout("label:Status")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .x
    };
    let before = at(&app);
    // 用键盘选:被选中的那一项持有焦点
    app.press("label:Rows per page").unwrap();
    settle(&mut app);
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.wait_for("Row 11").unwrap();
    assert!(!PANICKED.load(Ordering::Relaxed));
    assert_eq!(at(&app), before);
}

#[component]
fn SortedRows() -> impl IntoElement {
    view().w(px(480.0)).child(
        data_table_provider()
            .data(rows())
            .columns(movable_columns())
            .default_sorting(vec![SortRule {
                id: "name".into(),
                desc: true,
            }])
            .child(data_table()),
    )
}

#[component]
fn Tree() -> impl IntoElement {
    let mut folder = record(&[("id", "d"), ("name", "Design")]);
    folder.as_object_mut().unwrap().insert(
        "children".into(),
        JsonValue::Array(vec![
            record(&[("id", "d1"), ("name", "Logo")]),
            record(&[("id", "d2"), ("name", "Icons")]),
        ]),
    );
    view().w(px(360.0)).child(
        data_table_provider()
            .data(vec![folder, record(&[("id", "n"), ("name", "Notes")])])
            .columns(vec![column("name", "Name", ColumnType::Text)])
            .sub_rows("children")
            .child(data_table()),
    )
}

#[component]
fn Actions() -> impl IntoElement {
    let log = signal(String::new());
    let mut actions = DataTableColumn::helper_column(ColumnHelper::Actions);
    actions.actions = vec![DataTableAction {
        value: "open".into(),
        label: "Open record".into(),
        ..DataTableAction::default()
    }];
    view()
        .w(px(360.0))
        .child(
            data_table_provider()
                .data(rows())
                .columns(vec![column("name", "Name", ColumnType::Text), actions])
                .child(data_table().on_row_action(move |call: &DataTableRowActionCall| {
                    log.set(format!("{} {}", call.value, call.row_id));
                })),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[component]
fn Empty() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .w(px(360.0))
        .child(
            data_table_provider()
                .data(Vec::new())
                .columns(columns())
                .child(
                    data_table()
                        .empty(DataTableEmptyState {
                            title: Some("No components left".into()),
                            description: "Add one.".into(),
                            action: "Add component".into(),
                        })
                        .on_empty_action(move || log.set("add".into())),
                ),
        )
        .child(text(move || format!("log:{}", log.get())))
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

fn x(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(&format!("{selector} >> nth=0"))
        .unwrap()
        .unwrap_or_else(|| panic!("{selector} is not on screen"))
        .bounds
        .origin
        .x
        .0
}

fn y(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(&format!("{selector} >> nth=0"))
        .unwrap()
        .unwrap_or_else(|| panic!("{selector} is not on screen"))
        .bounds
        .origin
        .y
        .0
}

fn order(app: &Headless, names: &[&'static str]) -> Vec<&'static str> {
    let mut sorted: Vec<(&'static str, f32)> = names
        .iter()
        .map(|name| (*name, y(app, &format!("text:{name}"))))
        .collect();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    sorted.into_iter().map(|(name, _)| name).collect()
}

fn by(dx: f32, dy: f32) -> Point<Points> {
    point(px(dx), px(dy))
}

#[test]
fn resizes_with_keys_pointer_and_double_press() {
    let mut app = mount::<Grid>();
    let start = x(&app, "text:Status");
    app.drag("label:Resize Name", by(40.0, 0.0), DragOptions::default())
        .unwrap();
    settle(&mut app);
    assert_eq!(x(&app, "text:Status"), start + 40.0);
    app.press_key("right").unwrap();
    settle(&mut app);
    assert_eq!(x(&app, "text:Status"), start + 56.0);
    app.fast_forward(Duration::from_millis(500)).unwrap();
    for _ in 0..2 {
        app.drag("label:Resize Name", by(0.0, 0.0), DragOptions::default())
            .unwrap();
    }
    settle(&mut app);
    assert_eq!(x(&app, "text:Status"), start);
}

#[test]
fn moves_columns_by_drag_and_from_the_menu() {
    let mut app = mount::<Grid>();
    assert!(x(&app, "text:Name") < x(&app, "text:Status"));
    app.drag("label:Name >> nth=0", by(400.0, 0.0), DragOptions::default())
        .unwrap();
    settle(&mut app);
    assert!(x(&app, "text:Status") < x(&app, "text:Name"));
    // 拖完不弹菜单
    assert!(!app.shows("Sort ascending"));
    app.press("label:Name >> nth=0").unwrap();
    settle(&mut app);
    app.press("Move left").unwrap();
    settle(&mut app);
    assert!(x(&app, "text:Name") < x(&app, "text:Status"));
}

#[test]
fn edits_text_and_select_cells_and_undoes() {
    let mut app = mount::<Grid>();
    app.press("text:Alpha").unwrap();
    settle(&mut app);
    app.type_text("id:zx-dt-edit-r1-name", "!").unwrap();
    settle(&mut app);
    app.wait_for("text:log:r1.name=\"Alpha!\"").unwrap();
    app.press_key("enter").unwrap();
    settle(&mut app);
    app.wait_for("text:Alpha!").unwrap();

    app.press("label:Status: todo >> nth=0").unwrap();
    settle(&mut app);
    app.press("label:done >> nth=0").unwrap();
    settle(&mut app);
    app.wait_for("text:log:r1.status=\"done\"").unwrap();

    app.press_key("ctrl+z").unwrap();
    settle(&mut app);
    app.press_key("ctrl+z").unwrap();
    settle(&mut app);
    app.wait_for("text:Alpha").unwrap();
}

#[test]
fn moves_rows_with_alt_arrows_and_by_dragging_the_handle() {
    let mut app = mount::<Movable>();
    let names = ["Alpha", "Bravo", "Charlie", "Delta"];
    app.press("text:Alpha").unwrap();
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Bravo", "Alpha", "Charlie", "Delta"]);
    app.wait_for("text:log:r1 after r2").unwrap();
    std::thread::sleep(Duration::from_millis(20));
    // 焦点跟着行走,能接着移
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Bravo", "Charlie", "Alpha", "Delta"]);

    let row = y(&app, "text:Charlie") - y(&app, "text:Bravo");
    app.drag("id:zx-dt-handle-r4", by(0.0, -3.4 * row), DragOptions::default())
        .unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Delta", "Bravo", "Charlie", "Alpha"]);
    app.wait_for("text:log:r4 before r2").unwrap();
}

#[test]
fn hovered_row_takes_row_keys_without_stealing_focus() {
    let mut app = mount::<Movable>();
    let names = ["Alpha", "Bravo", "Charlie", "Delta"];
    // 焦点不在表里:按键作用在指针下的行上
    app.hover("text:Bravo").unwrap();
    settle(&mut app);
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Alpha", "Charlie", "Bravo", "Delta"]);
    // 焦点在行上但指针又动过:仍以指针下的行为准
    app.hover("text:Delta").unwrap();
    settle(&mut app);
    std::thread::sleep(Duration::from_millis(20));
    app.press_key("alt+up").unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Alpha", "Charlie", "Delta", "Bravo"]);
}

#[component]
fn MovableWithPagination() -> impl IntoElement {
    view().w(px(480.0)).child(
        data_table_provider()
            .data(rows())
            .columns(movable_columns())
            .child(data_table())
            .child(data_table_pagination()),
    )
}

#[test]
fn hovered_row_ignores_row_keys_while_a_part_has_focus() {
    let mut app = mount::<MovableWithPagination>();
    // 关掉弹层后焦点回到每页行数的触发器上
    app.press("label:Rows per page").unwrap();
    settle(&mut app);
    app.press_key("escape").unwrap();
    settle(&mut app);
    app.hover("text:Bravo").unwrap();
    settle(&mut app);
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    assert_eq!(
        order(&app, &["Alpha", "Bravo", "Charlie", "Delta"]),
        ["Alpha", "Bravo", "Charlie", "Delta"]
    );
}

#[test]
fn escape_puts_a_dragged_row_back() {
    let mut app = mount::<Movable>();
    let names = ["Alpha", "Bravo", "Charlie", "Delta"];
    app.drag_and_hold("id:zx-dt-handle-r1", by(0.0, 120.0), DragOptions::default())
        .unwrap();
    settle(&mut app);
    app.wait_for("id:zx-dt-ghost").unwrap();
    app.press_key("escape").unwrap();
    app.drop_held().unwrap();
    settle(&mut app);
    assert!(!app.shows("id:zx-dt-ghost"));
    assert_eq!(order(&app, &names), ["Alpha", "Bravo", "Charlie", "Delta"]);
}

#[test]
fn rows_that_changed_places_still_light_on_hover() {
    let mut app = mount::<Movable>();
    app.press("text:Alpha").unwrap();
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    // 换过位置的两行和没动过的行:手柄都要跟着高亮出现
    for (name, id) in [("Bravo", "r2"), ("Alpha", "r1"), ("Delta", "r4")] {
        app.hover(&format!("text:{name}")).unwrap();
        settle(&mut app);
        let grip = app
            .screen()
            .view_style(&format!("id:zx-dt-handle-{id}"))
            .unwrap()
            .unwrap();
        assert_eq!(grip.effective_opacity, 1.0, "{name} 没有高亮");
    }
}

#[test]
fn a_sorted_table_asks_before_moving_rows() {
    let mut app = mount::<SortedRows>();
    let names = ["Alpha", "Bravo", "Charlie", "Delta"];
    assert_eq!(order(&app, &names), ["Delta", "Charlie", "Bravo", "Alpha"]);
    let row = y(&app, "text:Charlie") - y(&app, "text:Delta");
    // 把 Alpha 拖到最上面(Delta 之前)
    app.drag("id:zx-dt-handle-r1", by(0.0, -4.0 * row), DragOptions::default())
        .unwrap();
    settle(&mut app);
    app.wait_for("Remove sorting?").unwrap();
    app.press("Remove sorting").unwrap();
    settle(&mut app);
    assert_eq!(order(&app, &names), ["Bravo", "Charlie", "Alpha", "Delta"]);
}

#[test]
fn sub_rows_open_and_close_by_chevron_and_arrows() {
    let mut app = mount::<Tree>();
    assert!(!app.shows("Logo"));
    app.press("label:Expand 2 sub-rows").unwrap();
    settle(&mut app);
    app.wait_for("Logo").unwrap();
    app.wait_for("id:zx-dt-guide").unwrap();
    // 子行不缩进
    assert_eq!(x(&app, "text:Logo"), x(&app, "text:Design"));
    app.press("label:Collapse 2 sub-rows").unwrap();
    settle(&mut app);
    assert!(!app.shows("Logo"));
    app.press("text:Design").unwrap();
    app.press_key("right").unwrap();
    settle(&mut app);
    app.wait_for("Icons").unwrap();
    app.press_key("right").unwrap();
    settle(&mut app);
    app.press_key("left").unwrap();
    settle(&mut app);
    app.press_key("left").unwrap();
    settle(&mut app);
    assert!(!app.shows("Logo"));
}

#[test]
fn dragging_over_checkboxes_selects_a_run() {
    let mut app = mount::<Movable>();
    let row = y(&app, "text:Bravo") - y(&app, "text:Alpha");
    app.drag("label:Select row >> nth=0", by(0.0, 2.0 * row), DragOptions::default())
        .unwrap();
    settle(&mut app);
    // 移动时一起走,说明前三行都选上了
    app.press("text:Alpha").unwrap();
    app.press_key("alt+down").unwrap();
    settle(&mut app);
    app.wait_for("text:log:r1,r2,r3 after r4").unwrap();
}

#[test]
fn row_menu_reports_the_row() {
    let mut app = mount::<Actions>();
    app.press("label:Row actions >> nth=0").unwrap();
    settle(&mut app);
    app.press("Open record").unwrap();
    settle(&mut app);
    app.wait_for("text:log:open r1").unwrap();
}

#[test]
fn an_empty_table_offers_its_action() {
    let mut app = mount::<Empty>();
    app.wait_for("No components left").unwrap();
    app.wait_for("Add one.").unwrap();
    app.press("Add component").unwrap();
    settle(&mut app);
    app.wait_for("text:log:add").unwrap();
}
