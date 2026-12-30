use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "tooltip",
    demos: &[
        ("basic", basic),
        ("placement", placement),
        ("rich-content", rich_content),
        ("keyboard-shortcut", keyboard_shortcut),
        ("group", group),
        ("vertical-group", vertical_group),
        ("follow-cursor", follow_cursor),
        ("delay", delay),
        ("playground", playground),
    ],
};

fn button(text: &'static str, variant: ButtonVariant) -> Button {
    Button::new(text).variant(variant).text(text)
}

/// 带说明的图标按钮,`paths` 是 24 网格里的描边路径。
fn tool(label: &'static str, paths: &'static [&'static str]) -> Tooltip {
    Tooltip::new(label).content(label).child(
        Button::new(label)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .label(label)
            .child(glyph(Glyph::Custom(paths))),
    )
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Tooltip::new("basic")
        .content("Save your changes")
        .child(button("Save", ButtonVariant::Secondary))
        .into_any_element()
}

pub fn placement(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let sides = [
        (Side::Top, "top", "Top"),
        (Side::Right, "right", "Right"),
        (Side::Bottom, "bottom", "Bottom"),
        (Side::Left, "left", "Left"),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .children(sides.map(|(side, name, label)| {
            Tooltip::new(name)
                .content(format!("On the {name}"))
                .side(side)
                .child(button(label, ButtonVariant::Tertiary))
        }))
        .into_any_element()
}

pub fn rich_content(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Tooltip::new("rich")
        .content(TooltipContent::element(|_, cx| {
            let muted = color(cx.zx().colors().muted_foreground);
            div()
                .flex()
                .flex_col()
                .child(div().zx_weight(Weight::Semibold).child("Sync paused"))
                .child(
                    div()
                        .text_color(muted)
                        .child("Resumes when you are back online."),
                )
        }))
        .child(button("Status", ButtonVariant::Secondary))
        .into_any_element()
}

pub fn keyboard_shortcut(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(px(8.))
        .child(
            Tooltip::new("search")
                .content("Search")
                .shortcut("mod+k")
                .child(button("Search", ButtonVariant::Secondary)),
        )
        .child(
            Tooltip::new("open")
                .content("Open file")
                .shortcut("⇧⌘O")
                .child(button("Open", ButtonVariant::Secondary)),
        )
        .into_any_element()
}

pub fn group(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let tools = [
        ("Copy", &["M9 9h11v11H9zM5 15H4V4h11v1"]),
        (
            "Edit",
            &["M5 15L15.5 4.5a2.1 2.1 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
        ),
        (
            "Search",
            &["M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20"],
        ),
        ("Delete", &["M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14"]),
    ];
    TooltipGroup::new("group")
        .flex()
        .gap(px(4.))
        .children(tools.map(|(label, paths)| tool(label, paths)))
        .into_any_element()
}

pub fn vertical_group(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let tools = [
        ("Select", &["M6 3l12 9-6 1-3 6z"]),
        (
            "Draw",
            &["M5 15L15.5 4.5a2.1 2.1 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
        ),
        ("Rectangle", &["M5 5h14v14H5z"]),
        ("Ellipse", &["M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"]),
    ];
    TooltipGroup::new("vertical")
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(tools.map(|(label, paths)| tool(label, paths).side(Side::Right)))
        .into_any_element()
}

pub fn follow_cursor(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(32.))
        .child(
            Tooltip::new("wide")
                .content("Follows along x")
                .follow_cursor(Axis::Horizontal)
                .child(
                    button("Wide area", ButtonVariant::Tertiary)
                        .w(px(280.))
                        .h(px(64.)),
                ),
        )
        .child(
            Tooltip::new("tall")
                .content("Follows along y")
                .side(Side::Right)
                .follow_cursor(Axis::Vertical)
                .child(
                    button("Tall area", ButtonVariant::Tertiary)
                        .w(px(96.))
                        .h(px(180.)),
                ),
        )
        .into_any_element()
}

pub fn delay(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let delays = [
        ("No delay", "Opens at once", 0),
        ("500ms", "Opens after half a second", 500),
    ];
    div()
        .flex()
        .gap(px(8.))
        .children(delays.map(|(label, content, millis)| {
            Tooltip::new(label)
                .content(content)
                .delay_duration(Duration::from_millis(millis))
                .child(button(label, ButtonVariant::Secondary))
        }))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let text = |key: &str, default: &str| props[key].as_str().unwrap_or(default).to_owned();
    let number = |key: &str, default: f64| props[key].as_f64().unwrap_or(default).max(0.);
    let side = match props["side"].as_str() {
        Some("right") => Side::Right,
        Some("bottom") => Side::Bottom,
        Some("left") => Side::Left,
        _ => Side::Top,
    };
    let follow = match props["followCursor"].as_str() {
        Some("x") => Some(Axis::Horizontal),
        Some("y") => Some(Axis::Vertical),
        _ => None,
    };

    Tooltip::new("playground")
        .content(text("content", "Save your changes"))
        .shortcut(text("shortcut", ""))
        .side(side)
        .side_offset(px(number("sideOffset", 8.) as f32))
        .delay_duration(Duration::from_millis(number("delayDuration", 200.) as u64))
        .hoverable(props["hoverable"].as_bool().unwrap_or(true))
        .when_some(follow, Tooltip::follow_cursor)
        .child(button("Hover me", ButtonVariant::Secondary))
        .into_any_element()
}
