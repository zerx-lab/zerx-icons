use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::format::{self, Style};
use super::*;
use crate::theme::{ThemeConfig, set_theme};

const SETTLE: Duration = Duration::from_millis(600);
/// 2026-10-15 12:00 UTC。
const NOW: u64 = 1_792_065_600;

fn day(iso: &str) -> Day {
    Day::parse(iso).unwrap()
}

/* ── 纯函数 ── */

#[test]
fn typed_times_follow_the_suffix_and_range_rules() {
    let parsed = |text| format::parse_time(text).map(format::time_of);
    for (text, expected) in [
        ("1130", "11:30"),
        ("930", "09:30"),
        ("123", "01:23"),
        ("11:30am", "11:30"),
        (" 9 PM ", "21:00"),
        ("9h", "09:00"),
        ("12am", "00:00"),
        ("12pm", "12:00"),
        ("23.15", "23:15"),
    ] {
        assert_eq!(parsed(text).as_deref(), Some(expected), "{text}");
    }
    for text in ["", "24", "13pm", "0am", "10:60", "1:5", "10-30", "noon", "12345"] {
        assert_eq!(parsed(text), None, "{text}");
    }
}

#[test]
fn typed_dates_reject_impossible_days_and_respect_month_order() {
    let today = day("2026-10-15");
    let parsed = |text, style| format::parse_date_input(text, today, style).map(Day::iso);
    for (text, expected) in [
        ("today", "2026-10-15"),
        ("Tomorrow", "2026-10-16"),
        ("2026-11-4", "2026-11-04"),
        ("11/4", "2026-11-04"),
        ("4/11/27", "2027-04-11"),
        ("nov 4", "2026-11-04"),
        ("4 November 2027", "2027-11-04"),
        ("Wed, Nov 4th", "2026-11-04"),
    ] {
        assert_eq!(parsed(text, Style::Us).as_deref(), Some(expected), "{text}");
    }
    assert_eq!(parsed("4/11", Style::Gb).as_deref(), Some("2026-11-04"));
    for text in ["2/30", "13/1", "november", "nov 4 extra", "11/4/202"] {
        assert_eq!(parsed(text, Style::Us), None, "{text}");
    }
    let range = |text| {
        format::parse_range_input(text, today, Style::Us).map(|(a, b)| (a.iso(), b.iso()))
    };
    let span = Some(("2026-11-04".to_owned(), "2026-11-11".to_owned()));
    assert_eq!(range("Nov 4 → Nov 11"), span);
    assert_eq!(range("nov 11 to nov 4"), span);
    assert_eq!(range("2026-11-04 - 2026-11-11"), span);
    assert_eq!(range("nov 4 - nov 5 - nov 6"), None);
}

#[test]
fn moving_the_start_keeps_the_duration_and_an_early_end_is_ignored() {
    assert_eq!(format::set_time_range(Some((660, 765)), true, 900), Some((900, 1005)));
    assert_eq!(format::set_time_range(Some((660, 765)), true, 1400), Some((1400, 1439)));
    assert_eq!(format::set_time_range(Some((660, 765)), false, 600), Some((660, 765)));
    assert_eq!(format::set_time_range(None, false, 30), Some((0, 30)));
}

#[test]
fn labels_carry_the_year_only_outside_the_current_one() {
    let today = day("2026-10-15");
    let label = |value| format::date_label(Some(value), today, Style::Us).unwrap();
    assert_eq!(label(Dates::One(day("2026-10-21"))), "Wed Oct 21");
    assert_eq!(label(Dates::One(day("2027-10-21"))), "Thu Oct 21, 2027");
    assert_eq!(
        label(Dates::Span(day("2026-12-30"), Some(day("2027-01-02")))),
        "Dec 30, 2026 → Jan 2, 2027"
    );
    assert_eq!(label(Dates::Span(day("2026-10-21"), None)), "Oct 21 →");
}

/* ── 组件 ── */

fn record(log: Signal<String>, entry: String) {
    log.update(|log| {
        log.push_str(&entry);
        log.push(';');
    });
}

fn show(value: &CalendarValue) -> String {
    match value {
        CalendarValue::Date(date) => date.to_string(),
        CalendarValue::Range(range) => {
            format!("{}/{}", range.from, range.to.as_deref().unwrap_or(""))
        }
        _ => "null".to_owned(),
    }
}

fn frame(picker: impl IntoElement + 'static, log: Signal<String>) -> impl IntoElement {
    view()
        .items_start()
        .child(picker)
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn SingleApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .aria_label("Due date")
            .on_value_change(move |value: &CalendarValue| record(log, show(value)))
            .on_open_change(move |open: &bool| record(log, format!("open={open}"))),
        log,
    )
}

#[component]
fn RangeApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .mode(CalendarMode::Range)
            .default_value(CalendarValue::Range(crate::calendar::DateRange {
                from: "2026-10-05".into(),
                to: Some("2026-10-07".into()),
            }))
            .on_value_change(move |value: &CalendarValue| record(log, show(value))),
        log,
    )
}

#[component]
fn EventApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .variant(DatePickerVariant::Ghost)
            .default_value(CalendarValue::date("2026-10-15"))
            .default_time_range(TimeRangeValue::range("11:00", "12:45"))
            .on_time_range_change(move |range: &Option<TimeRange>| {
                let text = range
                    .as_ref()
                    .map_or("null".to_owned(), |range| format!("{}-{}", range.start, range.end));
                record(log, text);
            }),
        log,
    )
}

#[component]
fn ControlledApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .value(CalendarValue::date("2026-10-20"))
            .on_value_change(move |value: &CalendarValue| record(log, show(value))),
        log,
    )
}

#[component]
fn DisabledApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .disabled(true)
            .default_value(CalendarValue::date("2026-10-20"))
            .default_time(TimeValue::at("10:00"))
            .on_open_change(move |open: &bool| record(log, format!("open={open}"))),
        log,
    )
}

#[component]
fn TypeableApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        date_picker()
            .typeable(true)
            .on_value_change(move |value: &CalendarValue| record(log, show(value))),
        log,
    )
}

#[component]
fn StillApp() -> impl IntoElement {
    set_theme(ThemeConfig {
        reduced_motion: Some(true),
        ..ThemeConfig::default()
    });
    view().child(single_app())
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
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(NOW)),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn wait(app: &mut Headless, millis: u64) {
    app.fast_forward(Duration::from_millis(millis)).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn field(app: &Headless, id: &str) -> String {
    app.screen()
        .input_field_text(&format!("id:{id}"))
        .unwrap()
        .unwrap_or_default()
        .to_owned()
}

const DATE: &str = "id:zx-date-picker-date";

fn open(app: &Headless) -> bool {
    app.screen().shows("October 2026")
}

#[test]
fn a_picked_day_shows_before_the_popover_closes() {
    let mut app = start::<SingleApp>();
    press(&mut app, DATE);
    assert!(open(&app));
    app.press("id:zx-day-2026-10-21").unwrap();
    assert!(open(&app), "选中先显示出来,停够才关");
    wait(&mut app, 600);
    assert!(!open(&app));
    assert!(app.screen().shows("Wed Oct 21"));
    assert_eq!(log(&app), "open=true;2026-10-21;open=false;");
}

#[test]
fn reopening_during_the_hold_is_not_closed_by_the_old_timer() {
    let mut app = start::<SingleApp>();
    press(&mut app, DATE);
    app.press("id:zx-day-2026-10-21").unwrap();
    wait(&mut app, 50);
    app.press(DATE).unwrap();
    wait(&mut app, 20);
    app.press(DATE).unwrap();
    wait(&mut app, 800);
    assert!(open(&app));
}

#[test]
fn toggling_five_times_fast_ends_in_the_last_state_with_one_panel() {
    let mut app = start::<SingleApp>();
    for _ in 0..5 {
        app.press(DATE).unwrap();
        wait(&mut app, 15);
    }
    wait(&mut app, 600);
    assert!(open(&app));
    assert_eq!(app.screen().match_texts("October 2026").unwrap().len(), 1);
    app.press(DATE).unwrap();
    wait(&mut app, 600);
    assert!(!open(&app));
}

#[test]
fn the_keyboard_opens_picks_and_comes_back_to_the_trigger() {
    let mut app = start::<SingleApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(open(&app));
    key(&mut app, "right");
    key(&mut app, "enter");
    assert!(!open(&app));
    assert!(app.screen().shows("Fri Oct 16"));
    // 焦点回到了触发器
    key(&mut app, "enter");
    assert!(open(&app));
    key(&mut app, "escape");
    assert!(!open(&app));
    key(&mut app, "enter");
    assert!(open(&app));
}

#[test]
fn reduced_motion_opens_and_closes_the_same_way() {
    let mut app = start::<StillApp>();
    press(&mut app, DATE);
    assert!(open(&app));
    key(&mut app, "escape");
    assert!(!open(&app));
}

#[test]
fn a_half_picked_range_stays_inside_and_escape_undoes_it_first() {
    let mut app = start::<RangeApp>();
    press(&mut app, DATE);
    press(&mut app, "id:zx-day-2026-10-20");
    assert_eq!(log(&app), "");
    assert!(app.screen().shows("Oct 5 → Oct 7"));
    key(&mut app, "escape");
    assert!(open(&app), "第一下只撤销草稿");
    key(&mut app, "escape");
    assert!(!open(&app));
    assert_eq!(log(&app), "");

    press(&mut app, DATE);
    press(&mut app, "id:zx-day-2026-10-20");
    press(&mut app, "id:zx-day-2026-10-22");
    assert_eq!(log(&app), "2026-10-20/2026-10-22;");
    assert!(!open(&app));
}

#[test]
fn closing_mid_range_drops_the_draft() {
    let mut app = start::<RangeApp>();
    press(&mut app, DATE);
    press(&mut app, "id:zx-day-2026-10-20");
    press(&mut app, DATE);
    press(&mut app, DATE);
    press(&mut app, "id:zx-day-2026-10-22");
    assert_eq!(log(&app), "", "重新打开后第一下仍是起点");
}

#[test]
fn clearing_empties_everything_and_keeps_the_keyboard_on_the_trigger() {
    let mut app = start::<RangeApp>();
    press(&mut app, "id:zx-date-picker-clear");
    assert_eq!(log(&app), "null;");
    assert!(app.screen().shows("Pick dates"));
    assert!(!app.screen().matches("id:zx-date-picker-clear").unwrap());
    key(&mut app, "enter");
    assert!(open(&app));
}

#[test]
fn a_controlled_value_only_reports() {
    let mut app = start::<ControlledApp>();
    press(&mut app, DATE);
    press(&mut app, "id:zx-day-2026-10-21");
    assert_eq!(log(&app), "2026-10-21;");
    assert!(app.screen().shows("Tue Oct 20"));
}

#[test]
fn a_disabled_picker_does_not_open() {
    let mut app = start::<DisabledApp>();
    let _ = app.press(DATE);
    wait(&mut app, 600);
    assert!(!open(&app));
    assert!(!app.screen().matches("id:zx-date-picker-clear").unwrap());
    assert_eq!(log(&app), "");
}

#[test]
fn a_typed_start_time_keeps_the_duration() {
    let mut app = start::<EventApp>();
    assert_eq!(field(&app, "zx-date-picker-start"), "11:00 AM");
    app.type_text("id:zx-date-picker-start", "930").unwrap();
    wait(&mut app, 100);
    key(&mut app, "enter");
    assert_eq!(log(&app), "09:30-11:15;");
    assert_eq!(field(&app, "zx-date-picker-start"), "9:30 AM");
    assert_eq!(field(&app, "zx-date-picker-end"), "11:15 AM");
}

#[test]
fn arrows_walk_the_slots_and_enter_commits_the_row() {
    let mut app = start::<EventApp>();
    press(&mut app, "id:zx-date-picker-end");
    assert!(app.screen().shows("15min"), "结束列表带时长");
    key(&mut app, "down");
    assert_eq!(field(&app, "zx-date-picker-end"), "1:00 PM");
    key(&mut app, "enter");
    assert_eq!(log(&app), "11:00-13:00;");
    assert!(!app.screen().shows("15min"));
}

#[test]
fn escape_and_unreadable_text_restore_the_time() {
    let mut app = start::<EventApp>();
    app.type_text("id:zx-date-picker-end", "99").unwrap();
    wait(&mut app, 100);
    key(&mut app, "escape");
    assert_eq!(field(&app, "zx-date-picker-end"), "12:45 PM");
    // 不晚于开始的结束时间丢弃
    app.type_text("id:zx-date-picker-end", "9am").unwrap();
    wait(&mut app, 100);
    key(&mut app, "tab");
    assert_eq!(field(&app, "zx-date-picker-end"), "12:45 PM");
    assert_eq!(log(&app), "");
}

#[test]
fn escape_after_arrowing_discards_the_row() {
    let mut app = start::<EventApp>();
    press(&mut app, "id:zx-date-picker-end");
    key(&mut app, "down");
    key(&mut app, "escape");
    assert_eq!(field(&app, "zx-date-picker-end"), "12:45 PM");
    assert!(!app.screen().shows("15min"));
    assert_eq!(log(&app), "");
}

#[test]
fn a_row_press_commits_and_closes_the_list() {
    let mut app = start::<EventApp>();
    press(&mut app, "id:zx-date-picker-start");
    press(&mut app, "id:zx-time-11:30");
    assert_eq!(log(&app), "11:30-13:15;");
    assert!(!app.screen().matches("id:zx-time-11:30").unwrap());
}

#[test]
fn typed_dates_preview_then_commit_on_enter() {
    let mut app = start::<TypeableApp>();
    app.type_text(DATE, "nov 4").unwrap();
    wait(&mut app, 600);
    assert!(app.screen().shows("November 2026"), "预览翻到那个月");
    assert_eq!(log(&app), "");
    key(&mut app, "enter");
    assert_eq!(log(&app), "2026-11-04;");
    assert_eq!(field(&app, "zx-date-picker-date"), "Wed Nov 4");
    assert!(!app.screen().shows("November 2026"));
    app.type_text(DATE, "nonsense").unwrap();
    wait(&mut app, 100);
    key(&mut app, "escape");
    assert_eq!(field(&app, "zx-date-picker-date"), "Wed Nov 4");
    assert_eq!(log(&app), "2026-11-04;");
}
