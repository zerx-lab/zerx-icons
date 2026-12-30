use std::{cell::RefCell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonVariant, Dropdown, DropdownContent, DropdownEmpty, DropdownLabel, DropdownMenu,
	DropdownSearch, DropdownSeparator, DropdownSub, DropdownSubContent, DropdownSubTrigger,
	DropdownTrigger, Glyph, MenuItem, Rows, button, can_create, create_item_label, filter_by_query,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "dropdown",
	demos: &[
		("basic", basic),
		("groups", groups),
		("triggered-menu", triggered_menu),
		("submenus", submenus),
		("multiple-selection", multiple_selection),
		("searchable", searchable),
		("searchable-multiple", searchable_multiple),
		("create-from-query", create_from_query),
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

const LIST: Icon = icon!(
	"list",
	"M6 4h7.333M6 8h7.333M6 12h7.333M2.667 4h.007M2.667 8h.007M2.667 12h.007"
);
const BOARD: Icon = icon!("board", "M3.333 2.667h2.667v10.667H3.333zM10 2.667h2.667v6.667H10z");
const CALENDAR: Icon = icon!(
	"calendar",
	"M2.667 4h10.667v9.333H2.667zM2.667 6.667h10.667M5.333 2v2.667M10.667 2v2.667"
);
const GALLERY: Icon = icon!(
	"gallery",
	"M2.667 2.667h4.667v4.667H2.667zM8.667 2.667h4.667v4.667H8.667zM2.667 8.667h4.667v4.667H2.667zM8.667 8.667h4.667v4.667H8.667z"
);
const SHARE: Icon =
	icon!("share", "M8 2.667v8M4.667 6l3.333-3.333L11.333 6M3.333 13.333h9.333");

type State<T> = Rc<RefCell<T>>;

fn state<T>(value: T) -> State<T> {
	Rc::new(RefCell::new(value))
}

/// 点一下勾上,再点取消。
fn toggle(list: &mut Vec<String>, item: &str) {
	match list.iter().position(|other| other == item) {
		Some(index) => {
			list.remove(index);
		},
		None => list.push(item.to_owned()),
	}
}

/// 弹层示例把 trigger 放在预览区顶部,给面板留出高度。返回菜单根和 trigger。
fn menu(doc: &mut Document, parent: NodeId, height: u32, text: &str) -> (NodeId, NodeId) {
	let top = doc.create(Tag::Div);
	doc.set_style(
		top,
		&format!("display: flex; justify-content: center; align-items: flex-start; height: {height}px"),
	);
	doc.append(parent, top);
	let root = DropdownMenu::new().mount(doc, top);
	let trigger = Button::new(text).variant(ButtonVariant::Secondary).mount(doc, root);
	DropdownTrigger::new().attach(doc, trigger);
	(root, trigger)
}

/// 单选行:点了就记下这一项。
fn radio(rows: &mut Rows, current: &State<String>, label: &str, icon: Option<Icon>) {
	let mut item = MenuItem::new(label).checked(*current.borrow() == label);
	if let Some(icon) = icon {
		item = item.icon(icon);
	}
	let (current, label) = (current.clone(), label.to_owned());
	rows.add(item.on_select(move |_| current.borrow_mut().clone_from(&label)));
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let view = state(String::from("List"));
	Dropdown::new(move |rows| {
		for (label, icon) in
			[("List", LIST), ("Board", BOARD), ("Calendar", CALENDAR), ("Gallery", GALLERY)]
		{
			radio(rows, &view, label, Some(icon));
		}
	})
	.aria_label("View")
	.mount(doc, parent);
}

fn groups(doc: &mut Document, parent: NodeId, _props: &Value) {
	let sort = state(String::from("Name"));
	Dropdown::new(move |rows| {
		rows.add(DropdownLabel::new("Sort by"));
		for label in ["Name", "Date modified", "Size"] {
			radio(rows, &sort, label, None);
		}
		rows.add(DropdownSeparator)
			.add(DropdownLabel::new("Actions"))
			.add(MenuItem::new("Rename"))
			.add(MenuItem::new("Duplicate").shortcut("mod+d"))
			.add(MenuItem::new("Delete").destructive(true));
	})
	.aria_label("File options")
	.mount(doc, parent);
}

fn triggered_menu(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (root, _) = menu(doc, parent, 272, "Options");
	DropdownContent::new(|rows| {
		rows.add(MenuItem::new("Edit").shortcut("mod+e"))
			.add(MenuItem::new("Duplicate").shortcut("mod+d"))
			.add(MenuItem::new("Archive"))
			.add(MenuItem::new("Move").disabled(true))
			.add(DropdownSeparator)
			.add(MenuItem::new("Delete").destructive(true));
	})
	.mount(doc, root);
}

fn submenus(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (root, _) = menu(doc, parent, 292, "File");
	DropdownContent::new(|rows| {
		rows.add(MenuItem::new("New file"))
			.add(DropdownSub::new(
				DropdownSubTrigger::new("Share"),
				DropdownSubContent::new(|rows| {
					rows.add(MenuItem::new("Copy link"))
						.add(MenuItem::new("Email"))
						.add(MenuItem::new("Message"));
				}),
			))
			.add(DropdownSub::new(
				DropdownSubTrigger::new("Export as"),
				DropdownSubContent::new(|rows| {
					rows.add(MenuItem::new("PDF"))
						.add(MenuItem::new("Markdown"))
						.add(MenuItem::new("HTML"));
				}),
			))
			.add(DropdownSeparator)
			.add(MenuItem::new("Close"));
	})
	.mount(doc, root);
}

fn multiple_selection(doc: &mut Document, parent: NodeId, _props: &Value) {
	let shown = state(vec![String::from("Name"), String::from("Status")]);
	let (root, _) = menu(doc, parent, 292, "Columns");
	DropdownContent::new(move |rows| {
		for column in ["Name", "Status", "Owner", "Priority", "Updated"] {
			let checked = shown.borrow().iter().any(|c| c == column);
			let shown = shown.clone();
			rows.add(
				MenuItem::new(column)
					.checked(checked)
					.on_select(move |_| toggle(&mut shown.borrow_mut(), column)),
			);
		}
	})
	.multiple(true)
	.mount(doc, root);
}

fn searchable(doc: &mut Document, parent: NodeId, _props: &Value) {
	const COUNTRIES: [&str; 18] = [
		"Argentina",
		"Australia",
		"Brazil",
		"Canada",
		"Chile",
		"Denmark",
		"Egypt",
		"Finland",
		"France",
		"Germany",
		"India",
		"Italy",
		"Japan",
		"Kenya",
		"Mexico",
		"Norway",
		"Portugal",
		"Spain",
	];
	let country = state("Japan");
	let (root, trigger) = menu(doc, parent, 532, "Japan");
	DropdownContent::new(move |rows| {
		rows.add(DropdownSearch::new());
		let matches = filter_by_query(&COUNTRIES, rows.query(), |name| name);
		if matches.is_empty() {
			rows.add(DropdownEmpty::new("No countries found"));
		}
		for &name in matches {
			let checked = *country.borrow() == name;
			let country = country.clone();
			rows.add(MenuItem::new(name).checked(checked).on_select(move |doc| {
				*country.borrow_mut() = name;
				button::set_text(doc, trigger, name);
			}));
		}
	})
	.mount(doc, root);
}

fn searchable_multiple(doc: &mut Document, parent: NodeId, _props: &Value) {
	const LABELS: [&str; 8] = [
		"Accessibility",
		"Bug",
		"Design",
		"Documentation",
		"Enhancement",
		"Performance",
		"Question",
		"Security",
	];
	let picked = state(vec![String::from("Bug")]);
	let (root, trigger) = menu(doc, parent, 432, "Labels (1)");
	DropdownContent::new(move |rows| {
		rows.add(DropdownSearch::new().placeholder("Search labels…"));
		let matches = filter_by_query(&LABELS, rows.query(), |label| label);
		if matches.is_empty() {
			rows.add(DropdownEmpty::new("No labels found"));
		}
		for &label in matches {
			let checked = picked.borrow().iter().any(|p| p == label);
			let picked = picked.clone();
			rows.add(MenuItem::new(label).checked(checked).on_select(move |doc| {
				toggle(&mut picked.borrow_mut(), label);
				button::set_text(doc, trigger, &format!("Labels ({})", picked.borrow().len()));
			}));
		}
	})
	.multiple(true)
	.mount(doc, root);
}

fn create_from_query(doc: &mut Document, parent: NodeId, _props: &Value) {
	let tags = state(
		["Design", "Engineering", "Marketing", "Research", "Sales"].map(String::from).to_vec(),
	);
	let picked = state(vec![String::from("Design")]);
	let query = state(String::new());
	let (root, trigger) = menu(doc, parent, 492, "Tags (1)");
	let relabel = {
		let picked = picked.clone();
		move |doc: &mut Document| {
			button::set_text(doc, trigger, &format!("Tags ({})", picked.borrow().len()));
		}
	};
	DropdownContent::new(move |rows| {
		let typed = query.clone();
		rows.add(
			DropdownSearch::new()
				.value(query.borrow().clone())
				.placeholder("Find or create…")
				.on_value_change(move |_, value| value.clone_into(&mut typed.borrow_mut())),
		);
		let text = query.borrow().clone();
		let names = tags.borrow();
		for name in filter_by_query(&names, &text, |tag| tag) {
			let checked = picked.borrow().contains(name);
			let (picked, name, relabel) = (picked.clone(), name.clone(), relabel.clone());
			rows.add(MenuItem::new(name.clone()).checked(checked).on_select(move |doc| {
				toggle(&mut picked.borrow_mut(), &name);
				relabel(doc);
			}));
		}
		if can_create(&text, names.iter()) {
			let (tags, picked, query, relabel) =
				(tags.clone(), picked.clone(), query.clone(), relabel.clone());
			let tag = text.trim().to_owned();
			rows.add(
				MenuItem::new(create_item_label(&text))
					.value("+create")
					.icon(Glyph::Plus)
					.close_on_click(false)
					.on_select(move |doc| {
						tags.borrow_mut().push(tag.clone());
						picked.borrow_mut().push(tag.clone());
						query.borrow_mut().clear();
						relabel(doc);
					}),
			);
		}
	})
	.multiple(true)
	.mount(doc, root);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
	let inline = props["mode"] == "inline";
	let multiple = props["selection"] == "multiple";
	let selectable = props["selection"] != "none";
	let search = flag("search", false);
	let creatable = flag("creatable", false);
	let icons = flag("icons", true);
	let groups = flag("groups", false);
	let disabled_row = flag("disabledRow", false);
	let submenu = flag("submenu", true);

	let items = state(["Overview", "Activity", "Members", "Settings"].map(String::from).to_vec());
	let picked = state(vec![String::from("Overview")]);
	let query = state(String::new());

	let render = move |rows: &mut Rows| {
		if search {
			let typed = query.clone();
			rows.add(
				DropdownSearch::new()
					.value(query.borrow().clone())
					.on_value_change(move |_, value| value.clone_into(&mut typed.borrow_mut())),
			);
		}
		if groups {
			rows.add(DropdownLabel::new("Workspace"));
		}
		let text = query.borrow().clone();
		let names = items.borrow();
		let matches = filter_by_query(&names, &text, |item| item);
		let create = search && creatable && can_create(&text, names.iter());
		let empty = matches.is_empty() && !create;
		for (index, name) in matches.into_iter().enumerate() {
			let mut row = MenuItem::new(name.clone()).disabled(disabled_row && index == 1);
			if icons {
				row = row.icon(Glyph::File);
			}
			if selectable {
				row = row.checked(picked.borrow().contains(name));
			}
			let (picked, name) = (picked.clone(), name.clone());
			rows.add(row.on_select(move |_| {
				if multiple {
					toggle(&mut picked.borrow_mut(), &name);
				} else {
					*picked.borrow_mut() = vec![name.clone()];
				}
			}));
		}
		if create {
			let (items, picked, query) = (items.clone(), picked.clone(), query.clone());
			let item = text.trim().to_owned();
			rows.add(
				MenuItem::new(create_item_label(&text))
					.value("+create")
					.icon(Glyph::Plus)
					.close_on_click(!multiple)
					.on_select(move |_| {
						items.borrow_mut().push(item.clone());
						let mut picked = picked.borrow_mut();
						if !multiple {
							picked.clear();
						}
						picked.push(item.clone());
						query.borrow_mut().clear();
					}),
			);
		}
		if empty {
			rows.add(DropdownEmpty::new("No results"));
		}
		if submenu {
			rows.add(DropdownSeparator);
			if groups {
				rows.add(DropdownLabel::new("More"));
			}
			let mut share = DropdownSubTrigger::new("Share");
			if icons {
				share = share.icon(SHARE);
			}
			rows.add(DropdownSub::new(
				share,
				DropdownSubContent::new(|rows| {
					rows.add(MenuItem::new("Copy link")).add(MenuItem::new("Email"));
				}),
			));
		}
	};

	if inline {
		Dropdown::new(render).aria_label("Pages").multiple(multiple).mount(doc, parent);
		return;
	}
	let (root, _) = menu(doc, parent, 532, "Open menu");
	DropdownContent::new(render).multiple(multiple).mount(doc, root);
}
