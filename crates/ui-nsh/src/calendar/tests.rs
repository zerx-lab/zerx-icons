use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);
const TODAY: &str = "2026-10-15";

fn record(log: Signal<String>) -> impl Fn(&CalendarValue) + 'static {
    move |value: &CalendarValue| {
        log.update(|log| {
            match value {
                CalendarValue::Date(date) => log.push_str(date),
                CalendarValue::Range(range) => {
                    log.push_str(&range.from);
                    log.push('/');
                    log.push_str(range.to.as_deref().unwrap_or(""));
                }
                _ => log.push_str("null"),
            }
            log.push(';');
        })
    }
}

#[component]
fn SingleApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            calendar()
                .today(Some(TODAY.into()))
                .disabled(DateMatchers::weekdays(vec![0, 6]))
                .on_value_change(record(log)),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn RangeApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            calendar()
                .today(Some(TODAY.into()))
                .mode(CalendarMode::Range)
                .booked(DateMatchers::dates(["2026-10-22"]))
                .on_value_change(record(log)),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn day(app: &mut Headless, date: &str) {
    press(app, &format!("id:zx-day-{date}"));
}

#[test]
fn a_day_selects_and_clears_and_disabled_days_report_nothing() {
    let mut app = start::<SingleApp>();
    day(&mut app, "2026-10-21");
    day(&mut app, "2026-10-24");
    day(&mut app, "2026-10-21");
    assert_eq!(log(&app), "2026-10-21;null;");
}

#[test]
fn a_range_is_reported_half_then_whole_in_date_order() {
    let mut app = start::<RangeApp>();
    day(&mut app, "2026-10-20");
    day(&mut app, "2026-10-13");
    assert_eq!(log(&app), "2026-10-20/;2026-10-13/2026-10-20;");
    // 跨过已订日期时从所点日重新开始
    day(&mut app, "2026-10-19");
    day(&mut app, "2026-10-26");
    assert!(log(&app).ends_with("2026-10-19/;2026-10-26/;"));
}

#[test]
fn escape_while_picking_reports_the_value_before_it() {
    let mut app = start::<RangeApp>();
    day(&mut app, "2026-10-05");
    day(&mut app, "2026-10-07");
    day(&mut app, "2026-10-12");
    key(&mut app, "escape");
    assert_eq!(
        log(&app),
        "2026-10-05/;2026-10-05/2026-10-07;2026-10-12/;2026-10-05/2026-10-07;"
    );
}

#[test]
fn one_tab_stop_moves_over_weekends_and_into_the_next_month() {
    let mut app = start::<SingleApp>();
    // 前两个 Tab 是翻页按钮之前的网格停靠点
    key(&mut app, "tab");
    key(&mut app, "right");
    key(&mut app, "enter");
    assert_eq!(log(&app), "2026-10-16;");
    key(&mut app, "right");
    key(&mut app, "enter");
    assert_eq!(log(&app), "2026-10-16;2026-10-19;");
    key(&mut app, "pagedown");
    assert!(app.screen().shows("November 2026"));
    key(&mut app, "enter");
    assert_eq!(log(&app), "2026-10-16;2026-10-19;2026-11-19;");
}

#[test]
fn the_arrows_turn_the_month() {
    let mut app = start::<SingleApp>();
    press(&mut app, "label:Next month");
    assert!(app.screen().shows("November 2026"));
    assert!(!app.screen().shows("October 2026"));
    press(&mut app, "label:Previous month");
    press(&mut app, "label:Previous month");
    assert!(app.screen().shows("September 2026"));
}
