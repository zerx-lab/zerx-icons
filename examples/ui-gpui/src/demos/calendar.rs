use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "calendar",
    demos: &[
        ("single", single),
        ("range", range),
        ("stacked", stacked),
        ("booked", booked),
        ("available", available),
        ("cell-size", cell_size),
        ("week-numbers", week_numbers),
        ("playground", playground),
    ],
};

pub fn single(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Calendar::new("single")
        .default_value(CalendarValue::Day(Date::today()))
        .into_any_element()
}

pub fn range(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today();
    Calendar::new("range")
        .mode(CalendarMode::Range)
        .number_of_months(2)
        .default_value(CalendarValue::Range(DateRange::new(
            today.add_days(2),
            today.add_days(8),
        )))
        .into_any_element()
}

pub fn stacked(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .id("stacked-scroll")
        .h(px(520.))
        .overflow_y_scroll()
        .child(
            Calendar::new("stacked")
                .mode(CalendarMode::Range)
                .number_of_months(2)
                .orientation(CalendarOrientation::Vertical),
        )
        .into_any_element()
}

/// 今天起第几天已订。
fn booked_days(today: Date) -> Vec<Date> {
    [4, 5, 6, 12, 19, 20]
        .into_iter()
        .map(|offset| today.add_days(offset))
        .collect()
}

pub fn booked(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today();
    Calendar::new("booked")
        .mode(CalendarMode::Range)
        .booked(booked_days(today))
        .disabled(DateMatcher::Before(today))
        .into_any_element()
}

pub fn available(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Calendar::new("available")
        .available(DateMatcher::weekdays(1..=5))
        .into_any_element()
}

/// 任意日期的固定假房价。
fn price(date: Date) -> Option<DayDetail> {
    let seed = date.year() as u64 * 400 + (date.month() as u64 - 1) * 32 + date.day() as u64;
    let hash = (seed * 2_654_435_761) % (1 << 32);
    let value = 99 + ((hash >> 8) % 10) * 10;
    let tone = if value <= 119 {
        DayTone::Success
    } else {
        DayTone::Muted
    };
    Some(DayDetail::new(format!("${value}"), tone))
}

pub fn cell_size(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Calendar::new("cell-size")
        .cell_size(px(56.))
        .day_detail(price)
        .into_any_element()
}

pub fn week_numbers(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Calendar::new("week-numbers")
        .show_week_number(true)
        .week_starts_on(1)
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today();
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let mode = if props["mode"] == "single" {
        CalendarMode::Single
    } else {
        CalendarMode::Range
    };
    let orientation = match props["orientation"].as_str() {
        Some("horizontal") => CalendarOrientation::Horizontal,
        Some("vertical") => CalendarOrientation::Vertical,
        _ => CalendarOrientation::Auto,
    };
    let cell = props["cellSize"]
        .as_str()
        .and_then(|size| size.parse::<f32>().ok());
    let week_start = props["weekStartsOn"]
        .as_str()
        .and_then(|day| day.parse::<u8>().ok());
    let id = if mode == CalendarMode::Single {
        "playground-single"
    } else {
        "playground-range"
    };
    let calendar = Calendar::new(id)
        .mode(mode)
        .number_of_months(if props["numberOfMonths"] == "1" { 1 } else { 2 })
        .orientation(orientation)
        .cell_size(cell.map(px))
        .show_week_number(flag("showWeekNumber", false))
        .show_outside_days(flag("showOutsideDays", true))
        .fill(flag("fill", false))
        .required(flag("required", false))
        .week_starts_on(week_start);
    match props["days"].as_str() {
        Some("booked") => calendar
            .booked(booked_days(today))
            .disabled(DateMatcher::Before(today)),
        Some("weekdays") => calendar.available(DateMatcher::weekdays(1..=5)),
        _ => calendar,
    }
    .into_any_element()
}
