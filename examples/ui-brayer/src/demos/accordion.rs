use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::{Accordion, AccordionHighlight, AccordionItem, AccordionType};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "accordion",
	demos: &[
		("standalone", standalone),
		("single-expand", single_expand),
		("multiple-expand", multiple_expand),
		("row-highlight", row_highlight),
		("playground", playground),
	],
};

/// (值, 标题, 内容)。
type Row = (&'static str, &'static str, &'static str);

const SHIPPING: [Row; 1] = [(
	"shipping",
	"Shipping and delivery",
	"Orders placed before 2 pm leave the same day. Standard delivery takes three to five business \
	 days.",
)];

const QUESTIONS: [Row; 4] = [
	(
		"plan",
		"Can I change plans later?",
		"Yes. Upgrades apply right away and downgrades take effect at the next billing date.",
	),
	("trial", "Is there a free trial?", "Every paid plan starts with 14 days free. No card is required."),
	("seats", "How are seats counted?", "A seat is anyone who can edit. Viewers and guests are free."),
	(
		"cancel",
		"How do I cancel?",
		"Cancel from billing settings at any time. Your data stays readable for 30 days.",
	),
];

const SETTINGS: [Row; 3] = [
	("general", "General", "Language, time zone and the page that opens at launch."),
	("editor", "Editor", "Font size, line width and whether spelling is checked as you type."),
	("advanced", "Advanced", "Developer tools, experimental features and local cache controls."),
];

const BILLING: [Row; 3] = [
	("invoices", "Invoices", "Sent on the first of each month to the billing address on file."),
	(
		"payments",
		"Payment methods",
		"Cards and bank transfer. Annual plans can also be paid by purchase order.",
	),
	(
		"tax",
		"Tax details",
		"Add a VAT or tax number and it appears on every invoice from then on.",
	),
];

const PROJECT: [Row; 3] = [
	("overview", "Overview", "What the project does and who it is for."),
	("members", "Members", "Invite people and set what each of them can change."),
	("archive", "Archive", "Archived projects are read only."),
];

/// `disabled` 是不可开合那一行的值。
fn rows(
	doc: &mut Document,
	parent: NodeId,
	accordion: Accordion,
	rows: &[Row],
	disabled: Option<&str>,
) {
	let root = accordion.mount(doc, parent);
	for &(value, title, content) in rows {
		let body = AccordionItem::new(value, title)
			.disabled(disabled == Some(value))
			.mount(doc, root);
		doc.set_text(body, content);
	}
}

fn standalone(doc: &mut Document, parent: NodeId, _props: &Value) {
	rows(doc, parent, Accordion::new(), &SHIPPING, None);
}

fn single_expand(doc: &mut Document, parent: NodeId, _props: &Value) {
	rows(doc, parent, Accordion::group().default_value(["plan"]), &QUESTIONS, None);
}

fn multiple_expand(doc: &mut Document, parent: NodeId, _props: &Value) {
	let accordion = Accordion::group()
		.kind(AccordionType::Multiple)
		.default_value(["general", "editor"]);
	rows(doc, parent, accordion, &SETTINGS, None);
}

fn row_highlight(doc: &mut Document, parent: NodeId, _props: &Value) {
	let accordion =
		Accordion::group().highlight(AccordionHighlight::Trigger).default_value(["invoices"]);
	rows(doc, parent, accordion, &BILLING, None);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let mut accordion = Accordion::group()
		.collapsible(props.get("collapsible").and_then(Value::as_bool).unwrap_or(true))
		.default_value(["overview"]);
	if text("type") == Some("multiple") {
		accordion = accordion.kind(AccordionType::Multiple);
	}
	if text("highlight") == Some("trigger") {
		accordion = accordion.highlight(AccordionHighlight::Trigger);
	}
	rows(doc, parent, accordion, &PROJECT, Some("archive"));
}
