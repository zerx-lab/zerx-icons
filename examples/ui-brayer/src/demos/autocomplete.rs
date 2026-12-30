use std::{cell::Cell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteItem, autocomplete,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "autocomplete",
	demos: &[
		("basic", basic),
		("inline-completion", inline_completion),
		("async-search", async_search),
		("limit", limit),
		("custom-rows", custom_rows),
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

const SEARCH: Icon = icon!(
	"search",
	"M7 2.667a4.333 4.333 0 1 1 0 8.667a4.333 4.333 0 1 1 0 -8.667zM10.133 10.133L13.333 13.333"
);
const PIN: Icon = icon!(
	"pin",
	"M8 14s-4 -3.667 -4 -7.333a4 4 0 0 1 8 0c0 3.667 -4 7.333 -4 7.333zM8 5.333a1.333 1.333 0 1 1 0 \
	 2.667a1.333 1.333 0 1 1 0 -2.667z"
);

const CITIES: [&str; 9] = [
	"Amsterdam",
	"Barcelona",
	"Berlin",
	"Copenhagen",
	"Lisbon",
	"London",
	"Porto",
	"Prague",
	"Vienna",
];

/// 字段靠上放,弹层在示例高度内向下展开。
fn stage(doc: &mut Document, parent: NodeId, height: u32, column: bool) -> NodeId {
	let node = doc.create(Tag::Div);
	let flow = if column {
		"flex-direction: column; justify-content: flex-start; align-items: center"
	} else {
		"justify-content: center; align-items: flex-start"
	};
	doc.set_style(node, &format!("display: flex; {flow}; gap: 16px; height: {height}px"));
	doc.append(parent, node);
	node
}

fn mount(
	doc: &mut Document,
	parent: NodeId,
	root: Autocomplete,
	field: AutocompleteInput,
	content: AutocompleteContent,
) -> NodeId {
	let root = root.mount(doc, parent);
	field.mount(doc, root);
	content.mount(doc, root);
	root
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 388, false);
	mount(
		doc,
		stage,
		Autocomplete::new(CITIES),
		AutocompleteInput::new()
			.aria_label("City")
			.placeholder("Where to?")
			.width("280px"),
		AutocompleteContent::new().empty("No suggestion, your text is kept"),
	);
}

fn inline_completion(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 428, true);
	for (inline_complete, label) in [(true, "With inline completion"), (false, "Without")] {
		mount(
			doc,
			stage,
			Autocomplete::new([
				"git checkout",
				"git cherry-pick",
				"git commit",
				"git fetch",
				"git rebase",
				"git stash",
			])
			.inline_complete(inline_complete),
			AutocompleteInput::new()
				.aria_label(label)
				.placeholder(label)
				.width("280px"),
			AutocompleteContent::new(),
		);
	}
}

fn async_search(doc: &mut Document, parent: NodeId, _props: &Value) {
	const PACKAGES: [&str; 11] = [
		"astro",
		"react",
		"react-dom",
		"react-router",
		"redux",
		"remix",
		"rollup",
		"svelte",
		"vite",
		"vitest",
		"vue",
	];
	let stage = stage(doc, parent, 388, false);
	// 模拟一次远程搜索:只认最后一次输入的结果。
	let latest = Rc::new(Cell::new(0_u64));
	let root = Autocomplete::new(Vec::<String>::new())
		.unfiltered()
		.value("")
		.on_value_change(move |doc, query| {
			let Some(root) = doc.children(stage).first().copied() else {
				return;
			};
			let needle = query.trim().to_lowercase();
			let generation = latest.get() + 1;
			latest.set(generation);
			autocomplete::set_value(doc, root, query);
			autocomplete::set_loading(doc, root, !needle.is_empty());
			if needle.is_empty() {
				autocomplete::set_items(doc, root, Vec::<String>::new());
				return;
			}
			let latest = latest.clone();
			doc.after_for(root, 600.0, move |doc| {
				if latest.get() == generation {
					autocomplete::set_items(
						doc,
						root,
						PACKAGES.into_iter().filter(|name| name.contains(&needle)),
					);
					autocomplete::set_loading(doc, root, false);
				}
			});
		});
	mount(
		doc,
		stage,
		root,
		AutocompleteInput::new()
			.aria_label("Package")
			.icon(SEARCH)
			.placeholder("Search packages…")
			.width("280px"),
		AutocompleteContent::new()
			.empty("No package found")
			.loading_label("Searching…"),
	);
}

fn limit(doc: &mut Document, parent: NodeId, _props: &Value) {
	let stage = stage(doc, parent, 328, false);
	mount(
		doc,
		stage,
		Autocomplete::new([
			"Basil",
			"Bay leaf",
			"Black pepper",
			"Cardamom",
			"Cinnamon",
			"Clove",
			"Coriander",
			"Cumin",
			"Dill",
			"Fennel",
			"Ginger",
			"Nutmeg",
			"Oregano",
			"Paprika",
			"Rosemary",
			"Thyme",
		])
		.limit(5),
		AutocompleteInput::new()
			.aria_label("Ingredient")
			.placeholder("Add an ingredient…")
			.width("280px"),
		AutocompleteContent::new()
			.empty("No ingredient found")
			.status(),
	);
}

fn custom_rows(doc: &mut Document, parent: NodeId, _props: &Value) {
	const PAGES: [(&str, &str, &str); 6] = [
		("install", "Installation", "Getting started"),
		("theming", "Theming", "Getting started"),
		("button", "Button", "Components"),
		("dialog", "Dialog", "Components"),
		("select", "Select", "Components"),
		("motion", "Motion tokens", "Foundations"),
	];
	let stage = stage(doc, parent, 388, false);
	mount(
		doc,
		stage,
		Autocomplete::new(
			PAGES.map(|(value, label, _)| zerx_ui_brayer::AutocompleteItemData::new(value, label)),
		),
		AutocompleteInput::new()
			.aria_label("Documentation page")
			.placeholder("Search the docs…")
			.width("320px"),
		AutocompleteContent::new()
			.render_item(|item, query| {
				let (label, query) = (item.label().to_owned(), query.to_owned());
				let group = PAGES
					.iter()
					.find(|page| page.0 == item.value())
					.map_or("", |page| page.2);
				AutocompleteItem::new(item.value()).content(move |doc, slot| {
					let line = doc.create(Tag::Span);
					doc.set_style(line, "display: flex; justify-content: space-between; gap: 12px");
					doc.append(slot, line);
					let name = doc.create(Tag::Span);
					doc.append(line, name);
					autocomplete::autocomplete_match(doc, name, &label, &query);
					let aside = doc.create(Tag::Span);
					doc.set_style(aside, "color: var(--zx-muted-foreground)");
					doc.set_text(aside, group);
					doc.append(line, aside);
				})
			})
			.empty("No page found"),
	);
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let root = Autocomplete::new(Vec::<String>::new())
		.default_value("Lisbon")
		.disabled(true)
		.mount(doc, parent);
	AutocompleteInput::new()
		.aria_label("City")
		.width("280px")
		.mount(doc, root);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let stage = stage(doc, parent, 428, false);
	let mut field = AutocompleteInput::new()
		.aria_label("City")
		.placeholder("Where to?")
		.clearable(flag("clearable", false))
		.error(flag("error", false))
		.width("280px");
	if flag("icon", true) {
		field = field.icon(PIN);
	}
	mount(
		doc,
		stage,
		Autocomplete::new(CITIES)
			.inline_complete(flag("inlineComplete", true))
			.loading(flag("loading", false))
			.disabled(flag("disabled", false)),
		field,
		AutocompleteContent::new()
			.empty("No city found")
			.loading_label("Searching…"),
	);
}
