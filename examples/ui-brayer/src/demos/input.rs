use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, Field, FieldDescription, FieldError, FieldLabel, Input, InputType, theme::Size,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "input",
	demos: &[
		("basic", basic),
		("with-field", with_field),
		("invalid", invalid),
		("disabled", disabled),
		("types", types),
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
	column(doc, parent, "width: 320px; max-width: 100%")
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	Input::new()
		.input_type(InputType::Email)
		.placeholder("you@company.com")
		.aria_label("Email")
		.mount(doc, area);
}

fn with_field(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	let field = Field::new().mount(doc, area);
	FieldLabel::new("Username")
		.html_for("input-username")
		.mount(doc, field);
	Input::new()
		.id("input-username")
		.placeholder("ada")
		.mount(doc, field);
	FieldDescription::new("Choose a unique username for your account.").mount(doc, field);
}

fn invalid(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	let field = Field::new().invalid(true).mount(doc, area);
	FieldLabel::new("Work email address")
		.html_for("input-work-email")
		.mount(doc, field);
	Input::new()
		.id("input-work-email")
		.input_type(InputType::Email)
		.default_value("ada@anthropic")
		.invalid(true)
		.mount(doc, field);
	FieldError::new("Enter a valid email address").mount(doc, field);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	Input::new()
		.placeholder("Read-only workspace")
		.aria_label("Workspace")
		.disabled(true)
		.mount(doc, area);
}

fn types(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 12px; width: 320px; max-width: 100%",
	);
	Input::new()
		.input_type(InputType::Password)
		.placeholder("Password")
		.aria_label("Password")
		.mount(doc, area);
	Input::new()
		.input_type(InputType::Number)
		.placeholder("Seats")
		.aria_label("Seats")
		.min(1.0)
		.mount(doc, area);
	Input::new()
		.input_type(InputType::File)
		.aria_label("Attachment")
		.mount(doc, area);
}

fn with_button(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = column(doc, parent, "display: flex; gap: 8px; width: 384px; max-width: 100%");
	Input::new()
		.input_type(InputType::Email)
		.placeholder("you@company.com")
		.aria_label("Email")
		.mount(doc, row);
	Button::new("Subscribe").mount(doc, row);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
	let area = narrow(doc, parent);
	Input::new()
		.input_type(text("type").and_then(InputType::parse).unwrap_or_default())
		.size(text("size").and_then(Size::parse).unwrap_or_default())
		.placeholder(text("placeholder").unwrap_or("Type something"))
		.invalid(flag("invalid"))
		.disabled(flag("disabled"))
		.read_only(flag("readOnly"))
		.aria_label("Playground")
		.mount(doc, area);
}
