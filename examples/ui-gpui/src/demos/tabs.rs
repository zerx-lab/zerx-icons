use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "tabs",
    demos: &[
        ("basic", basic),
        ("with-icons", with_icons),
        ("active-label", active_label),
        ("playground", playground),
    ],
};

const VIEWS: [(&str, &str, &[&str]); 4] = [
    (
        "overview",
        "Overview",
        &["M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"],
    ),
    (
        "activity",
        "Activity",
        &["M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0zM12 8v4l3 2"],
    ),
    (
        "starred",
        "Starred",
        &["M12 4l2.4 5 5.4.7-4 3.8 1 5.4-4.8-2.6-4.8 2.6 1-5.4-4-3.8 5.4-.7z"],
    ),
    (
        "members",
        "Members",
        &[
            "M12 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM3.5 19a5.5 5.5 0 0 1 11 0M16 5.2a3 3 0 0 1 0 5.6M17 13.8a5.5 5.5 0 0 1 3.5 5.2",
        ],
    ),
];

/// 列表加四个面板;`icons` 决定标签带不带图标。
fn views(id: &'static str, icons: bool, size: Option<ZxSize>, cx: &App) -> Tabs {
    let muted = color(cx.zx().colors().muted_foreground);
    let list = TabsList::new()
        .aria_label("Workspace views")
        .children(VIEWS.map(|(value, label, paths)| {
            let item = TabsItem::new(value).label(label);
            if icons {
                item.icon(glyph(Glyph::Custom(paths)))
            } else {
                item
            }
        }));
    Tabs::new(id)
        .default_value("overview")
        .size(size)
        .gap(px(16.))
        .max_w_full()
        .child(list)
        .children(VIEWS.map(|(value, label, _)| {
            TabsPanel::new(value).child(
                div()
                    .px(px(12.))
                    .zx_text(TextRole::Body, resolve_size(None, cx))
                    .text_color(muted)
                    .child(format!("Showing the {label} panel.")),
            )
        }))
}

pub fn basic(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    views("basic", false, None, cx).into_any_element()
}

pub fn with_icons(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    views("with-icons", true, None, cx).into_any_element()
}

pub fn active_label(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    views("active-label", true, None, cx)
        .active_label(true)
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let size = (props["size"] == "compact").then_some(ZxSize::Compact);
    views("playground", true, size, cx)
        .active_label(props["activeLabel"].as_bool().unwrap_or(false))
        .into_any_element()
}
