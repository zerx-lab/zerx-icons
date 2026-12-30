use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonVariant, Input, Kbd, KbdGroup, KbdTone, KeyboardShortcut, Keys,
	kbd::{group_caps, is_mac},
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "kbd",
	demos: &[
		("key", key),
		("combo", combo),
		("prose", prose),
		("inverted", inverted),
		("listen", listen),
		("playground", playground),
	],
};

fn element(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn key(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = element(doc, parent, Tag::Div, "display: flex; gap: 12px");
	for name in ["Esc", "↵", "Tab"] {
		Kbd::new(name).mount(doc, row);
	}
}

fn combo(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = element(doc, parent, Tag::Div, "display: flex; flex-wrap: wrap; gap: 16px");
	KbdGroup::new("mod+k").mount(doc, row);
	KbdGroup::new("mod+shift+p").mount(doc, row);
	KbdGroup::new("alt+↑").mount(doc, row);
	KbdGroup::new(["Page Up"]).mount(doc, row);
}

fn prose(doc: &mut Document, parent: NodeId, _props: &Value) {
	let text = element(doc, parent, Tag::P, "max-width: 384px; margin: 0; font-size: 14px; line-height: 24px");
	doc.append_text(text, "Open search with ");
	KbdGroup::new("mod+k").mount(doc, text);
	doc.append_text(text, ", or tap ");
	Kbd::new("/").mount(doc, text);
	doc.append_text(text, " when no field has focus.");
}

fn inverted(doc: &mut Document, parent: NodeId, _props: &Value) {
	// 按钮按平台画出 `mod+enter`;primary 按钮里的键帽自动用 inverted。
	let caps = group_caps(&Keys::from("mod+enter"), is_mac(doc, parent));
	Button::new("Send").shortcut(caps).mount(doc, parent);
}

fn listen(doc: &mut Document, parent: NodeId, _props: &Value) {
	const SAVE: &str = "mod+s";
	let area = element(
		doc,
		parent,
		Tag::Div,
		"display: flex; flex-direction: column; align-items: center; gap: 12px",
	);
	let row = element(doc, area, Tag::Div, "display: flex; gap: 8px");
	let title = Input::new()
		.aria_label("Title")
		.default_value("Weekly notes")
		.mount(doc, row);
	// Input 默认占满整行,这里保持原生输入框的宽度。
	doc.set_style(title, "width: 176px");

	let caps = group_caps(&Keys::from(SAVE), is_mac(doc, parent));
	let button = Button::new("Save")
		.variant(ButtonVariant::Secondary)
		.shortcut(caps);
	let count = element(
		doc,
		area,
		Tag::P,
		"margin: 0; font-size: 13px; color: var(--zx-muted-foreground)",
	);
	doc.set_attr(count, "aria-live", "polite");
	doc.set_text(count, "Nothing saved yet");

	let saved = Rc::new(Cell::new(0_u32));
	let save = move |doc: &mut Document| {
		saved.set(saved.get() + 1);
		let times = if saved.get() == 1 { "time" } else { "times" };
		doc.set_text(count, &format!("Saved {} {times}", saved.get()));
	};
	button.on_click(save.clone()).mount(doc, row);
	KeyboardShortcut::new(SAVE, save).scope(area).attach(doc, area);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let keys = props.get("keys").and_then(Value::as_str).unwrap_or("mod+shift+p");
	let tone = props
		.get("tone")
		.and_then(Value::as_str)
		.and_then(KbdTone::parse)
		.unwrap_or_default();
	// inverted 键帽要放在深色表面上才看得见。
	let background = if tone == KbdTone::Inverted {
		"; background: var(--zx-foreground)"
	} else {
		""
	};
	let surface = element(
		doc,
		parent,
		Tag::Div,
		&format!("display: inline-flex; padding: 12px; border-radius: 8px{background}"),
	);
	KbdGroup::new(keys).tone(tone).mount(doc, surface);
}
