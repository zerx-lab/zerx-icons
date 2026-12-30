use std::time::{Duration, SystemTime};

use nsh_core::Checked;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

#[component]
fn SwitchApp() -> impl IntoElement {
    let log = signal(String::new());
    let report = move |name: &'static str| {
        move |next: &bool| log.update(|log| log.push_str(&format!("{name}={next};")))
    };
    view()
        .items_start()
        .gap_4()
        .child(switch().label("Sync").on_checked_change(report("sync")))
        .child(
            switch()
                .label("Beta")
                .disabled(true)
                .on_checked_change(report("beta")),
        )
        .child(
            switch()
                .label("Held")
                .checked(Some(false))
                .on_checked_change(report("held")),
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
        ..EngineConfig::new(windowed_root::<SwitchApp>())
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

fn drag(app: &mut Headless, label: &str, dx: f32) {
    app.drag(
        &format!("label:{label}"),
        point(px(dx), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn checked(app: &Headless, label: &str) -> Option<Checked> {
    app.screen()
        .accessibility_state(&format!("label:{label}"))
        .unwrap()
        .checked
}

#[test]
fn the_track_the_row_and_the_keyboard_each_toggle_once() {
    let mut app = start();
    press(&mut app, "label:Sync");
    assert_eq!(checked(&app, "Sync"), Some(Checked::True));
    press(&mut app, "Sync");
    assert_eq!(checked(&app, "Sync"), Some(Checked::False));
    key(&mut app, "tab");
    key(&mut app, "space");
    key(&mut app, "enter");
    assert_eq!(
        log(&app),
        "sync=true;sync=false;sync=true;sync=false;"
    );
}

#[test]
fn a_drag_commits_the_side_it_is_released_on() {
    let mut app = start();
    drag(&mut app, "Sync", 30.0);
    assert_eq!(checked(&app, "Sync"), Some(Checked::True));
    // 已经在右端,再往右拖不改变
    drag(&mut app, "Sync", 30.0);
    drag(&mut app, "Sync", -30.0);
    assert_eq!(checked(&app, "Sync"), Some(Checked::False));
    assert_eq!(log(&app), "sync=true;sync=false;");
}

#[test]
fn disabled_and_controlled_switches_keep_their_state() {
    let mut app = start();
    assert!(app.press("label:Beta").is_err());
    let _ = app.drag("label:Beta", point(px(30.0), px(0.0)), DragOptions::default());
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(checked(&app, "Beta"), Some(Checked::False));
    press(&mut app, "label:Held");
    assert_eq!(checked(&app, "Held"), Some(Checked::False));
    assert_eq!(log(&app), "held=true;");
}
