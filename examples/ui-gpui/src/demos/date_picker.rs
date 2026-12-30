use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "date-picker",
    demos: &[
        ("date", date),
        ("range-presets", range_presets),
        ("event-time", event_time),
        ("single-time", single_time),
        ("booked-days", booked_days),
        ("playground", playground),
    ],
};

pub fn date(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    DatePicker::new("date")
        .aria_label("Due date")
        .into_any_element()
}

fn presets(today: Date) -> Vec<DatePreset> {
    let weekend = weekend_range(today);
    vec![
        DatePreset::new("Next 7 days", today, today.add_days(6)),
        DatePreset::new("Next 14 days", today, today.add_days(13)),
        DatePreset::new("Next 30 days", today, today.add_days(29)),
        DatePreset::new("This weekend", weekend.from, weekend.to.unwrap_or(weekend.from)),
    ]
}

pub fn range_presets(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    DatePicker::new("range-presets")
        .mode(CalendarMode::Range)
        .aria_label("Report period")
        .presets(presets(Date::today()))
        .into_any_element()
}

pub fn event_time(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    DatePicker::new("event-time")
        .variant(DatePickerVariant::Ghost)
        .aria_label("Event")
        .default_value(CalendarValue::Day(Date::today()))
        .default_time_range(Time::new(11, 0).zip(Time::new(12, 45)).map(|(start, end)| TimeRange { start, end }))
        .into_any_element()
}

pub fn single_time(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    DatePicker::new("single-time")
        .aria_label("Reminder")
        .step(30)
        .default_time(None)
        .into_any_element()
}

pub fn booked_days(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today();
    DatePicker::new("booked-days")
        .mode(CalendarMode::Range)
        .aria_label("Stay")
        .placeholder("Check in → check out")
        .booked(
            [3, 4, 5, 11, 12]
                .into_iter()
                .map(|offset| today.add_days(offset))
                .collect::<Vec<_>>(),
        )
        .disabled_days(DateMatcher::Before(today))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today();
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let range = props["mode"] == "range";
    let time = props["time"].as_str().unwrap_or("timeRange");
    // 时间框由初始属性决定,换一种就换一个实例。
    let id = match (range, time) {
        (true, "time") => "playground-range-time",
        (true, "none") => "playground-range",
        (true, _) => "playground-range-span",
        (false, "time") => "playground-single-time",
        (false, "none") => "playground-single",
        (false, _) => "playground-single-span",
    };
    let mut picker = DatePicker::new(id)
        .variant(if props["variant"] == "outline" {
            DatePickerVariant::Outline
        } else {
            DatePickerVariant::Ghost
        })
        .mode(if range {
            CalendarMode::Range
        } else {
            CalendarMode::Single
        })
        .step(
            props["step"]
                .as_str()
                .and_then(|step| step.parse().ok())
                .unwrap_or(15),
        )
        .hour_cycle(match props["hourCycle"].as_str() {
            Some("12") => Some(HourCycle::H12),
            Some("24") => Some(HourCycle::H24),
            _ => None,
        })
        .number_of_months(if range && props["numberOfMonths"] != "1" {
            2
        } else {
            1
        })
        .orientation(match props["orientation"].as_str() {
            Some("horizontal") => CalendarOrientation::Horizontal,
            Some("vertical") => CalendarOrientation::Vertical,
            _ => CalendarOrientation::Auto,
        })
        .show_week_number(flag("showWeekNumber", false))
        .size(match props["size"].as_str() {
            Some("default") => Some(ZxSize::Default),
            Some("compact") => Some(ZxSize::Compact),
            _ => None,
        })
        .clearable(flag("clearable", true))
        .typeable(flag("typeable", false))
        .fit_label(flag("fitLabel", false))
        .disabled(flag("disabled", false));
    if time == "time" {
        picker = picker.default_time(Time::new(11, 0));
    }
    if time == "timeRange" {
        picker = picker.default_time_range(
            Time::new(11, 0)
                .zip(Time::new(12, 45))
                .map(|(start, end)| TimeRange { start, end }),
        );
    }
    if flag("presets", false) {
        picker = picker.presets(presets(today));
    }
    if props["days"] == "booked" {
        picker = picker
            .booked(
                [4, 5, 6, 12, 19, 20]
                    .into_iter()
                    .map(|offset| today.add_days(offset))
                    .collect::<Vec<_>>(),
            )
            .disabled_days(DateMatcher::Before(today));
    }
    if let Some(placeholder) = props["placeholder"].as_str().filter(|p| !p.is_empty()) {
        picker = picker.placeholder(SharedString::from(placeholder.to_owned()));
    }
    picker.into_any_element()
}
