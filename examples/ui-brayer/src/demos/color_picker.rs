use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonVariant, ColorFormat, ColorPicker, ColorPickerPopover, TriggerLabelPosition,
	color_picker, theme::Size,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "color-picker",
	demos: &[
		("basic", basic),
		("popover", popover),
		("swatches", swatches),
		("oklch", oklch),
		("controlled", controlled),
		("removable", removable),
		("playground", playground),
	],
};

const BLUE: &str = "#6B97FF";
const SWATCHES: [&str; 7] =
	["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	ColorPicker::new().default_value(BLUE).mount(doc, parent);
}

fn popover(doc: &mut Document, parent: NodeId, _props: &Value) {
	ColorPickerPopover::new().default_value(BLUE).trigger_label("Fill").mount(doc, parent);
}

fn swatches(doc: &mut Document, parent: NodeId, _props: &Value) {
	ColorPicker::new().default_value(BLUE).swatches(SWATCHES).mount(doc, parent);
}

fn oklch(doc: &mut Document, parent: NodeId, _props: &Value) {
	ColorPicker::new().default_value(BLUE).default_format(ColorFormat::Oklch).mount(doc, parent);
}

fn controlled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = doc.create(Tag::Div);
	doc.set_style(column, "display: flex; flex-direction: column; align-items: center; gap: 12px");
	doc.append(parent, column);
	let picker = Rc::new(Cell::new(NodeId::default()));
	let code = Rc::new(Cell::new(NodeId::default()));
	let (this, shown) = (picker.clone(), code.clone());
	picker.set(
		ColorPicker::new()
			.value(BLUE)
			.on_value_change(move |doc, value, _| {
				doc.set_text(shown.get(), value);
				color_picker::set_value(doc, this.get(), value);
			})
			.mount(doc, column),
	);
	let line = doc.create(Tag::P);
	doc.set_style(line, "margin: 0; font-size: 13px");
	doc.append(column, line);
	let lead = doc.create(Tag::Span);
	doc.append(line, lead);
	doc.set_text(lead, "Current: ");
	let value = doc.create(Tag::Code);
	doc.append(line, value);
	doc.set_text(value, BLUE);
	code.set(value);
}

fn removable(doc: &mut Document, parent: NodeId, _props: &Value) {
	let holder = doc.create(Tag::Div);
	doc.append(parent, holder);
	fill(doc, holder, BLUE);
}

/// 有填充色时是弹出式触发器;移除后换成加回来的按钮。
fn fill(doc: &mut Document, holder: NodeId, color: &str) {
	let picker = Rc::new(Cell::new(NodeId::default()));
	let this = picker.clone();
	picker.set(
		ColorPickerPopover::new()
			.value(color)
			.trigger_label("Fill")
			.trigger_show_remove(true)
			.on_value_change(move |doc, value, _| color_picker::set_value(doc, this.get(), value))
			.on_trigger_remove(move |doc| {
				// 按下的按钮在被换掉的子树里,等事件走完再换。
				doc.after_for(holder, 0.0, move |doc| {
					clear(doc, holder);
					let add = Button::new("+ Add fill")
						.variant(ButtonVariant::Ghost)
						.on_click(move |doc| {
							doc.after_for(holder, 0.0, move |doc| {
								clear(doc, holder);
								fill(doc, holder, BLUE);
							});
						})
						.mount(doc, holder);
					doc.set_style(add, "border: 1px dashed var(--zx-border)");
				});
			})
			.mount(doc, holder),
	);
}

fn clear(doc: &mut Document, node: NodeId) {
	for child in doc.children(node).to_vec() {
		doc.remove(child);
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag =
		|name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let format = text("format").and_then(ColorFormat::parse).unwrap_or(ColorFormat::Hex);
	let size = match text("size") {
		Some("default") => Some(Size::Default),
		Some("compact") => Some(Size::Compact),
		_ => None,
	};
	let swatches = flag("swatches", false).then_some(SWATCHES);
	// 取色器按钮在这个平台上本来就不出现,`hideEyedropper` 没有可藏的东西。
	if flag("popover", false) {
		let mut picker = ColorPickerPopover::new()
			.default_value(BLUE)
			.default_format(format)
			.swatches(swatches.into_iter().flatten())
			.trigger_label(text("triggerLabel").unwrap_or("Fill"))
			.trigger_label_position(match text("triggerLabelPosition") {
				Some("right") => TriggerLabelPosition::Right,
				_ => TriggerLabelPosition::Left,
			})
			.trigger_show_value(flag("triggerShowValue", true))
			.trigger_show_remove(flag("triggerShowRemove", false));
		if let Some(size) = size {
			picker = picker.size(size);
		}
		picker.mount(doc, parent);
	} else {
		let mut picker = ColorPicker::new()
			.default_value(BLUE)
			.default_format(format)
			.swatches(swatches.into_iter().flatten());
		if let Some(size) = size {
			picker = picker.size(size);
		}
		picker.mount(doc, parent);
	}
}
