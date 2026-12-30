use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::{RadioGroup, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "radio-group",
	demos: &[("basic", basic), ("playground", playground)],
};

fn frequency() -> RadioGroup {
	RadioGroup::new()
		.label("Digest frequency")
		.default_value("daily")
		.item("daily", "Daily")
		.item("weekly", "Weekly")
		.item("monthly", "Monthly")
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	frequency().mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let mut group = frequency();
	if props.get("size").and_then(Value::as_str) == Some("compact") {
		group = group.size(Size::Compact);
	}
	group.mount(doc, parent);
}
