use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "number-field",
    demos: &[
        ("basic", basic),
        ("with-field", with_field),
        ("scrub-label", scrub_label),
        ("format", format),
        ("min-max-step", min_max_step),
        ("states", states),
        ("playground", playground),
    ],
};

fn column() -> Div {
    div().flex().flex_col().w(px(176.))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            NumberField::new("seats")
                .default_value(3.)
                .min(1.)
                .aria_label("Seats"),
        )
        .into_any_element()
}

pub fn with_field(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Field::new("field")
                .child(FieldLabel::new("Seats").html_for("seats"))
                .child(
                    NumberField::new("seats")
                        .default_value(5.)
                        .min(1.)
                        .max(50.),
                )
                .child(FieldDescription::new("One seat per person who edits.")),
        )
        .into_any_element()
}

pub fn scrub_label(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let hint = text(
        "Drag the label sideways to change the value, one step every 4px. Hold Shift for steps of ten, Alt for tenths.",
        TextRole::Body,
        cx,
    )
    .max_w(px(320.))
    .text_center()
    .text_color(color(cx.zx().colors().muted_foreground));

    div()
        .max_w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(16.))
        .child(hint)
        .child(
            column().child(
                NumberField::new("duration")
                    .scrub_label("Duration")
                    .default_value(200.)
                    .min(0.)
                    .max(1000.)
                    .step(10.)
                    .format(NumberFormat::Unit("ms")),
            ),
        )
        .into_any_element()
}

pub fn format(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .gap(px(12.))
        .child(
            NumberField::new("price")
                .default_value(24.)
                .min(0.)
                .format(NumberFormat::Currency)
                .aria_label("Price"),
        )
        .child(
            NumberField::new("opacity")
                .default_value(0.25)
                .min(0.)
                .max(1.)
                .format(NumberFormat::Percent)
                .aria_label("Opacity"),
        )
        .child(
            NumberField::new("duration")
                .default_value(200.)
                .min(0.)
                .step(50.)
                .format(NumberFormat::Unit("ms"))
                .aria_label("Duration"),
        )
        .into_any_element()
}

pub fn min_max_step(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let radius = window.use_keyed_state("radius", cx, |_, _| Some(8.0_f64));
    let value = *radius.read(cx);
    let shown = value.map_or_else(|| "empty".to_owned(), |value| value.to_string());

    column()
        .gap(px(8.))
        .child(
            NumberField::new("radius")
                .value(value)
                .min(0.)
                .max(24.)
                .step(2.)
                .aria_label("Corner radius")
                .on_value_change(move |next, _, cx| {
                    radius.update(cx, |radius, cx| {
                        *radius = next;
                        cx.notify();
                    })
                }),
        )
        .child(
            text(
                SharedString::from(format!("Value: {shown}")),
                TextRole::Body,
                cx,
            )
            .text_color(color(cx.zx().colors().muted_foreground)),
        )
        .into_any_element()
}

pub fn states(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .gap(px(12.))
        .child(
            NumberField::new("columns")
                .default_value(4.)
                .disabled(true)
                .aria_label("Columns"),
        )
        .child(
            NumberField::new("rows")
                .default_value(2.)
                .steppers(false)
                .aria_label("Rows"),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = match props["size"].as_str() {
        Some("compact") => ZxSize::Compact,
        _ => ZxSize::Default,
    };
    let number = |key: &str, fallback: f64| props[key].as_f64().unwrap_or(fallback);

    column()
        .child(
            NumberField::new("playground")
                .size(size)
                .default_value(10.)
                .min(number("min", 0.))
                .max(number("max", 100.))
                .step(number("step", 1.))
                .steppers(props["steppers"].as_bool().unwrap_or(true))
                .invalid(props["invalid"].as_bool().unwrap_or(false))
                .disabled(props["disabled"].as_bool().unwrap_or(false))
                .read_only(props["readOnly"].as_bool().unwrap_or(false))
                .aria_label("Value"),
        )
        .into_any_element()
}
