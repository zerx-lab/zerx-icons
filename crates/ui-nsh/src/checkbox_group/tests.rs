use std::time::{Duration, SystemTime};

use nsh_core::Checked;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

#[component]
fn GroupApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .gap_4()
        .child(
            checkbox_group()
                .aria_label("Channels")
                .default_value(vec![SharedString::from("push")])
                .on_value_change(move |next: &Vec<SharedString>| {
                    log.update(|log| {
                        log.push_str(&next.join(","));
                        log.push(';');
                    })
                })
                .child(checkbox_item().value("email").label("Email"))
                .child(checkbox_item().value("push").label("Push"))
                .child(checkbox_item().value("sms").label("SMS")),
        )
        .child(
            checkbox_group()
                .aria_label("Held")
                .value(Some(Vec::new()))
                .child(checkbox_item().value("a").label("Alpha")),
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
        ..EngineConfig::new(windowed_root::<GroupApp>())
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

fn checked(app: &Headless, label: &str) -> Option<Checked> {
    app.screen()
        .accessibility_state(&format!("label:{label}"))
        .unwrap()
        .checked
}

#[test]
fn rows_toggle_independently_and_report_in_row_order() {
    let mut app = start();
    press(&mut app, "label:SMS");
    press(&mut app, "label:Email");
    press(&mut app, "label:Push");
    assert_eq!(checked(&app, "Email"), Some(Checked::True));
    assert_eq!(checked(&app, "Push"), Some(Checked::False));
    assert_eq!(log(&app), "push,sms;email,push,sms;email,sms;");
}

#[test]
fn arrows_move_focus_without_toggling_and_space_toggles() {
    let mut app = start();
    key(&mut app, "tab");
    key(&mut app, "down");
    key(&mut app, "down");
    assert_eq!(log(&app), "");
    key(&mut app, "space");
    assert_eq!(checked(&app, "SMS"), Some(Checked::True));
    // 到头后回到第一行
    key(&mut app, "home");
    key(&mut app, "enter");
    assert_eq!(checked(&app, "Email"), Some(Checked::True));
}

#[test]
fn a_controlled_group_stays_as_the_owner_holds_it() {
    let mut app = start();
    press(&mut app, "label:Alpha");
    assert_eq!(checked(&app, "Alpha"), Some(Checked::False));
}
