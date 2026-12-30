use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "switch",
    demos: &[
        ("basic", basic),
        ("disabled", disabled),
        ("playground", playground),
    ],
};

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Switch::new("sync")
        .label("Sync in background")
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Switch::new("beta")
        .label("Beta features")
        .disabled(true)
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let label = props["label"].as_str().unwrap_or("Sync in background");
    Switch::new("playground")
        .label(label.to_owned())
        .disabled(props["disabled"].as_bool().unwrap_or(false))
        .into_any_element()
}
