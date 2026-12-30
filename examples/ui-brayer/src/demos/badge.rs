use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{Badge, BadgeColor, BadgeVariant, theme};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "badge",
	demos: &[
		("solid", solid),
		("dot", dot),
		("ghost", ghost),
		("colors", colors),
		("playground", playground),
	],
};

const BADGES: [(BadgeColor, &str); 5] = [
	(BadgeColor::Violet, "Design"),
	(BadgeColor::Amber, "Research"),
	(BadgeColor::Green, "Stable"),
	(BadgeColor::Blue, "Docs"),
	(BadgeColor::Rose, "Urgent"),
];

const ROW: &str = "display: flex; flex-wrap: wrap; justify-content: center; gap: 8px";

fn container(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn row(doc: &mut Document, parent: NodeId, variant: BadgeVariant) {
	let row = container(doc, parent, ROW);
	for (color, text) in BADGES {
		Badge::new(text).variant(variant).color(color).mount(doc, row);
	}
}

fn solid(doc: &mut Document, parent: NodeId, _props: &Value) {
	row(doc, parent, BadgeVariant::Solid);
}

fn dot(doc: &mut Document, parent: NodeId, _props: &Value) {
	row(doc, parent, BadgeVariant::Dot);
}

fn ghost(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(
		doc,
		parent,
		"display: flex; flex-wrap: wrap; justify-content: center; gap: 16px; \
		 color: var(--zx-muted-foreground)",
	);
	for (color, text) in [
		(BadgeColor::Green, "Passed"),
		(BadgeColor::Blue, "Running"),
		(BadgeColor::Gray, "Queued"),
		(BadgeColor::Red, "Broken"),
	] {
		Badge::new(text)
			.variant(BadgeVariant::Ghost)
			.color(color)
			.mount(doc, row);
	}
}

fn colors(doc: &mut Document, parent: NodeId, _props: &Value) {
	doc.set_style(parent, "width: 100%");
	let column = container(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 560px; \
		 margin: 0 auto",
	);
	for variant in [BadgeVariant::Solid, BadgeVariant::Dot] {
		let row = container(doc, column, ROW);
		for color in BadgeColor::ALL {
			let name = color.as_str();
			let mut text = name[..1].to_uppercase();
			text.push_str(&name[1..]);
			Badge::new(text).variant(variant).color(color).mount(doc, row);
		}
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	Badge::new(text("label").unwrap_or("Badge"))
		.variant(text("variant").and_then(BadgeVariant::parse).unwrap_or_default())
		.color(text("color").and_then(BadgeColor::parse).unwrap_or_default())
		.size(text("size").and_then(theme::Size::parse).unwrap_or_default())
		.mount(doc, parent);
}
