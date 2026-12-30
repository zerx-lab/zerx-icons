use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "accordion",
    demos: &[
        ("standalone", standalone),
        ("single-expand", single_expand),
        ("multiple-expand", multiple_expand),
        ("row-highlight", row_highlight),
        ("playground", playground),
    ],
};

fn row(value: &'static str, title: &'static str, body: &'static str) -> AccordionItem {
    AccordionItem::new(value)
        .child(AccordionTrigger::new(title))
        .child(AccordionContent::new().child(body))
}

pub fn standalone(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Accordion::new("standalone")
        .child(row(
            "shipping",
            "Shipping and delivery",
            "Orders placed before 2 pm leave the same day. Standard delivery takes three to five business days.",
        ))
        .into_any_element()
}

pub fn single_expand(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const QUESTIONS: [(&str, &str, &str); 4] = [
        (
            "plan",
            "Can I change plans later?",
            "Yes. Upgrades apply right away and downgrades take effect at the next billing date.",
        ),
        (
            "trial",
            "Is there a free trial?",
            "Every paid plan starts with 14 days free. No card is required.",
        ),
        (
            "seats",
            "How are seats counted?",
            "A seat is anyone who can edit. Viewers and guests are free.",
        ),
        (
            "cancel",
            "How do I cancel?",
            "Cancel from billing settings at any time. Your data stays readable for 30 days.",
        ),
    ];
    AccordionGroup::new("single-expand")
        .default_value(["plan"])
        .children(QUESTIONS.map(|(value, title, answer)| row(value, title, answer)))
        .into_any_element()
}

pub fn multiple_expand(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    AccordionGroup::new("multiple-expand")
        .kind(AccordionType::Multiple)
        .default_value(["general", "editor"])
        .child(row(
            "general",
            "General",
            "Language, time zone and the page that opens at launch.",
        ))
        .child(row(
            "editor",
            "Editor",
            "Font size, line width and whether spelling is checked as you type.",
        ))
        .child(row(
            "advanced",
            "Advanced",
            "Developer tools, experimental features and local cache controls.",
        ))
        .into_any_element()
}

pub fn row_highlight(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    AccordionGroup::new("row-highlight")
        .highlight(AccordionHighlight::Trigger)
        .default_value(["invoices"])
        .child(row(
            "invoices",
            "Invoices",
            "Sent on the first of each month to the billing address on file.",
        ))
        .child(row(
            "payments",
            "Payment methods",
            "Cards and bank transfer. Annual plans can also be paid by purchase order.",
        ))
        .child(row(
            "tax",
            "Tax details",
            "Add a VAT or tax number and it appears on every invoice from then on.",
        ))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let multiple = props["type"] == "multiple";
    let highlight = if props["highlight"] == "trigger" {
        AccordionHighlight::Trigger
    } else {
        AccordionHighlight::Item
    };
    // 换展开方式时换一个 id,让初始展开项重新生效。
    AccordionGroup::new(if multiple {
        "playground-multiple"
    } else {
        "playground-single"
    })
    .kind(if multiple {
        AccordionType::Multiple
    } else {
        AccordionType::Single
    })
    .collapsible(props["collapsible"].as_bool().unwrap_or(true))
    .highlight(highlight)
    .default_value(["overview"])
    .child(row(
        "overview",
        "Overview",
        "What the project does and who it is for.",
    ))
    .child(row(
        "members",
        "Members",
        "Invite people and set what each of them can change.",
    ))
    .child(row("archive", "Archive", "Archived projects are read only.").disabled(true))
    .into_any_element()
}
