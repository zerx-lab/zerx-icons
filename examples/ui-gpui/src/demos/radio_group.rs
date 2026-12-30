use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "radio-group",
    demos: &[("basic", basic), ("playground", playground)],
};

fn digest() -> RadioGroup {
    RadioGroup::new("digest")
        .aria_label("Digest frequency")
        .default_value("daily")
        .child(RadioItem::new("daily").label("Daily"))
        .child(RadioItem::new("weekly").label("Weekly"))
        .child(RadioItem::new("monthly").label("Monthly"))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    digest().into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = (props["size"] == "compact").then_some(ZxSize::Compact);
    digest().size(size).into_any_element()
}
