use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{Slider, SliderVariant, slider::SliderValuePosition, theme::Size};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "slider",
	demos: &[
		("compact", compact),
		("range", range),
		("steps", steps),
		("non-uniform-steps", non_uniform_steps),
		("value-display", value_display),
		("format", format),
		("disabled", disabled),
		("default", default),
		("scrubber", scrubber),
		("default-format", default_format),
		("default-disabled", default_disabled),
		("playground", playground),
	],
};

/// 宽 288 的容器;`gap` 大于 0 时纵向排多个滑块。
fn column(doc: &mut Document, parent: NodeId, gap: u32) -> NodeId {
	let node = doc.create(Tag::Div);
	let style = if gap == 0 {
		"width: 288px; max-width: 100%".to_owned()
	} else {
		format!("display: flex; flex-direction: column; gap: {gap}px; width: 288px; max-width: 100%")
	};
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn compact(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new().size(Size::Compact).default_value(25.0).mount(doc, host);
}

fn range(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new().default_value([25.0, 75.0]).mount(doc, host);
}

fn steps(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 16);
	for step in [25.0, 10.0] {
		Slider::new().default_value(50.0).step(step).show_steps(true).mount(doc, host);
	}
}

fn non_uniform_steps(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new()
		.label("Rating")
		.steps([0.1, 0.5, 0.7, 1.1, 1.3])
		.default_value(0.7)
		.show_steps(true)
		.format_value(|value| format!("{value} A"))
		.mount(doc, host);
}

fn value_display(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 24);
	Slider::new()
		.label("Volume")
		.value_position(SliderValuePosition::Left)
		.default_value(40.0)
		.mount(doc, host);
	Slider::new()
		.label("Volume")
		.value_position(SliderValuePosition::Right)
		.default_value(60.0)
		.mount(doc, host);
	Slider::new()
		.value_position(SliderValuePosition::Tooltip)
		.default_value(50.0)
		.mount(doc, host);
}

fn format(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new()
		.size(Size::Compact)
		.label("Opacity")
		.default_value(75.0)
		.format_value(|value| format!("{value}%"))
		.mount(doc, host);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new().size(Size::Compact).default_value(50.0).disabled(true).mount(doc, host);
}

fn roundness() -> Slider {
	Slider::new().size(Size::Default).label("Roundness").min(0.0).max(4.0)
}

fn default(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	roundness().default_value(2.0).mount(doc, host);
}

fn scrubber(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	Slider::new()
		.size(Size::Default)
		.variant(SliderVariant::Scrubber)
		.label("Volume")
		.default_value(50.0)
		.format_value(|value| format!("{value}%"))
		.mount(doc, host);
}

fn default_format(doc: &mut Document, parent: NodeId, _props: &Value) {
	const LEVELS: [&str; 5] = ["Off", "Low", "Medium", "High", "Ultra"];
	let host = column(doc, parent, 0);
	Slider::new()
		.size(Size::Default)
		.label("Quality")
		.min(0.0)
		.max(4.0)
		.default_value(2.0)
		.format_value(|value| {
			LEVELS.get(value as usize).map_or_else(|| value.to_string(), |&level| level.to_owned())
		})
		.mount(doc, host);
}

fn default_disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let host = column(doc, parent, 0);
	roundness().value(2.0).disabled(true).mount(doc, host);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let flag = |key: &str| props.get(key).and_then(Value::as_bool);
	let host = column(doc, parent, 0);
	// 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。
	let mut slider = Slider::new().default_value(50.0);
	if text("variant") == Some("scrubber") {
		slider = slider.variant(SliderVariant::Scrubber);
	}
	if let Some(label) = text("label").filter(|label| !label.is_empty()) {
		slider = slider.label(label);
	}
	if let Some(step) = props.get("step").and_then(Value::as_f64).filter(|&s| s > 0.0 && s != 1.0) {
		slider = slider.step(step);
	}
	slider = slider.disabled(flag("disabled") == Some(true));
	if flag("showSteps") == Some(true) {
		slider = slider.show_steps(true);
	}
	if flag("showValue") == Some(false) {
		slider = slider.show_value(false);
	}
	let position = match text("valuePosition") {
		Some("right") => Some(SliderValuePosition::Right),
		Some("top") => Some(SliderValuePosition::Top),
		Some("bottom") => Some(SliderValuePosition::Bottom),
		Some("tooltip") => Some(SliderValuePosition::Tooltip),
		_ => None,
	};
	if let Some(position) = position {
		slider = slider.value_position(position);
	}
	slider.mount(doc, host);
}
