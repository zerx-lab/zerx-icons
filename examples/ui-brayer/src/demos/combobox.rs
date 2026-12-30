use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Combobox, ComboboxChips, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxItemData,
	ComboboxVariant, combobox,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "combobox",
	demos: &[
		("basic", basic),
		("with-icons", with_icons),
		("multiple-selection", multiple_selection),
		("create-from-query", create_from_query),
		("hide-picked", hide_picked),
		("variants", variants),
		("long-list", long_list),
		("error-disabled", error_disabled),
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

const SEARCH: Icon = icon!(
	"search",
	"M7 2.667a4.333 4.333 0 1 1 0 8.667a4.333 4.333 0 1 1 0 -8.667zM10.133 10.133L13.333 13.333"
);
const INBOX: Icon = icon!(
	"inbox",
	"M2.667 8.667l2 -5.333h6.667l2 5.333v4H2.667zM2.667 8.667h3.333l0.667 1.333h2.667l0.667 \
	 -1.333h3.333"
);
const FOLDER: Icon = icon!(
	"folder",
	"M2 4.667a1.333 1.333 0 0 1 1.333 -1.333h2.667l1.333 1.333h5.333a1.333 1.333 0 0 1 1.333 \
	 1.333v5.333a1.333 1.333 0 0 1 -1.333 1.333H3.333a1.333 1.333 0 0 1 -1.333 -1.333z"
);
const CALENDAR: Icon = icon!(
	"calendar",
	"M2.667 4h10.667v9.333H2.667zM2.667 6.667h10.667M5.333 2.667v2.667M10.667 2.667v2.667"
);
const MEMBERS: Icon = icon!(
	"members",
	"M8 3.333a2.333 2.333 0 1 1 0 4.667a2.333 2.333 0 1 1 0 -4.667zM3.333 13.333a4.667 4.667 0 0 1 \
	 9.333 0"
);
const BILLING: Icon = icon!("billing", "M2 4h12v8H2zM2 6.667h12M4.667 10h2.667");
const GLOBE: Icon = icon!(
	"globe",
	"M8 2.667a5.333 5.333 0 1 1 0 10.667a5.333 5.333 0 1 1 0 -10.667zM2.667 8h10.667M8 2.667c2 2 2 \
	 8.667 0 10.667M8 2.667c-2 2 -2 8.667 0 10.667"
);

/// 字段靠上放,弹层在示例高度内向下展开。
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

fn single(
	doc: &mut Document,
	parent: NodeId,
	root: Combobox,
	field: ComboboxInput,
	content: ComboboxContent,
) -> NodeId {
	let root = root.mount(doc, parent);
	field.mount(doc, root);
	content.mount(doc, root);
	root
}

fn multiple(
	doc: &mut Document,
	parent: NodeId,
	root: Combobox,
	field: ComboboxChips,
	content: ComboboxContent,
) -> NodeId {
	let root = root.multiple(true).mount(doc, parent);
	field.mount(doc, root);
	content.mount(doc, root);
	root
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 328);
	single(
		doc,
		stage,
		Combobox::new([
			"Next.js",
			"SvelteKit",
			"Nuxt",
			"Remix",
			"Astro",
			"SolidStart",
			"Qwik City",
			"TanStack Start",
		]),
		ComboboxInput::new()
			.aria_label("Framework")
			.placeholder("Search frameworks…")
			.width("240px"),
		ComboboxContent::new().empty("No framework found"),
	);
}

fn with_icons(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 328);
	let sections = [
		("inbox", "Inbox", INBOX),
		("projects", "Projects", FOLDER),
		("calendar", "Calendar", CALENDAR),
		("members", "Members", MEMBERS),
		("billing", "Billing", BILLING),
	]
	.map(|(value, label, icon)| ComboboxItemData::new(value, label).icon(icon));
	single(
		doc,
		stage,
		Combobox::new(sections),
		ComboboxInput::new()
			.aria_label("Section")
			.icon(SEARCH)
			.placeholder("Jump to…")
			.width("240px"),
		ComboboxContent::new().empty("No section found"),
	);
}

fn multiple_selection(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 388);
	multiple(
		doc,
		stage,
		Combobox::new([
			"TypeScript",
			"Rust",
			"Go",
			"Python",
			"Swift",
			"Kotlin",
			"Elixir",
			"Zig",
		])
		.default_value(["TypeScript", "Rust"]),
		ComboboxChips::new()
			.aria_label("Languages")
			.placeholder("Add a language…")
			.clearable(true)
			.width("320px"),
		ComboboxContent::new().empty("No language found"),
	);
}

fn create_from_query(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 408);
	multiple(
		doc,
		stage,
		Combobox::new(["Bug", "Feature", "Design", "Docs"])
			.default_value(["Bug"])
			.on_create(|_, query| Some(query.into())),
		ComboboxChips::new()
			.aria_label("Labels")
			.placeholder("Add a label…")
			.width("320px"),
		ComboboxContent::new().empty("No label found"),
	);
}

fn hide_picked(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 408);
	multiple(
		doc,
		stage,
		Combobox::new(["Ada Okafor", "Ben Ruiz", "Chloe Martin", "Dmitri Novak", "Emi Tanaka"])
			.hide_selected(true)
			.default_value(["Ada Okafor"]),
		ComboboxChips::new()
			.aria_label("Reviewers")
			.placeholder("Add a reviewer…")
			.width("320px"),
		ComboboxContent::new()
			.empty("No teammate found")
			.all_selected("Everyone is added"),
	);
}

fn variants(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 328);
	for (variant, label) in [
		(ComboboxVariant::Bordered, "Currency, bordered"),
		(ComboboxVariant::Borderless, "Currency, borderless"),
	] {
		single(
			doc,
			stage,
			Combobox::new(["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"]),
			ComboboxInput::new()
				.variant(variant)
				.aria_label(label)
				.placeholder("Currency…")
				.width("200px"),
			ComboboxContent::new().empty("No currency found"),
		);
	}
}

const ZONES: [&str; 25] = [
	"Honolulu",
	"Anchorage",
	"Los Angeles",
	"Vancouver",
	"Denver",
	"Mexico City",
	"Chicago",
	"New York",
	"Toronto",
	"São Paulo",
	"Reykjavík",
	"London",
	"Lisbon",
	"Berlin",
	"Madrid",
	"Cairo",
	"Nairobi",
	"Dubai",
	"Mumbai",
	"Bangkok",
	"Singapore",
	"Shanghai",
	"Tokyo",
	"Sydney",
	"Auckland",
];

fn long_list(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 388);
	single(
		doc,
		stage,
		Combobox::new(ZONES),
		ComboboxInput::new()
			.aria_label("Time zone")
			.placeholder("Search time zones…")
			.width("240px"),
		ComboboxContent::new()
			.render_item(|item| ComboboxItem::new(item.value()).icon(GLOBE))
			.empty("No time zone found"),
	);
}

fn error_disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	const MESSAGE: &str = "Choose a country to continue.";
	const COUNTRIES: [&str; 5] = ["France", "Germany", "Japan", "Portugal", "Sweden"];
	let stage = stage(doc, parent, 428);
	doc.style(stage)
		.text(brayer::ui::css::Property::FlexDirection, "column")
		.text(brayer::ui::css::Property::FlexWrap, "nowrap")
		.text(brayer::ui::css::Property::AlignItems, "center")
		.text(brayer::ui::css::Property::JustifyContent, "flex-start");
	// 根节点挂载后才有,回调用自己所在的舞台找它。
	let billing = Combobox::new(COUNTRIES)
		.value(Vec::<String>::new())
		.required(true)
		.on_value_change(move |doc, value| {
			let Some(root) = doc.children(stage).first().copied() else {
				return;
			};
			combobox::set_value(doc, root, value.to_vec());
			combobox::set_error(doc, root, value.is_empty().then_some(MESSAGE));
		});
	single(
		doc,
		stage,
		billing,
		ComboboxInput::new()
			.aria_label("Billing country")
			.placeholder("Billing country…")
			.error(MESSAGE)
			.width("260px"),
		ComboboxContent::new().empty("No country found"),
	);
	single(
		doc,
		stage,
		Combobox::new(COUNTRIES)
			.default_value(["Japan"])
			.disabled(true),
		ComboboxInput::new()
			.aria_label("Shipping country")
			.width("260px"),
		ComboboxContent::new(),
	);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let variant = props
		.get("variant")
		.and_then(Value::as_str)
		.and_then(ComboboxVariant::parse)
		.unwrap_or_default();
	let stage = stage(doc, parent, 428);
	let mut root = Combobox::new(["Design", "Engineering", "Marketing", "Sales", "Support"])
		.hide_selected(flag("hideSelected", false))
		.disabled(flag("disabled", false));
	if flag("creatable", false) {
		root = root.on_create(|_, query| Some(query.into()));
	}
	let content = ComboboxContent::new()
		.empty("No team found")
		.all_selected("Every team is added");
	macro_rules! field {
		($field:ty) => {{
			let mut field = <$field>::new()
				.variant(variant)
				.aria_label("Team")
				.placeholder("Search teams…")
				.clearable(flag("clearable", false))
				.width("280px");
			if flag("icon", false) {
				field = field.icon(SEARCH);
			}
			if flag("error", false) {
				field = field.error("Choose a team to continue.");
			}
			field
		}};
	}
	if flag("multiple", true) {
		multiple(doc, stage, root, field!(ComboboxChips), content);
	} else {
		single(doc, stage, root, field!(ComboboxInput), content);
	}
}
