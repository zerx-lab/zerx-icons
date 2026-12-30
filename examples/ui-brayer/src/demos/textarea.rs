use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, Field, FieldDescription, FieldError, FieldLabel, Textarea, theme::Size,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "textarea",
	demos: &[
		("basic", basic),
		("with-field", with_field),
		("invalid", invalid),
		("disabled", disabled),
		("with-button", with_button),
		("playground", playground),
	],
};

fn column(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn narrow(doc: &mut Document, parent: NodeId) -> NodeId {
	column(doc, parent, "width: 384px; max-width: 100%")
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	Textarea::new()
		.placeholder("Type your message here.")
		.aria_label("Message")
		.mount(doc, area);
}

fn with_field(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	let field = Field::new().mount(doc, area);
	FieldLabel::new("Feedback")
		.html_for("textarea-feedback")
		.mount(doc, field);
	Textarea::new()
		.id("textarea-feedback")
		.placeholder("What worked, what didn’t?")
		.mount(doc, field);
	FieldDescription::new("It grows with your text.").mount(doc, field);
}

fn invalid(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	let field = Field::new().invalid(true).mount(doc, area);
	FieldLabel::new("Bio")
		.html_for("textarea-bio")
		.mount(doc, field);
	Textarea::new()
		.id("textarea-bio")
		.default_value("Hi")
		.invalid(true)
		.mount(doc, field);
	FieldError::new("Write at least 20 characters").mount(doc, field);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	Textarea::new()
		.placeholder("Comments are closed.")
		.aria_label("Comment")
		.disabled(true)
		.mount(doc, area);
}

fn with_button(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 8px; width: 384px; max-width: 100%",
	);
	Textarea::new()
		.placeholder("Type your message here.")
		.aria_label("Message")
		.mount(doc, area);
	Button::new("Send message").mount(doc, area);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
	let area = narrow(doc, parent);
	Textarea::new()
		.size(text("size").and_then(Size::parse).unwrap_or_default())
		.placeholder(text("placeholder").unwrap_or("Type your message here."))
		.invalid(flag("invalid"))
		.disabled(flag("disabled"))
		.read_only(flag("readOnly"))
		.aria_label("Message")
		.mount(doc, area);
}
