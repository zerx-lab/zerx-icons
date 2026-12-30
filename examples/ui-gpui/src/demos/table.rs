use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "table",
    demos: &[
        ("basic", basic),
        ("empty", empty),
        ("playground", playground),
    ],
};

fn header(titles: &[&'static str]) -> TableHeader {
    TableHeader::new()
        .child(TableRow::new().children(titles.iter().map(|title| TableHead::new().text(*title))))
}

fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const MEMBERS: [[&str; 3]; 3] = [
        ["Ada Lovelace", "Engineer", "Active"],
        ["Grace Hopper", "Designer", "Invited"],
        ["Alan Turing", "Product manager", "Active"],
    ];
    div()
        .w_full()
        .child(
            Table::new("basic")
                .child(header(&["Name", "Role", "Status"]))
                .child(TableBody::new().children(MEMBERS.iter().enumerate().map(
                    |(index, member)| {
                        TableRow::new()
                            .index(index)
                            .children(member.iter().map(|value| TableCell::new().text(*value)))
                    },
                ))),
        )
        .into_any_element()
}

fn empty(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w_full()
        .child(
            Table::new("empty")
                .child(header(&["Name", "Role", "Status"]))
                .child(
                    TableBody::new().child(
                        TableEmpty::new(3)
                            .title("No members yet")
                            .description("People you invite show up here.")
                            .action(
                                Button::new("invite")
                                    .variant(ButtonVariant::Tertiary)
                                    .size(ButtonSize::Compact)
                                    .text("Invite member"),
                            ),
                    ),
                ),
        )
        .into_any_element()
}

fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const INVOICES: [[&str; 4]; 4] = [
        ["INV-001", "Northwind", "Paid", "$1,250.00"],
        ["INV-002", "Initech", "Pending", "$420.00"],
        ["INV-003", "Umbrella", "Paid", "$2,310.00"],
        ["INV-004", "Stark Industries", "Overdue", "$980.00"],
    ];
    let size = match props["size"].as_str() {
        Some("compact") => Some(ZxSize::Compact),
        Some("default") => Some(ZxSize::Default),
        _ => None,
    };
    div()
        .w_full()
        .child(
            Table::new("playground")
                .size(size)
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .child(TableHead::new().text("Invoice"))
                            .child(TableHead::new().text("Customer"))
                            .child(TableHead::new().text("Status"))
                            .child(TableHead::new().text("Amount").align(TableAlign::End)),
                    ),
                )
                .child(TableBody::new().children(INVOICES.iter().enumerate().map(
                    |(index, invoice)| {
                        TableRow::new()
                            .index(index)
                            .child(TableCell::new().text(invoice[0]))
                            .child(TableCell::new().text(invoice[1]))
                            .child(TableCell::new().text(invoice[2]))
                            .child(TableCell::new().text(invoice[3]).align(TableAlign::End))
                    },
                ))),
        )
        .into_any_element()
}
