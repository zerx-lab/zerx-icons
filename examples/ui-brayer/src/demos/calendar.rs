use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Calendar, CalendarMode, CalendarOrientation, DateMatcher, DayDetail, DayTone,
	date::{self, Availability, Date},
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "calendar",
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

fn weekdays() -> DateMatcher {
	DateMatcher::DayOfWeek(vec![1, 2, 3, 4, 5])
}

/// 今天起第 4、5、6、12、19、20 天已订,过去的日子不可选。
fn booked_rules(today: Date) -> Availability {
	Availability {
		booked: [4, 5, 6, 12, 19, 20].map(|offset| date::add_days(today, offset)).to_vec().into(),
		disabled: DateMatcher::Before(today).into(),
		..Availability::default()
	}
}

/// 任意日期的一个稳定的假房价。
fn price(date: Date) -> Option<DayDetail> {
	let (year, month, day) = (date.year() as u64, date.month() as u64, date.day() as u64);
	let hash = ((year * 400 + (month - 1) * 32 + day) * 2_654_435_761) % (1 << 32);
	let value = 99 + ((hash >> 8) % 10) * 10;
	let tone = if value <= 119 { DayTone::Success } else { DayTone::Muted };
	Some(DayDetail::new(format!("${value}"), tone))
}

fn single(doc: &mut Document, parent: NodeId, _props: &Value) {
	Calendar::new().default_value(date::today()).mount(doc, parent);
}

fn range(doc: &mut Document, parent: NodeId, _props: &Value) {
	let today = date::today();
	Calendar::new()
		.mode(CalendarMode::Range)
		.number_of_months(2)
		.default_value((date::add_days(today, 2), date::add_days(today, 8)))
		.mount(doc, parent);
}

fn stacked(doc: &mut Document, parent: NodeId, _props: &Value) {
	let scroll = doc.create(Tag::Div);
	doc.set_style(scroll, "height: 520px; overflow-y: auto");
	doc.append(parent, scroll);
	Calendar::new()
		.mode(CalendarMode::Range)
		.number_of_months(2)
		.orientation(CalendarOrientation::Vertical)
		.mount(doc, scroll);
}

fn booked(doc: &mut Document, parent: NodeId, _props: &Value) {
	Calendar::new()
		.mode(CalendarMode::Range)
		.availability(booked_rules(date::today()))
		.mount(doc, parent);
}

fn available(doc: &mut Document, parent: NodeId, _props: &Value) {
	Calendar::new().available(weekdays()).mount(doc, parent);
}

fn cell_size(doc: &mut Document, parent: NodeId, _props: &Value) {
	Calendar::new().cell_size(56.0).day_detail(price).mount(doc, parent);
}

fn week_numbers(doc: &mut Document, parent: NodeId, _props: &Value) {
	Calendar::new().show_week_number(true).week_starts_on(1).mount(doc, parent);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag =
		|name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let mut calendar = Calendar::new()
		.mode(match text("mode") {
			Some("single") => CalendarMode::Single,
			_ => CalendarMode::Range,
		})
		.number_of_months(if text("numberOfMonths") == Some("1") { 1 } else { 2 })
		.orientation(match text("orientation") {
			Some("horizontal") => CalendarOrientation::Horizontal,
			Some("vertical") => CalendarOrientation::Vertical,
			_ => CalendarOrientation::Auto,
		})
		.show_week_number(flag("showWeekNumber", false))
		.show_outside_days(flag("showOutsideDays", true))
		.fill(flag("fill", false))
		.required(flag("required", false));
	if let Some(cell) = text("cellSize").and_then(|v| v.parse().ok()) {
		calendar = calendar.cell_size(cell);
	}
	if let Some(day) = text("weekStartsOn").and_then(|v| v.parse().ok()) {
		calendar = calendar.week_starts_on(day);
	}
	calendar = match text("days") {
		Some("booked") => calendar.availability(booked_rules(date::today())),
		Some("weekdays") => calendar.available(weekdays()),
		_ => calendar,
	};
	calendar.mount(doc, parent);
}
