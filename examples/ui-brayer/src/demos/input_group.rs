use brayer::{
	icons::{IconData, IconSet, IconStyle, Size as IconSize},
	ui::{Document, NodeId},
};
use serde_json::Value;
use zerx_ui_brayer::{InputField, InputGroup, InputType, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "input-group",
	demos: &[
		("basic", basic),
		("multiple-fields", multiple_fields),
		("error-state", error_state),
		("playground", playground),
	],
};

macro_rules! icon {
	($name:ident, $path:literal) => {
		#[derive(Clone, Copy)]
		struct $name;

		impl IconSet for $name {
			fn data(self) -> &'static IconData {
				const DATA: &IconData = &IconData {
					name:   stringify!($name),
					source: concat!(
						r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
						$path,
						r#""/></svg>"#
					),
					size:   IconSize::new(16.0, 16.0),
					style:  IconStyle::Stroke,
				};
				DATA
			}
		}
	};
}

icon!(
	Search,
	"M11.3333 7a4.3333 4.3333 0 1 1 -8.6667 0a4.3333 4.3333 0 0 1 8.6667 0zM10.1333 10.1333L13.3333 13.3333"
);
icon!(
	Mail,
	"M3.3333 3.3333h9.3333a1.3333 1.3333 0 0 1 1.3333 1.3333v6.6667a1.3333 1.3333 0 0 1 -1.3333 1.3333H3.3333a1.3333 1.3333 0 0 1 -1.3333 -1.3333V4.6667a1.3333 1.3333 0 0 1 1.3333 -1.3333zM2.3333 5L8 8.6667l5.6667 -3.6667"
);

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let group = InputGroup::new().mount(doc, parent);
	InputField::new("Search")
		.placeholder("Search teamspaces…")
		.icon(Search)
		.mount(doc, group);
}

fn multiple_fields(doc: &mut Document, parent: NodeId, _props: &Value) {
	let group = InputGroup::new().mount(doc, parent);
	let name = InputField::new("Name")
		.placeholder("Your name")
		.mount(doc, group);
	doc.set_attr(name, "autocomplete", "name");
	let email = InputField::new("Email")
		.input_type(InputType::Email)
		.placeholder("you@example.com")
		.icon(Mail)
		.mount(doc, group);
	doc.set_attr(email, "autocomplete", "email");
}

fn error_state(doc: &mut Document, parent: NodeId, _props: &Value) {
	let group = InputGroup::new().mount(doc, parent);
	InputField::new("Email")
		.input_type(InputType::Email)
		.default_value("bad@")
		.error("Please enter a valid email address.")
		.icon(Mail)
		.mount(doc, group);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
	let group = InputGroup::new()
		.size(text("size").and_then(Size::parse).unwrap_or_default())
		.mount(doc, parent);
	InputField::new(text("label").unwrap_or("Email"))
		.label_hidden(flag("labelHidden"))
		.placeholder(text("placeholder").unwrap_or("you@example.com"))
		.error(text("error").unwrap_or_default())
		.disabled(flag("disabled"))
		.icon(Mail)
		.mount(doc, group);
}
