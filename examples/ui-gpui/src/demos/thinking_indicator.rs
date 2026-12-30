use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "thinking-indicator",
    demos: &[("basic", basic), ("playground", playground)],
};

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ThinkingIndicator::new("thinking").into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ThinkingIndicator::new("thinking")
        .show_icon(props["showIcon"].as_bool().unwrap_or(true))
        .into_any_element()
}
