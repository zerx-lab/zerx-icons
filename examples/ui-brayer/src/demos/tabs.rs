use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{Tabs, TabsItem, TabsList, TabsPanel, theme};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "tabs",
	demos: &[
		("basic", basic),
		("with-icons", with_icons),
		("active-label", active_label),
		("playground", playground),
	],
};

/// 路径是 React 示例的 24 网格换算到 16 网格。
#[derive(Clone, Copy)]
struct ViewIcon {
	data: &'static IconData,
}

impl IconSet for ViewIcon {
	fn data(self) -> &'static IconData {
		self.data
	}
}

macro_rules! view_icon {
	($name:literal, $path:literal) => {
		ViewIcon {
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

const VIEWS: [(&str, &str, ViewIcon); 4] = [
	(
		"overview",
		"Overview",
		view_icon!(
			"overview",
			"M2.6667 2.6667h4.6667v4.6667H2.6667zM8.6667 2.6667h4.6667v4.6667H8.6667zM2.6667 8.6667h4.6667v4.6667H2.6667zM8.6667 8.6667h4.6667v4.6667H8.6667z"
		),
	),
	(
		"activity",
		"Activity",
		view_icon!(
			"activity",
			"M13.3333 8a5.3333 5.3333 0 1 1-10.6667 0 5.3333 5.3333 0 0 1 10.6667 0zM8 5.3333v2.6667l2 1.3333"
		),
	),
	(
		"starred",
		"Starred",
		view_icon!(
			"starred",
			"M8 2.6667l1.6 3.3333 3.6 0.4667-2.6667 2.5333 0.6667 3.6-3.2-1.7333-3.2 1.7333 0.6667-3.6-2.6667-2.5333 3.6-0.4667z"
		),
	),
	(
		"members",
		"Members",
		view_icon!(
			"members",
			"M8 5.3333a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM2.3333 12.6667a3.6667 3.6667 0 0 1 7.3333 0M10.6667 3.4667a2 2 0 0 1 0 3.7333M11.3333 9.2a3.6667 3.6667 0 0 1 2.3333 3.4667"
		),
	),
];

const PANEL: &str = "padding-inline: 12px; font-size: var(--zx-fs-body); line-height: \
                     var(--zx-lh-body); color: var(--zx-muted-foreground)";

fn views(doc: &mut Document, parent: NodeId, tabs: Tabs, icons: bool) {
	let root = tabs.default_value("overview").mount(doc, parent);
	let column = doc.create(Tag::Div);
	doc.set_style(column, "display: flex; flex-direction: column; gap: 16px; max-width: 100%");
	doc.append(root, column);
	let list = TabsList::new().label("Workspace views").mount(doc, column);
	for (value, label, icon) in VIEWS {
		let item = TabsItem::new(value, label);
		if icons { item.icon(icon) } else { item }.mount(doc, list);
	}
	for (value, label, _) in VIEWS {
		let panel = TabsPanel::new(value).mount(doc, column);
		let content = doc.create(Tag::Div);
		doc.set_style(content, PANEL);
		doc.set_text(content, &format!("Showing the {label} panel."));
		doc.append(panel, content);
	}
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	views(doc, parent, Tabs::new(), false);
}

fn with_icons(doc: &mut Document, parent: NodeId, _props: &Value) {
	views(doc, parent, Tabs::new(), true);
}

fn active_label(doc: &mut Document, parent: NodeId, _props: &Value) {
	views(doc, parent, Tabs::new().active_label(true), true);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let mut tabs = Tabs::new()
		.active_label(props.get("activeLabel").and_then(Value::as_bool).unwrap_or(false));
	if props.get("size").and_then(Value::as_str) == Some("compact") {
		tabs = tabs.size(theme::Size::Compact);
	}
	views(doc, parent, tabs, true);
}
