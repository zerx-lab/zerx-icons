use std::time::{Duration, SystemTime};

use nsh_core::Checked;
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::field::{field, field_label};

const SETTLE: Duration = Duration::from_millis(600);

#[component]
fn CheckboxApp() -> impl IntoElement {
    let log = signal(String::new());
    let report = move |name: &'static str| {
        move |next: &bool| log.update(|log| log.push_str(&format!("{name}={next};")))
    };
    let owned = signal(false);
    view()
        .items_start()
        .gap_4()
        .child(checkbox().aria_label("Own").on_checked_change(report("own")))
        .child(
            checkbox()
                .aria_label("Mixed")
                .indeterminate(true)
                .on_checked_change(report("mixed")),
        )
        .child(
            checkbox()
                .aria_label("Locked")
                .default_checked(true)
                .disabled(true)
                .on_checked_change(report("locked")),
        )
        .child(
            checkbox()
                .aria_label("Held")
                .checked(move || Some(owned.get()))
                .on_checked_change(report("held")),
        )
        .child(
            view()
                .test_id("owner")
                .w(px(80.0))
                .h(px(20.0))
                .on_press(move |_: &PressEvent| owned.set(true)),
        )
        .child(
            field()
                .child(checkbox().id("linked").on_checked_change(report("linked")))
                .child(field_label().html_for("linked").child("Remember me")),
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
        ..EngineConfig::new(windowed_root::<CheckboxApp>())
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
fn pointer_and_space_toggle_and_report() {
    let mut app = start();
    press(&mut app, "label:Own");
    assert_eq!(checked(&app, "Own"), Some(Checked::True));
    press(&mut app, "label:Own");
    assert_eq!(checked(&app, "Own"), Some(Checked::False));
    // 焦点在刚按过的框上
    key(&mut app, "space");
    assert_eq!(checked(&app, "Own"), Some(Checked::True));
    assert_eq!(log(&app), "own=true;own=false;own=true;");
}

#[test]
fn indeterminate_reports_true_and_disabled_ignores_input() {
    let mut app = start();
    assert_eq!(checked(&app, "Mixed"), Some(Checked::Mixed));
    press(&mut app, "label:Mixed");
    press(&mut app, "label:Locked");
    assert_eq!(checked(&app, "Locked"), Some(Checked::True));
    assert_eq!(log(&app), "mixed=true;");
}

#[test]
fn controlled_box_shows_only_what_the_owner_says() {
    let mut app = start();
    press(&mut app, "label:Held");
    assert_eq!(checked(&app, "Held"), Some(Checked::False));
    press(&mut app, "id:owner");
    assert_eq!(checked(&app, "Held"), Some(Checked::True));
    assert_eq!(log(&app), "held=true;");
}

#[test]
fn the_linked_label_names_and_toggles_it() {
    let mut app = start();
    press(&mut app, "Remember me");
    assert_eq!(checked(&app, "Remember me"), Some(Checked::True));
    assert_eq!(log(&app), "linked=true;");
}
