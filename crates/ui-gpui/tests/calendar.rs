//! `Calendar` 与日期数学:月末、周起始、不可用日、范围顺序、键盘与选择状态机。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui_kit::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

fn date(text: &str) -> Date {
    Date::parse(text).expect("日期")
}

#[test]
fn month_ends_leap_years_and_week_start() {
    assert_eq!(date("2026-01-31").add_months(1), date("2026-02-28"));
    assert_eq!(date("2028-01-31").add_months(1), date("2028-02-29"));
    assert_eq!(date("2026-03-31").add_months(-1), date("2026-02-28"));
    assert_eq!(date("2026-12-31").add_days(1), date("2027-01-01"));
    assert!(Date::parse("2026-02-29").is_none());
    assert_eq!(Date::from_ordinal(date("1969-12-31").ordinal()), date("1969-12-31"));
    // 2026-12-30 是周三。
    assert_eq!(date("2026-12-30").weekday(), 3);
    assert_eq!(date("2026-12-30").start_of_week(1), date("2026-12-28"));
    assert_eq!(date("2026-12-30").start_of_week(6), date("2026-12-26"));
    // 2026 年 2 月从周日开始,周日起始时恰好 4 行。
    assert_eq!(month_grid(date("2026-02-10"), 0), (date("2026-02-01"), 4));
    assert_eq!(month_grid(date("2026-02-10"), 1).1, 5);
    assert_eq!(iso_week(date("2027-01-01")), 53);
}

#[test]
fn range_picking_orders_ends_and_restarts_on_broken_rules() {
    let rules = PickRules::default();
    let (first, picking) = pick_range(None, false, date("2026-10-20"), &rules);
    assert!(picking);
    let (range, picking) = pick_range(first, true, date("2026-10-12"), &rules);
    assert!(!picking);
    assert_eq!(
        range,
        Some(DateRange::new(date("2026-10-12"), date("2026-10-20")))
    );

    let rules = PickRules {
        availability: Availability {
            booked: date("2026-10-15").into(),
            ..Default::default()
        },
        ..Default::default()
    };
    // 范围跨过已订日:从所点日期重新开始。
    let (next, picking) = pick_range(first, true, date("2026-10-12"), &rules);
    assert!(picking);
    assert_eq!(next, Some(DateRange::open(date("2026-10-12"))));

    let rules = PickRules {
        max: 3,
        min: 2,
        ..Default::default()
    };
    assert!(pick_range(first, true, date("2026-10-25"), &rules).1);
    assert!(pick_range(first, true, date("2026-10-21"), &rules).1);
    assert!(!pick_range(first, true, date("2026-10-23"), &rules).1);
}

#[test]
fn keyboard_moves_skip_unavailable_and_stop_at_bounds() {
    let options = MoveDateOptions {
        availability: Availability {
            disabled: DateMatcher::weekdays([0, 6]).into(),
            ..Default::default()
        },
        week_starts_on: 0,
        end_month: Some(date("2026-10-01")),
        ..Default::default()
    };
    // 周五向右跳过周末。
    assert_eq!(
        move_date(date("2026-10-16"), "right", &options),
        Some(date("2026-10-19"))
    );
    // Home 落在周日(不可用),往周内回找到周一。
    assert_eq!(
        move_date(date("2026-10-15"), "home", &options),
        Some(date("2026-10-12"))
    );
    // 越过末月停在边界(10-31 是周六,停在原处)。
    assert_eq!(
        move_date(date("2026-10-30"), "right", &options),
        Some(date("2026-10-30"))
    );
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} 应当在画面上"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

type Log = Rc<RefCell<Vec<Option<CalendarValue>>>>;

fn calendar(
    log: &Log,
    build: impl Fn(Calendar) -> Calendar + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let log = log.clone();
    move |_, _| {
        let log = log.clone();
        build(
            Calendar::new("calendar")
                .today(date("2026-10-14"))
                .on_value_change(move |value, _, _| log.borrow_mut().push(value)),
        )
        .into_any_element()
    }
}

fn day(text: &str) -> Option<CalendarValue> {
    Some(CalendarValue::Day(date(text)))
}

#[gpui_kit::test]
fn click_toggles_single_day_and_ignores_disabled(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        calendar(&log, |c| c.disabled(DateMatcher::Before(date("2026-10-10")))),
    );
    click(cx, "zx-calendar-day-2026-10-20");
    click(cx, "zx-calendar-day-2026-10-05");
    click(cx, "zx-calendar-day-2026-10-20");
    assert_eq!(*log.borrow(), [day("2026-10-20"), None]);
}

#[gpui_kit::test]
fn keyboard_pages_months_and_selects(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, calendar(&log, |c| c.auto_focus(true)));
    // 焦点落在今天;下翻一月、右移一天、回车。
    keys(cx, "pagedown");
    keys(cx, "right");
    keys(cx, "enter");
    assert_eq!(*log.borrow(), [day("2026-11-15")]);
    assert!(
        cx.debug_bounds("zx-calendar-day-2026-11-15").is_some(),
        "换到目标日所在月"
    );
}

#[gpui_kit::test]
fn month_buttons_respect_bounds(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, calendar(&log, |c| c.start_month(date("2026-10-01"))));
    click(cx, "zx-calendar-previous");
    assert!(cx.debug_bounds("zx-calendar-day-2026-10-14").is_some());
    click(cx, "zx-calendar-next");
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("zx-calendar-day-2026-11-14").is_some());
}

#[gpui_kit::test]
fn range_preview_follows_and_escape_restores(cx: &mut TestAppContext) {
    let log = Log::default();
    let original = DateRange::new(date("2026-10-05"), date("2026-10-07"));
    let cx = open(
        cx,
        calendar(&log, move |c| {
            c.mode(CalendarMode::Range)
                .default_value(CalendarValue::Range(original))
        }),
    );
    click(cx, "zx-calendar-day-2026-10-20");
    let target = bounds(cx, "zx-calendar-day-2026-10-23").center();
    cx.simulate_mouse_move(target, None, Modifiers::default());
    cx.run_until_parked();
    // 弹簧只在出帧时推进。
    for _ in 0..3 {
        cx.executor().advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    let highlight = bounds(cx, "zx-calendar-highlight");
    assert!(highlight.contains(&target), "高亮停在候选终点");
    keys(cx, "escape");
    assert_eq!(
        *log.borrow(),
        [
            Some(CalendarValue::Range(DateRange::open(date("2026-10-20")))),
            Some(CalendarValue::Range(original)),
        ]
    );
}

#[gpui_kit::test]
fn controlled_value_is_not_changed_internally(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        calendar(&log, |c| {
            c.value(CalendarValue::Day(date("2026-10-14")))
                .auto_focus(true)
        }),
    );
    click(cx, "zx-calendar-day-2026-10-20");
    click(cx, "zx-calendar-day-2026-10-14");
    assert_eq!(*log.borrow(), [day("2026-10-20"), None]);
}
