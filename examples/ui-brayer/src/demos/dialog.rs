use std::rc::Rc;

use brayer::{
	base::{Select, SelectChange, SelectOption},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonVariant, DIALOG_SETTINGS, DIALOG_SR_ONLY, Dialog, DialogClose, DialogContent,
	DialogDescription, DialogFooter, DialogHeader, DialogPosition, DialogSize, DialogTitle,
	DialogTrigger, Switch, button, dialog, theme,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "dialog",
	demos: &[
		("basic", basic),
		("sizes", sizes),
		("with-sidebar", with_sidebar),
		("playground", playground),
	],
};

// 名字要和组件自带的 `dialog.css` 区分开:`use_sheet` 按名字去重。
const SHEET: Sheet = sheet!("dialog-demo.css", "dialog.css");

/// 挂一个对话框和它的触发按钮,返回对话框节点。
fn with_trigger(
	doc: &mut Document,
	parent: NodeId,
	root: Dialog,
	text: &str,
	variant: ButtonVariant,
) -> NodeId {
	let dialog = root.mount(doc, parent);
	let trigger = Button::new(text).variant(variant).mount(doc, dialog);
	DialogTrigger::attach(doc, trigger);
	dialog
}

fn header(doc: &mut Document, content: NodeId, title: &str, description: &str) {
	let header = DialogHeader::new().mount(doc, content);
	DialogTitle::new(title).mount(doc, header);
	DialogDescription::new(description).mount(doc, header);
}

fn close_button(doc: &mut Document, footer: NodeId, text: &str, variant: ButtonVariant) {
	let button = Button::new(text).variant(variant).mount(doc, footer);
	DialogClose::attach(doc, button);
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let dialog = with_trigger(doc, parent, Dialog::new(), "New project", ButtonVariant::Secondary);
	let content = DialogContent::new().mount(doc, dialog);
	header(doc, content, "Create project", "A project keeps related files and people together.");
	let footer = DialogFooter::new().mount(doc, content);
	close_button(doc, footer, "Cancel", ButtonVariant::Ghost);
	close_button(doc, footer, "Create", ButtonVariant::Primary);
}

fn sizes(doc: &mut Document, parent: NodeId, _props: &Value) {
	const SIZES: [(DialogSize, &str, u32); 3] = [
		(DialogSize::Sm, "Small", 400),
		(DialogSize::Lg, "Large", 540),
		(DialogSize::Xl, "Extra large", 880),
	];
	let row = element(doc, parent, Tag::Div, "");
	doc.set_style(row, "display: flex; flex-wrap: wrap; gap: 8px");
	for (size, label, width) in SIZES {
		let dialog = with_trigger(doc, row, Dialog::new(), label, ButtonVariant::Tertiary);
		let content = DialogContent::new().size(size).mount(doc, dialog);
		header(doc, content, &format!("{label} dialog"), &format!("Up to {width}px wide."));
		let footer = DialogFooter::new().mount(doc, content);
		close_button(doc, footer, "Done", ButtonVariant::Secondary);
	}
}

struct Section {
	name:    &'static str,
	summary: &'static str,
	rows:    &'static [(&'static str, &'static str)],
}

const SECTIONS: [Section; 3] = [
	Section {
		name:    "General",
		summary: "How the app starts and behaves.",
		rows:    &[
			("Launch at login", "Open the app when you sign in."),
			("Restore windows", "Reopen what you had open last time."),
			("Spell checking", "Underline misspelled words as you type."),
		],
	},
	Section {
		name:    "Notifications",
		summary: "What is worth interrupting you for.",
		rows:    &[
			("Mentions", "Someone writes your name."),
			("Replies", "Someone answers one of your threads."),
			("Weekly digest", "A summary every Monday morning."),
		],
	},
	Section {
		name:    "Privacy",
		summary: "What others can see about you.",
		rows:    &[
			("Read receipts", "Show when you have read a message."),
			("Online status", "Show when you are active."),
			("Usage data", "Share anonymous statistics."),
		],
	},
];

fn section_select(name: &str) -> Select {
	Select::default()
		.label("Section")
		.value(name)
		.options(SECTIONS.iter().map(|s| SelectOption::new(s.name, s.name)).collect())
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	if !class.is_empty() {
		doc.add_class(node, class);
	}
	doc.append(parent, node);
	node
}

fn text(doc: &mut Document, parent: NodeId, tag: Tag, class: &str, text: &str) -> NodeId {
	let node = element(doc, parent, tag, class);
	doc.set_text(node, text);
	node
}

fn with_sidebar(doc: &mut Document, parent: NodeId, _props: &Value) {
	theme::use_sheet(doc, &SHEET);
	let dialog =
		with_trigger(doc, parent, Dialog::new(), "Open settings", ButtonVariant::Secondary);
	let content = DialogContent::new()
		.size(DialogSize::Xl)
		.class(DIALOG_SETTINGS)
		.mount(doc, dialog);

	let aside = element(doc, content, Tag::Div, "zx-dialog-settings-aside");
	let aside_header = element(doc, aside, Tag::Div, "zx-dialog-settings-aside-header");
	DialogTitle::new("Settings").mount(doc, aside_header);
	let description =
		DialogDescription::new("Preferences for this workspace.").mount(doc, aside_header);
	doc.add_class(description, DIALOG_SR_ONLY);
	let nav = element(doc, aside, Tag::Nav, "zx-dialog-settings-nav");

	let main = element(doc, content, Tag::Div, "zx-dialog-settings-main");
	let top = element(doc, main, Tag::Div, "zx-dialog-settings-header");
	let narrow = element(doc, top, Tag::Div, "zx-dialog-settings-narrow");
	text(doc, narrow, Tag::H2, "", "Settings");
	let select = doc.mount_component::<Select>(narrow, section_select(SECTIONS[0].name));
	doc.add_class(select, "demo-select");
	let heading = text(doc, top, Tag::H3, "zx-dialog-settings-heading", SECTIONS[0].name);
	let summary = text(doc, top, Tag::P, "zx-dialog-settings-subheading", SECTIONS[0].summary);
	let scroll = dialog::scroll_area(doc, main);

	// 三个分区都装好,只切换显隐,开关状态得以保留。
	let tabs: Rc<Vec<(NodeId, NodeId)>> = Rc::new(
		SECTIONS
			.iter()
			.map(|section| {
				let tab = Button::new(section.name).variant(ButtonVariant::Ghost).mount(doc, nav);
				let rows = element(doc, scroll, Tag::Div, "");
				for &(label, hint) in section.rows {
					settings_row(doc, rows, label, hint);
				}
				(tab, rows)
			})
			.collect(),
	);

	let show: Rc<dyn Fn(&mut Document, usize)> = Rc::new({
		let tabs = tabs.clone();
		move |doc: &mut Document, current: usize| {
			for (index, &(tab, rows)) in tabs.iter().enumerate() {
				let active = index == current;
				button::set_active(doc, tab, active);
				if active {
					doc.set_attr(tab, "aria-current", "page");
					doc.remove_attr(rows, "hidden");
				} else {
					doc.remove_attr(tab, "aria-current");
					doc.set_attr(rows, "hidden", true);
				}
			}
			let section = &SECTIONS[current];
			doc.set_text(heading, section.name);
			doc.set_text(summary, section.summary);
			doc.patch_component::<Select>(select, section_select(section.name));
			if let Some(area) = doc.parent(scroll) {
				doc.set_scroll(area, 0.0, 0.0);
			}
		}
	});
	for (index, &(tab, _)) in tabs.iter().enumerate() {
		let show = show.clone();
		doc.on(tab, EventKind::Click, move |doc, _| show(doc, index));
	}
	show(doc, 0);
	doc.on_action::<SelectChange>(select, move |doc, change| {
		if let Some(index) = SECTIONS.iter().position(|s| s.name == change.value) {
			show(doc, index);
		}
		true
	});
}

fn settings_row(doc: &mut Document, parent: NodeId, label: &str, hint: &str) {
	let row = element(doc, parent, Tag::Div, "zx-dialog-settings-row");
	let copy = element(doc, row, Tag::Div, "zx-dialog-settings-row-text");
	text(doc, copy, Tag::Div, "", label);
	text(doc, copy, Tag::Div, "zx-dialog-settings-description", hint);
	// 开关只给读屏一个名字,不重复显示行标签。
	let toggle = Switch::new("").default_checked(true).mount(doc, row);
	doc.set_attr(toggle, "aria-label", label.to_owned());
	doc.add_class(toggle, "demo-switch");
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let on = |key: &str| props.get(key).and_then(Value::as_bool).unwrap_or(true);
	let root = Dialog::new().modal(on("modal"));
	let dialog = with_trigger(doc, parent, root, "Open dialog", ButtonVariant::Secondary);
	let content = DialogContent::new()
		.size(text("size").and_then(DialogSize::parse).unwrap_or_default())
		.position(text("position").and_then(DialogPosition::parse).unwrap_or_default())
		.show_close_button(on("showCloseButton"))
		.mount(doc, dialog);
	header(
		doc,
		content,
		"Invite your team",
		"Everyone you invite can view and edit this project.",
	);
	let footer = DialogFooter::new().mount(doc, content);
	close_button(doc, footer, "Cancel", ButtonVariant::Ghost);
	close_button(doc, footer, "Send invites", ButtonVariant::Primary);
}
