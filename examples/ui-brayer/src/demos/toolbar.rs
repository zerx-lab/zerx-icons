use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId},
};
use serde_json::Value;
use zerx_ui_brayer::{
	DropdownContent, DropdownMenu, DropdownTrigger, MenuItem, Toolbar, ToolbarButton, ToolbarGroup,
	ToolbarGroupType, ToolbarOrientation, ToolbarSeparator, ToolbarToggle, ToolbarVariant,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "toolbar",
	demos: &[
		("basic", basic),
		("text-and-menus", text_and_menus),
		("vertical", vertical),
		("ghost", ghost),
		("disabled", disabled),
		("playground", playground),
	],
};

#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

/// 路径是 Web 版 24 网格图形按 2/3 换算到 16 网格的结果。
macro_rules! icon {
	($name:literal, $path:literal) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
				$path,
				r#""/></svg>"#
			),
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const UNDO: Icon =
	icon!("undo", "M5.333 3.333L2.667 6l2.667 2.667M2.667 6h7a3.667 3.667 0 0 1 0 7.333H7.333");
const REDO: Icon =
	icon!("redo", "M10.667 3.333l2.667 2.667-2.667 2.667M13.333 6H6.333a3.667 3.667 0 0 0 0 7.333H8.667");
const BOLD: Icon = icon!(
	"bold",
	"M4.667 3.333h4a2.333 2.333 0 0 1 0 4.667H4.667zM4.667 8h4.667a2.333 2.333 0 0 1 0 4.667H4.667z"
);
const ITALIC: Icon = icon!("italic", "M7.333 3.333h4M4.667 12.667h4M9.333 3.333l-2.667 9.333");
const UNDERLINE: Icon =
	icon!("underline", "M4.667 3.333v4a3.333 3.333 0 0 0 6.667 0V3.333M4 13.333h8");
const ALIGN_LEFT: Icon = icon!("align-left", "M2.667 4h10.667M2.667 8h6.667M2.667 12h8.667");
const ALIGN_CENTER: Icon = icon!("align-center", "M2.667 4h10.667M4.667 8h6.667M3.667 12h8.667");
const ALIGN_RIGHT: Icon = icon!("align-right", "M2.667 4h10.667M6.667 8h6.667M4.667 12h8.667");
const LINK: Icon = icon!(
	"link",
	"M6.667 9.333a2.667 2.667 0 0 0 4 .267l2-2a2.667 2.667 0 0 0-3.8-3.8l-1 1M9.333 6.667a2.667 2.667 0 0 0-4-.267l-2 2a2.667 2.667 0 0 0 3.8 3.8l1-1"
);
const HISTORY: Icon =
	icon!("history", "M8 2a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM8 4.667v3.333l2 1.333");
const ATTACH: Icon = icon!(
	"attach",
	"M12.667 7.667l-4.533 4.533a2.8 2.8 0 0 1-4-4L8.667 3.667a1.867 1.867 0 0 1 2.667 2.667l-4.533 4.533a.933 .933 0 0 1-1.333-1.333L9.667 5.333"
);
const EMOJI: Icon = icon!(
	"emoji",
	"M8 2a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM5.667 9.333a3 3 0 0 0 4.667 0M6 6.333h.007M10 6.333h.007"
);
const COMMENT: Icon = icon!("comment", "M3.333 3.333h9.333v6.667H6.667l-3.333 2.667z");
const CHEVRON: Icon = icon!("chevron", "M4 6l4 4 4-4");
const SELECT: Icon = icon!("select", "M3.333 2.667l4 10.667 1.667-4.333L13.333 7.333z");
const DRAW: Icon = icon!(
	"draw",
	"M3.333 10L10.333 3a1.413 1.413 0 0 1 2 2L5.333 12l-2.667 .667zM9 4.333l2 2"
);
const SHAPE: Icon = icon!(
	"shape",
	"M4.667 3.333h6.667a1.333 1.333 0 0 1 1.333 1.333v6.667a1.333 1.333 0 0 1-1.333 1.333H4.667a1.333 1.333 0 0 1-1.333-1.333V4.667a1.333 1.333 0 0 1 1.333-1.333z"
);
const TEXT: Icon = icon!("text", "M3.333 4.667V3.333h9.333v1.333M8 3.333v9.333M6 12.667h4");
const COLOR: Icon = icon!(
	"color",
	"M8.333 4.333l3.333 3.333M9.667 5.667l2-2a1.413 1.413 0 0 1 2 2l-2 2M9 5L3.333 10.667v2h2l5.667-5.667"
);

fn separator(doc: &mut Document, bar: NodeId) {
	ToolbarSeparator::new().mount(doc, bar);
}

fn button(doc: &mut Document, bar: NodeId, label: &str, icon: Icon, shortcut: &str) -> NodeId {
	ToolbarButton::icon(label, icon).shortcut(shortcut).mount(doc, bar)
}

fn toggle(doc: &mut Document, bar: NodeId, label: &str, icon: Icon, shortcut: &str) -> NodeId {
	ToolbarToggle::icon(label, icon).shortcut(shortcut).mount(doc, bar)
}

/// 单选的对齐组。
fn alignment(doc: &mut Document, bar: NodeId, options: &[(&str, &str, Icon)]) {
	let group = ToolbarGroup::new()
		.kind(ToolbarGroupType::Single)
		.default_value(["left"])
		.label("Alignment")
		.mount(doc, bar);
	for &(value, label, icon) in options {
		ToolbarToggle::icon(label, icon).value(value).mount(doc, group);
	}
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let bar = Toolbar::new("Text formatting").mount(doc, parent);
	button(doc, bar, "Undo", UNDO, "mod+z");
	button(doc, bar, "Redo", REDO, "mod+shift+z");
	separator(doc, bar);
	ToolbarToggle::icon("Bold", BOLD).shortcut("mod+b").default_pressed(true).mount(doc, bar);
	toggle(doc, bar, "Italic", ITALIC, "mod+i");
	toggle(doc, bar, "Underline", UNDERLINE, "mod+u");
	separator(doc, bar);
	alignment(doc, bar, &[
		("left", "Align left", ALIGN_LEFT),
		("center", "Align center", ALIGN_CENTER),
		("right", "Align right", ALIGN_RIGHT),
	]);
	separator(doc, bar);
	button(doc, bar, "Insert link", LINK, "mod+k");
}

fn text_and_menus(doc: &mut Document, parent: NodeId, _props: &Value) {
	let bar = Toolbar::new("Document actions").mount(doc, parent);
	ToolbarButton::new("Undo").shortcut("mod+z").mount(doc, bar);
	separator(doc, bar);
	ToolbarButton::new("Comment").leading_icon(COMMENT).mount(doc, bar);
	let menu = DropdownMenu::new().mount(doc, bar);
	let export = ToolbarButton::new("Export").trailing_icon(CHEVRON).mount(doc, menu);
	DropdownTrigger::new().attach(doc, export);
	DropdownContent::new(|rows| {
		rows.add(MenuItem::new("PDF document").value("pdf"));
		rows.add(MenuItem::new("Markdown").value("markdown"));
		rows.add(MenuItem::new("Web page").value("html"));
	})
	.width(200.0)
	.mount(doc, menu);
}

fn vertical(doc: &mut Document, parent: NodeId, _props: &Value) {
	let bar = Toolbar::new("Drawing tools")
		.orientation(ToolbarOrientation::Vertical)
		.mount(doc, parent);
	let group = ToolbarGroup::new()
		.kind(ToolbarGroupType::Single)
		.default_value(["select"])
		.label("Tool")
		.mount(doc, bar);
	for (value, label, icon, key) in [
		("select", "Select", SELECT, "v"),
		("draw", "Draw", DRAW, "p"),
		("shape", "Shape", SHAPE, "r"),
		("text", "Text", TEXT, "t"),
	] {
		ToolbarToggle::icon(label, icon).value(value).shortcut(key).mount(doc, group);
	}
	separator(doc, bar);
	button(doc, bar, "Pick color", COLOR, "i");
}

fn ghost(doc: &mut Document, parent: NodeId, _props: &Value) {
	let bar =
		Toolbar::new("Message formatting").variant(ToolbarVariant::Ghost).mount(doc, parent);
	toggle(doc, bar, "Bold", BOLD, "mod+b");
	toggle(doc, bar, "Italic", ITALIC, "mod+i");
	separator(doc, bar);
	ToolbarButton::icon("Attach file", ATTACH).mount(doc, bar);
	ToolbarButton::icon("Add emoji", EMOJI).mount(doc, bar);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let bar = Toolbar::new("History").mount(doc, parent);
	button(doc, bar, "Undo", UNDO, "mod+z");
	ToolbarButton::icon("Redo", REDO).shortcut("mod+shift+z").disabled(true).mount(doc, bar);
	separator(doc, bar);
	ToolbarButton::icon("Version history", HISTORY).mount(doc, bar);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let bar = Toolbar::new("Text formatting")
		.orientation(text("orientation").and_then(ToolbarOrientation::parse).unwrap_or_default())
		.variant(text("variant").and_then(ToolbarVariant::parse).unwrap_or_default())
		.loop_focus(props.get("loop").and_then(Value::as_bool).unwrap_or(true))
		.mount(doc, parent);
	button(doc, bar, "Undo", UNDO, "mod+z");
	separator(doc, bar);
	toggle(doc, bar, "Bold", BOLD, "mod+b");
	toggle(doc, bar, "Italic", ITALIC, "mod+i");
	separator(doc, bar);
	alignment(doc, bar, &[
		("left", "Align left", ALIGN_LEFT),
		("right", "Align right", ALIGN_RIGHT),
	]);
}
