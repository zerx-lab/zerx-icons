//! DatePicker 的行为测试,场景见 `components/date-picker/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	CalendarMode, CalendarValue, Date, DatePicker, DatePreset, Time, TimeRange,
	date::{self, Locale},
	date_picker,
};

fn d(month: i8, day: i8) -> Date {
	date::date(2026, month, day).expect("valid date")
}

fn t(hour: i8, minute: i8) -> Time {
	Time::constant(hour, minute, 0, 0)
}

type Log = Rc<RefCell<Vec<Option<CalendarValue>>>>;

fn stage(build: impl FnOnce(DatePicker) -> DatePicker) -> (App, NodeId, Log) {
	let mut app = App::new();
	let host = app.host();
	let log: Log = Rc::default();
	let sink = log.clone();
	let base = DatePicker::new()
		.today(d(10, 14))
		.on_value_change(move |_, value| sink.borrow_mut().push(value));
	let root = build(base).mount(&mut app.doc, host);
	app.settle();
	(app, root, log)
}

fn trigger(app: &App, root: NodeId) -> NodeId {
	app.one(root, ".zx-dp-segment[data-kind='date']")
}

fn day(app: &App, root: NodeId, date: Date) -> NodeId {
	let name = Locale::EnUs.full_date_name(date);
	app.one(root, &format!(".zx-cal-day[aria-label*='{name}']:not([data-outside])"))
}

fn input(app: &App, root: NodeId, label: &str) -> NodeId {
	app.one(root, &format!("input[aria-label='{label}']"))
}

fn label(app: &App, root: NodeId) -> String {
	app.doc.text_content(app.one(root, ".zx-dp-value"))
}

#[test]
fn picking_a_day_closes_after_a_beat_and_returns_focus() {
	let (mut app, root, log) = stage(|p| p);
	assert_eq!(label(&app, root), "Pick a date");
	app.click(trigger(&app, root));
	app.settle();
	assert!(date_picker::is_open(&app.doc, root));
	app.click(day(&app, root, d(10, 21)));
	assert!(date_picker::is_open(&app.doc, root));
	app.run(600.0);
	assert!(!date_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger(&app, root)));
	assert_eq!(label(&app, root), "Wed Oct 21");
	assert_eq!(*log.borrow(), [Some(d(10, 21).into())]);
}

#[test]
fn a_range_is_reported_only_when_both_ends_are_set() {
	let (mut app, root, log) = stage(|p| p.mode(CalendarMode::Range));
	app.click(trigger(&app, root));
	app.settle();
	app.click(day(&app, root, d(10, 22)));
	app.settle();
	assert!(log.borrow().is_empty());
	assert!(date_picker::is_open(&app.doc, root));
	app.click(day(&app, root, d(10, 19)));
	app.run(600.0);
	assert_eq!(*log.borrow(), [Some((d(10, 19), d(10, 22)).into())]);
	assert!(!date_picker::is_open(&app.doc, root));
}

#[test]
fn escape_and_outside_press_close_without_clicking_through() {
	let (mut app, root, _) = stage(|p| p);
	app.click(trigger(&app, root));
	app.settle();
	app.key(Key::Escape);
	app.settle();
	assert!(!date_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger(&app, root)));

	app.click(trigger(&app, root));
	app.settle();
	// 页面右下角,弹层之外。
	app.down(780.0, 620.0);
	app.up(780.0, 620.0);
	app.settle();
	assert!(!date_picker::is_open(&app.doc, root));
}

#[test]
fn reopening_during_the_exit_keeps_it_open() {
	let (mut app, root, _) = stage(|p| p);
	app.click(trigger(&app, root));
	app.settle();
	app.click(trigger(&app, root));
	app.click(trigger(&app, root));
	app.run(800.0);
	assert!(date_picker::is_open(&app.doc, root));
	assert_eq!(app.all(root, ".zx-calendar").len(), 1);
	app.click(day(&app, root, d(10, 21)));
	app.run(600.0);
	assert_eq!(label(&app, root), "Wed Oct 21");
}

#[test]
fn typed_text_previews_commits_and_rejects_nonsense() {
	let (mut app, root, log) = stage(|p| p.typeable(true).aria_label("Due"));
	let field = input(&app, root, "Due");
	app.click(field);
	app.settle();
	assert!(date_picker::is_open(&app.doc, root));
	app.type_text("nov 3");
	app.settle();
	assert!(log.borrow().is_empty());
	assert!(app.attr(day(&app, root, d(11, 3)), "data-selected").is_some());
	app.key(Key::Enter);
	app.settle();
	assert!(!date_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.input_value(field), "Tue Nov 3");

	app.doc.select_input(field);
	app.type_text("not a day");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(app.doc.input_value(field), "Tue Nov 3");
	assert_eq!(*log.borrow(), [Some(d(11, 3).into())]);
}

#[test]
fn escape_drops_the_typed_draft() {
	let (mut app, root, log) =
		stage(|p| p.typeable(true).aria_label("Due").default_value(d(10, 2)));
	let field = input(&app, root, "Due");
	app.click(field);
	app.settle();
	app.doc.select_input(field);
	app.type_text("12/25");
	app.key(Key::Escape);
	app.settle();
	assert!(!date_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.input_value(field), "Fri Oct 2");
	assert!(log.borrow().is_empty());
}

#[test]
fn a_typed_range_accepts_either_order() {
	let (mut app, root, _) = stage(|p| p.typeable(true).mode(CalendarMode::Range).aria_label("Stay"));
	let field = input(&app, root, "Stay");
	app.click(field);
	app.settle();
	app.type_text("oct 24 - oct 21");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(date_picker::value(&app.doc, root), Some((d(10, 21), d(10, 24)).into()));
	assert_eq!(app.doc.input_value(field), "Oct 21 → Oct 24");
}

#[test]
fn clearing_empties_everything_without_opening() {
	let (mut app, root, log) = stage(|p| {
		p.default_value(d(10, 21)).default_time_range(Some(TimeRange::new(t(11, 0), t(12, 45))))
	});
	app.click(app.one(root, ".zx-dp-clear"));
	app.settle();
	assert!(!date_picker::is_open(&app.doc, root));
	assert_eq!(date_picker::value(&app.doc, root), None);
	assert_eq!(date_picker::time_range(&app.doc, root), None);
	assert_eq!(app.doc.input_value(input(&app, root, "Start time")), "");
	assert!(app.all(root, ".zx-dp-clear").is_empty());
	assert_eq!(*log.borrow(), [None]);
}

#[test]
fn moving_the_start_keeps_the_length_and_an_earlier_end_is_dropped() {
	let (mut app, root, _) = stage(|p| {
		p.default_value(d(10, 21)).default_time_range(Some(TimeRange::new(t(11, 0), t(12, 45))))
	});
	let start = input(&app, root, "Start time");
	app.doc.focus(start);
	app.frame(8.0);
	app.settle();
	app.type_text("2pm");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(date_picker::time_range(&app.doc, root), Some(TimeRange::new(t(14, 0), t(15, 45))));
	assert_eq!(app.doc.input_value(start), "2:00 PM");

	let end = input(&app, root, "End time");
	app.doc.focus(end);
	app.frame(8.0);
	app.settle();
	app.type_text("9am");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(date_picker::time_range(&app.doc, root), Some(TimeRange::new(t(14, 0), t(15, 45))));
	assert_eq!(app.doc.input_value(end), "3:45 PM");
}

#[test]
fn arrows_walk_the_time_list_and_click_picks_a_row() {
	let (mut app, root, _) = stage(|p| p.step(30).default_time(Some(t(9, 0))));
	let field = input(&app, root, "Time");
	app.doc.focus(field);
	app.frame(8.0);
	app.settle();
	app.key(Key::Down);
	app.key(Key::Down);
	app.key(Key::Enter);
	app.settle();
	assert_eq!(date_picker::time(&app.doc, root), Some(t(10, 0)));
	assert!(app.all(root, "[role='listbox']:not([hidden])").len() <= 1);

	app.click(field);
	app.settle();
	let selected = app.one(root, "[role='option'][aria-selected='true']");
	let list = app.doc.parent(selected).expect("in the list");
	let rows = app.all(list, "[role='option']");
	let next = rows[rows.iter().position(|&r| r == selected).expect("listed") + 1];
	app.click(next);
	app.settle();
	assert_eq!(date_picker::time(&app.doc, root), Some(t(10, 30)));
	assert_eq!(app.doc.focused(), Some(field));
}

#[test]
fn a_preset_sets_the_range_and_shows_its_month() {
	let presets = [DatePreset::new("Holiday", d(12, 24), d(12, 31))];
	let (mut app, root, log) =
		stage(|p| p.mode(CalendarMode::Range).number_of_months(1).presets(presets));
	app.click(trigger(&app, root));
	app.settle();
	app.click(app.one(root, ".zx-dp-preset"));
	app.settle();
	assert_eq!(*log.borrow(), [Some((d(12, 24), d(12, 31)).into())]);
	assert_eq!(app.attr(app.one(root, ".zx-dp-preset"), "aria-pressed").as_deref(), Some("true"));
	assert_eq!(app.attr(day(&app, root, d(12, 24)), "aria-selected"), None);
	assert!(app.attr(day(&app, root, d(12, 24)), "data-selected").is_some());
}

#[test]
fn typed_dates_follow_the_locale_order() {
	let today = d(10, 14);
	let parse = |text, locale| date_picker::parse_date_input(text, today, locale);
	assert_eq!(parse("3/4", "en-US"), Some(d(3, 4)));
	assert_eq!(parse("3/4", "en-GB"), Some(d(4, 3)));
	assert_eq!(parse("Wed, Oct 21st 2026", "en-US"), Some(d(10, 21)));
	assert_eq!(parse("tomorrow", "en-US"), Some(d(10, 15)));
	assert_eq!(parse("2/29/2026", "en-US"), None);
	assert_eq!(parse("oct", "en-US"), None);
}

#[test]
fn times_read_the_usual_shorthand() {
	for (text, time) in [
		("930", t(9, 30)),
		("11:30am", t(11, 30)),
		("9 pm", t(21, 0)),
		("12a", t(0, 0)),
		("9h", t(9, 0)),
	] {
		assert_eq!(date_picker::parse_time(text), Some(time), "{text}");
	}
	for text in ["", "24:00", "13pm", "9:5", "noon"] {
		assert_eq!(date_picker::parse_time(text), None, "{text}");
	}
}
