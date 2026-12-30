use brayer::ui::{Document, NodeId};
use serde_json::Value;
use zerx_ui_brayer::{
	CalendarMode, CalendarOrientation, DateMatcher, DatePicker, DatePickerVariant, DatePreset,
	HourCycle, Time, TimeRange,
	date::{self, Date},
	date_picker::weekend_range,
	theme::Size,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "date-picker",
	demos: &[
		("date", date),
		("range-presets", range_presets),
		("event-time", event_time),
		("single-time", single_time),
		("booked-days", booked_days),
		("playground", playground),
	],
};

fn meeting() -> TimeRange {
	TimeRange::new(Time::constant(11, 0, 0, 0), Time::constant(12, 45, 0, 0))
}

fn shortcuts(today: Date) -> [DatePreset; 4] {
	let days = |label, count: i32| DatePreset::new(label, today, date::add_days(today, count - 1));
	let (from, to) = weekend_range(today);
	[
		days("Next 7 days", 7),
		days("Next 14 days", 14),
		days("Next 30 days", 30),
		DatePreset::new("This weekend", from, to),
	]
}

fn date(doc: &mut Document, parent: NodeId, _props: &Value) {
	DatePicker::new().aria_label("Due date").mount(doc, parent);
}

fn range_presets(doc: &mut Document, parent: NodeId, _props: &Value) {
	DatePicker::new()
		.mode(CalendarMode::Range)
		.aria_label("Report period")
		.presets(shortcuts(date::today()))
		.mount(doc, parent);
}

fn event_time(doc: &mut Document, parent: NodeId, _props: &Value) {
	DatePicker::new()
		.variant(DatePickerVariant::Ghost)
		.aria_label("Event")
		.default_value(date::today())
		.default_time_range(Some(meeting()))
		.mount(doc, parent);
}

fn single_time(doc: &mut Document, parent: NodeId, _props: &Value) {
	DatePicker::new().aria_label("Reminder").step(30).default_time(None).mount(doc, parent);
}

fn booked_days(doc: &mut Document, parent: NodeId, _props: &Value) {
	let today = date::today();
	DatePicker::new()
		.mode(CalendarMode::Range)
		.aria_label("Stay")
		.placeholder("Check in → check out")
		.booked([3, 4, 5, 11, 12].map(|offset| date::add_days(today, offset)).to_vec())
		.disabled_days(DateMatcher::Before(today))
		.mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag =
		|name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let today = date::today();
	let range = text("mode") == Some("range");
	let mut picker = DatePicker::new()
		.variant(match text("variant") {
			Some("outline") => DatePickerVariant::Outline,
			_ => DatePickerVariant::Ghost,
		})
		.mode(if range { CalendarMode::Range } else { CalendarMode::Single })
		.step(text("step").and_then(|v| v.parse().ok()).unwrap_or(15))
		.number_of_months(if range && text("numberOfMonths") != Some("1") { 2 } else { 1 })
		.orientation(match text("orientation") {
			Some("horizontal") => CalendarOrientation::Horizontal,
			Some("vertical") => CalendarOrientation::Vertical,
			_ => CalendarOrientation::Auto,
		})
		.show_week_number(flag("showWeekNumber", false))
		.clearable(flag("clearable", true))
		.typeable(flag("typeable", false))
		.fit_label(flag("fitLabel", false))
		.disabled(flag("disabled", false));
	picker = match text("time") {
		Some("none") => picker,
		Some("time") => picker.default_time(Some(Time::constant(11, 0, 0, 0))),
		_ => picker.default_time_range(Some(meeting())),
	};
	picker = match text("hourCycle") {
		Some("12") => picker.hour_cycle(HourCycle::H12),
		Some("24") => picker.hour_cycle(HourCycle::H24),
		_ => picker,
	};
	picker = match text("size") {
		Some("default") => picker.size(Size::Default),
		Some("compact") => picker.size(Size::Compact),
		_ => picker,
	};
	if flag("presets", false) {
		picker = picker.presets(shortcuts(today));
	}
	if text("days") == Some("booked") {
		picker = picker
			.booked([4, 5, 6, 12, 19, 20].map(|offset| date::add_days(today, offset)).to_vec())
			.disabled_days(DateMatcher::Before(today));
	}
	if let Some(placeholder) = text("placeholder").filter(|v| !v.is_empty()) {
		picker = picker.placeholder(placeholder);
	}
	picker.mount(doc, parent);
}
