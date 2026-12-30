use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "slider",
    demos: &[
        ("compact", compact),
        ("range", range),
        ("steps", steps),
        ("non-uniform-steps", non_uniform_steps),
        ("value-display", value_display),
        ("format", format),
        ("disabled", disabled),
        ("default", default),
        ("scrubber", scrubber),
        ("default-format", default_format),
        ("default-disabled", default_disabled),
        ("playground", playground),
    ],
};

fn narrow(child: impl IntoElement) -> AnyElement {
    div().w(px(288.)).child(child).into_any_element()
}

pub fn compact(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("compact")
            .size(ZxSize::Compact)
            .default_value(25.0),
    )
}

pub fn range(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(Slider::new("range").default_value([25.0, 75.0]))
}

pub fn steps(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let slider = |id: &'static str, step: f64| {
        Slider::new(id)
            .default_value(50.0)
            .step(step)
            .show_steps(true)
    };
    narrow(
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(slider("by-25", 25.0))
            .child(slider("by-10", 10.0)),
    )
}

pub fn non_uniform_steps(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("rating")
            .label("Rating")
            .steps([0.1, 0.5, 0.7, 1.1, 1.3])
            .default_value(0.7)
            .show_steps(true)
            .format_value(|value| format!("{value} A")),
    )
}

pub fn value_display(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(
                Slider::new("left")
                    .label("Volume")
                    .value_position(SliderValuePosition::Left)
                    .default_value(40.0),
            )
            .child(
                Slider::new("right")
                    .label("Volume")
                    .value_position(SliderValuePosition::Right)
                    .default_value(60.0),
            )
            .child(
                Slider::new("tooltip")
                    .value_position(SliderValuePosition::Tooltip)
                    .default_value(50.0),
            ),
    )
}

pub fn format(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("opacity")
            .size(ZxSize::Compact)
            .label("Opacity")
            .default_value(75.0)
            .format_value(|value| format!("{value}%")),
    )
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("disabled")
            .size(ZxSize::Compact)
            .default_value(50.0)
            .disabled(true),
    )
}

pub fn default(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("roundness")
            .size(ZxSize::Default)
            .label("Roundness")
            .max(4.0)
            .default_value(2.0),
    )
}

pub fn scrubber(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("volume")
            .size(ZxSize::Default)
            .variant(SliderVariant::Scrubber)
            .label("Volume")
            .default_value(50.0)
            .format_value(|value| format!("{value}%")),
    )
}

pub fn default_format(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const LEVELS: [&str; 5] = ["Off", "Low", "Medium", "High", "Ultra"];
    narrow(
        Slider::new("quality")
            .size(ZxSize::Default)
            .label("Quality")
            .max(4.0)
            .default_value(2.0)
            .format_value(|value| {
                LEVELS
                    .get(value as usize)
                    .map_or_else(|| value.to_string(), |level| (*level).to_owned())
            }),
    )
}

pub fn default_disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    narrow(
        Slider::new("locked")
            .size(ZxSize::Default)
            .label("Roundness")
            .max(4.0)
            .value(2.0)
            .disabled(true),
    )
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    // 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。
    let position = match props["valuePosition"].as_str() {
        Some("right") => Some(SliderValuePosition::Right),
        Some("top") => Some(SliderValuePosition::Top),
        Some("bottom") => Some(SliderValuePosition::Bottom),
        Some("tooltip") => Some(SliderValuePosition::Tooltip),
        _ => None,
    };
    let mut slider = Slider::new("playground")
        .default_value(50.0)
        .disabled(props["disabled"].as_bool().unwrap_or(false))
        .show_steps((props["showSteps"] == true).then_some(true))
        .show_value((props["showValue"] == false).then_some(false))
        .value_position(position);
    if props["variant"] == "scrubber" {
        slider = slider.variant(SliderVariant::Scrubber);
    }
    if let Some(label) = props["label"].as_str().filter(|label| !label.is_empty()) {
        slider = slider.label(label.to_owned());
    }
    if let Some(step) = props["step"].as_f64().filter(|step| *step > 0.0) {
        slider = slider.step(step);
    }
    narrow(slider)
}
