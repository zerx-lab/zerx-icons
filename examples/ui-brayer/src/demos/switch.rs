use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::Switch;

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "switch",
	demos: &[("basic", basic), ("disabled", disabled), ("playground", playground)],
};

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	Switch::new("Sync in background").mount(doc, parent);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	Switch::new("Beta features").disabled(true).mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let label = props.get("label").and_then(Value::as_str).unwrap_or("Sync in background");
	let disabled = props.get("disabled").and_then(Value::as_bool).unwrap_or(false);
	Switch::new(label).disabled(disabled).mount(doc, parent);
}
