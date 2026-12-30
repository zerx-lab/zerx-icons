use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{Button, ButtonVariant, FollowCursor, Tooltip, TooltipGroup, TooltipSide};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "tooltip",
	demos: &[
		("basic", basic),
		("placement", placement),
		("rich-content", rich_content),
		("keyboard-shortcut", keyboard_shortcut),
		("group", group),
		("vertical-group", vertical_group),
		("follow-cursor", follow_cursor),
		("delay", delay),
		("playground", playground),
	],
};

fn container(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn button(doc: &mut Document, parent: NodeId, text: &str, variant: ButtonVariant) -> NodeId {
	Button::new(text).variant(variant).mount(doc, parent)
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let save = button(doc, parent, "Save", ButtonVariant::Secondary);
	Tooltip::new("Save your changes").attach(doc, save);
}

fn placement(doc: &mut Document, parent: NodeId, _props: &Value) {
	const SIDES: [(TooltipSide, &str, &str); 4] = [
		(TooltipSide::Top, "Top", "On the top"),
		(TooltipSide::Right, "Right", "On the right"),
		(TooltipSide::Bottom, "Bottom", "On the bottom"),
		(TooltipSide::Left, "Left", "On the left"),
	];
	let row = container(doc, parent, "display: flex; flex-wrap: wrap; gap: 8px");
	for (side, text, content) in SIDES {
		let trigger = button(doc, row, text, ButtonVariant::Tertiary);
		Tooltip::new(content).side(side).attach(doc, trigger);
	}
}

fn rich_content(doc: &mut Document, parent: NodeId, _props: &Value) {
	let status = button(doc, parent, "Status", ButtonVariant::Secondary);
	Tooltip::rich(|doc, bubble| {
		for (class, text) in [
			("zx-tooltip-title", "Sync paused"),
			("zx-tooltip-muted", "Resumes when you are back online."),
		] {
			let line = doc.create(Tag::Span);
			doc.add_class(line, class);
			doc.set_text(line, text);
			doc.append(bubble, line);
		}
	})
	.attach(doc, status);
}

fn keyboard_shortcut(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(doc, parent, "display: flex; gap: 8px");
	let search = button(doc, row, "Search", ButtonVariant::Secondary);
	Tooltip::new("Search").shortcut("mod+k").attach(doc, search);
	let open = button(doc, row, "Open", ButtonVariant::Secondary);
	Tooltip::new("Open file").shortcut("⇧⌘O").attach(doc, open);
}

/// 分组示例里的工具图标,图形与 React 示例相同。
#[derive(Clone, Copy)]
struct ToolIcon {
	data: &'static IconData,
}

impl IconSet for ToolIcon {
	fn data(self) -> &'static IconData {
		self.data
	}
}

/// 路径是 React 示例的 24 网格换算到 16 网格,线宽约定与组件库内部图标相同。
macro_rules! tool_icon {
	($name:literal, $path:literal) => {
		ToolIcon {
			data: &IconData {
				name:   $name,
				source: concat!(
					r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
					$path,
					r#""/></svg>"#
				),
				size:   Size::new(16.0, 16.0),
				style:  IconStyle::Stroke,
			},
		}
	};
}

const PENCIL: ToolIcon = tool_icon!(
	"pencil",
	"M3.3333 10L10.3333 3a1.4 1.4 0 0 1 2 2L5.3333 12l-2.6667 0.6667zM9 4.3333l2 2"
);

const ROW_TOOLS: [(&str, ToolIcon); 4] = [
	(
		"Copy",
		tool_icon!("copy", "M6 6h7.3333v7.3333H6zM3.3333 10H2.6667V2.6667h7.3333v0.6667"),
	),
	("Edit", PENCIL),
	(
		"Search",
		tool_icon!(
			"search",
			"M11.3333 7a4.3333 4.3333 0 1 1-8.6667 0 4.3333 4.3333 0 0 1 8.6667 0zM10.1333 10.1333L13.3333 13.3333"
		),
	),
	(
		"Delete",
		tool_icon!(
			"delete",
			"M2.6667 4.6667h10.6667M6 4.6667V2.6667h4v2M4 4.6667l0.6667 9.3333h6.6667l0.6667-9.3333"
		),
	),
];

const COLUMN_TOOLS: [(&str, ToolIcon); 4] = [
	("Select", tool_icon!("select", "M4 2l8 6-4 0.6667-2 4z")),
	("Draw", PENCIL),
	("Rectangle", tool_icon!("rectangle", "M3.3333 3.3333h9.3333v9.3333H3.3333z")),
	(
		"Ellipse",
		tool_icon!(
			"ellipse",
			"M13.3333 8a5.3333 5.3333 0 1 1-10.6667 0 5.3333 5.3333 0 0 1 10.6667 0z"
		),
	),
];

fn tools(doc: &mut Document, parent: NodeId, side: TooltipSide, list: [(&str, ToolIcon); 4]) {
	for (label, icon) in list {
		let tool = Button::icon(icon)
			.label(label)
			.variant(ButtonVariant::Ghost)
			.mount(doc, parent);
		Tooltip::new(label).side(side).attach(doc, tool);
	}
}

fn group(doc: &mut Document, parent: NodeId, _props: &Value) {
	let group = TooltipGroup::new().mount(doc, parent);
	let row = container(doc, group, "display: flex; gap: 4px");
	tools(doc, row, TooltipSide::Top, ROW_TOOLS);
}

fn vertical_group(doc: &mut Document, parent: NodeId, _props: &Value) {
	let group = TooltipGroup::new().mount(doc, parent);
	let column = container(doc, group, "display: inline-flex; flex-direction: column; gap: 4px");
	tools(doc, column, TooltipSide::Right, COLUMN_TOOLS);
}

fn follow_cursor(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(
		doc,
		parent,
		"display: flex; flex-wrap: wrap; align-items: flex-start; gap: 32px",
	);
	let wide = button(doc, row, "Wide area", ButtonVariant::Tertiary);
	doc.set_style(wide, "width: 280px; height: 64px");
	Tooltip::new("Follows along x").follow_cursor(FollowCursor::X).attach(doc, wide);
	let tall = button(doc, row, "Tall area", ButtonVariant::Tertiary);
	doc.set_style(tall, "width: 96px; height: 180px");
	Tooltip::new("Follows along y")
		.follow_cursor(FollowCursor::Y)
		.side(TooltipSide::Right)
		.attach(doc, tall);
}

fn delay(doc: &mut Document, parent: NodeId, _props: &Value) {
	let row = container(doc, parent, "display: flex; gap: 8px");
	let instant = button(doc, row, "No delay", ButtonVariant::Secondary);
	Tooltip::new("Opens at once").delay_duration(0.0).attach(doc, instant);
	let slow = button(doc, row, "500ms", ButtonVariant::Secondary);
	Tooltip::new("Opens after half a second").delay_duration(500.0).attach(doc, slow);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let number = |key: &str| props.get(key).and_then(Value::as_f64);
	let trigger = button(doc, parent, "Hover me", ButtonVariant::Secondary);
	let mut tooltip = Tooltip::new(text("content").unwrap_or("Save your changes"))
		.shortcut(text("shortcut").unwrap_or_default())
		.side(text("side").and_then(TooltipSide::parse).unwrap_or_default())
		.side_offset(number("sideOffset").unwrap_or(8.0) as f32)
		.delay_duration(number("delayDuration").unwrap_or(200.0))
		.hoverable(props.get("hoverable").and_then(Value::as_bool).unwrap_or(true));
	if let Some(axis) = text("followCursor").and_then(FollowCursor::parse) {
		tooltip = tooltip.follow_cursor(axis);
	}
	tooltip.attach(doc, trigger);
}
