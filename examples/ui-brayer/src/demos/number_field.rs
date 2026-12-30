use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{Field, FieldDescription, FieldLabel, NumberField, NumberFormat, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "number-field",
	demos: &[
		("basic", basic),
		("with-field", with_field),
		("scrub-label", scrub_label),
		("format", format),
		("min-max-step", min_max_step),
		("states", states),
		("playground", playground),
	],
};

fn element(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn narrow(doc: &mut Document, parent: NodeId) -> NodeId {
	element(doc, parent, Tag::Div, "width: 176px")
}

fn stack(doc: &mut Document, parent: NodeId, gap: u32) -> NodeId {
	let style = format!("display: flex; flex-direction: column; gap: {gap}px; width: 176px");
	element(doc, parent, Tag::Div, &style)
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	NumberField::new()
		.default_value(3.0)
		.min(1.0)
		.aria_label("Seats")
		.mount(doc, area);
}

fn with_field(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = narrow(doc, parent);
	let field = Field::new().mount(doc, area);
	FieldLabel::new("Seats")
		.html_for("number-field-seats")
		.mount(doc, field);
	NumberField::new()
		.id("number-field-seats")
		.default_value(5.0)
		.min(1.0)
		.max(50.0)
		.mount(doc, field);
	FieldDescription::new("One seat per person who edits.").mount(doc, field);
}

fn scrub_label(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = element(
		doc,
		parent,
		Tag::Div,
		"display: flex; flex-direction: column; align-items: center; gap: 16px",
	);
	let note = element(
		doc,
		area,
		Tag::P,
		"max-width: 320px; margin: 0; font-size: var(--zx-fs-body); line-height: var(--zx-lh-body); color: var(--zx-muted-foreground); text-align: center",
	);
	doc.set_text(
		note,
		"Drag the label sideways to change the value, one step every 4px. Hold Shift for steps of ten, Alt for tenths.",
	);
	let host = narrow(doc, area);
	NumberField::new()
		.default_value(200.0)
		.min(0.0)
		.max(1000.0)
		.step(10.0)
		.format(NumberFormat::Unit("ms"))
		.scrub_label("Duration")
		.mount(doc, host);
}

fn format(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = stack(doc, parent, 12);
	NumberField::new()
		.default_value(24.0)
		.min(0.0)
		.format(NumberFormat::Usd)
		.aria_label("Price")
		.mount(doc, area);
	NumberField::new()
		.default_value(0.25)
		.min(0.0)
		.max(1.0)
		.format(NumberFormat::Percent)
		.aria_label("Opacity")
		.mount(doc, area);
	NumberField::new()
		.default_value(200.0)
		.min(0.0)
		.step(50.0)
		.format(NumberFormat::Unit("ms"))
		.aria_label("Duration")
		.mount(doc, area);
}

fn readout(value: Option<f64>) -> String {
	match value {
		Some(value) => format!("Value: {value}"),
		None => "Value: empty".to_owned(),
	}
}

fn min_max_step(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = stack(doc, parent, 8);
	let host = element(doc, area, Tag::Div, "");
	let note = element(
		doc,
		area,
		Tag::Span,
		"color: var(--zx-muted-foreground); font-size: 13px; font-variant-numeric: tabular-nums",
	);
	doc.set_text(note, &readout(Some(8.0)));
	NumberField::new()
		.default_value(8.0)
		.min(0.0)
		.max(24.0)
		.step(2.0)
		.aria_label("Corner radius")
		.on_value_change(move |doc, value| doc.set_text(note, &readout(value)))
		.mount(doc, host);
}

fn states(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = stack(doc, parent, 12);
	NumberField::new()
		.default_value(4.0)
		.disabled(true)
		.aria_label("Columns")
		.mount(doc, area);
	NumberField::new()
		.default_value(2.0)
		.steppers(false)
		.aria_label("Rows")
		.mount(doc, area);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let number = |name: &str, default: f64| props.get(name).and_then(Value::as_f64).unwrap_or(default);
	let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
	let area = narrow(doc, parent);
	NumberField::new()
		.size(
			props
				.get("size")
				.and_then(Value::as_str)
				.and_then(Size::parse)
				.unwrap_or_default(),
		)
		.default_value(10.0)
		.min(number("min", 0.0))
		.max(number("max", 100.0))
		.step(number("step", 1.0))
		.steppers(props.get("steppers").and_then(Value::as_bool).unwrap_or(true))
		.invalid(flag("invalid"))
		.disabled(flag("disabled"))
		.read_only(flag("readOnly"))
		.aria_label("Value")
		.mount(doc, area);
}
