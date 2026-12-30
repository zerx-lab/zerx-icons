use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "checkbox",
    demos: &[
        ("basic", basic),
        ("with-description", with_description),
        ("invalid-and-disabled", invalid_and_disabled),
        ("playground", playground),
    ],
};

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Field::new("field")
        .orientation(FieldOrientation::Horizontal)
        .w_auto()
        .child(Checkbox::new("remember"))
        .child(FieldLabel::new("Remember this device").html_for("remember"))
        .into_any_element()
}

pub fn with_description(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Field::new("field")
        .orientation(FieldOrientation::Horizontal)
        .w(px(320.))
        .child(Checkbox::new("digest").default_checked(true))
        .content(
            FieldContent::new()
                .child(FieldLabel::new("Weekly digest").html_for("digest"))
                .child(FieldDescription::new("A short summary every Monday.")),
        )
        .into_any_element()
}

pub fn invalid_and_disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w(px(320.))
        .child(
            Field::new("rules-field")
                .orientation(FieldOrientation::Horizontal)
                .invalid(true)
                .child(Checkbox::new("rules").invalid(true))
                .content(
                    FieldContent::new()
                        .child(FieldLabel::new("I accept the community rules").html_for("rules"))
                        .child(FieldError::new(["Accept the rules to continue"])),
                ),
        )
        .child(
            Field::new("required-field")
                .orientation(FieldOrientation::Horizontal)
                .child(
                    Checkbox::new("required")
                        .default_checked(true)
                        .disabled(true),
                )
                .child(FieldLabel::new("Required by your workspace").html_for("required")),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let flag = |name: &str| props[name].as_bool().unwrap_or(false);
    Field::new("field")
        .orientation(FieldOrientation::Horizontal)
        .invalid(flag("invalid"))
        .w_auto()
        .child(
            Checkbox::new("playground")
                .indeterminate(flag("indeterminate"))
                .disabled(flag("disabled"))
                .invalid(flag("invalid")),
        )
        .child(FieldLabel::new("Remember this device").html_for("playground"))
        .into_any_element()
}
