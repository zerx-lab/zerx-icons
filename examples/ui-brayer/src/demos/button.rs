use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, EventKind, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{Button, ButtonSize, ButtonVariant, Glyph, button};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "button",
	demos: &[
		("variants", variants),
		("icons", icons),
		("shortcut", shortcut),
		("loading", loading),
		("playground", playground),
	],
};

fn container(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn variants(doc: &mut Document, parent: NodeId, _props: &Value) {
	const VARIANTS: [(ButtonVariant, &str); 5] = [
		(ButtonVariant::Primary, "Primary"),
		(ButtonVariant::Secondary, "Secondary"),
		(ButtonVariant::Tertiary, "Tertiary"),
		(ButtonVariant::Ghost, "Ghost"),
		(ButtonVariant::Destructive, "Delete"),
	];
	// 容器收缩到上面一行的宽度,下面一列拉满它。
	let stack = container(doc, parent, "display: flex; flex-direction: column; gap: 32px; width: max-content");
	let row = container(doc, stack, "display: flex; gap: 8px");
	let column = container(doc, stack, "display: flex; flex-direction: column; gap: 8px");
	for parent in [row, column] {
		for (variant, text) in VARIANTS {
			Button::new(text).variant(variant).mount(doc, parent);
		}
	}
}

fn icons(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(doc, parent, "display: flex; flex-wrap: wrap; gap: 8px");
	Button::new("Add item").leading_icon(Glyph::Plus).mount(doc, row);
	Button::new("Continue")
		.variant(ButtonVariant::Secondary)
		.trailing_icon(Glyph::ArrowRight)
		.mount(doc, row);
	Button::new("Filter")
		.variant(ButtonVariant::Tertiary)
		.leading_icon(Glyph::Search)
		.trailing_icon(Glyph::ArrowRight)
		.mount(doc, row);
}

fn shortcut(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(doc, parent, "display: flex; flex-wrap: wrap; gap: 8px");
	Button::new("Insert").shortcut("⌘↵").mount(doc, row);
	Button::new("Find")
		.variant(ButtonVariant::Secondary)
		.shortcut("⌘K")
		.mount(doc, row);
	Button::new("Save")
		.variant(ButtonVariant::Tertiary)
		.shortcut(["Ctrl", "S"])
		.mount(doc, row);
}

/// 两段圆弧加箭头;16 网格。
#[derive(Clone, Copy)]
struct Sync;

impl IconSet for Sync {
	fn data(self) -> &'static IconData {
		static DATA: IconData = IconData {
			name:   "sync",
			source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d="M13.333 8a5.333 5.333 0 0 1-9.333 3.533M2.667 8a5.333 5.333 0 0 1 9.333-3.533M12 2v2.667H9.333M4 14v-2.667h2.667"/></svg>"#,
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		};
		&DATA
	}
}

fn loading(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(doc, parent, "display: flex; flex-wrap: wrap; gap: 8px");
	let publish = Button::new("Publish").mount(doc, row);
	doc.on(publish, EventKind::Click, move |doc, _| {
		button::set_loading(doc, publish, true);
		doc.after_for(publish, 2000.0, move |doc| button::set_loading(doc, publish, false));
	});
	Button::new("Syncing")
		.variant(ButtonVariant::Secondary)
		.leading_icon(Sync)
		.loading(true)
		.mount(doc, row);
	Button::new("Unavailable").disabled(true).mount(doc, row);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let on = |key: &str| props.get(key).and_then(Value::as_bool).unwrap_or(false);
	let label = text("label").unwrap_or("Get started");
	let icon_only = on("iconOnly");
	let size = match (icon_only, text("size") == Some("compact")) {
		(false, false) => ButtonSize::Default,
		(false, true) => ButtonSize::Compact,
		(true, false) => ButtonSize::Icon,
		(true, true) => ButtonSize::IconCompact,
	};

	let mut button = if icon_only {
		Button::icon(Glyph::Plus).label(label)
	} else {
		Button::new(label)
	};
	button = button
		.variant(text("variant").and_then(ButtonVariant::parse).unwrap_or_default())
		.size(size)
		.loading(on("loading"))
		.active(on("active"))
		.disabled(on("disabled"));
	if on("leadingIcon") {
		button = button.leading_icon(Glyph::Plus);
	}
	match text("trailing") {
		Some("icon") => button = button.trailing_icon(Glyph::ArrowRight),
		Some("shortcut") => button = button.shortcut("⌘↵"),
		_ => {},
	}
	button.mount(doc, parent);
}
