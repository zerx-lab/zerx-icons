use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "badge",
    demos: &[
        ("solid", solid),
        ("dot", dot),
        ("ghost", ghost),
        ("colors", colors),
        ("playground", playground),
    ],
};

const BADGES: [(BadgeColor, &str); 5] = [
    (BadgeColor::Violet, "Design"),
    (BadgeColor::Amber, "Research"),
    (BadgeColor::Green, "Stable"),
    (BadgeColor::Blue, "Docs"),
    (BadgeColor::Rose, "Urgent"),
];

pub fn solid(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .children(BADGES.map(|(color, label)| Badge::new(label).color(color)))
        .into_any_element()
}

pub fn dot(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .children(BADGES.map(|(color, label)| {
            Badge::new(label)
                .variant(BadgeVariant::Dot)
                .color(color)
        }))
        .into_any_element()
}

pub fn ghost(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    const RUNS: [(BadgeColor, &str); 4] = [
        (BadgeColor::Green, "Passed"),
        (BadgeColor::Blue, "Running"),
        (BadgeColor::Gray, "Queued"),
        (BadgeColor::Red, "Broken"),
    ];

    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(16.))
        .text_color(color(cx.zx().colors().muted_foreground))
        .children(RUNS.map(|(color, label)| {
            Badge::new(label)
                .variant(BadgeVariant::Ghost)
                .color(color)
        }))
        .into_any_element()
}

pub fn colors(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let title = |name: &str| {
        let mut chars = name.chars();
        let first = chars.next().map(|first| first.to_ascii_uppercase());
        SharedString::from(first.into_iter().chain(chars).collect::<String>())
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .max_w(px(560.))
        .children([BadgeVariant::Solid, BadgeVariant::Dot].map(|variant| {
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(8.))
                .children(BadgeColor::ALL.map(|color| {
                    Badge::new(title(color.name()))
                        .variant(variant)
                        .color(color)
                }))
        }))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let variant = match props["variant"].as_str() {
        Some("dot") => BadgeVariant::Dot,
        Some("ghost") => BadgeVariant::Ghost,
        _ => BadgeVariant::Solid,
    };
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };
    let color = BadgeColor::ALL
        .into_iter()
        .find(|color| props["color"].as_str() == Some(color.name()))
        .unwrap_or_default();
    let label = SharedString::from(props["label"].as_str().unwrap_or("Badge").to_owned());

    Badge::new(label)
        .variant(variant)
        .size(size)
        .color(color)
        .into_any_element()
}
