use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn GroupApp() -> impl IntoElement {
    let error = signal(SharedString::from("Invalid address"));
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            input_group()
                .child(
                    input_field()
                        .label("Email")
                        .default_value("bad@")
                        .error(move || error.get())
                        .on_value_change(move |value: &SharedString| {
                            log.set(value.to_string());
                            error.set(SharedString::default());
                        }),
                )
                .child(input_field().label("Secret").label_hidden(true))
                .child(input_field().label("Off").disabled(true)),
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
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn value(app: &Headless, label: &str) -> String {
    app.screen()
        .input_text(&format!("label:{label}"))
        .unwrap()
        .unwrap()
        .to_owned()
}

#[test]
fn pressing_the_label_focuses_its_field() {
    let mut app = start();
    app.press("text:Email").unwrap();
    app.press_char("x").unwrap();
    assert_eq!(value(&app, "Email"), "bad@x");
}

#[test]
fn the_error_describes_the_field_until_it_is_cleared() {
    let mut app = start();
    let described = |app: &Headless| {
        app.screen()
            .accessibility(Some("label:Email"))
            .unwrap()
            .unwrap()
            .description
    };
    assert_eq!(described(&app).as_deref(), Some("Invalid address"));
    app.type_text("label:Email", "a").unwrap();
    assert_eq!(app.screen().match_texts("id:log").unwrap()[0], "bad@a");
    assert_eq!(described(&app), None);
    assert!(!app.screen().shows("Invalid address"));
}

#[test]
fn a_hidden_label_still_names_the_field() {
    let mut app = start();
    assert!(!app.screen().shows("Secret"));
    app.type_text("label:Secret", "s").unwrap();
    assert_eq!(value(&app, "Secret"), "s");
}

#[test]
fn a_disabled_field_takes_no_text() {
    let mut app = start();
    assert!(app.type_text("label:Off", "x").is_err());
    assert_eq!(value(&app, "Off"), "");
}
