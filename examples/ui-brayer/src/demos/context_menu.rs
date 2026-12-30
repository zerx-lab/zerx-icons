use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	ContextMenu, ContextMenuContent, ContextMenuTrigger, DropdownSeparator, DropdownSub,
	DropdownSubContent, DropdownSubTrigger, MenuItem,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "context-menu",
	demos: &[("basic", basic), ("filter", filter), ("playground", playground)],
};

const AREA: &str = "display: grid; place-items: center; width: 320px; max-width: 100%; height: \
                    180px; border: 1px dashed var(--zx-border); border-radius: \
                    var(--zx-radius-container); color: var(--zx-muted-foreground); font-size: \
                    13px; user-select: none";

fn element(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

/// 示例的舞台:菜单靠上放,弹层在示例高度内向下展开。
fn stage(doc: &mut Document, parent: NodeId, height: u32) -> NodeId {
	let style =
		format!("display: flex; justify-content: center; align-items: flex-start; height: {height}px");
	element(doc, parent, Tag::Div, &style)
}

fn area(doc: &mut Document, root: NodeId) {
	let area = ContextMenuTrigger::new().mount(doc, root);
	doc.set_style(area, AREA);
	doc.set_text(area, "Right-click here");
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 408);
	let root = ContextMenu::new().mount(doc, stage);
	area(doc, root);
	let bookmarks = Rc::new(Cell::new(true));
	ContextMenuContent::new(move |rows| {
		let bookmarks = bookmarks.clone();
		rows.add(MenuItem::new("Back").shortcut("mod+["))
			.add(MenuItem::new("Forward").shortcut("mod+]").disabled(true))
			.add(MenuItem::new("Reload").shortcut("mod+r"))
			.add(DropdownSub::new(
				DropdownSubTrigger::new("More tools"),
				DropdownSubContent::new(|rows| {
					rows.add(MenuItem::new("Save page as…"))
						.add(MenuItem::new("Create shortcut…"))
						.add(MenuItem::new("Developer tools"));
				}),
			))
			.add(DropdownSeparator)
			.add(
				MenuItem::new("Show bookmarks")
					.checked(bookmarks.get())
					.on_select(move |_| bookmarks.set(!bookmarks.get())),
			);
	})
	.width(224.0)
	.mount(doc, root);
}

const FILES: [&str; 4] = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"];
const ROW: &str = "padding: 8px; border-radius: var(--zx-radius-item)";

fn filter(doc: &mut Document, parent: NodeId, _props: &Value) {
	/// 右键命中的行;菜单打开期间点亮。
	#[derive(Default)]
	struct Hit {
		row:  Cell<Option<NodeId>>,
		rows: RefCell<Vec<NodeId>>,
	}

	fn paint(doc: &mut Document, hit: &Hit, open: bool) {
		for &row in hit.rows.borrow().iter() {
			let style = if open && hit.row.get() == Some(row) {
				format!("{ROW}; background: var(--zx-hover)")
			} else {
				ROW.to_owned()
			};
			doc.set_style(row, &style);
		}
	}

	let stage = stage(doc, parent, 348);
	let hit = Rc::new(Hit::default());
	let closed = hit.clone();
	let root = ContextMenu::new()
		.on_open_change(move |doc, open| paint(doc, &closed, open))
		.mount(doc, stage);
	let (target, opened) = (hit.clone(), hit.clone());
	let list = ContextMenuTrigger::new()
		.filter(move |doc, node| {
			let row = doc.closest(node, "[data-file]");
			target.row.set(row);
			row.is_some()
		})
		.on_open(move |doc| paint(doc, &opened, true))
		.mount(doc, root);
	doc.set_style(
		list,
		"width: 280px; max-width: 100%; padding: 4px; border: 1px solid var(--zx-border); \
		 border-radius: var(--zx-radius-container); font-size: 13px; user-select: none",
	);
	let header = element(
		doc,
		list,
		Tag::Div,
		"padding: 6px 8px; color: var(--zx-muted-foreground)",
	);
	doc.set_text(header, "Only file rows open the menu");
	for name in FILES {
		let row = element(doc, list, Tag::Div, ROW);
		doc.set_attr(row, "data-file", name);
		doc.set_attr(row, "tabindex", "0");
		doc.set_text(row, name);
		hit.rows.borrow_mut().push(row);
	}
	ContextMenuContent::new(|rows| {
		rows.add(MenuItem::new("Open"))
			.add(MenuItem::new("Rename"))
			.add(MenuItem::new("Duplicate").shortcut("mod+d"))
			.add(DropdownSeparator)
			.add(MenuItem::new("Delete").destructive(true));
	})
	.width(192.0)
	.mount(doc, root);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let disabled = props.get("disabled").and_then(Value::as_bool).unwrap_or(false);
	let stage = stage(doc, parent, 408);
	let root = ContextMenu::new().disabled(disabled).mount(doc, stage);
	area(doc, root);
	ContextMenuContent::new(|rows| {
		rows.add(MenuItem::new("Cut").shortcut("mod+x"))
			.add(MenuItem::new("Copy").shortcut("mod+c"))
			.add(MenuItem::new("Paste").shortcut("mod+v"))
			.add(DropdownSeparator)
			.add(MenuItem::new("Delete").destructive(true));
	})
	.width(224.0)
	.mount(doc, root);
}
