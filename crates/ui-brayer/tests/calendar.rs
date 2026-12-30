//! Calendar 的行为测试,场景见 `components/calendar/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, Modifiers, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	Calendar, CalendarMode, CalendarValue, Date, DateMatcher, calendar,
	date::{self, Locale},
};

fn d(month: i8, day: i8) -> Date {
	date::date(2026, month, day).expect("valid date")
}

type Log = Rc<RefCell<Vec<Option<CalendarValue>>>>;

fn stage(build: impl FnOnce(Calendar) -> Calendar) -> (App, NodeId, Log) {
	let mut app = App::new();
	let host = app.host();
	let log: Log = Rc::default();
	let sink = log.clone();
	let base = Calendar::new()
		.today(d(10, 14))
		.on_value_change(move |_, value| sink.borrow_mut().push(value));
	let root = build(base).mount(&mut app.doc, host);
	app.settle();
	(app, root, log)
}

fn day(app: &App, root: NodeId, date: Date) -> NodeId {
	let name = Locale::EnUs.full_date_name(date);
	app.one(root, &format!(".zx-cal-day[aria-label*='{name}']:not([data-outside])"))
}

fn title(app: &App, root: NodeId) -> Vec<String> {
	app.all(root, ".zx-cal-title:not([aria-hidden])")
		.into_iter()
		.map(|n| app.doc.text_content(n))
		.collect()
}

fn banded(app: &App, root: NodeId) -> usize {
	app.all(root, ".zx-cal-band:not([hidden])").len()
}

fn shift() -> Modifiers {
	Modifiers { shift: true, ..Modifiers::default() }
}

#[test]
fn single_click_selects_and_second_click_clears() {
	let (mut app, root, log) = stage(|c| c);
	app.click(day(&app, root, d(10, 21)));
	assert_eq!(calendar::value(&app.doc, root), Some(CalendarValue::Single(d(10, 21))));
	app.click(day(&app, root, d(10, 21)));
	assert_eq!(calendar::value(&app.doc, root), None);
	assert_eq!(*log.borrow(), [Some(d(10, 21).into()), None]);
}

#[test]
fn required_keeps_the_selected_day() {
	let (mut app, root, _) = stage(|c| c.required(true).default_value(d(10, 21)));
	app.click(day(&app, root, d(10, 21)));
	assert_eq!(calendar::value(&app.doc, root), Some(d(10, 21).into()));
}

#[test]
fn controlled_value_only_reports() {
	let (mut app, root, log) = stage(|c| c.value(Some(d(10, 5).into())));
	app.click(day(&app, root, d(10, 21)));
	assert_eq!(calendar::value(&app.doc, root), Some(d(10, 5).into()));
	assert_eq!(*log.borrow(), [Some(d(10, 21).into())]);
	calendar::set_value(&mut app.doc, root, Some(d(10, 21).into()));
	app.settle();
	assert!(app.attr(day(&app, root, d(10, 21)), "data-selected").is_some());
	assert!(app.attr(day(&app, root, d(10, 5)), "data-selected").is_none());
}

#[test]
fn range_previews_under_the_pointer_and_orders_its_ends() {
	let (mut app, root, log) = stage(|c| c.mode(CalendarMode::Range));
	app.click(day(&app, root, d(10, 20)));
	assert_eq!(log.borrow().last(), Some(&Some(CalendarValue::Range { from: d(10, 20), to: None })));
	// 指针扫过一串日子,带只跟最后停下的那一天。
	for date in [d(10, 28), d(10, 2), d(10, 12)] {
		let node = day(&app, root, date);
		let (x, y) = app.center(node);
		app.move_to(x, y);
	}
	app.settle();
	assert_eq!(banded(&app, root), 9);
	app.click(day(&app, root, d(10, 12)));
	assert_eq!(calendar::value(&app.doc, root), Some((d(10, 12), d(10, 20)).into()));
	assert!(!calendar::is_picking(&app.doc, root));
}

#[test]
fn escape_abandons_a_pick_and_restores_the_old_range() {
	let (mut app, root, _) =
		stage(|c| c.mode(CalendarMode::Range).default_value((d(10, 5), d(10, 9))));
	app.click(day(&app, root, d(10, 20)));
	assert!(calendar::is_picking(&app.doc, root));
	app.key(Key::Escape);
	app.settle();
	assert_eq!(calendar::value(&app.doc, root), Some((d(10, 5), d(10, 9)).into()));
	assert!(!calendar::is_picking(&app.doc, root));
	assert_eq!(banded(&app, root), 5);
}

#[test]
fn a_range_across_an_unavailable_day_restarts_there() {
	let (mut app, root, log) =
		stage(|c| c.mode(CalendarMode::Range).disabled(DateMatcher::On(d(10, 15))));
	// 不可用日点不动。
	app.click(day(&app, root, d(10, 15)));
	assert!(log.borrow().is_empty());
	app.click(day(&app, root, d(10, 12)));
	app.click(day(&app, root, d(10, 20)));
	assert_eq!(
		calendar::value(&app.doc, root),
		Some(CalendarValue::Range { from: d(10, 20), to: None })
	);
}

#[test]
fn keyboard_skips_unavailable_days_and_crosses_months() {
	let (mut app, root, _) =
		stage(|c| c.default_value(d(10, 30)).disabled(DateMatcher::On(d(10, 31))));
	app.doc.focus(day(&app, root, d(10, 30)));
	app.frame(8.0);
	app.key(Key::Right);
	app.settle();
	assert_eq!(title(&app, root), ["November 2026"]);
	assert_eq!(app.doc.focused(), Some(day(&app, root, d(11, 1))));
	app.key(Key::PageUp);
	app.settle();
	assert_eq!(title(&app, root), ["October 2026"]);
	assert_eq!(app.doc.focused(), Some(day(&app, root, d(10, 1))));
	app.key_with(Key::Down, shift());
	app.settle();
	assert_eq!(title(&app, root), ["October 2027"]);
	app.key(Key::Enter);
	assert_eq!(
		calendar::value(&app.doc, root),
		Some(date::date(2027, 10, 1).expect("valid").into())
	);
}

#[test]
fn month_navigation_stops_at_the_bounds() {
	let months: Rc<RefCell<Vec<Date>>> = Rc::default();
	let sink = months.clone();
	let (mut app, root, _) = stage(|c| {
		c.start_month(d(10, 1))
			.end_month(d(11, 1))
			.on_month_change(move |_, month| sink.borrow_mut().push(month))
	});
	let previous = app.one(root, ".zx-cal-previous");
	let next = app.one(root, ".zx-cal-next");
	app.click(previous);
	app.click(next);
	app.click(next);
	app.settle();
	assert_eq!(title(&app, root), ["November 2026"]);
	assert_eq!(*months.borrow(), [d(11, 1)]);
	assert!(app.attr(next, "data-disabled").is_some());
}

#[test]
fn rapid_paging_leaves_one_grid_with_or_without_motion() {
	for reduced in [false, true] {
		let (mut app, root, _) = stage(|c| c);
		app.doc.reduced_motion = reduced;
		let next = app.one(root, ".zx-cal-next");
		for _ in 0..4 {
			app.click(next);
		}
		app.run(1500.0);
		assert_eq!(app.all(root, ".zx-cal-weeks").len(), 1, "reduced = {reduced}");
		assert_eq!(title(&app, root), ["February 2027"]);
	}
}

#[test]
fn only_one_day_is_in_the_tab_order() {
	let (app, root, _) = stage(|c| c.number_of_months(2).default_value(d(11, 3)));
	let stops = app.all(root, ".zx-cal-day[tabindex='0']");
	assert_eq!(stops, [day(&app, root, d(11, 3))]);
}
