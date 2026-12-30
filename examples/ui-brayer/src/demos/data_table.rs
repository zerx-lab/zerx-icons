use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value as Json;
use zerx_ui_brayer::{
	BadgeColor, Button, ButtonSize, ButtonVariant, CellAlign, ColumnType, CommandMenuItemData,
	DataTable, DataTableCellEdit, DataTableColumn, DataTableEmpty, DataTableFilter,
	DataTableFilterChips, DataTableFilterValue, DataTableFilters, DataTableOption,
	DataTableOptions, DataTablePagination, DataTablePinning, DataTableRowMove, DataTableSearch,
	DataTableSelectionBar, DataTableSort, DataTableState, DataTableTitle, DataTableView,
	DataTableViewOptions, DataTableViewState, DataTableViews, DataTableViewsOptions,
	DataTableViewsState, Expanded, Glyph, KbdGroup, Lines, OptionsFilterOp, RowAction, TableAlign,
	UndoableRows, Value, data_table, data_table_actions, data_table_toolbar, move_rows,
	row_actions_column, row_handle_column, select_column, theme::Size,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "data-table",
	demos: &[
		("selection-and-actions", selection_and_actions),
		("filters", filters),
		("editable-cells", editable_cells),
		("column-resize-and-reorder", column_resize_and_reorder),
		("frozen-columns", frozen_columns),
		("row-reorder", row_reorder),
		("sub-rows", sub_rows),
		("sorting", sorting),
		("search-and-empty", search_and_empty),
		("loading", loading),
		("saved-views", saved_views),
		("wrapped-text", wrapped_text),
		("keyboard-shortcuts", keyboard_shortcuts),
		("playground", playground),
	],
};

/* ── 共用数据 ── */

const TEAMS: [&str; 5] = ["Design", "Engineering", "Marketing", "Operations", "Sales"];

fn options(list: &[(&str, BadgeColor)]) -> Vec<DataTableOption> {
	list.iter().map(|&(value, color)| DataTableOption::new(value).color(color)).collect()
}

fn roles() -> Vec<DataTableOption> {
	options(&[
		("Owner", BadgeColor::Violet),
		("Admin", BadgeColor::Blue),
		("Member", BadgeColor::Gray),
		("Guest", BadgeColor::Amber),
	])
}

fn invoice_statuses() -> Vec<DataTableOption> {
	options(&[
		("Paid", BadgeColor::Green),
		("Open", BadgeColor::Blue),
		("Overdue", BadgeColor::Red),
		("Draft", BadgeColor::Gray),
	])
}

fn task_statuses() -> Vec<DataTableOption> {
	options(&[
		("Todo", BadgeColor::Gray),
		("In progress", BadgeColor::Blue),
		("In review", BadgeColor::Amber),
		("Done", BadgeColor::Green),
	])
}

fn task_tags() -> Vec<DataTableOption> {
	options(&[
		("bug", BadgeColor::Red),
		("design", BadgeColor::Pink),
		("docs", BadgeColor::Teal),
		("infra", BadgeColor::Indigo),
	])
}

fn plans() -> Vec<DataTableOption> {
	options(&[
		("Starter", BadgeColor::Gray),
		("Team", BadgeColor::Blue),
		("Enterprise", BadgeColor::Violet),
	])
}

fn health_states() -> Vec<DataTableOption> {
	options(&[
		("Healthy", BadgeColor::Green),
		("At risk", BadgeColor::Amber),
		("Churning", BadgeColor::Red),
	])
}

/// 成员行;`note` 和 `children` 只有 playground 用。
#[derive(Clone, PartialEq)]
struct Member {
	id:       String,
	name:     String,
	email:    String,
	role:     String,
	team:     String,
	joined:   String,
	note:     String,
	children: Vec<Self>,
}

fn members() -> Vec<Member> {
	[
		("m1", "Ava Chen", "Owner", "Design", "2023-02-14"),
		("m2", "Noah Patel", "Admin", "Engineering", "2023-05-02"),
		("m3", "Mia Rodriguez", "Member", "Marketing", "2023-08-21"),
		("m4", "Liam Novak", "Member", "Engineering", "2023-11-06"),
		("m5", "Zoe Okafor", "Admin", "Operations", "2024-01-30"),
		("m6", "Ethan Brooks", "Guest", "Sales", "2024-03-12"),
		("m7", "Isla Haddad", "Member", "Design", "2024-06-04"),
		("m8", "Lucas Meyer", "Member", "Engineering", "2024-09-17"),
		("m9", "Nora Lindqvist", "Member", "Sales", "2025-01-08"),
		("m10", "Owen Tanaka", "Guest", "Marketing", "2025-04-22"),
		("m11", "Priya Raman", "Member", "Operations", "2025-07-15"),
		("m12", "Theo Martin", "Member", "Engineering", "2025-10-01"),
	]
	.map(|(id, name, role, team, joined)| Member {
		id:       id.to_owned(),
		name:     name.to_owned(),
		email:    format!(
			"{}@acme.co",
			name.split(' ').next().unwrap_or_default().to_lowercase()
		),
		role:     role.to_owned(),
		team:     team.to_owned(),
		joined:   joined.to_owned(),
		note:     String::new(),
		children: Vec::new(),
	})
	.into()
}

#[derive(Clone, PartialEq)]
struct Invoice {
	id:     String,
	client: &'static str,
	status: &'static str,
	amount: u32,
	issued: &'static str,
}

fn invoices() -> Vec<Invoice> {
	[
		(1042, "Northwind Traders", "Paid", 4200, "2026-09-03"),
		(1043, "Globex", "Open", 1850, "2026-09-11"),
		(1044, "Initech", "Overdue", 920, "2026-09-18"),
		(1045, "Umbrella Health", "Paid", 12400, "2026-10-02"),
		(1046, "Stark Labs", "Draft", 3100, "2026-10-09"),
		(1047, "Wayne Logistics", "Open", 7600, "2026-10-21"),
		(1048, "Hooli", "Paid", 2300, "2026-11-04"),
		(1049, "Vehement Capital", "Overdue", 5400, "2026-11-12"),
		(1050, "Soylent Foods", "Open", 640, "2026-11-25"),
		(1051, "Massive Dynamic", "Paid", 8900, "2026-12-01"),
		(1052, "Acme Studio", "Open", 1500, "2026-12-09"),
		(1053, "Cyberdyne", "Draft", 2750, "2026-12-18"),
	]
	.map(|(number, client, status, amount, issued)| Invoice {
		id: format!("INV-{number}"),
		client,
		status,
		amount,
		issued,
	})
	.into()
}

#[derive(Clone, PartialEq)]
struct Task {
	id:     &'static str,
	title:  String,
	status: String,
	points: Option<f64>,
	due:    String,
	tags:   Vec<String>,
	link:   String,
}

fn tasks() -> Vec<Task> {
	let rows: [(&str, &str, &str, f64, &str, &[&str], &str); 10] = [
		("t1", "Write the onboarding guide", "In progress", 3.0, "2026-12-31", &["docs"], "acme.co/onboarding"),
		("t2", "Fix the date range off by one", "In review", 2.0, "2027-01-04", &["bug"], "acme.co/issues/412"),
		("t3", "Redesign the billing page", "Todo", 8.0, "2027-01-15", &["design"], "acme.co/billing"),
		("t4", "Move builds to the new runners", "Todo", 5.0, "2027-01-22", &["infra"], "acme.co/ci"),
		("t5", "Audit keyboard shortcuts", "Done", 1.0, "2026-12-18", &["docs", "design"], "acme.co/keys"),
		("t6", "Cache the search index", "In progress", 5.0, "2027-01-08", &["infra"], "acme.co/search"),
		("t7", "Empty state illustrations", "Todo", 2.0, "2027-02-01", &["design"], "acme.co/empty"),
		("t8", "Crash when pasting a table", "In progress", 3.0, "2027-01-05", &["bug"], "acme.co/issues/431"),
		("t9", "Publish the API reference", "Done", 3.0, "2026-12-11", &["docs"], "acme.co/api"),
		("t10", "Rotate the signing keys", "Todo", 2.0, "2027-01-29", &["infra"], "acme.co/security"),
	];
	rows.map(|(id, title, status, points, due, tags, link)| Task {
		id,
		title: title.to_owned(),
		status: status.to_owned(),
		points: Some(points),
		due: due.to_owned(),
		tags: tags.iter().map(|&tag| tag.to_owned()).collect(),
		link: link.to_owned(),
	})
	.into()
}

#[derive(Clone, PartialEq)]
struct Account {
	id:      &'static str,
	company: &'static str,
	owner:   &'static str,
	plan:    &'static str,
	region:  &'static str,
	seats:   u32,
	revenue: u32,
	renewal: &'static str,
	health:  &'static str,
}

fn accounts() -> Vec<Account> {
	[
		("a1", "Northwind Traders", "Ava Chen", "Enterprise", "Europe", 240, 96000, "2027-03-01", "Healthy"),
		("a2", "Globex", "Noah Patel", "Team", "North America", 48, 18200, "2027-01-15", "At risk"),
		("a3", "Initech", "Mia Rodriguez", "Starter", "North America", 9, 1800, "2027-05-20", "Healthy"),
		("a4", "Umbrella Health", "Liam Novak", "Enterprise", "Asia Pacific", 610, 212_000, "2027-02-10", "Healthy"),
		("a5", "Stark Labs", "Zoe Okafor", "Team", "Europe", 75, 27500, "2027-07-04", "Churning"),
		("a6", "Wayne Logistics", "Ethan Brooks", "Enterprise", "North America", 320, 128_000, "2027-04-18", "At risk"),
		("a7", "Hooli", "Isla Haddad", "Team", "Asia Pacific", 33, 11900, "2027-09-02", "Healthy"),
		("a8", "Soylent Foods", "Lucas Meyer", "Starter", "Europe", 6, 1200, "2027-06-11", "Healthy"),
	]
	.map(|(id, company, owner, plan, region, seats, revenue, renewal, health)| Account {
		id,
		company,
		owner,
		plan,
		region,
		seats,
		revenue,
		renewal,
		health,
	})
	.into()
}

#[derive(Clone, PartialEq)]
struct Payment {
	id:     &'static str,
	payer:  &'static str,
	method: &'static str,
	amount: u32,
	date:   &'static str,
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
	.map(|(id, payer, method, amount, date)| Payment { id, payer, method, amount, date })
	.into()
}

/* ── 共用部件 ── */

/// 与网页版一样:撑满预览区,纵向间距 8px。
fn column_box(doc: &mut Document, parent: NodeId) -> NodeId {
	doc.set_style(parent, "width: 100%; padding: 16px");
	let node = doc.create(Tag::Div);
	doc.set_style(node, "display: flex; flex-direction: column; gap: 8px; width: 100%");
	doc.append(parent, node);
	node
}

/// `toLocaleString("en-US")`:整数部分加千分位。
fn thousands(value: u32) -> String {
	let digits = value.to_string();
	let mut out = String::with_capacity(digits.len() + digits.len() / 3);
	for (index, digit) in digits.chars().enumerate() {
		if index > 0 && (digits.len() - index) % 3 == 0 {
			out.push(',');
		}
		out.push(digit);
	}
	out
}

fn money<R: 'static>(amount: fn(&R) -> u32) -> DataTableColumn<R> {
	DataTableColumn::new("amount")
		.header("Amount")
		.kind(ColumnType::Number)
		.align(TableAlign::End)
		.value(move |row: &R| amount(row))
		.cell(move |doc, slot, row| doc.set_text(slot, &format!("${}", thousands(amount(row)))))
}

fn text<R: 'static>(id: &str, header: &str, value: fn(&R) -> &str) -> DataTableColumn<R> {
	DataTableColumn::new(id).header(header).value(move |row: &R| value(row).to_owned())
}

fn date<R: 'static>(id: &str, header: &str, value: fn(&R) -> &str) -> DataTableColumn<R> {
	text(id, header, value).kind(ColumnType::Date)
}

fn select<R: 'static>(
	id: &str,
	header: &str,
	options: impl IntoIterator<Item = impl Into<DataTableOption>>,
	value: fn(&R) -> &str,
) -> DataTableColumn<R> {
	text(id, header, value).kind(ColumnType::Select).options(options)
}

fn number<R: 'static>(id: &str, header: &str, value: fn(&R) -> u32) -> DataTableColumn<R> {
	DataTableColumn::new(id)
		.header(header)
		.kind(ColumnType::Number)
		.align(TableAlign::End)
		.value(move |row: &R| value(row))
}

fn set_cell(value: &Value, into: &mut String) {
	*into = value.text();
}

/* ── 示例 ── */

fn selection_and_actions(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let data = UndoableRows::new(members(), |m: &Member| m.id.clone());
	let remove = data.clone();
	let table = DataTableState::new(
		DataTableOptions::new(data.rows(), [
			select_column(),
			text("name", "Name", |m: &Member| &m.name).grow(true).hideable(false),
			select("role", "Role", roles(), |m: &Member| &m.role),
			select("team", "Team", TEAMS, |m: &Member| &m.team),
			date("joined", "Joined", |m: &Member| &m.joined),
			row_actions_column(move |m: &Member| {
				let (email, id, data) = (m.email.clone(), m.id.clone(), remove.clone());
				vec![
					RowAction::new("Copy email", move |doc| doc.copy(email.clone())).icon(Glyph::Copy),
					RowAction::new("Remove", move |doc| {
						data.remove(doc, std::slice::from_ref(&id), None);
					})
					.icon(Glyph::Trash)
					.destructive(true),
				]
			}),
		])
		.get_row_id(|m, _| m.id.clone())
		.default_row_selection(vec!["m2".to_owned(), "m3".to_owned(), "m5".to_owned()]),
	);
	data.bind(&table);

	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Team").level(2).mount(doc, toolbar);
	DataTableFilters::new(&table).mount(doc, toolbar);
	DataTableFilterChips::new(&table).mount(doc, root);
	let (undo, redo) = (data.clone(), data.clone());
	DataTable::new(&table)
		.aria_label("Team members")
		.on_undo(move |doc| undo.undo(doc))
		.on_redo(move |doc| redo.redo(doc))
		.mount(doc, root);
	DataTablePagination::new(&table).mount(doc, root);
	let state = table.clone();
	DataTableSelectionBar::new(&table)
		.actions(move |rows: &[Member]| {
			let emails: Vec<String> = rows.iter().map(|m: &Member| m.email.clone()).collect();
			let ids: Vec<String> = rows.iter().map(|m: &Member| m.id.clone()).collect();
			let (data, state) = (data.clone(), state.clone());
			vec![
				CommandMenuItemData::new("copy", "Copy emails")
					.icon(Glyph::Copy)
					.on_select(move |doc| doc.copy(emails.join(", "))),
				CommandMenuItemData::new("remove", "Remove from team")
					.icon(Glyph::Trash)
					.destructive(true)
					.on_select(move |doc| {
						data.remove(doc, &ids, None);
						state.clear_selection(doc);
					}),
			]
		})
		.mount(doc, root);
}

fn filters(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(invoices(), [
			text("id", "Invoice", |i: &Invoice| &i.id).width(104.0),
			text("client", "Client", |i: &Invoice| i.client).grow(true),
			select("status", "Status", invoice_statuses(), |i: &Invoice| i.status),
			money(|i: &Invoice| i.amount),
			date("issued", "Issued", |i: &Invoice| i.issued),
		])
		.get_row_id(|i, _| i.id.clone())
		.default_column_filters(vec![
			DataTableFilter::new("status", DataTableFilterValue::Options {
				values: ["Open", "Overdue", "Paid"].map(str::to_owned).into(),
				op:     OptionsFilterOp::default(),
			}),
			DataTableFilter::new("amount", DataTableFilterValue::Number {
				min: Some(900.0),
				max: None,
			}),
		]),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Invoices").level(2).mount(doc, toolbar);
	DataTableFilters::new(&table).mount(doc, toolbar);
	DataTableSearch::new(&table)
		.column("client")
		.placeholder("Search clients…")
		.mount(doc, toolbar);
	DataTableFilterChips::new(&table).mount(doc, root);
	DataTable::new(&table).aria_label("Invoices").mount(doc, root);
	DataTablePagination::new(&table).mount(doc, root);
}

fn edit_task(task: &mut Task, column: &str, value: &Value) {
	match column {
		"title" => set_cell(value, &mut task.title),
		"status" => set_cell(value, &mut task.status),
		"points" => task.points = value.as_number(),
		"due" => set_cell(value, &mut task.due),
		"tags" => task.tags = value.as_list().to_vec(),
		"link" => set_cell(value, &mut task.link),
		_ => {},
	}
}

fn editable_cells(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let data = UndoableRows::new(tasks(), |t: &Task| t.id.to_owned());
	let table = DataTableState::new(
		DataTableOptions::new(data.rows(), [
			text("title", "Title", |t: &Task| &t.title)
				.grow(true)
				.min_width(200.0)
				.editable(true),
			select("status", "Status", task_statuses(), |t: &Task| &t.status).editable(true),
			DataTableColumn::new("points")
				.header("Points")
				.kind(ColumnType::Number)
				.align(TableAlign::End)
				.width(80.0)
				.value(|t: &Task| t.points)
				.editable(true),
			date("due", "Due", |t: &Task| &t.due).editable(true),
			DataTableColumn::new("tags")
				.header("Tags")
				.kind(ColumnType::Tags)
				.options(task_tags())
				.creatable(true)
				.value(|t: &Task| t.tags.clone())
				.editable(true),
			text("link", "Link", |t: &Task| &t.link)
				.kind(ColumnType::Link)
				.editable(true),
		])
		.get_row_id(|t, _| t.id.to_owned()),
	);
	data.bind(&table);
	DataTableTitle::new(&table, "Tasks").level(2).mount(doc, root);
	let (edit, undo, redo) = (data.clone(), data.clone(), data);
	DataTable::new(&table)
		.aria_label("Tasks")
		.on_cell_edit(move |doc, change: DataTableCellEdit<Task>| {
			edit.edit(doc, &change.row_id, &change.column_id, |task| {
				edit_task(task, &change.column_id, &change.value);
			});
		})
		.on_undo(move |doc| undo.undo(doc))
		.on_redo(move |doc| redo.redo(doc))
		.mount(doc, root);
}

fn column_resize_and_reorder(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(accounts(), [
			text("company", "Company", |a: &Account| a.company).width(176.0),
			text("owner", "Owner", |a: &Account| a.owner).width(144.0),
			select("plan", "Plan", plans(), |a: &Account| a.plan).width(112.0),
			text("region", "Region", |a: &Account| a.region).width(136.0),
			number("seats", "Seats", |a: &Account| a.seats).width(88.0),
		])
		.get_row_id(|a, _| a.id.to_owned())
		.default_page_size(6)
		// 打开时 Plan 已经挪到第二列。
		.default_column_order(
			["company", "plan", "owner", "region", "seats"].map(str::to_owned).into(),
		),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Accounts").level(2).mount(doc, toolbar);
	DataTableViewOptions::new(&table).mount(doc, toolbar);
	DataTable::new(&table)
		.aria_label("Accounts")
		.resize_columns(true)
		.reorder_columns(true)
		.mount(doc, root);
}

fn frozen_columns(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(accounts(), [
			select_column(),
			text("company", "Company", |a: &Account| a.company).width(176.0),
			text("owner", "Owner", |a: &Account| a.owner).width(160.0),
			select("plan", "Plan", plans(), |a: &Account| a.plan).width(128.0),
			text("region", "Region", |a: &Account| a.region).width(152.0),
			number("seats", "Seats", |a: &Account| a.seats).width(96.0),
			number("revenue", "Revenue", |a: &Account| a.revenue).width(128.0),
			date("renewal", "Renewal", |a: &Account| a.renewal).width(128.0),
			select("health", "Health", health_states(), |a: &Account| a.health).width(128.0),
			row_actions_column(|a: &Account| {
				let company = a.company;
				vec![RowAction::new("Copy name", move |doc| doc.copy(company.to_owned())).icon(Glyph::Copy)]
			}),
		])
		.get_row_id(|a, _| a.id.to_owned())
		.default_page_size(6)
		.pinning(true)
		.default_column_pinning(DataTablePinning {
			left:  vec!["__select".to_owned(), "company".to_owned()],
			right: vec!["__actions".to_owned()],
		}),
	);
	DataTableTitle::new(&table, "Accounts").level(2).mount(doc, root);
	DataTable::new(&table).aria_label("Accounts").mount(doc, root);
}

#[derive(Clone, PartialEq)]
struct Step {
	id:     &'static str,
	step:   &'static str,
	owner:  &'static str,
	status: &'static str,
}

fn row_reorder(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let checklist = [
		("s1", "Freeze the release branch", "Noah", "Done"),
		("s2", "Run the migration on staging", "Priya", "Done"),
		("s3", "Smoke test the sign-in flow", "Liam", "In progress"),
		("s4", "Update the changelog", "Ava", "In progress"),
		("s5", "Draft the announcement", "Mia", "Todo"),
		("s6", "Flip the feature flag", "Theo", "Todo"),
		("s7", "Watch error rates for an hour", "Zoe", "Todo"),
	]
	.map(|(id, step, owner, status)| Step { id, step, owner, status });
	let data = UndoableRows::new(checklist, |s: &Step| s.id.to_owned());
	let table = DataTableState::new(
		DataTableOptions::new(data.rows(), [
			row_handle_column(),
			select_column(),
			text("step", "Step", |s: &Step| s.step).grow(true).sortable(false),
			text("owner", "Owner", |s: &Step| s.owner).sortable(false),
			select("status", "Status", task_statuses(), |s: &Step| s.status).sortable(false),
		])
		.get_row_id(|s: &Step, _| s.id.to_owned())
		.default_row_selection(vec!["s4".to_owned(), "s5".to_owned()]),
	);
	data.bind(&table);
	DataTableTitle::new(&table, "Launch checklist").level(2).mount(doc, root);
	let (moved, undo, redo) = (data.clone(), data.clone(), data);
	DataTable::new(&table)
		.aria_label("Launch checklist")
		.on_row_reorder(move |doc, change: DataTableRowMove<Step>| {
			moved.apply(
				doc,
				"Moved rows",
				|rows| {
					move_rows(
						&rows,
						|s: &Step| s.id.to_owned(),
						&change.row_ids,
						&change.target_id,
						change.place,
					)
				},
				None,
			);
		})
		.on_undo(move |doc| undo.undo(doc))
		.on_redo(move |doc| redo.redo(doc))
		.mount(doc, root);
}

#[derive(Clone, PartialEq)]
struct Entry {
	id:       &'static str,
	name:     &'static str,
	kind:     &'static str,
	size:     u32,
	modified: &'static str,
	children: Vec<Self>,
}

const fn file(
	id: &'static str,
	name: &'static str,
	kind: &'static str,
	size: u32,
	modified: &'static str,
) -> Entry {
	Entry { id, name, kind, size, modified, children: Vec::new() }
}

fn folder(id: &'static str, name: &'static str, children: Vec<Entry>) -> Entry {
	Entry {
		id,
		name,
		kind: "Folder",
		size: children.iter().map(|child| child.size).sum(),
		modified: children.iter().map(|child| child.modified).max().unwrap_or_default(),
		children,
	}
}

fn files() -> Vec<Entry> {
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

fn kilobytes(size: u32) -> String {
	if size < 1000 {
		format!("{size} KB")
	} else {
		format!("{:.1} MB", f64::from(size) / 1000.0)
	}
}

fn sub_rows(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(files(), [
			select_column(),
			text("name", "Name", |e: &Entry| e.name).grow(true),
			text("kind", "Kind", |e: &Entry| e.kind),
			number("size", "Size", |e: &Entry| e.size)
				.cell(|doc, slot, e| doc.set_text(slot, &kilobytes(e.size))),
			date("modified", "Modified", |e: &Entry| e.modified),
		])
		.get_row_id(|e, _| e.id.to_owned())
		.get_sub_rows(|e: &Entry| e.children.clone())
		.default_expanded(Expanded::Ids(vec!["design".to_owned()])),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Files").level(2).mount(doc, toolbar);
	DataTableSearch::new(&table)
		.column("name")
		.placeholder("Search files…")
		.mount(doc, toolbar);
	DataTable::new(&table).aria_label("Files").mount(doc, root);
}

fn sorting(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(payments(), [
			text("payer", "Payer", |p: &Payment| p.payer).grow(true),
			text("method", "Method", |p: &Payment| p.method),
			money(|p: &Payment| p.amount),
			date("date", "Date", |p: &Payment| p.date),
		])
		.get_row_id(|p, _| p.id.to_owned())
		.default_sorting(vec![DataTableSort::desc("amount")]),
	);
	DataTable::new(&table).aria_label("Payments").mount(doc, root);
}

fn search_and_empty(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(members(), [
			text("name", "Name", |m: &Member| &m.name).grow(true),
			text("email", "Email", |m: &Member| &m.email),
			select("role", "Role", roles(), |m: &Member| &m.role),
			text("team", "Team", |m: &Member| &m.team),
		])
		.get_row_id(|m, _| m.id.clone())
		.default_page_size(6),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "People").level(2).mount(doc, toolbar);
	DataTableSearch::new(&table)
		.collapsible(false)
		.placeholder("Search everything…")
		.mount(doc, toolbar);
	let state = table.clone();
	DataTable::new(&table)
		.aria_label("People")
		.empty(
			DataTableEmpty::new()
				.title("No one matches")
				.description("Try a name, an email or a team.")
				.action(move |doc, slot| {
					let state = state.clone();
					Button::new("Clear search")
						.variant(ButtonVariant::Tertiary)
						.size(ButtonSize::Compact)
						.on_click(move |doc| state.set_search(doc, "".into()))
						.mount(doc, slot);
				}),
		)
		.mount(doc, root);
}

fn loading(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	doc.set_style(
		root,
		"display: flex; flex-direction: column; align-items: flex-start; gap: 8px; width: 100%",
	);
	let table = DataTableState::new(
		DataTableOptions::new(Vec::new(), [
			text("payer", "Payer", |p: &Payment| p.payer).grow(true),
			text("method", "Method", |p: &Payment| p.method),
			number("amount", "Amount", |p: &Payment| p.amount),
			date("date", "Date", |p: &Payment| p.date),
		])
		.get_row_id(|p, _| p.id.to_owned())
		.default_page_size(5),
	);
	let button = Button::new("Load rows").variant(ButtonVariant::Secondary).mount(doc, root);
	let grid = DataTable::new(&table)
		.aria_label("Payments")
		.loading(true)
		.loading_rows(5)
		.mount(doc, root);
	doc.set_style(grid, "align-self: stretch");
	let waiting = std::cell::Cell::new(true);
	doc.on(button, brayer::ui::EventKind::Click, move |doc, _| {
		let next = !waiting.get();
		waiting.set(next);
		table.set_data(doc, if next { Vec::new() } else { payments() });
		data_table::set_loading(doc, grid, next);
		zerx_ui_brayer::button::set_text(
			doc,
			button,
			if next { "Load rows" } else { "Start loading again" },
		);
	});
}

fn view(id: &str, name: &str, state: DataTableViewState) -> DataTableView {
	DataTableView { id: id.to_owned(), name: name.to_owned(), state }
}

/// 打开的视图有未保存改动时显示的按钮。
fn save_button(doc: &mut Document, parent: NodeId, views: &DataTableViewsState) -> NodeId {
	let save = views.clone();
	let button = Button::new("Save view")
		.variant(ButtonVariant::Ghost)
		.on_click(move |doc| {
			save.save(doc);
		})
		.mount(doc, parent);
	views.watch(doc, button, move |doc, views| {
		if views.dirty() {
			doc.remove_attr(button, "hidden");
		} else {
			doc.set_attr(button, "hidden", true);
		}
	});
	button
}

fn saved_views(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(invoices(), [
			text("id", "Invoice", |i: &Invoice| &i.id).width(104.0),
			text("client", "Client", |i: &Invoice| i.client).grow(true),
			select("status", "Status", invoice_statuses(), |i: &Invoice| i.status),
			number("amount", "Amount", |i: &Invoice| i.amount),
			date("issued", "Issued", |i: &Invoice| i.issued),
		])
		.get_row_id(|i, _| i.id.clone())
		.default_page_size(6),
	);
	let views = DataTableViewsState::new(
		&table,
		DataTableViewsOptions::new().default_views(vec![
			view("overdue", "Overdue", DataTableViewState {
				column_filters: vec![DataTableFilter::new("status", DataTableFilterValue::Options {
					values: vec!["Overdue".to_owned()],
					op:     OptionsFilterOp::default(),
				})],
				..DataTableViewState::default()
			}),
			view("large", "Over $3,000", DataTableViewState {
				column_filters: vec![DataTableFilter::new("amount", DataTableFilterValue::Number {
					min: Some(3000.0),
					max: None,
				})],
				sorting: vec![DataTableSort::desc("amount")],
				column_visibility: [("issued".to_owned(), false)].into(),
				..DataTableViewState::default()
			}),
		]),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Invoices").level(2).mount(doc, toolbar);
	DataTableFilters::new(&table).mount(doc, toolbar);
	DataTableViewOptions::new(&table).mount(doc, toolbar);
	DataTableViews::new(&views).mount(doc, root);
	let saved = views;
	DataTableFilterChips::new(&table)
		.actions(move |doc, slot| {
			save_button(doc, slot, &saved);
		})
		.mount(doc, root);
	DataTable::new(&table).aria_label("Invoices").mount(doc, root);
}

#[derive(Clone, PartialEq)]
struct Release {
	id:      &'static str,
	version: &'static str,
	date:    &'static str,
	summary: &'static str,
}

fn wrapped_text(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let changelog = [
		("v5", "2.4.0", "2026-12-16", "Saved views can now be reordered by dragging their tabs, and the open view shows when it has unsaved changes so you never lose a filter by accident."),
		("v4", "2.3.2", "2026-11-30", "Fixed a crash when pasting a table with merged cells."),
		("v3", "2.3.0", "2026-11-09", "Date columns gained before, after and between filters. Presets cover the last 7 and 30 days, this month and this year."),
		("v2", "2.2.0", "2026-10-12", "Sub-rows open into nested folders, and searching keeps the parent of every match visible: acme.co/releases/2026/10/sub-rows-and-search"),
		("v1", "2.1.0", "2026-09-21", "Columns can be frozen to either side from their header menu."),
	]
	.map(|(id, version, date, summary)| Release { id, version, date, summary });
	let table = DataTableState::new(
		DataTableOptions::new(changelog, [
			text("version", "Version", |r: &Release| r.version).width(96.0),
			date("date", "Released", |r: &Release| r.date).width(128.0),
			text("summary", "Summary", |r: &Release| r.summary)
				.grow(true)
				.min_width(240.0)
				.lines(Lines::Wrap),
		])
		.get_row_id(|r, _| r.id.to_owned()),
	);
	DataTableTitle::new(&table, "Changelog").level(2).mount(doc, root);
	DataTable::new(&table).aria_label("Changelog").resize_columns(true).mount(doc, root);
}

#[derive(Clone, PartialEq)]
struct Shortcut {
	id:       String,
	action:   &'static str,
	keys:     Vec<&'static str>,
	children: Vec<Self>,
}

fn group(
	id: &str,
	action: &'static str,
	entries: &[(&'static str, &[&'static str])],
) -> Shortcut {
	Shortcut {
		id: id.to_owned(),
		action,
		keys: Vec::new(),
		children: entries
			.iter()
			.enumerate()
			.map(|(index, &(action, keys))| Shortcut {
				id: format!("{id}-{index}"),
				action,
				keys: keys.to_vec(),
				children: Vec::new(),
			})
			.collect(),
	}
}

fn shortcuts() -> [Shortcut; 5] {
	[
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

fn keyboard_shortcuts(doc: &mut Document, parent: NodeId, _props: &Json) {
	let root = column_box(doc, parent);
	let table = DataTableState::new(
		DataTableOptions::new(shortcuts(), [
			text("action", "Action", |s: &Shortcut| s.action)
				.grow(true)
				.sortable(false)
				.filterable(false),
			DataTableColumn::new("keys")
				.header("Keys")
				.sortable(false)
				.filterable(false)
				.align(TableAlign::End)
				.value(|s: &Shortcut| s.keys.join(" "))
				.cell(|doc, slot, s: &Shortcut| {
					let span = doc.create(Tag::Span);
					doc.set_style(span, "display: inline-flex; gap: 4px");
					doc.append(slot, span);
					for &keys in &s.keys {
						KbdGroup::new(keys).mount(doc, span);
					}
				}),
		])
		.get_row_id(|s, _| s.id.clone())
		.get_sub_rows(|s: &Shortcut| s.children.clone())
		.default_expanded(Expanded::All)
		.default_page_size(100),
	);
	let toolbar = data_table_toolbar(doc, root);
	DataTableTitle::new(&table, "Keyboard shortcuts").level(2).mount(doc, toolbar);
	DataTableSearch::new(&table).placeholder("Search shortcuts…").mount(doc, toolbar);
	DataTable::new(&table)
		.aria_label("Keyboard shortcuts")
		.row_hover(false)
		.size(Size::Compact)
		.mount(doc, root);
}

/* ── playground ── */

const NOTES: [&str; 4] = [
	"Leads the design reviews and keeps the component library tidy.",
	"On call this week.",
	"Running the spring campaign with two agencies, so replies may take a day.",
	"Mentoring the new hires.",
];

/// 子行存在父行的 `children` 里,改动要落到那一层;`change` 返回 `false` 表示删除。
fn change_rows(
	rows: Vec<Member>,
	ids: &[String],
	change: &dyn Fn(&mut Member) -> bool,
) -> Vec<Member> {
	rows
		.into_iter()
		.filter_map(|mut row| {
			if ids.contains(&row.id) && !change(&mut row) {
				return None;
			}
			row.children = change_rows(std::mem::take(&mut row.children), ids, change);
			Some(row)
		})
		.collect()
}

fn edit_member(member: &mut Member, column: &str, value: &Value) {
	match column {
		"name" => set_cell(value, &mut member.name),
		"role" => set_cell(value, &mut member.role),
		"team" => set_cell(value, &mut member.team),
		"joined" => set_cell(value, &mut member.joined),
		"note" => set_cell(value, &mut member.note),
		_ => {},
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Json) {
	let root = column_box(doc, parent);
	let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
	let choice = |name: &str, default: &'static str| props[name].as_str().unwrap_or(default).to_owned();
	let sub = flag("subRows", false);
	let selection = flag("rowSelection", true);
	let actions = flag("rowActions", true);
	let reorder = flag("reorderRows", false);
	let editable = flag("editableCells", false);
	let wrap = flag("textWrap", false);
	let header_icons = flag("headerIcons", false);
	let sticky_left = flag("stickyLeft", true);
	let sticky_right = flag("stickyRight", true);
	let pagination = flag("pagination", true);
	let size = if choice("size", "default") == "compact" { Size::Compact } else { Size::Default };

	let people: Vec<Member> = members()
		.into_iter()
		.enumerate()
		.map(|(index, member)| Member { note: NOTES[index % NOTES.len()].to_owned(), ..member })
		.collect();
	let count = people.len();
	// 子行示例:按团队分组,组行是该团队的第一个人。
	let rows = if sub {
		TEAMS
			.iter()
			.filter_map(|&team| {
				let mut group = people.iter().filter(|person| person.team == team).cloned();
				let lead = group.next()?;
				Some(Member { children: group.collect(), ..lead })
			})
			.collect()
	} else {
		people
	};
	let data = UndoableRows::new(rows, |m: &Member| m.id.clone());
	let remove = {
		let data = data.clone();
		move |doc: &mut Document, ids: &[String]| {
			data.apply(doc, "Removed rows", |rows| change_rows(rows, ids, &|_| false), None);
		}
	};

	let icon = |column: DataTableColumn<Member>, glyph: Glyph| {
		if header_icons { column.icon(glyph) } else { column }
	};
	let mut columns = Vec::new();
	if reorder {
		columns.push(row_handle_column());
	}
	if selection {
		columns.push(select_column());
	}
	columns.extend([
		icon(text("name", "Name", |m: &Member| &m.name), Glyph::Circle)
			.width(168.0)
			.hideable(false)
			.editable(editable),
		icon(select("role", "Role", roles(), |m: &Member| &m.role), Glyph::Pin).editable(editable),
		icon(select("team", "Team", TEAMS, |m: &Member| &m.team), Glyph::Circle).editable(editable),
		icon(text("email", "Email", |m: &Member| &m.email), Glyph::File).width(184.0),
		icon(date("joined", "Joined", |m: &Member| &m.joined), Glyph::Calendar).editable(editable),
	]);
	if wrap {
		columns.push(
			icon(text("note", "Note", |m: &Member| &m.note), Glyph::File)
				.width(240.0)
				.lines(Lines::Wrap)
				.editable(editable),
		);
	}
	if actions {
		let remove = remove.clone();
		columns.push(row_actions_column(move |m: &Member| {
			let (email, id, remove) = (m.email.clone(), m.id.clone(), remove.clone());
			vec![
				RowAction::new("Copy email", move |doc| doc.copy(email.clone())).icon(Glyph::Copy),
				RowAction::new("Remove", move |doc| remove(doc, std::slice::from_ref(&id)))
					.icon(Glyph::Trash)
					.destructive(true),
			]
		}));
	}

	let page_size = choice("pageSize", "10").parse().unwrap_or(10);
	let mut table_options = DataTableOptions::new(data.rows(), columns)
		.get_row_id(|m, _| m.id.clone())
		.default_page_size(if pagination { page_size } else { count + 1 })
		.pinning(sticky_left || sticky_right)
		.default_column_pinning(DataTablePinning {
			left:  if sticky_left {
				["__handle", "__select", "name"].map(str::to_owned).into()
			} else {
				Vec::new()
			},
			right: if sticky_right { vec!["__actions".to_owned()] } else { Vec::new() },
		});
	if sub {
		table_options = table_options.get_sub_rows(|m: &Member| m.children.clone());
	}
	let table = DataTableState::new(table_options);
	data.bind(&table);
	let views = DataTableViewsState::new(&table, DataTableViewsOptions::new());

	let toolbar = data_table_toolbar(doc, root);
	if flag("title", true) {
		DataTableTitle::new(&table, "Team").level(2).size(size).mount(doc, toolbar);
	}
	let tools = data_table_actions(doc, toolbar);
	if flag("filters", true) {
		DataTableFilters::new(&table).size(size).mount(doc, tools);
	}
	if flag("columnsMenu", true) {
		DataTableViewOptions::new(&table).size(size).mount(doc, tools);
	}
	match choice("search", "column").as_str() {
		"column" => {
			DataTableSearch::new(&table)
				.column("name")
				.placeholder("Search names…")
				.size(size)
				.mount(doc, tools);
		},
		"all" => {
			DataTableSearch::new(&table)
				.placeholder("Search everything…")
				.size(size)
				.mount(doc, tools);
		},
		_ => {},
	}
	if flag("newItemButton", false) {
		let (data, state) = (data.clone(), table.clone());
		let mut button = Button::new("New item")
			.variant(ButtonVariant::Tertiary)
			.leading_icon(Glyph::Plus)
			.on_click(move |doc| {
				let id = format!("new-{}", data.rows().len() + 1);
				let member = Member {
					id,
					name: "New teammate".to_owned(),
					email: "new@acme.co".to_owned(),
					role: "Member".to_owned(),
					team: "Design".to_owned(),
					joined: "2026-12-30".to_owned(),
					note: "Just added.".to_owned(),
					children: Vec::new(),
				};
				data.insert(doc, vec![member], 0, None);
				state.set_page_index(doc, 0);
			});
		if size == Size::Compact {
			button = button.size(ButtonSize::Compact);
		}
		button.mount(doc, tools);
	}
	if flag("savedViews", true) {
		DataTableViews::new(&views).size(size).mount(doc, root);
		let button = save_button(doc, root, &views);
		doc.set_style(button, "align-self: flex-start");
	}
	if flag("filters", true) {
		DataTableFilterChips::new(&table).size(size).mount(doc, root);
	}
	let (undo, redo) = (data.clone(), data.clone());
	let mut grid = DataTable::new(&table)
		.size(size)
		.aria_label("Team members")
		.resize_columns(flag("resizeColumns", true))
		.reorder_columns(flag("reorderColumns", true))
		.cell_align(match choice("cellAlign", "auto").as_str() {
			"center" => CellAlign::Center,
			"top" => CellAlign::Top,
			_ => CellAlign::Auto,
		})
		.loading(flag("loading", false))
		.on_undo(move |doc| undo.undo(doc))
		.on_redo(move |doc| redo.redo(doc));
	match choice("rowHover", "auto").as_str() {
		"on" => grid = grid.row_hover(true),
		"off" => grid = grid.row_hover(false),
		_ => {},
	}
	if editable {
		let data = data.clone();
		grid = grid.on_cell_edit(move |doc, change: DataTableCellEdit<Member>| {
			let ids = std::slice::from_ref(&change.row_id);
			data.apply(
				doc,
				"Edited a row",
				|rows| {
					change_rows(rows, ids, &|member| {
						edit_member(member, &change.column_id, &change.value);
						true
					})
				},
				Some(&format!("edit:{}:{}", change.row_id, change.column_id)),
			);
		});
	}
	if reorder {
		let data = data.clone();
		grid = grid.on_row_reorder(move |doc, change: DataTableRowMove<Member>| {
			data.apply(
				doc,
				"Moved rows",
				|rows| {
					move_rows(&rows, |m: &Member| m.id.clone(), &change.row_ids, &change.target_id, change.place)
				},
				None,
			);
		});
	}
	grid.mount(doc, root);
	if pagination {
		DataTablePagination::new(&table).size(size).mount(doc, root);
	}
	if selection {
		let state = table.clone();
		DataTableSelectionBar::new(&table)
			.size(size)
			.actions(move |rows: &[Member]| {
				let ids: Vec<String> = rows.iter().map(|m: &Member| m.id.clone()).collect();
				let (remove, state) = (remove.clone(), state.clone());
				vec![
					CommandMenuItemData::new("remove", "Remove from team")
						.icon(Glyph::Trash)
						.destructive(true)
						.on_select(move |doc| {
							remove(doc, &ids);
							state.clear_selection(doc);
						}),
				]
			})
			.mount(doc, root);
	}
}
