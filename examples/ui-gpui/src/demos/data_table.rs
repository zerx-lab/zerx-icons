use gpui_kit::{prelude::*, *};
use serde_json::Value as Props;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "data-table",
    demos: &[
        ("column-resize-and-reorder", column_resize_and_reorder),
        ("editable-cells", editable_cells),
        ("filters", filters),
        ("frozen-columns", frozen_columns),
        ("keyboard-shortcuts", keyboard_shortcuts),
        ("loading", loading),
        ("playground", playground),
        ("row-reorder", row_reorder),
        ("saved-views", saved_views),
        ("search-and-empty", search_and_empty),
        ("selection-and-actions", selection_and_actions),
        ("sorting", sorting),
        ("sub-rows", sub_rows),
        ("wrapped-text", wrapped_text),
    ],
};

/* ── 数据 ── */

const TEAMS: [&str; 5] = ["Design", "Engineering", "Marketing", "Operations", "Sales"];

#[derive(Clone)]
struct Member {
    id: String,
    name: String,
    email: String,
    role: String,
    team: String,
    joined: String,
    note: String,
    children: Vec<Member>,
}

fn member(id: &str, name: &str, role: &str, team: &str, joined: &str) -> Member {
    Member {
        id: id.into(),
        name: name.into(),
        email: format!("{}@acme.co", name.split(' ').next().unwrap_or(name).to_lowercase()),
        role: role.into(),
        team: team.into(),
        joined: joined.into(),
        note: String::new(),
        children: Vec::new(),
    }
}

fn members() -> Vec<Member> {
    vec![
        member("m1", "Ava Chen", "Owner", "Design", "2023-02-14"),
        member("m2", "Noah Patel", "Admin", "Engineering", "2023-05-02"),
        member("m3", "Mia Rodriguez", "Member", "Marketing", "2023-08-21"),
        member("m4", "Liam Novak", "Member", "Engineering", "2023-11-06"),
        member("m5", "Zoe Okafor", "Admin", "Operations", "2024-01-30"),
        member("m6", "Ethan Brooks", "Guest", "Sales", "2024-03-12"),
        member("m7", "Isla Haddad", "Member", "Design", "2024-06-04"),
        member("m8", "Lucas Meyer", "Member", "Engineering", "2024-09-17"),
        member("m9", "Nora Lindqvist", "Member", "Sales", "2025-01-08"),
        member("m10", "Owen Tanaka", "Guest", "Marketing", "2025-04-22"),
        member("m11", "Priya Raman", "Member", "Operations", "2025-07-15"),
        member("m12", "Theo Martin", "Member", "Engineering", "2025-10-01"),
    ]
}

fn option(value: &str, color: BadgeColor) -> DataTableOption {
    DataTableOption::new(value).color(color)
}

fn roles() -> Vec<DataTableOption> {
    vec![
        option("Owner", BadgeColor::Violet),
        option("Admin", BadgeColor::Blue),
        option("Member", BadgeColor::Gray),
        option("Guest", BadgeColor::Amber),
    ]
}

fn invoice_statuses() -> Vec<DataTableOption> {
    vec![
        option("Paid", BadgeColor::Green),
        option("Open", BadgeColor::Blue),
        option("Overdue", BadgeColor::Red),
        option("Draft", BadgeColor::Gray),
    ]
}

fn task_statuses() -> Vec<DataTableOption> {
    vec![
        option("Todo", BadgeColor::Gray),
        option("In progress", BadgeColor::Blue),
        option("In review", BadgeColor::Amber),
        option("Done", BadgeColor::Green),
    ]
}

fn task_tags() -> Vec<DataTableOption> {
    vec![
        option("bug", BadgeColor::Red),
        option("design", BadgeColor::Pink),
        option("docs", BadgeColor::Teal),
        option("infra", BadgeColor::Indigo),
    ]
}

fn plans() -> Vec<DataTableOption> {
    vec![
        option("Starter", BadgeColor::Gray),
        option("Team", BadgeColor::Blue),
        option("Enterprise", BadgeColor::Violet),
    ]
}

fn health_states() -> Vec<DataTableOption> {
    vec![
        option("Healthy", BadgeColor::Green),
        option("At risk", BadgeColor::Amber),
        option("Churning", BadgeColor::Red),
    ]
}

#[derive(Clone)]
struct Invoice {
    id: &'static str,
    client: &'static str,
    status: &'static str,
    amount: i64,
    issued: &'static str,
}

fn invoices() -> Vec<Invoice> {
    [
        ("INV-1042", "Northwind Traders", "Paid", 4200, "2026-09-03"),
        ("INV-1043", "Globex", "Open", 1850, "2026-09-11"),
        ("INV-1044", "Initech", "Overdue", 920, "2026-09-18"),
        ("INV-1045", "Umbrella Health", "Paid", 12400, "2026-10-02"),
        ("INV-1046", "Stark Labs", "Draft", 3100, "2026-10-09"),
        ("INV-1047", "Wayne Logistics", "Open", 7600, "2026-10-21"),
        ("INV-1048", "Hooli", "Paid", 2300, "2026-11-04"),
        ("INV-1049", "Vehement Capital", "Overdue", 5400, "2026-11-12"),
        ("INV-1050", "Soylent Foods", "Open", 640, "2026-11-25"),
        ("INV-1051", "Massive Dynamic", "Paid", 8900, "2026-12-01"),
        ("INV-1052", "Acme Studio", "Open", 1500, "2026-12-09"),
        ("INV-1053", "Cyberdyne", "Draft", 2750, "2026-12-18"),
    ]
    .map(|(id, client, status, amount, issued)| Invoice {
        id,
        client,
        status,
        amount,
        issued,
    })
    .into()
}

#[derive(Clone)]
struct Task {
    id: &'static str,
    title: String,
    status: String,
    points: Option<f64>,
    due: String,
    tags: Vec<String>,
    link: String,
}

fn tasks() -> Vec<Task> {
    let task = |id, title: &str, status: &str, points: f64, due: &str, tags: &[&str], link: &str| {
        Task {
            id,
            title: title.into(),
            status: status.into(),
            points: Some(points),
            due: due.into(),
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            link: link.into(),
        }
    };
    vec![
        task("t1", "Write the onboarding guide", "In progress", 3., "2026-12-31", &["docs"], "acme.co/onboarding"),
        task("t2", "Fix the date range off by one", "In review", 2., "2027-01-04", &["bug"], "acme.co/issues/412"),
        task("t3", "Redesign the billing page", "Todo", 8., "2027-01-15", &["design"], "acme.co/billing"),
        task("t4", "Move builds to the new runners", "Todo", 5., "2027-01-22", &["infra"], "acme.co/ci"),
        task("t5", "Audit keyboard shortcuts", "Done", 1., "2026-12-18", &["docs", "design"], "acme.co/keys"),
        task("t6", "Cache the search index", "In progress", 5., "2027-01-08", &["infra"], "acme.co/search"),
        task("t7", "Empty state illustrations", "Todo", 2., "2027-02-01", &["design"], "acme.co/empty"),
        task("t8", "Crash when pasting a table", "In progress", 3., "2027-01-05", &["bug"], "acme.co/issues/431"),
        task("t9", "Publish the API reference", "Done", 3., "2026-12-11", &["docs"], "acme.co/api"),
        task("t10", "Rotate the signing keys", "Todo", 2., "2027-01-29", &["infra"], "acme.co/security"),
    ]
}

#[derive(Clone)]
struct Account {
    id: &'static str,
    company: &'static str,
    owner: &'static str,
    plan: &'static str,
    region: &'static str,
    seats: i64,
    revenue: i64,
    renewal: &'static str,
    health: &'static str,
}

fn accounts() -> Vec<Account> {
    [
        ("a1", "Northwind Traders", "Ava Chen", "Enterprise", "Europe", 240, 96000, "2027-03-01", "Healthy"),
        ("a2", "Globex", "Noah Patel", "Team", "North America", 48, 18200, "2027-01-15", "At risk"),
        ("a3", "Initech", "Mia Rodriguez", "Starter", "North America", 9, 1800, "2027-05-20", "Healthy"),
        ("a4", "Umbrella Health", "Liam Novak", "Enterprise", "Asia Pacific", 610, 212000, "2027-02-10", "Healthy"),
        ("a5", "Stark Labs", "Zoe Okafor", "Team", "Europe", 75, 27500, "2027-07-04", "Churning"),
        ("a6", "Wayne Logistics", "Ethan Brooks", "Enterprise", "North America", 320, 128000, "2027-04-18", "At risk"),
        ("a7", "Hooli", "Isla Haddad", "Team", "Asia Pacific", 33, 11900, "2027-09-02", "Healthy"),
        ("a8", "Soylent Foods", "Lucas Meyer", "Starter", "Europe", 6, 1200, "2027-06-11", "Healthy"),
    ]
    .map(
        |(id, company, owner, plan, region, seats, revenue, renewal, health)| Account {
            id,
            company,
            owner,
            plan,
            region,
            seats,
            revenue,
            renewal,
            health,
        },
    )
    .into()
}

#[derive(Clone)]
struct Step {
    id: &'static str,
    step: &'static str,
    owner: &'static str,
    status: &'static str,
}

fn checklist() -> Vec<Step> {
    [
        ("s1", "Freeze the release branch", "Noah", "Done"),
        ("s2", "Run the migration on staging", "Priya", "Done"),
        ("s3", "Smoke test the sign-in flow", "Liam", "In progress"),
        ("s4", "Update the changelog", "Ava", "In progress"),
        ("s5", "Draft the announcement", "Mia", "Todo"),
        ("s6", "Flip the feature flag", "Theo", "Todo"),
        ("s7", "Watch error rates for an hour", "Zoe", "Todo"),
    ]
    .map(|(id, step, owner, status)| Step {
        id,
        step,
        owner,
        status,
    })
    .into()
}

#[derive(Clone)]
struct Entry {
    id: &'static str,
    version: &'static str,
    date: &'static str,
    summary: &'static str,
}

fn changelog() -> Vec<Entry> {
    [
        ("v5", "2.4.0", "2026-12-16", "Saved views can now be reordered by dragging their tabs, and the open view shows when it has unsaved changes so you never lose a filter by accident."),
        ("v4", "2.3.2", "2026-11-30", "Fixed a crash when pasting a table with merged cells."),
        ("v3", "2.3.0", "2026-11-09", "Date columns gained before, after and between filters. Presets cover the last 7 and 30 days, this month and this year."),
        ("v2", "2.2.0", "2026-10-12", "Sub-rows open into nested folders, and searching keeps the parent of every match visible: acme.co/releases/2026/10/sub-rows-and-search"),
        ("v1", "2.1.0", "2026-09-21", "Columns can be frozen to either side from their header menu."),
    ]
    .map(|(id, version, date, summary)| Entry {
        id,
        version,
        date,
        summary,
    })
    .into()
}

#[derive(Clone)]
struct File {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    size: i64,
    modified: &'static str,
    children: Vec<File>,
}

fn file(id: &'static str, name: &'static str, kind: &'static str, size: i64, modified: &'static str) -> File {
    File {
        id,
        name,
        kind,
        size,
        modified,
        children: Vec::new(),
    }
}

fn folder(id: &'static str, name: &'static str, children: Vec<File>) -> File {
    File {
        id,
        name,
        kind: "Folder",
        size: children.iter().map(|child| child.size).sum(),
        modified: children.iter().map(|child| child.modified).max().unwrap_or(""),
        children,
    }
}

fn files() -> Vec<File> {
    vec![
        folder("design", "Design", vec![
            file("d1", "Brand guide.pdf", "PDF", 4200, "2026-11-18"),
            file("d2", "Icon set.fig", "Figma", 8600, "2026-12-02"),
            folder("mocks", "Mockups", vec![
                file("d3", "Billing page.fig", "Figma", 3100, "2026-12-20"),
                file("d4", "Onboarding.fig", "Figma", 2700, "2026-12-08"),
            ]),
        ]),
        folder("engineering", "Engineering", vec![
            file("e1", "Architecture.md", "Markdown", 24, "2026-12-27"),
            file("e2", "Migration plan.md", "Markdown", 12, "2026-12-14"),
            file("e3", "Load test.csv", "Spreadsheet", 940, "2026-10-30"),
        ]),
        folder("finance", "Finance", vec![
            file("f1", "Forecast 2027.xlsx", "Spreadsheet", 380, "2026-12-22"),
            file("f2", "Invoices.zip", "Archive", 15800, "2026-12-01"),
        ]),
        file("r1", "Readme.md", "Markdown", 6, "2026-09-05"),
    ]
}

#[derive(Clone)]
struct Payment {
    id: &'static str,
    payer: &'static str,
    method: &'static str,
    amount: i64,
    date: &'static str,
}

fn payments() -> Vec<Payment> {
    [
        ("p1", "Northwind Traders", "Wire", 4200, "2026-12-03"),
        ("p2", "Globex", "Card", 1850, "2026-12-07"),
        ("p3", "Initech", "Card", 920, "2026-12-09"),
        ("p4", "Umbrella Health", "Wire", 12400, "2026-12-12"),
        ("p5", "Stark Labs", "Direct debit", 3100, "2026-12-15"),
        ("p6", "Hooli", "Card", 2300, "2026-12-19"),
        ("p7", "Soylent Foods", "Direct debit", 640, "2026-12-23"),
    ]
    .map(|(id, payer, method, amount, date)| Payment {
        id,
        payer,
        method,
        amount,
        date,
    })
    .into()
}

/// `$12,400`。
fn money(amount: i64) -> String {
    let digits = amount.to_string();
    let mut out = String::from("$");
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/* ── 公共 ── */

/// 示例的纵向排版:8px 间距,占满宽度。
fn stack() -> Div {
    div().flex().flex_col().gap(px(8.)).w_full().min_w_0()
}

fn toolbar() -> Div {
    div().flex().flex_wrap().items_center().gap(px(4.)).mb(px(4.))
}

fn title(table: &Entity<DataTableState>, text: &'static str) -> DataTableTitle {
    DataTableTitle::new(table).child(text).mr_auto()
}

fn text<R: 'static>(
    id: &str,
    header: &str,
    value: impl Fn(&R) -> String + 'static,
) -> DataTableColumn<R> {
    DataTableColumn::new(id).header(header).value(value)
}

/// 改可撤销的行数组,再写回表格。
fn change<R: Clone + 'static>(
    rows: &Entity<UndoableRows<R>>,
    table: &Entity<DataTableState>,
    cx: &mut App,
    edit: impl FnOnce(&mut UndoableRows<R>, &App),
) {
    let next = rows.update(cx, |rows, cx| {
        edit(rows, cx);
        rows.rows()
    });
    table.update(cx, |table, cx| table.set_data(next, cx));
}

type Step_ = Box<dyn Fn(&mut Window, &mut App)>;

fn history<R: Clone + 'static>(
    rows: &Entity<UndoableRows<R>>,
    table: &Entity<DataTableState>,
) -> (Step_, Step_) {
    let (undo_rows, undo_table) = (rows.clone(), table.clone());
    let (redo_rows, redo_table) = (rows.clone(), table.clone());
    (
        Box::new(move |_, cx| {
            change(&undo_rows, &undo_table, cx, |rows, _| {
                rows.undo();
            })
        }),
        Box::new(move |_, cx| {
            change(&redo_rows, &redo_table, cx, |rows, _| {
                rows.redo();
            })
        }),
    )
}

fn copy(text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
}

/* ── 示例 ── */

fn column_resize_and_reorder(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(accounts(), vec![
            text("company", "Company", |r: &Account| r.company.into()).width(176.),
            text("owner", "Owner", |r: &Account| r.owner.into()).width(144.),
            text("plan", "Plan", |r: &Account| r.plan.into())
                .kind(ColumnType::Select)
                .options(plans())
                .width(112.),
            text("region", "Region", |r: &Account| r.region.into()).width(136.),
            DataTableColumn::new("seats")
                .header("Seats")
                .value(|r: &Account| r.seats)
                .kind(ColumnType::Number)
                .align(TableAlign::End)
                .width(88.),
        ])
        .row_id(|r: &Account| r.id)
        .default_page_size(6)
        .default_column_order(["company", "plan", "owner", "region", "seats"].map(String::from).into())
    });
    stack()
        .child(
            toolbar()
                .child(title(&table, "Accounts"))
                .child(DataTableViewOptions::new("options", &table)),
        )
        .child(
            DataTable::new("grid", &table)
                .aria_label("Accounts")
                .resize_columns(true)
                .reorder_columns(true),
        )
        .into_any_element()
}

fn task_columns() -> Vec<DataTableColumn<Task>> {
    vec![
        text("title", "Title", |r: &Task| r.title.clone())
            .grow(true)
            .min_width(200.)
            .editable(true),
        text("status", "Status", |r: &Task| r.status.clone())
            .kind(ColumnType::Select)
            .options(task_statuses())
            .editable(true),
        DataTableColumn::new("points")
            .header("Points")
            .value(|r: &Task| r.points)
            .kind(ColumnType::Number)
            .align(TableAlign::End)
            .width(80.)
            .editable(true),
        text("due", "Due", |r: &Task| r.due.clone())
            .kind(ColumnType::Date)
            .editable(true),
        DataTableColumn::new("tags")
            .header("Tags")
            .value(|r: &Task| r.tags.clone())
            .kind(ColumnType::Tags)
            .options(task_tags())
            .creatable(true)
            .editable(true),
        text("link", "Link", |r: &Task| r.link.clone())
            .kind(ColumnType::Link)
            .editable(true),
    ]
}

fn set_task(task: &mut Task, column: &str, value: &zerx_ui_gpui::Value) {
    use zerx_ui_gpui::Value as Cell;
    let string = || match value {
        Cell::Text(text) => text.clone(),
        _ => String::new(),
    };
    match column {
        "title" => task.title = string(),
        "status" => task.status = string(),
        "points" => task.points = value.as_number(),
        "due" => task.due = string(),
        "tags" => task.tags = value.as_list().to_vec(),
        "link" => task.link = string(),
        _ => {}
    }
}

fn editable_cells(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let rows = window.use_keyed_state("rows", cx, |_, _| {
        UndoableRows::new(tasks(), |r: &Task| r.id)
    });
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(tasks(), task_columns()).row_id(|r: &Task| r.id)
    });
    let (undo, redo) = history(&rows, &table);
    let (edit_rows, edit_table) = (rows.clone(), table.clone());
    stack()
        .child(title(&table, "Tasks"))
        .child(
            DataTable::new("grid", &table)
                .aria_label("Tasks")
                .on_cell_edit(move |edit, _, cx| {
                    change(&edit_rows, &edit_table, cx, |rows, cx| {
                        rows.edit(
                            &edit.row_id,
                            &edit.column_id,
                            |task| set_task(task, &edit.column_id, &edit.value),
                            cx,
                        )
                    })
                })
                .on_undo(undo)
                .on_redo(redo),
        )
        .into_any_element()
}

fn filters(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(invoices(), vec![
            text("id", "Invoice", |r: &Invoice| r.id.into()).width(104.),
            text("client", "Client", |r: &Invoice| r.client.into()).grow(true),
            text("status", "Status", |r: &Invoice| r.status.into())
                .kind(ColumnType::Select)
                .options(invoice_statuses()),
            DataTableColumn::new("amount")
                .header("Amount")
                .value(|r: &Invoice| r.amount)
                .kind(ColumnType::Number)
                .align(TableAlign::End)
                .cell(|r: &Invoice, _, _| SharedString::from(money(r.amount))),
            text("issued", "Issued", |r: &Invoice| r.issued.into()).kind(ColumnType::Date),
        ])
        .row_id(|r: &Invoice| r.id)
        .default_column_filters(vec![
            DataTableFilter::new(
                "status",
                DataTableFilterValue::Options {
                    values: ["Open", "Overdue", "Paid"].map(String::from).into(),
                    op: OptionsFilterOp::Is,
                },
            ),
            DataTableFilter::new(
                "amount",
                DataTableFilterValue::Number {
                    min: Some(900.),
                    max: None,
                },
            ),
        ])
    });
    stack()
        .child(
            toolbar()
                .child(title(&table, "Invoices"))
                .child(DataTableFilters::new("filters", &table))
                .child(
                    DataTableSearch::new("search", &table)
                        .column("client")
                        .placeholder("Search clients…"),
                ),
        )
        .child(DataTableFilterChips::new("chips", &table))
        .child(DataTable::new("grid", &table).aria_label("Invoices"))
        .child(DataTablePagination::new("pages", &table))
        .into_any_element()
}

fn frozen_columns(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        let number = |id: &str, header: &str, value: fn(&Account) -> i64| {
            DataTableColumn::new(id)
                .header(header)
                .value(value)
                .kind(ColumnType::Number)
                .align(TableAlign::End)
        };
        let select = |id: &str, header: &str, value: fn(&Account) -> &'static str| {
            DataTableColumn::new(id)
                .header(header)
                .value(value)
                .kind(ColumnType::Select)
        };
        DataTableState::new(accounts(), vec![
            select_column(),
            text("company", "Company", |r: &Account| r.company.into()).width(176.),
            text("owner", "Owner", |r: &Account| r.owner.into()).width(160.),
            select("plan", "Plan", |r| r.plan).options(plans()).width(128.),
            text("region", "Region", |r: &Account| r.region.into()).width(152.),
            number("seats", "Seats", |r| r.seats).width(96.),
            number("revenue", "Revenue", |r| r.revenue).width(128.),
            text("renewal", "Renewal", |r: &Account| r.renewal.into())
                .kind(ColumnType::Date)
                .width(128.),
            select("health", "Health", |r| r.health)
                .options(health_states())
                .width(128.),
            row_actions_column(|r: &Account| {
                let company = r.company;
                vec![RowAction::new("Copy name", move |_, cx| copy(company.into(), cx)).icon(Glyph::Copy)]
            }),
        ])
        .row_id(|r: &Account| r.id)
        .default_page_size(6)
        .default_column_pinning(Some(DataTablePinning {
            left: ["__select", "company"].map(String::from).into(),
            right: vec!["__actions".into()],
        }))
    });
    stack()
        .child(title(&table, "Accounts"))
        .child(DataTable::new("grid", &table).aria_label("Accounts"))
        .into_any_element()
}

#[derive(Clone)]
struct Keys {
    id: String,
    action: &'static str,
    keys: &'static [&'static str],
    children: Vec<Keys>,
}

fn group(id: &str, action: &'static str, entries: &[(&'static str, &'static [&'static str])]) -> Keys {
    Keys {
        id: id.into(),
        action,
        keys: &[],
        children: entries
            .iter()
            .enumerate()
            .map(|(index, &(action, keys))| Keys {
                id: format!("{id}-{index}"),
                action,
                keys,
                children: Vec::new(),
            })
            .collect(),
    }
}

fn shortcuts() -> Vec<Keys> {
    vec![
        group("move", "Moving around", &[
            ("Previous or next row", &["up", "down"]),
            ("First or last row", &["home", "end"]),
            ("Scroll a page", &["pageup", "pagedown"]),
            ("Into the first row from search or header", &["down"]),
            ("Open or close a sub-row", &["left", "right"]),
        ]),
        group("select", "Selecting", &[
            ("Select the row", &["space"]),
            ("Extend the selection", &["shift+up", "shift+down"]),
            ("Select every row", &["mod+a"]),
            ("Clear the selection", &["escape"]),
            ("Actions for the selection", &["mod+k"]),
        ]),
        group("edit", "Editing", &[
            ("Edit the cell", &["enter"]),
            ("Save and move down", &["enter"]),
            ("Save and move across", &["tab"]),
            ("Cancel the edit", &["escape"]),
        ]),
        group("rows", "Rows", &[
            ("Open the row", &["enter"]),
            ("Row menu", &["shift+f10"]),
            ("Move the row", &["alt+up", "alt+down"]),
            ("Undo", &["mod+z"]),
            ("Redo", &["mod+shift+z"]),
        ]),
        group("columns", "Columns and views", &[
            ("Sort by another column too", &["shift+enter"]),
            ("Move a column in the menu", &["alt+up", "alt+down"]),
            ("Move a view tab", &["alt+left", "alt+right"]),
        ]),
    ]
}

fn keyboard_shortcuts(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(shortcuts(), vec![
            text("action", "Action", |r: &Keys| r.action.into())
                .grow(true)
                .sortable(false)
                .filterable(false),
            text("keys", "Keys", |r: &Keys| r.keys.join(" "))
                .sortable(false)
                .filterable(false)
                .align(TableAlign::End)
                .cell(|r: &Keys, _, _| {
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(4.))
                        .children(r.keys.iter().map(|&keys| KbdGroup::new(keys)))
                }),
        ])
        .row_id(|r: &Keys| r.id.clone())
        .sub_rows(|r: &Keys| r.children.clone())
        .default_expanded(Expanded::All)
        .default_page_size(100)
    });
    stack()
        .child(
            toolbar()
                .child(title(&table, "Keyboard shortcuts"))
                .child(
                    DataTableSearch::new("search", &table).placeholder("Search shortcuts…"),
                ),
        )
        .child(
            DataTable::new("grid", &table)
                .aria_label("Keyboard shortcuts")
                .row_hover(false)
                .size(ZxSize::Compact),
        )
        .into_any_element()
}

fn loading(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let loading = window.use_keyed_state("loading", cx, |_, _| true);
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(Vec::new(), vec![
            text("payer", "Payer", |r: &Payment| r.payer.into()).grow(true),
            text("method", "Method", |r: &Payment| r.method.into()),
            DataTableColumn::new("amount")
                .header("Amount")
                .value(|r: &Payment| r.amount)
                .kind(ColumnType::Number)
                .align(TableAlign::End),
            text("date", "Date", |r: &Payment| r.date.into()).kind(ColumnType::Date),
        ])
        .row_id(|r: &Payment| r.id)
        .default_page_size(5)
    });
    let busy = *loading.read(cx);
    let (state, rows) = (loading.clone(), table.clone());
    stack()
        .items_start()
        .child(
            Button::new("toggle")
                .variant(ButtonVariant::Secondary)
                .text(if busy { "Load rows" } else { "Start loading again" })
                .on_click(move |_, _, cx| {
                    state.update(cx, |state, cx| {
                        *state = !busy;
                        cx.notify();
                    });
                    let next = if busy { payments() } else { Vec::new() };
                    rows.update(cx, |table, cx| table.set_data(next, cx));
                }),
        )
        .child(
            div().w_full().child(
                DataTable::new("grid", &table)
                    .aria_label("Payments")
                    .loading(busy)
                    .loading_rows(5),
            ),
        )
        .into_any_element()
}

fn row_reorder(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let rows = window.use_keyed_state("rows", cx, |_, _| {
        UndoableRows::new(checklist(), |r: &Step| r.id)
    });
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(checklist(), vec![
            row_handle_column(),
            select_column(),
            text("step", "Step", |r: &Step| r.step.into()).grow(true).sortable(false),
            text("owner", "Owner", |r: &Step| r.owner.into()).sortable(false),
            text("status", "Status", |r: &Step| r.status.into())
                .kind(ColumnType::Select)
                .options(task_statuses())
                .sortable(false),
        ])
        .row_id(|r: &Step| r.id)
        .default_row_selection(["s4", "s5"].map(String::from).into())
    });
    let (undo, redo) = history(&rows, &table);
    let (move_rows_, move_table) = (rows.clone(), table.clone());
    stack()
        .child(title(&table, "Launch checklist"))
        .child(
            DataTable::new("grid", &table)
                .aria_label("Launch checklist")
                .on_row_reorder(move |step, _, cx| {
                    change(&move_rows_, &move_table, cx, |rows, cx| {
                        rows.apply(
                            "Moved rows",
                            |data| {
                                move_rows(
                                    &data,
                                    |r: &Step| r.id.into(),
                                    &step.row_ids,
                                    &step.target_id,
                                    step.place,
                                )
                            },
                            None,
                            cx,
                        )
                    })
                })
                .on_undo(undo)
                .on_redo(redo),
        )
        .into_any_element()
}

fn saved_views(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(invoices(), vec![
            text("id", "Invoice", |r: &Invoice| r.id.into()).width(104.),
            text("client", "Client", |r: &Invoice| r.client.into()).grow(true),
            text("status", "Status", |r: &Invoice| r.status.into())
                .kind(ColumnType::Select)
                .options(invoice_statuses()),
            DataTableColumn::new("amount")
                .header("Amount")
                .value(|r: &Invoice| r.amount)
                .kind(ColumnType::Number)
                .align(TableAlign::End),
            text("issued", "Issued", |r: &Invoice| r.issued.into()).kind(ColumnType::Date),
        ])
        .row_id(|r: &Invoice| r.id)
        .default_page_size(6)
    });
    let views = window.use_keyed_state("views", cx, |_, cx| {
        DataTableViewsState::new(table.clone(), cx).default_views(vec![
            DataTableView {
                id: "overdue".into(),
                name: "Overdue".into(),
                state: DataTableViewState {
                    column_filters: vec![DataTableFilter::new(
                        "status",
                        DataTableFilterValue::Options {
                            values: vec!["Overdue".into()],
                            op: OptionsFilterOp::Is,
                        },
                    )],
                    ..Default::default()
                },
            },
            DataTableView {
                id: "large".into(),
                name: "Over $3,000".into(),
                state: DataTableViewState {
                    column_filters: vec![DataTableFilter::new(
                        "amount",
                        DataTableFilterValue::Number {
                            min: Some(3000.),
                            max: None,
                        },
                    )],
                    sorting: vec![DataTableSort {
                        id: "amount".into(),
                        desc: true,
                    }],
                    column_visibility: [("issued".to_owned(), false)].into(),
                    ..Default::default()
                },
            },
        ])
    });
    let mut chips = DataTableFilterChips::new("chips", &table);
    if views.read(cx).dirty(cx) {
        let views = views.clone();
        chips = chips.actions(
            Button::new("save")
                .variant(ButtonVariant::Ghost)
                .text("Save view")
                .on_click(move |_, _, cx| {
                    views.update(cx, |views, cx| {
                        views.save(cx);
                    })
                }),
        );
    }
    stack()
        .child(
            toolbar()
                .child(title(&table, "Invoices"))
                .child(DataTableFilters::new("filters", &table))
                .child(DataTableViewOptions::new("options", &table)),
        )
        .child(DataTableViews::new("views", &views))
        .child(chips)
        .child(DataTable::new("grid", &table).aria_label("Invoices"))
        .into_any_element()
}

fn search_and_empty(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(members(), vec![
            text("name", "Name", |r: &Member| r.name.clone()).grow(true),
            text("email", "Email", |r: &Member| r.email.clone()),
            text("role", "Role", |r: &Member| r.role.clone())
                .kind(ColumnType::Select)
                .options(roles()),
            text("team", "Team", |r: &Member| r.team.clone()),
        ])
        .row_id(|r: &Member| r.id.clone())
        .default_page_size(6)
    });
    let clear = table.clone();
    stack()
        .child(
            toolbar().child(title(&table, "People")).child(
                DataTableSearch::new("search", &table)
                    .collapsible(false)
                    .placeholder("Search everything…"),
            ),
        )
        .child(
            DataTable::new("grid", &table)
                .aria_label("People")
                .empty_title("No one matches")
                .empty_description("Try a name, an email or a team.")
                .empty_action("Clear search", move |_, cx| {
                    clear.update(cx, |table, cx| table.set_search("".into(), cx))
                }),
        )
        .into_any_element()
}

fn selection_and_actions(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let rows = window.use_keyed_state("rows", cx, |_, _| {
        UndoableRows::new(members(), |r: &Member| r.id.clone())
    });
    let table = window.use_keyed_state("table", cx, |_, cx| {
        let table = cx.entity();
        let rows = rows.clone();
        DataTableState::new(members(), vec![
            select_column(),
            text("name", "Name", |r: &Member| r.name.clone())
                .grow(true)
                .hideable(false),
            text("role", "Role", |r: &Member| r.role.clone())
                .kind(ColumnType::Select)
                .options(roles()),
            text("team", "Team", |r: &Member| r.team.clone())
                .kind(ColumnType::Select)
                .options(TEAMS),
            text("joined", "Joined", |r: &Member| r.joined.clone()).kind(ColumnType::Date),
            row_actions_column(move |r: &Member| {
                let (email, id) = (r.email.clone(), r.id.clone());
                let (rows, table) = (rows.clone(), table.clone());
                vec![
                    RowAction::new("Copy email", move |_, cx| copy(email.clone(), cx))
                        .icon(Glyph::Copy),
                    RowAction::new("Remove", move |_, cx| {
                        let id = id.clone();
                        change(&rows, &table, cx, |rows, cx| rows.remove(&[id], None, cx))
                    })
                    .icon(Glyph::Trash)
                    .destructive(true),
                ]
            }),
        ])
        .row_id(|r: &Member| r.id.clone())
        .default_row_selection(["m2", "m3", "m5"].map(String::from).into())
    });
    let (undo, redo) = history(&rows, &table);
    let (bar_rows, bar_table) = (rows.clone(), table.clone());
    stack()
        .child(
            toolbar()
                .child(title(&table, "Team"))
                .child(DataTableFilters::new("filters", &table)),
        )
        .child(DataTableFilterChips::new("chips", &table))
        .child(
            DataTable::new("grid", &table)
                .aria_label("Team members")
                .on_undo(undo)
                .on_redo(redo),
        )
        .child(DataTablePagination::new("pages", &table))
        .child(DataTableSelectionBar::new("bar", &table).actions(move |selected: Vec<Member>| {
            let emails: Vec<String> = selected.iter().map(|r| r.email.clone()).collect();
            let ids: Vec<String> = selected.iter().map(|r| r.id.clone()).collect();
            let (rows, table) = (bar_rows.clone(), bar_table.clone());
            vec![
                CommandMenuItem::new("copy", "Copy emails")
                    .icon(Glyph::Copy)
                    .on_select(move |_, cx| copy(emails.join(", "), cx)),
                CommandMenuItem::new("remove", "Remove from team")
                    .icon(Glyph::Trash)
                    .destructive(true)
                    .on_select(move |_, cx| {
                        change(&rows, &table, cx, |rows, cx| rows.remove(&ids, None, cx));
                        table.update(cx, |table, cx| table.clear_selection(cx));
                    }),
            ]
        }))
        .into_any_element()
}

fn sorting(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(payments(), vec![
            text("payer", "Payer", |r: &Payment| r.payer.into()).grow(true),
            text("method", "Method", |r: &Payment| r.method.into()),
            DataTableColumn::new("amount")
                .header("Amount")
                .value(|r: &Payment| r.amount)
                .kind(ColumnType::Number)
                .align(TableAlign::End)
                .cell(|r: &Payment, _, _| SharedString::from(money(r.amount))),
            text("date", "Date", |r: &Payment| r.date.into()).kind(ColumnType::Date),
        ])
        .row_id(|r: &Payment| r.id)
        .default_sorting(vec![DataTableSort {
            id: "amount".into(),
            desc: true,
        }])
    });
    DataTable::new("grid", &table)
        .aria_label("Payments")
        .into_any_element()
}

fn file_size(kilobytes: i64) -> String {
    if kilobytes < 1000 {
        format!("{kilobytes} KB")
    } else {
        format!("{:.1} MB", kilobytes as f64 / 1000.0)
    }
}

fn sub_rows(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(files(), vec![
            select_column(),
            text("name", "Name", |r: &File| r.name.into()).grow(true),
            text("kind", "Kind", |r: &File| r.kind.into()),
            DataTableColumn::new("size")
                .header("Size")
                .value(|r: &File| r.size)
                .kind(ColumnType::Number)
                .align(TableAlign::End)
                .cell(|r: &File, _, _| SharedString::from(file_size(r.size))),
            text("modified", "Modified", |r: &File| r.modified.into()).kind(ColumnType::Date),
        ])
        .row_id(|r: &File| r.id)
        .sub_rows(|r: &File| r.children.clone())
        .default_expanded(Expanded::Ids(vec!["design".into()]))
    });
    stack()
        .child(
            toolbar().child(title(&table, "Files")).child(
                DataTableSearch::new("search", &table)
                    .column("name")
                    .placeholder("Search files…"),
            ),
        )
        .child(DataTable::new("grid", &table).aria_label("Files"))
        .into_any_element()
}

fn wrapped_text(_: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("table", cx, |_, _| {
        DataTableState::new(changelog(), vec![
            text("version", "Version", |r: &Entry| r.version.into()).width(96.),
            text("date", "Released", |r: &Entry| r.date.into())
                .kind(ColumnType::Date)
                .width(128.),
            text("summary", "Summary", |r: &Entry| r.summary.into())
                .grow(true)
                .min_width(240.)
                .lines(Lines::Wrap),
        ])
        .row_id(|r: &Entry| r.id)
    });
    stack()
        .child(title(&table, "Changelog"))
        .child(
            DataTable::new("grid", &table)
                .aria_label("Changelog")
                .resize_columns(true),
        )
        .into_any_element()
}

/* ── Playground ── */

const NOTES: [&str; 4] = [
    "Leads the design reviews and keeps the component library tidy.",
    "On call this week.",
    "Running the spring campaign with two agencies, so replies may take a day.",
    "Mentoring the new hires.",
];

fn people(grouped: bool) -> Vec<Member> {
    let people: Vec<Member> = members()
        .into_iter()
        .enumerate()
        .map(|(index, member)| Member {
            note: NOTES[index % NOTES.len()].into(),
            ..member
        })
        .collect();
    if !grouped {
        return people;
    }
    // 子行示例:按团队分组,组行是该团队的第一个人。
    TEAMS
        .iter()
        .filter_map(|team| {
            let mut own = people.iter().filter(|person| person.team == *team).cloned();
            let mut lead = own.next()?;
            lead.children = own.collect();
            Some(lead)
        })
        .collect()
}

/// 子行存在父行的 `children` 里,改动要落到那一层;`change` 返回 `None` 表示删除。
fn change_rows(
    rows: Vec<Member>,
    ids: &[String],
    edit: &dyn Fn(Member) -> Option<Member>,
) -> Vec<Member> {
    rows.into_iter()
        .filter_map(|row| {
            let mut next = if ids.contains(&row.id) { edit(row)? } else { row };
            next.children = change_rows(std::mem::take(&mut next.children), ids, edit);
            Some(next)
        })
        .collect()
}

fn remove_members(
    rows: &Entity<UndoableRows<Member>>,
    table: &Entity<DataTableState>,
    ids: Vec<String>,
    cx: &mut App,
) {
    change(rows, table, cx, |rows, cx| {
        rows.apply(
            "Removed rows",
            |data| change_rows(data, &ids, &|_| None),
            None,
            cx,
        )
    });
}

fn edit_member(rows: Vec<Member>, id: &str, column: &str, value: &zerx_ui_gpui::Value) -> Vec<Member> {
    let text = match value {
        zerx_ui_gpui::Value::Text(text) => text.clone(),
        _ => String::new(),
    };
    change_rows(rows, &[id.to_owned()], &|mut row| {
        match column {
            "name" => row.name = text.clone(),
            "role" => row.role = text.clone(),
            "team" => row.team = text.clone(),
            "joined" => row.joined = text.clone(),
            "note" => row.note = text.clone(),
            _ => {}
        }
        Some(row)
    })
}

struct Playground {
    rows: Entity<UndoableRows<Member>>,
    table: Entity<DataTableState>,
    views: Entity<DataTableViewsState>,
}

fn playground_state(props: &Props, window: &mut Window, cx: &mut App) -> Playground {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let sub_rows = flag("subRows", false);
    let page_size: usize = props["pageSize"]
        .as_str()
        .and_then(|size| size.parse().ok())
        .unwrap_or(10);
    let paged = flag("pagination", true);
    let columns_flags = [
        flag("reorderRows", false),
        flag("rowSelection", true),
        flag("headerIcons", false),
        flag("editableCells", false),
        flag("textWrap", false),
        flag("rowActions", true),
    ];
    let (left, right) = (flag("stickyLeft", true), flag("stickyRight", true));
    // 列定义和每页行数只在挂载时取一次,换了结构就重新挂载。
    let key = SharedString::from(format!(
        "play-{sub_rows}-{page_size}-{paged}-{columns_flags:?}-{left}-{right}"
    ));
    let rows = window.use_keyed_state(
        ElementId::Name(format!("{key}-rows").into()),
        cx,
        |_, _| UndoableRows::new(people(sub_rows), |r: &Member| r.id.clone()),
    );
    let table = window.use_keyed_state(ElementId::Name(format!("{key}-table").into()), cx, |_, cx| {
        let [reorder, selection, icons, editable, wrap, actions] = columns_flags;
        let entity = cx.entity();
        let mut columns: Vec<DataTableColumn<Member>> = Vec::new();
        if reorder {
            columns.push(row_handle_column());
        }
        if selection {
            columns.push(select_column());
        }
        let column = |id: &str, header: &str, icon: Glyph, value: fn(&Member) -> String| {
            let column = DataTableColumn::new(id).header(header).value(value);
            if icons { column.icon(icon) } else { column }
        };
        columns.extend([
            column("name", "Name", Glyph::Circle, |r| r.name.clone())
                .width(168.)
                .hideable(false)
                .editable(editable),
            column("role", "Role", Glyph::Pin, |r| r.role.clone())
                .kind(ColumnType::Select)
                .options(roles())
                .editable(editable),
            column("team", "Team", Glyph::Circle, |r| r.team.clone())
                .kind(ColumnType::Select)
                .options(TEAMS)
                .editable(editable),
            column("email", "Email", Glyph::File, |r| r.email.clone()).width(184.),
            column("joined", "Joined", Glyph::Calendar, |r| r.joined.clone())
                .kind(ColumnType::Date)
                .editable(editable),
        ]);
        if wrap {
            columns.push(
                column("note", "Note", Glyph::File, |r| r.note.clone())
                    .width(240.)
                    .lines(Lines::Wrap)
                    .editable(editable),
            );
        }
        if actions {
            let rows = rows.clone();
            columns.push(row_actions_column(move |r: &Member| {
                let (email, id) = (r.email.clone(), r.id.clone());
                let (rows, table) = (rows.clone(), entity.clone());
                vec![
                    RowAction::new("Copy email", move |_, cx| copy(email.clone(), cx))
                        .icon(Glyph::Copy),
                    RowAction::new("Remove", move |_, cx| {
                        remove_members(&rows, &table, vec![id.clone()], cx)
                    })
                    .icon(Glyph::Trash)
                    .destructive(true),
                ]
            }));
        }
        let mut table = DataTableState::new(people(sub_rows), columns)
            .row_id(|r: &Member| r.id.clone())
            .default_page_size(if paged { page_size } else { members().len() + 1 })
            .pinning(left || right)
            .default_column_pinning(Some(DataTablePinning {
                left: if left {
                    ["__handle", "__select", "name"].map(String::from).into()
                } else {
                    Vec::new()
                },
                right: if right {
                    vec!["__actions".into()]
                } else {
                    Vec::new()
                },
            }));
        if sub_rows {
            table = table.sub_rows(|r: &Member| r.children.clone());
        }
        table
    });
    let views = window.use_keyed_state(ElementId::Name(format!("{key}-views").into()), cx, |_, cx| {
        DataTableViewsState::new(table.clone(), cx)
    });
    Playground { rows, table, views }
}

fn playground(props: Props, window: &mut Window, cx: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let Playground { rows, table, views } = playground_state(&props, window, cx);
    let size = match props["size"].as_str() {
        Some("compact") => Some(ZxSize::Compact),
        _ => None,
    };
    let search = props["search"].as_str().unwrap_or("column");
    let filters = flag("filters", true);

    let mut actions = div()
        .flex()
        .flex_grow(1.)
        .flex_basis(px(288.))
        .justify_end()
        .items_center()
        .gap(px(4.))
        .min_w_0();
    if filters {
        actions = actions.child(DataTableFilters::new("filters", &table).size(size));
    }
    if flag("columnsMenu", true) {
        actions = actions.child(DataTableViewOptions::new("options", &table).size(size));
    }
    if search != "none" {
        let one = search == "column";
        let mut field = DataTableSearch::new("search", &table)
            .placeholder(if one { "Search names…" } else { "Search everything…" })
            .size(size);
        if one {
            field = field.column("name");
        }
        actions = actions.child(field);
    }
    if flag("newItemButton", false) {
        let (rows, table) = (rows.clone(), table.clone());
        actions = actions.child(
            Button::new("new")
                .variant(ButtonVariant::Tertiary)
                .size(size.map(|_| ButtonSize::Compact))
                .leading_icon(Glyph::Plus)
                .text("New item")
                .on_click(move |_, _, cx| {
                    change(&rows, &table, cx, |rows, cx| {
                        let count = rows.rows().len();
                        rows.insert(
                            vec![Member {
                                note: "Just added.".into(),
                                email: "new@acme.co".into(),
                                ..member(
                                    &format!("new-{count}"),
                                    "New teammate",
                                    "Member",
                                    "Design",
                                    "2026-12-30",
                                )
                            }],
                            0,
                            None,
                            cx,
                        )
                    });
                    table.update(cx, |table, cx| table.set_page_index(0, cx));
                }),
        );
    }
    let mut head = toolbar();
    if flag("title", true) {
        let mut heading = title(&table, "Team");
        heading = heading.size(size);
        head = head.child(heading);
    }
    let mut page = stack().child(head.child(actions));

    if flag("savedViews", true) {
        page = page.child(DataTableViews::new("views", &views).size(size));
        if views.read(cx).dirty(cx) {
            let views = views.clone();
            page = page.child(
                div().flex().child(
                    Button::new("save")
                        .variant(ButtonVariant::Ghost)
                        .text("Save view")
                        .on_click(move |_, _, cx| {
                            views.update(cx, |views, cx| {
                                views.save(cx);
                            })
                        }),
                ),
            );
        }
    }
    if filters {
        page = page.child(DataTableFilterChips::new("chips", &table).size(size));
    }

    let (undo, redo) = history(&rows, &table);
    let mut grid = DataTable::new("grid", &table)
        .size(size)
        .aria_label("Team members")
        .resize_columns(flag("resizeColumns", true))
        .reorder_columns(flag("reorderColumns", true))
        .cell_align(match props["cellAlign"].as_str() {
            Some("center") => DataTableCellAlign::Center,
            Some("top") => DataTableCellAlign::Top,
            _ => DataTableCellAlign::Auto,
        })
        .loading(flag("loading", false))
        .on_undo(undo)
        .on_redo(redo);
    match props["rowHover"].as_str() {
        Some("on") => grid = grid.row_hover(true),
        Some("off") => grid = grid.row_hover(false),
        _ => {}
    }
    if flag("editableCells", false) {
        let (rows, table) = (rows.clone(), table.clone());
        grid = grid.on_cell_edit(move |edit, _, cx| {
            change(&rows, &table, cx, |rows, cx| {
                rows.apply(
                    "Edited a row",
                    |data| edit_member(data, &edit.row_id, &edit.column_id, &edit.value),
                    Some(format!("edit:{}:{}", edit.row_id, edit.column_id)),
                    cx,
                )
            })
        });
    }
    if flag("reorderRows", false) {
        let (rows, table) = (rows.clone(), table.clone());
        grid = grid.on_row_reorder(move |step, _, cx| {
            change(&rows, &table, cx, |rows, cx| {
                rows.apply(
                    "Moved rows",
                    |data| {
                        move_rows(
                            &data,
                            |r: &Member| r.id.clone(),
                            &step.row_ids,
                            &step.target_id,
                            step.place,
                        )
                    },
                    None,
                    cx,
                )
            })
        });
    }
    page = page.child(grid);
    if flag("pagination", true) {
        page = page.child(DataTablePagination::new("pages", &table).size(size));
    }
    if flag("rowSelection", true) {
        let (rows, table_) = (rows.clone(), table.clone());
        page = page.child(
            DataTableSelectionBar::new("bar", &table)
                .size(size)
                .actions(move |selected: Vec<Member>| {
                    let ids: Vec<String> = selected.iter().map(|r| r.id.clone()).collect();
                    let (rows, table) = (rows.clone(), table_.clone());
                    vec![
                        CommandMenuItem::new("remove", "Remove from team")
                            .icon(Glyph::Trash)
                            .destructive(true)
                            .on_select(move |_, cx| {
                                remove_members(&rows, &table, ids.clone(), cx);
                                table.update(cx, |table, cx| table.clear_selection(cx));
                            }),
                    ]
                }),
        );
    }
    page.into_any_element()
}
