use std::time::{Duration, SystemTime};

use nsh_core::Checked;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

#[component]
fn RadioApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .gap_4()
        .child(
            radio_group()
                .aria_label("Frequency")
                .default_value("weekly")
                .on_value_change(move |next: &SharedString| {
                    log.update(|log| {
                        log.push_str(next);
                        log.push(';');
                    })
                })
                .child(radio_item().value("daily").label("Daily"))
                .child(radio_item().value("weekly").label("Weekly"))
                .child(radio_item().value("monthly").label("Monthly")),
        )
        .child(
            radio_group()
                .aria_label("Held")
                .value(Some("a".into()))
                .child(radio_item().value("a").label("Alpha"))
                .child(radio_item().value("b").label("Beta")),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<RadioApp>())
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

fn checked(app: &Headless, label: &str) -> bool {
    app.screen()
        .accessibility_state(&format!("label:{label}"))
        .unwrap()
        .checked
        == Some(Checked::True)
}

#[test]
fn pressing_a_row_selects_only_it_and_pressing_it_again_reports_nothing() {
    let mut app = start();
    press(&mut app, "label:Daily");
    press(&mut app, "label:Daily");
    assert!(checked(&app, "Daily"));
    assert!(!checked(&app, "Weekly"));
    assert_eq!(log(&app), "daily;");
}

#[test]
fn one_tab_stop_and_arrows_select_and_wrap() {
    let mut app = start();
    // Tab 落在选中的行,不是第一行
    key(&mut app, "tab");
    key(&mut app, "down");
    assert!(checked(&app, "Monthly"));
    key(&mut app, "down");
    assert!(checked(&app, "Daily"));
    key(&mut app, "up");
    assert!(checked(&app, "Monthly"));
    assert_eq!(log(&app), "monthly;daily;monthly;");
    // 下一个 Tab 离开整组
    key(&mut app, "tab");
    key(&mut app, "down");
    assert!(checked(&app, "Alpha"));
}

#[test]
fn a_controlled_group_stays_as_the_owner_holds_it() {
    let mut app = start();
    press(&mut app, "label:Beta");
    assert!(checked(&app, "Alpha"));
    assert!(!checked(&app, "Beta"));
}
