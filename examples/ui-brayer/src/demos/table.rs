use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonSize, ButtonVariant, TableAlign, TableBody, TableCell, TableEmpty, TableHead,
	TableHeader, TableRow, Table, theme,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "table",
	demos: &[("basic", basic), ("empty", empty), ("playground", playground)],
};

/// 表格撑满预览区,留白与网页版的预览框一致。
fn full_width(doc: &mut Document, parent: NodeId) {
	doc.set_style(parent, "width: 100%; padding: 16px");
}

fn header(doc: &mut Document, table: NodeId, columns: &[(&str, TableAlign)]) {
	let head = TableHeader::mount(doc, table);
	let row = TableRow::new().mount(doc, head);
	for &(title, align) in columns {
		TableHead::new().align(align).text(title).mount(doc, row);
	}
}

fn rows(doc: &mut Document, table: NodeId, data: &[&[&str]], last: TableAlign) {
	let body = TableBody::mount(doc, table);
	for (index, cells) in data.iter().enumerate() {
		let row = TableRow::new().index(index).mount(doc, body);
		for (at, text) in cells.iter().enumerate() {
			let align = if at + 1 == cells.len() { last } else { TableAlign::Start };
			TableCell::new().align(align).text(*text).mount(doc, row);
		}
	}
}

const START: TableAlign = TableAlign::Start;

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	full_width(doc, parent);
	let table = Table::new().mount(doc, parent);
	header(doc, table, &[("Name", START), ("Role", START), ("Status", START)]);
	rows(
		doc,
		table,
		&[
			&["Ada Lovelace", "Engineer", "Active"],
			&["Grace Hopper", "Designer", "Invited"],
			&["Alan Turing", "Product manager", "Active"],
		],
		START,
	);
}

fn empty(doc: &mut Document, parent: NodeId, _props: &Value) {
	full_width(doc, parent);
	let table = Table::new().mount(doc, parent);
	header(doc, table, &[("Name", START), ("Role", START), ("Status", START)]);
	let body = TableBody::mount(doc, table);
	TableEmpty::new(3)
		.title("No members yet")
		.description("People you invite show up here.")
		.action(|doc, slot| {
			Button::new("Invite member")
				.variant(ButtonVariant::Tertiary)
				.size(ButtonSize::Compact)
				.mount(doc, slot);
		})
		.mount(doc, body);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	full_width(doc, parent);
	let mut table = Table::new();
	if let Some(size) = props.get("size").and_then(Value::as_str).and_then(theme::Size::parse) {
		table = table.size(size);
	}
	let table = table.mount(doc, parent);
	header(
		doc,
		table,
		&[("Invoice", START), ("Customer", START), ("Status", START), ("Amount", TableAlign::End)],
	);
	rows(
		doc,
		table,
		&[
			&["INV-001", "Northwind", "Paid", "$1,250.00"],
			&["INV-002", "Initech", "Pending", "$420.00"],
			&["INV-003", "Umbrella", "Paid", "$2,310.00"],
			&["INV-004", "Stark Industries", "Overdue", "$980.00"],
		],
		TableAlign::End,
	);
}
