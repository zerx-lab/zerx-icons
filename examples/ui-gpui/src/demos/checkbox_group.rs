use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "checkbox-group",
    demos: &[("basic", basic), ("playground", playground)],
};

fn channels() -> CheckboxGroup {
    CheckboxGroup::new("channels")
        .aria_label("Notification channels")
        .default_value(["email"])
        .child(CheckboxItem::new("email").label("Email"))
        .child(CheckboxItem::new("push").label("Push"))
        .child(CheckboxItem::new("sms").label("SMS"))
        .child(CheckboxItem::new("in-app").label("In-app"))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    channels().into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = (props["size"] == "compact").then_some(ZxSize::Compact);
    channels().size(size).into_any_element()
}
