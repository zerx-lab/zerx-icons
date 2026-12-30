use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "input",
    demos: &[
        ("basic", basic),
        ("with-field", with_field),
        ("invalid", invalid),
        ("disabled", disabled),
        ("types", types),
        ("with-button", with_button),
        ("playground", playground),
    ],
};

fn column(width: f32) -> Div {
    div().flex().flex_col().w(px(width)).max_w_full()
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(320.)
        .child(
            Input::new("email")
                .input_type(InputType::Email)
                .placeholder("you@company.com")
                .aria_label("Email"),
        )
        .into_any_element()
}

pub fn with_field(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(320.)
        .child(
            Field::new("field")
                .child(FieldLabel::new("Username").html_for("username"))
                .child(Input::new("username").placeholder("ada"))
                .child(FieldDescription::new(
                    "Choose a unique username for your account.",
                )),
        )
        .into_any_element()
}

pub fn invalid(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(320.)
        .child(
            Field::new("field")
                .invalid(true)
                .child(FieldLabel::new("Work email address").html_for("email"))
                .child(
                    Input::new("email")
                        .input_type(InputType::Email)
                        .default_value("ada@anthropic")
                        .invalid(true),
                )
                .child(FieldError::new(["Enter a valid email address"])),
        )
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(320.)
        .child(
            Input::new("workspace")
                .placeholder("Read-only workspace")
                .aria_label("Workspace")
                .disabled(true),
        )
        .into_any_element()
}

pub fn types(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(320.)
        .gap(px(12.))
        .child(
            Input::new("password")
                .input_type(InputType::Password)
                .placeholder("Password")
                .aria_label("Password"),
        )
        .child(
            Input::new("seats")
                .input_type(InputType::Number)
                .placeholder("Seats")
                .aria_label("Seats")
                .min(1.),
        )
        .child(
            Input::new("attachment")
                .input_type(InputType::File)
                .aria_label("Attachment"),
        )
        .into_any_element()
}

pub fn with_button(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(px(8.))
        .w(px(384.))
        .max_w_full()
        .child(
            Input::new("email")
                .input_type(InputType::Email)
                .placeholder("you@company.com")
                .aria_label("Email")
                .flex_1(),
        )
        .child(Button::new("subscribe").text("Subscribe").flex_shrink_0())
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let input_type = match props["type"].as_str() {
        Some("email") => InputType::Email,
        Some("password") => InputType::Password,
        Some("number") => InputType::Number,
        Some("file") => InputType::File,
        _ => InputType::Text,
    };
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };
    let placeholder = props["placeholder"].as_str().unwrap_or("Type something");

    column(320.)
        .child(
            Input::new("playground")
                .input_type(input_type)
                .size(size)
                .placeholder(placeholder.to_owned())
                .invalid(props["invalid"].as_bool().unwrap_or(false))
                .disabled(props["disabled"].as_bool().unwrap_or(false))
                .read_only(props["readOnly"].as_bool().unwrap_or(false))
                .aria_label("Playground"),
        )
        .into_any_element()
}
