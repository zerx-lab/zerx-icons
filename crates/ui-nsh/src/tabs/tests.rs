use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

#[component]
fn TabsApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            tabs()
                .on_value_change(move |next: &SharedString| {
                    log.update(|log| {
                        log.push_str(next);
                        log.push(';');
                    })
                })
                .child(
                    tabs_list()
                        .aria_label("Views")
                        .child(tabs_item().value("overview").label("Overview"))
                        .child(tabs_item().value("activity").label("Activity"))
                        .child(tabs_item().value("members").label("Members")),
                )
                .child(tabs_panel().value("overview").child(text("Overview panel")))
                .child(tabs_panel().value("activity").child(text("Activity panel")))
                .child(tabs_panel().value("members").child(text("Members panel"))),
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
        ..EngineConfig::new(windowed_root::<TabsApp>())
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

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn the_first_tab_starts_selected_and_a_press_swaps_the_panel() {
    let mut app = start();
    assert!(shows(&app, "Overview panel"));
    press(&mut app, "label:Activity");
    assert!(shows(&app, "Activity panel"));
    assert!(!shows(&app, "Overview panel"));
    press(&mut app, "label:Activity");
    assert_eq!(log(&app), "activity;");
}

#[test]
fn arrows_only_move_focus_until_enter_or_space_selects() {
    let mut app = start();
    key(&mut app, "tab");
    key(&mut app, "right");
    assert!(shows(&app, "Overview panel"));
    key(&mut app, "enter");
    assert!(shows(&app, "Activity panel"));
    key(&mut app, "end");
    key(&mut app, "space");
    assert!(shows(&app, "Members panel"));
    // 到头后回到第一个
    key(&mut app, "right");
    key(&mut app, "enter");
    assert!(shows(&app, "Overview panel"));
    assert_eq!(log(&app), "activity;members;overview;");
}
