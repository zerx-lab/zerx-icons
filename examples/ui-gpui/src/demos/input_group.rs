use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "input-group",
    demos: &[
        ("basic", basic),
        ("multiple-fields", multiple_fields),
        ("error-state", error_state),
        ("playground", playground),
    ],
};

const SEARCH: Glyph = Glyph::Custom(&[
    "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20",
]);
const MAIL: Glyph = Glyph::Custom(&[
    "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 7.5L12 13l8.5-5.5",
]);

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    InputGroup::new()
        .field(
            InputField::new("search", "Search")
                .placeholder("Search teamspaces…")
                .icon(SEARCH),
        )
        .into_any_element()
}

pub fn multiple_fields(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    InputGroup::new()
        .field(InputField::new("name", "Name").placeholder("Your name"))
        .field(
            InputField::new("email", "Email")
                .input_type(InputType::Email)
                .placeholder("you@example.com")
                .icon(MAIL),
        )
        .into_any_element()
}

pub fn error_state(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    InputGroup::new()
        .field(
            InputField::new("email", "Email")
                .input_type(InputType::Email)
                .default_value("bad@")
                .error("Please enter a valid email address.")
                .icon(MAIL),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };
    let text = |key: &str, fallback: &str| {
        SharedString::from(props[key].as_str().unwrap_or(fallback).to_owned())
    };

    InputGroup::new()
        .size(size)
        .field(
            InputField::new("playground", text("label", "Email"))
                .label_hidden(props["labelHidden"].as_bool().unwrap_or(false))
                .placeholder(text("placeholder", "you@example.com"))
                .error(text("error", ""))
                .disabled(props["disabled"].as_bool().unwrap_or(false))
                .icon(MAIL),
        )
        .into_any_element()
}
