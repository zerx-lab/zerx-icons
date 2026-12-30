use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::ThinkingIndicator;

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "thinking-indicator",
	demos: &[("basic", basic), ("playground", playground)],
};

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	ThinkingIndicator::new().mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	ThinkingIndicator::new()
		.show_icon(props.get("showIcon").and_then(Value::as_bool).unwrap_or(true))
		.mount(doc, parent);
}
