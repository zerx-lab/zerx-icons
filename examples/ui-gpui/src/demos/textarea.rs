use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "textarea",
    demos: &[
        ("basic", basic),
        ("with-field", with_field),
        ("invalid", invalid),
        ("disabled", disabled),
        ("with-button", with_button),
        ("playground", playground),
    ],
};

fn column() -> Div {
    div().flex().flex_col().w(px(384.)).max_w_full()
}

fn message() -> Textarea {
    Textarea::new("message")
        .placeholder("Type your message here.")
        .aria_label("Message")
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column().child(message()).into_any_element()
}

pub fn with_field(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Field::new("field")
                .child(FieldLabel::new("Feedback").html_for("feedback"))
                .child(Textarea::new("feedback").placeholder("What worked, what didn’t?"))
                .child(FieldDescription::new("It grows with your text.")),
        )
        .into_any_element()
}

pub fn invalid(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Field::new("field")
                .invalid(true)
                .child(FieldLabel::new("Bio").html_for("bio"))
                .child(Textarea::new("bio").default_value("Hi").invalid(true))
                .child(FieldError::new(["Write at least 20 characters"])),
        )
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Textarea::new("comment")
                .placeholder("Comments are closed.")
                .aria_label("Comment")
                .disabled(true),
        )
        .into_any_element()
}

pub fn with_button(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .gap(px(8.))
        .child(message())
        .child(Button::new("send").text("Send message"))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };
    let placeholder = props["placeholder"]
        .as_str()
        .unwrap_or("Type your message here.");

    column()
        .child(
            Textarea::new("playground")
                .size(size)
                .placeholder(placeholder.to_owned())
                .invalid(props["invalid"].as_bool().unwrap_or(false))
                .disabled(props["disabled"].as_bool().unwrap_or(false))
                .read_only(props["readOnly"].as_bool().unwrap_or(false))
                .aria_label("Message"),
        )
        .into_any_element()
}
