use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "input-copy",
    demos: &[
        ("basic", basic),
        ("with-label", with_label),
        ("button-variant", button_variant),
        ("left-aligned", left_aligned),
        ("disabled", disabled),
        ("copy-callback", copy_callback),
        ("playground", playground),
    ],
};

const COMMAND: &str = "npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz";

fn column() -> Div {
    div().flex().flex_col().w(px(288.)).max_w_full()
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(InputCopy::new("install", COMMAND))
        .into_any_element()
}

pub fn with_label(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(InputCopy::new("install", COMMAND).label("Install command"))
        .into_any_element()
}

pub fn button_variant(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(InputCopy::new("install", COMMAND).variant(InputCopyVariant::Button))
        .into_any_element()
}

pub fn left_aligned(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .gap(px(16.))
        .child(InputCopy::new("icon", COMMAND).align(InputCopyAlign::Left))
        .child(
            InputCopy::new("button", COMMAND)
                .align(InputCopyAlign::Left)
                .variant(InputCopyVariant::Button),
        )
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            InputCopy::new("invite", "ABCD-1234-EFGH")
                .label("Invite code")
                .disabled(true),
        )
        .into_any_element()
}

pub fn copy_callback(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let copies = window.use_keyed_state("copies", cx, |_, _| 0usize);
    let count = *copies.read(cx);
    let times = if count == 1 { "time" } else { "times" };

    column()
        .gap(px(8.))
        .child(
            InputCopy::new("share", "https://ui.zerx.dev/components/input-copy")
                .label("Share link")
                .on_copy(move |_, cx| {
                    copies.update(cx, |count, cx| {
                        *count += 1;
                        cx.notify();
                    })
                }),
        )
        .child(
            text(
                SharedString::from(format!("Copied {count} {times}")),
                TextRole::Caption,
                cx,
            )
            .pl(px(4.))
            .text_color(color(cx.zx().colors().muted_foreground)),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let value = props["value"]
        .as_str()
        .unwrap_or("npm install @zerx-ui/react")
        .to_owned();
    let label = props["label"]
        .as_str()
        .unwrap_or("Install command")
        .to_owned();
    let variant = match props["variant"].as_str() {
        Some("button") => InputCopyVariant::Button,
        _ => InputCopyVariant::Icon,
    };
    let align = match props["align"].as_str() {
        Some("left") => InputCopyAlign::Left,
        _ => InputCopyAlign::Right,
    };
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };

    column()
        .child(
            InputCopy::new("playground", value)
                .label(label)
                .variant(variant)
                .align(align)
                .size(size)
                .disabled(props["disabled"].as_bool().unwrap_or(false)),
        )
        .into_any_element()
}
