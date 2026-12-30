//! Table 的行为测试,场景见 `components/table/craft.md`。

mod selection_app;

use brayer::ui::{NodeId, ScrollBehavior};
use selection_app::App;
use zerx_ui_brayer::{
	Table, TableBody, TableCell, TableEmpty, TableHead, TableHeader, TableRow, table,
	theme::Size,
};

struct Grid {
	root:  NodeId,
	heads: Vec<NodeId>,
	head:  NodeId,
	rows:  Vec<NodeId>,
}

fn mount(app: &mut App, table: Table, count: usize) -> Grid {
	let host = app.host;
	let root = table.mount(&mut app.doc, host);
	let header = TableHeader::mount(&mut app.doc, root);
	let head = TableRow::new().mount(&mut app.doc, header);
	let heads = ["Name", "Role"]
		.iter()
		.enumerate()
		.map(|(at, title)| TableHead::new().hover_index(at).text(*title).mount(&mut app.doc, head))
		.collect();
	let body = TableBody::mount(&mut app.doc, root);
	let rows = (0..count)
		.map(|index| {
			let row = TableRow::new().index(index).mount(&mut app.doc, body);
			TableCell::new().text(format!("row {index}")).mount(&mut app.doc, row);
			TableCell::new().text("Engineer").mount(&mut app.doc, row);
			row
		})
		.collect();
	app.settle();
	Grid { root, heads, head, rows }
}

fn flags(app: &App, rows: &[NodeId], name: &str) -> Vec<usize> {
	rows.iter()
		.enumerate()
		.filter(|&(_, &row)| app.attr(row, name).is_some())
		.map(|(at, _)| at)
		.collect()
}

#[test]
fn rows_are_36_or_28px_cells() {
	for (size, cell) in [(Size::Default, 36.0), (Size::Compact, 28.0)] {
		let mut app = App::new();
		let grid = mount(&mut app, Table::new().size(size), 2);
		let first = app.rect(grid.rows[0]);
		let second = app.rect(grid.rows[1]);
		assert!((second.1 - first.1 - cell - 1.0).abs() < 0.5, "pitch {}", second.1 - first.1);
	}
}

#[test]
fn one_row_highlights_and_hides_the_rules_it_covers() {
	let mut app = App::new();
	let grid = mount(&mut app, Table::new(), 3);
	let (x, y) = app.center(grid.rows[1]);
	app.move_to(x, y);
	app.settle();
	assert_eq!(flags(&app, &grid.rows, "data-highlighted"), [1]);
	// 亮行的上边线是上一行的底边,两条都藏。
	assert_eq!(flags(&app, &grid.rows, "data-rule-hidden"), [0, 1]);
	// 表头行没有序号,永远不亮。
	let (x, y) = app.center(grid.head);
	app.move_to(x, y);
	app.settle();
	assert_eq!(flags(&app, &grid.rows, "data-highlighted"), Vec::<usize>::new());
	assert_eq!(flags(&app, &grid.rows, "data-rule-hidden"), Vec::<usize>::new());
}

#[test]
fn highlight_follows_scroll_under_a_still_pointer() {
	let mut app = App::new();
	app.doc.set_style(app.host, "width: 384px; height: 100px; overflow: auto");
	let grid = mount(&mut app, Table::new(), 8);
	let (x, y) = app.center(grid.rows[0]);
	app.move_to(x, y);
	app.settle();
	assert_eq!(flags(&app, &grid.rows, "data-highlighted"), [0]);
	app.doc.scroll_to(app.host, 0.0, 37.0, ScrollBehavior::Instant);
	app.settle();
	assert_eq!(flags(&app, &grid.rows, "data-highlighted"), [1]);
}

#[test]
fn selected_rows_and_the_row_above_lose_their_rule() {
	let mut app = App::new();
	let grid = mount(&mut app, Table::new().selected_indices([2]), 4);
	assert_eq!(flags(&app, &grid.rows, "data-selected"), [2]);
	assert_eq!(flags(&app, &grid.rows, "data-before-selected"), [1]);
	table::set_selected_indices(&mut app.doc, grid.root, [0, 3]);
	app.settle();
	assert_eq!(flags(&app, &grid.rows, "data-selected"), [0, 3]);
	assert_eq!(flags(&app, &grid.rows, "data-before-selected"), [2]);
	// 首行选中时表头行的底线也去掉。
	assert!(app.attr(grid.head, "data-before-selected").is_some());
}

#[test]
fn sticky_header_keeps_its_rule_when_first_row_is_selected() {
	let mut app = App::new();
	let host = app.host;
	let root = Table::new().selected_indices([0]).mount(&mut app.doc, host);
	let header = TableHeader::mount(&mut app.doc, root);
	let head = TableRow::new().keep_rule(true).mount(&mut app.doc, header);
	TableHead::new().text("Name").mount(&mut app.doc, head);
	let body = TableBody::mount(&mut app.doc, root);
	let row = TableRow::new().index(0).mount(&mut app.doc, body);
	TableCell::new().text("Ada").mount(&mut app.doc, row);
	app.settle();
	assert!(app.attr(head, "data-before-selected").is_none());
}

#[test]
fn pressed_head_cell_turns_active_and_its_neighbour_only_hovers() {
	let mut app = App::new();
	let grid = mount(&mut app, Table::new(), 1);
	let wrapper = app.doc.parent(app.doc.parent(grid.head).unwrap()).unwrap();
	let wrapper = app.doc.parent(wrapper).unwrap();
	let (x, y) = app.center(grid.heads[0]);
	app.down(x, y);
	assert!(app.attr(wrapper, "data-pressed").is_some());
	let (nx, ny) = app.center(grid.heads[1]);
	app.move_to(nx, ny);
	assert!(app.attr(grid.heads[1], "data-highlighted").is_some());
	assert!(app.attr(wrapper, "data-pressed").is_none());
	app.up(nx, ny);
}

#[test]
fn empty_state_takes_the_height_of_three_rows() {
	let mut app = App::new();
	let host = app.host;
	let root = Table::new().mount(&mut app.doc, host);
	let body = TableBody::mount(&mut app.doc, root);
	let empty = TableEmpty::new(2).title("No members yet").mount(&mut app.doc, body);
	app.settle();
	let height = app.rect(empty).3;
	assert!((height - 111.0).abs() < 1.5, "height {height}");
}
