use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Checkbox, Field, FieldContent, FieldDescription, FieldError, FieldLabel, field::FieldOrientation,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "checkbox",
	demos: &[
		("basic", basic),
		("with-description", with_description),
		("invalid-and-disabled", invalid_and_disabled),
		("playground", playground),
	],
};

fn horizontal(doc: &mut Document, parent: NodeId, invalid: bool) -> NodeId {
	Field::new().orientation(FieldOrientation::Horizontal).invalid(invalid).mount(doc, parent)
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let field = horizontal(doc, parent, false);
	doc.set_style(field, "width: max-content");
	Checkbox::new().id("checkbox-basic").mount(doc, field);
	FieldLabel::new("Remember this device").html_for("checkbox-basic").mount(doc, field);
}

fn with_description(doc: &mut Document, parent: NodeId, _props: &Value) {
	let field = horizontal(doc, parent, false);
	doc.set_style(field, "width: 320px");
	Checkbox::new().id("checkbox-digest").default_checked(true).mount(doc, field);
	let content = FieldContent::new().mount(doc, field);
	FieldLabel::new("Weekly digest").html_for("checkbox-digest").mount(doc, content);
	FieldDescription::new("A short summary every Monday.").mount(doc, content);
}

fn invalid_and_disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = doc.create(Tag::Div);
	doc.set_style(column, "display: flex; flex-direction: column; gap: 20px; width: 320px");
	doc.append(parent, column);

	let rules = horizontal(doc, column, true);
	Checkbox::new().id("checkbox-rules").invalid(true).mount(doc, rules);
	let content = FieldContent::new().mount(doc, rules);
	FieldLabel::new("I accept the community rules").html_for("checkbox-rules").mount(doc, content);
	FieldError::new("Accept the rules to continue").mount(doc, content);

	let required = horizontal(doc, column, false);
	Checkbox::new().id("checkbox-required").default_checked(true).disabled(true).mount(doc, required);
	FieldLabel::new("Required by your workspace").html_for("checkbox-required").mount(doc, required);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |key: &str| props.get(key).and_then(Value::as_bool).unwrap_or(false);
	let field = horizontal(doc, parent, flag("invalid"));
	doc.set_style(field, "width: max-content");
	Checkbox::new()
		.id("checkbox-playground")
		.indeterminate(flag("indeterminate"))
		.disabled(flag("disabled"))
		.invalid(flag("invalid"))
		.mount(doc, field);
	FieldLabel::new("Remember this device").html_for("checkbox-playground").mount(doc, field);
}
