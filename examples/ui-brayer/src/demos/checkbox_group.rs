use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::{CheckboxGroup, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "checkbox-group",
	demos: &[("basic", basic), ("playground", playground)],
};

fn channels() -> CheckboxGroup {
	CheckboxGroup::new()
		.label("Notification channels")
		.default_value(["email"])
		.item("email", "Email")
		.item("push", "Push")
		.item("sms", "SMS")
		.item("in-app", "In-app")
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	channels().mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let mut group = channels();
	if props.get("size").and_then(Value::as_str) == Some("compact") {
		group = group.size(Size::Compact);
	}
	group.mount(doc, parent);
}
