use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{Select, SelectContent, SelectItem, SelectTrigger, SelectVariant, select};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "select",
	demos: &[
		("basic", basic),
		("variants", variants),
		("with-icons", with_icons),
		("groups", groups),
		("scrollable", scrollable),
		("error", error),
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

const FOLDER: Icon = icon!(
	"folder",
	"M2 4.667a1.333 1.333 0 0 1 1.333-1.333h2.667l1.333 1.333h5.333a1.333 1.333 0 0 1 1.333 \
	 1.333v5.333a1.333 1.333 0 0 1-1.333 1.333H3.333a1.333 1.333 0 0 1-1.333-1.333z"
);
const BELL: Icon = icon!("bell", "M4 10.667V7.333a4 4 0 0 1 8 0v3.333l1 1.333H3zM6.667 14h2.667");
const MAIL: Icon = icon!("mail", "M2.667 4h10.667v8H2.667zM2.667 4.667l5.333 4 5.333-4");
const PHONE: Icon = icon!("phone", "M5.333 2h5.333v12H5.333zM7.333 12h1.333");
const MUTE: Icon = icon!(
	"mute",
	"M3.333 3.333l9.333 9.333M4 10.667V7.333a4 4 0 0 1 6-3.467M12 7.333v2.667M6.667 14h2.667"
);

/// trigger 靠上放,弹层在示例高度内向下展开。
fn stage(doc: &mut Document, parent: NodeId, height: u32) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(
		node,
		&format!(
			"display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-start; gap: \
			 16px; height: {height}px"
		),
	);
	doc.append(parent, node);
	node
}

/// `(值, 标签)` 的一列选项。
fn content(doc: &mut Document, root: NodeId, options: &'static [(&'static str, &'static str)]) {
	SelectContent::new(move |list| {
		for &(value, label) in options {
			list.item(SelectItem::new(value, label));
		}
	})
	.mount(doc, root);
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 248);
	let root = Select::new().mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Fruit")
		.placeholder("Pick a fruit")
		.width("200px")
		.mount(doc, root);
	content(doc, root, &[
		("apple", "Apple"),
		("banana", "Banana"),
		("cherry", "Cherry"),
		("mango", "Mango"),
		("pear", "Pear"),
	]);
}

fn variants(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 188);
	for (variant, label) in [
		(SelectVariant::Bordered, "Digest frequency, bordered"),
		(SelectVariant::Borderless, "Digest frequency, borderless"),
	] {
		let root = Select::new().default_value("weekly").mount(doc, stage);
		SelectTrigger::new()
			.variant(variant)
			.aria_label(label)
			.width("180px")
			.mount(doc, root);
		content(doc, root, &[("daily", "Daily"), ("weekly", "Weekly"), ("monthly", "Monthly")]);
	}
}

fn with_icons(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 228);
	let root = Select::new().mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Notification channel")
		.icon(BELL)
		.placeholder("Notify me by")
		.width("200px")
		.mount(doc, root);
	SelectContent::new(|list| {
		list.item(SelectItem::new("email", "Email").icon(MAIL))
			.item(SelectItem::new("push", "Push").icon(PHONE))
			.item(SelectItem::new("app", "In app").icon(BELL))
			.item(SelectItem::new("none", "Nothing").icon(MUTE));
	})
	.mount(doc, root);
}

fn groups(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 308);
	let root = Select::new().mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Deployment region")
		.placeholder("Choose a region")
		.width("220px")
		.mount(doc, root);
	SelectContent::new(|list| {
		list.group("Europe", vec![
			SelectItem::new("fra", "Frankfurt"),
			SelectItem::new("lhr", "London"),
			SelectItem::new("arn", "Stockholm"),
		])
		.separator()
		.group("Americas", vec![
			SelectItem::new("iad", "Washington, D.C."),
			SelectItem::new("gru", "São Paulo"),
		]);
	})
	.mount(doc, root);
}

const ZONES: [&str; 16] = [
	"Honolulu",
	"Anchorage",
	"Los Angeles",
	"Denver",
	"Chicago",
	"New York",
	"São Paulo",
	"London",
	"Berlin",
	"Cairo",
	"Dubai",
	"Mumbai",
	"Bangkok",
	"Singapore",
	"Tokyo",
	"Auckland",
];

fn scrollable(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 388);
	let root = Select::new().mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Time zone")
		.placeholder("Select a time zone")
		.width("220px")
		.mount(doc, root);
	SelectContent::new(|list| {
		for zone in ZONES {
			list.item(SelectItem::new(zone, zone));
		}
	})
	.mount(doc, root);
}

fn error(doc: &mut Document, parent: NodeId, _props: &Value) {
	const MESSAGE: &str = "Choose a role to continue.";
	let stage = stage(doc, parent, 268);
	// 根节点挂载后才有,回调用自己所在的舞台找它。
	let root = Select::new()
		.value("")
		.required(true)
		.on_value_change(move |doc, role| {
			let Some(root) = doc.children(stage).first().copied() else {
				return;
			};
			select::set_value(doc, root, role);
			select::set_error(doc, root, role.is_empty().then_some(MESSAGE));
		})
		.mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Role")
		.placeholder("Select a role")
		.error(MESSAGE)
		.width("240px")
		.mount(doc, root);
	content(doc, root, &[("admin", "Administrator"), ("editor", "Editor"), ("viewer", "Viewer")]);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 248);
	let locked = Select::new()
		.default_value("team")
		.disabled(true)
		.mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Plan, locked")
		.width("180px")
		.mount(doc, locked);
	content(doc, locked, &[("team", "Team")]);
	let root = Select::new().mount(doc, stage);
	SelectTrigger::new()
		.aria_label("Plan")
		.placeholder("Choose a plan")
		.width("180px")
		.mount(doc, root);
	SelectContent::new(|list| {
		list.item(SelectItem::new("free", "Free"))
			.item(SelectItem::new("pro", "Pro"))
			.item(SelectItem::new("enterprise", "Enterprise").disabled(true));
	})
	.mount(doc, root);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
	let variant = match props.get("variant").and_then(Value::as_str) {
		Some("borderless") => SelectVariant::Borderless,
		_ => SelectVariant::Bordered,
	};
	let icon = flag("icon");
	let stage = stage(doc, parent, 388);
	let root = Select::new().disabled(flag("disabled")).mount(doc, stage);
	let mut trigger = SelectTrigger::new()
		.variant(variant)
		.aria_label("Project")
		.placeholder("Choose a project")
		.width("220px");
	if icon {
		trigger = trigger.icon(FOLDER);
	}
	if flag("error") {
		trigger = trigger.error("Choose a project to continue.");
	}
	trigger.mount(doc, root);
	SelectContent::new(move |list| {
		for (value, label) in [
			("website", "Website"),
			("mobile", "Mobile app"),
			("api", "Public API"),
			("docs", "Documentation"),
		] {
			let item = SelectItem::new(value, label);
			list.item(if icon { item.icon(FOLDER) } else { item });
		}
	})
	.mount(doc, root);
}
