use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "button",
    demos: &[
        ("variants", variants),
        ("icons", icons),
        ("shortcut", shortcut),
        ("loading", loading),
        ("playground", playground),
    ],
};

pub fn variants(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const VARIANTS: [(ButtonVariant, &str); 5] = [
        (ButtonVariant::Primary, "Primary"),
        (ButtonVariant::Secondary, "Secondary"),
        (ButtonVariant::Tertiary, "Tertiary"),
        (ButtonVariant::Ghost, "Ghost"),
        (ButtonVariant::Destructive, "Delete"),
    ];
    let button = |(variant, label): (ButtonVariant, &'static str), group: &'static str| {
        Button::new((group, variant as usize))
            .variant(variant)
            .text(label)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(32.))
        .child(
            div()
                .flex()
                .gap_2()
                .children(VARIANTS.map(|v| button(v, "inline"))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(VARIANTS.map(|v| button(v, "full").w_full())),
        )
        .into_any_element()
}

pub fn icons(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(Button::new("add").text("Add item").leading_icon(Glyph::Plus))
        .child(
            Button::new("continue")
                .variant(ButtonVariant::Secondary)
                .text("Continue")
                .trailing_icon(Glyph::ArrowRight),
        )
        .child(
            Button::new("filter")
                .variant(ButtonVariant::Tertiary)
                .text("Filter")
                .leading_icon(Glyph::Search)
                .trailing_icon(Glyph::ArrowRight),
        )
        .into_any_element()
}

pub fn shortcut(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(Button::new("insert").text("Insert").shortcut("⌘↵"))
        .child(
            Button::new("find")
                .variant(ButtonVariant::Secondary)
                .text("Find")
                .shortcut("⌘K"),
        )
        .child(
            Button::new("save")
                .variant(ButtonVariant::Tertiary)
                .text("Save")
                .shortcut(["Ctrl", "S"]),
        )
        .into_any_element()
}

pub fn loading(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let publishing = window.use_keyed_state("publishing", cx, |_, _| false);

    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(
            Button::new("publish")
                .text("Publish")
                .loading(*publishing.read(cx))
                .on_click(move |_, _, cx| {
                    let publishing = publishing.clone();
                    publishing.update(cx, |value, cx| {
                        *value = true;
                        cx.notify();
                    });
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        publishing.update(cx, |value, cx| {
                            *value = false;
                            cx.notify();
                        });
                    })
                    .detach();
                }),
        )
        .child(
            Button::new("sync")
                .variant(ButtonVariant::Secondary)
                .text("Syncing")
                .leading_icon(Glyph::Custom(&[
                    "M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4",
                ]))
                .loading(true),
        )
        .child(
            Button::new("unavailable")
                .text("Unavailable")
                .disabled(true),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let variant = match props["variant"].as_str() {
        Some("secondary") => ButtonVariant::Secondary,
        Some("tertiary") => ButtonVariant::Tertiary,
        Some("ghost") => ButtonVariant::Ghost,
        Some("destructive") => ButtonVariant::Destructive,
        _ => ButtonVariant::Primary,
    };
    let icon_only = props["iconOnly"].as_bool().unwrap_or(false);
    let size = match (props["size"].as_str(), icon_only) {
        (Some("compact"), false) => ButtonSize::Compact,
        (Some("compact"), true) => ButtonSize::IconCompact,
        (_, false) => ButtonSize::Default,
        (_, true) => ButtonSize::Icon,
    };
    let label = SharedString::from(props["label"].as_str().unwrap_or("Get started").to_owned());
    let trailing = props["trailing"].as_str().unwrap_or("none");

    Button::new("playground")
        .variant(variant)
        .size(size)
        .loading(props["loading"].as_bool().unwrap_or(false))
        .active(props["active"].as_bool().unwrap_or(false))
        .disabled(props["disabled"].as_bool().unwrap_or(false))
        .map(|button| {
            if icon_only {
                button.label(label).child(glyph(Glyph::Plus))
            } else {
                button.text(label)
            }
        })
        .when(props["leadingIcon"].as_bool().unwrap_or(false), |button| {
            button.leading_icon(Glyph::Plus)
        })
        .when(trailing == "icon", |button| {
            button.trailing_icon(Glyph::ArrowRight)
        })
        .when(trailing == "shortcut", |button| button.shortcut("⌘↵"))
        .into_any_element()
}
