use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{InputCopy, InputCopyAlign, InputCopyVariant, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "input-copy",
	demos: &[
		("basic", basic),
		("with-label", with_label),
		("button-variant", button_variant),
		("left-aligned", left_aligned),
		("disabled", disabled),
		("copy-callback", copy_callback),
		("playground", playground),
	],
};

const COMMAND: &str = "npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz";

fn column(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn narrow(doc: &mut Document, parent: NodeId) -> NodeId {
	column(doc, parent, "width: 288px; max-width: 100%")
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	InputCopy::new(COMMAND).mount(doc, area);
}

fn with_label(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	InputCopy::new(COMMAND)
		.label("Install command")
		.mount(doc, area);
}

fn button_variant(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	InputCopy::new(COMMAND)
		.variant(InputCopyVariant::Button)
		.mount(doc, area);
}

fn left_aligned(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 16px; width: 288px; max-width: 100%",
	);
	InputCopy::new(COMMAND)
		.align(InputCopyAlign::Left)
		.mount(doc, area);
	InputCopy::new(COMMAND)
		.align(InputCopyAlign::Left)
		.variant(InputCopyVariant::Button)
		.mount(doc, area);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	InputCopy::new("ABCD-1234-EFGH")
		.label("Invite code")
		.disabled(true)
		.mount(doc, area);
}

fn copy_callback(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 8px; width: 288px; max-width: 100%",
	);
	let host = column(doc, area, "");
	let note = doc.create(Tag::Span);
	doc.set_style(
		note,
		"font-size: var(--zx-fs-caption); line-height: var(--zx-lh-caption); color: var(--zx-muted-foreground); padding-inline-start: 4px",
	);
	doc.set_text(note, "Copied 0 times");
	doc.append(area, note);
	let count = Rc::new(Cell::new(0_u32));
	InputCopy::new("https://ui.zerx.dev/components/input-copy")
		.label("Share link")
		.on_copy(move |doc| {
			count.set(count.get() + 1);
			let times = if count.get() == 1 { "time" } else { "times" };
			doc.set_text(note, &format!("Copied {} {times}", count.get()));
		})
		.mount(doc, host);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let area = narrow(doc, parent);
	let copy = InputCopy::new(text("value").unwrap_or("npm install @zerx-ui/react"))
		.variant(text("variant").and_then(InputCopyVariant::parse).unwrap_or_default())
		.align(text("align").and_then(InputCopyAlign::parse).unwrap_or_default())
		.size(text("size").and_then(Size::parse).unwrap_or_default())
		.disabled(props.get("disabled").and_then(Value::as_bool).unwrap_or(false));
	// 空标签等于没有标签,组件自己处理。
	copy.label(text("label").unwrap_or("Install command"))
		.mount(doc, area);
}
