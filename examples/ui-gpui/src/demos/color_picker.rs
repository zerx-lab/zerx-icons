use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "color-picker",
    demos: &[
        ("basic", basic),
        ("popover", popover),
        ("swatches", swatches),
        ("oklch", oklch),
        ("controlled", controlled),
        ("removable", removable),
        ("playground", playground),
    ],
};

const SWATCHES: [&str; 7] = [
    "#000000",
    "#FFFFFF",
    "#FF3B30",
    "#F0F0F0",
    "#E5E5E5",
    "#D0D0D0",
    "rgba(0,0,0,0.5)",
];

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ColorPicker::new("basic")
        .default_value("#6B97FF")
        .into_any_element()
}

pub fn popover(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ColorPickerPopover::new("popover")
        .default_value("#6B97FF")
        .trigger_label("Fill")
        .into_any_element()
}

pub fn swatches(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ColorPicker::new("swatches")
        .default_value("#6B97FF")
        .swatches(SWATCHES)
        .into_any_element()
}

pub fn oklch(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ColorPicker::new("oklch")
        .default_value("#6B97FF")
        .default_format(ColorFormat::Oklch)
        .into_any_element()
}

pub fn controlled(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("controlled-color", cx, |_, _| {
        SharedString::from("#6B97FF")
    });
    let current = value.read(cx).clone();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(
            ColorPicker::new("controlled")
                .value(current.clone())
                .on_value_change(move |next, _, _, cx| {
                    value.update(cx, |value, cx| {
                        *value = SharedString::from(next.to_owned());
                        cx.notify();
                    })
                }),
        )
        .child(
            div()
                .flex()
                .gap(px(4.))
                .text_size(px(13.))
                .child("Current:")
                .child(div().font_family(MONO).child(current)),
        )
        .into_any_element()
}

pub fn removable(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let color = window.use_keyed_state("removable-color", cx, |_, _| {
        Some(SharedString::from("#6B97FF"))
    });
    let Some(current) = color.read(cx).clone() else {
        return Button::new("add-fill")
            .variant(ButtonVariant::Ghost)
            .border_1()
            .border_dashed()
            .border_color(zerx_ui_gpui::color(cx.zx().colors().border))
            .child("+ Add fill")
            .on_click(move |_, _, cx| {
                color.update(cx, |color, cx| {
                    *color = Some("#6B97FF".into());
                    cx.notify();
                })
            })
            .into_any_element();
    };
    let remove = color.clone();
    ColorPickerPopover::new("removable")
        .value(current)
        .on_value_change(move |next, _, _, cx| {
            color.update(cx, |color, cx| {
                *color = Some(SharedString::from(next.to_owned()));
                cx.notify();
            })
        })
        .trigger_label("Fill")
        .trigger_show_remove(true)
        .on_trigger_remove(move |_, cx| {
            remove.update(cx, |color, cx| {
                *color = None;
                cx.notify();
            })
        })
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let (format, id) = match props["format"].as_str() {
        Some("rgb") => (ColorFormat::Rgb, "playground-rgb"),
        Some("hsl") => (ColorFormat::Hsl, "playground-hsl"),
        Some("oklch") => (ColorFormat::Oklch, "playground-oklch"),
        _ => (ColorFormat::Hex, "playground-hex"),
    };
    let size = match props["size"].as_str() {
        Some("default") => Some(ZxSize::Default),
        Some("compact") => Some(ZxSize::Compact),
        _ => None,
    };
    let swatches: &[&str] = if flag("swatches", false) {
        &SWATCHES
    } else {
        &[]
    };
    let swatches = swatches.iter().map(|&color| ColorSwatchItem::new(color));
    let hide = flag("hideEyedropper", false);
    if !flag("popover", false) {
        return ColorPicker::new(id)
            .default_value("#6B97FF")
            .default_format(format)
            .swatches(swatches)
            .hide_eyedropper(hide)
            .size(size)
            .into_any_element();
    }
    let label = props["triggerLabel"].as_str().unwrap_or("Fill");
    let mut picker = ColorPickerPopover::new(id)
        .default_value("#6B97FF")
        .default_format(format)
        .swatches(swatches)
        .hide_eyedropper(hide)
        .size(size)
        .trigger_label_position(if props["triggerLabelPosition"] == "right" {
            ColorLabelPosition::Right
        } else {
            ColorLabelPosition::Left
        })
        .trigger_show_value(flag("triggerShowValue", true))
        .trigger_show_remove(flag("triggerShowRemove", false));
    if !label.is_empty() {
        picker = picker.trigger_label(SharedString::from(label.to_owned()));
    }
    picker.into_any_element()
}
