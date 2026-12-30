//! `DatePicker`:打开与关闭、选择回调、预设、时间框的解析与键盘。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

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

fn time(hour: u8, minute: u8) -> Time {
    Time::new(hour, minute).expect("时间")
}

/// 进出场动画走完。
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(300));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} 应当在画面上"))
        .center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

#[derive(Default)]
struct Events {
    values: Vec<Option<CalendarValue>>,
    ranges: Vec<Option<TimeRange>>,
    open: Vec<bool>,
}

type Log = Rc<RefCell<Events>>;

fn picker(
    log: &Log,
    build: impl Fn(DatePicker) -> DatePicker + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let log = log.clone();
    move |_, _| {
        let (values, ranges, opened) = (log.clone(), log.clone(), log.clone());
        build(
            DatePicker::new("picker")
                .locale("en-US")
                .on_value_change(move |value, _, _| values.borrow_mut().values.push(value))
                .on_time_range_change(move |value, _, _| ranges.borrow_mut().ranges.push(value))
                .on_open_change(move |open, _, _| opened.borrow_mut().open.push(open)),
        )
        .into_any_element()
    }
}

#[gpui_kit::test]
fn picking_a_day_reports_and_closes(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| {
            p.default_value(CalendarValue::Day(date("2026-10-14")))
        }),
    );
    click(cx, "zx-date-picker-date");
    click(cx, "zx-calendar-day-2026-10-20");
    let log = log.borrow();
    assert_eq!(log.values, [Some(CalendarValue::Day(date("2026-10-20")))]);
    assert_eq!(log.open, [true, false]);
    assert!(cx.debug_bounds("zx-calendar").is_none(), "单选选完即关");
}

#[gpui_kit::test]
fn range_stays_open_until_both_ends_and_escape_closes(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| {
            p.mode(CalendarMode::Range)
                .default_value(CalendarValue::Range(DateRange::new(
                    date("2026-10-05"),
                    date("2026-10-07"),
                )))
        }),
    );
    click(cx, "zx-date-picker-date");
    click(cx, "zx-calendar-day-2026-10-20");
    assert_eq!(log.borrow().open, [true], "只有起点时保持打开");
    click(cx, "zx-calendar-day-2026-10-12");
    assert_eq!(
        log.borrow().values.last(),
        Some(&Some(CalendarValue::Range(DateRange::new(
            date("2026-10-12"),
            date("2026-10-20")
        ))))
    );
    assert_eq!(log.borrow().open, [true, false]);

    click(cx, "zx-date-picker-date");
    keys(cx, "escape");
    assert_eq!(log.borrow().open, [true, false, true, false]);
}

#[gpui_kit::test]
fn preset_sets_the_range(cx: &mut TestAppContext) {
    let log = Log::default();
    let (from, to) = (date("2026-10-01"), date("2026-10-07"));
    let cx = open(
        cx,
        picker(&log, move |p| {
            p.mode(CalendarMode::Range)
                .presets([DatePreset::new("Week", from, to)])
        }),
    );
    click(cx, "zx-date-picker-date");
    click(cx, "zx-date-picker-preset-0");
    assert_eq!(
        log.borrow().values,
        [Some(CalendarValue::Range(DateRange::new(from, to)))]
    );
}

#[gpui_kit::test]
fn typed_time_commits_and_end_must_follow_start(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| {
            p.default_time_range(Some(TimeRange {
                start: time(11, 0),
                end: time(12, 45),
            }))
        }),
    );
    // 聚焦即全选,直接输入替换。
    click(cx, "zx-date-picker-start");
    cx.simulate_input("9:30am");
    keys(cx, "enter");
    assert_eq!(
        log.borrow().ranges.last(),
        Some(&Some(TimeRange {
            start: time(9, 30),
            end: time(11, 15),
        })),
        "改起点时保持时长"
    );
    let count = log.borrow().ranges.len();
    click(cx, "zx-date-picker-end");
    cx.simulate_input("8am");
    keys(cx, "enter");
    assert_eq!(log.borrow().ranges.len(), count, "不晚于起点的终点不提交");
}
