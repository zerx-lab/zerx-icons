use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::input::input;

fn item(message: &str) -> Option<FieldErrorItem> {
    Some(FieldErrorItem {
        message: Some(message.to_owned().into()),
    })
}

#[component]
fn FieldApp() -> impl IntoElement {
    let broken = signal(true);
    view()
        .w(px(320.0))
        .items_start()
        .child(
            field()
                .child(field_label().html_for("user").child("Username"))
                .child(input().id("user"))
                .child(field_description().children("Pick a unique name."))
                .child(field_error().errors(move || {
                    if broken.get() {
                        vec![item("Too short"), None, item("Too short"), item("No spaces")]
                    } else {
                        Vec::new()
                    }
                })),
        )
        .child(
            view()
                .test_id("fix")
                .w(px(100.0))
                .h(px(20.0))
                .on_press(move |_: &PressEvent| broken.set(false)),
        )
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<FieldApp>())
    })
    .unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn description(app: &Headless) -> String {
    app.screen()
        .accessibility(Some("label:Username"))
        .unwrap()
        .unwrap()
        .description
        .unwrap_or_default()
}

#[test]
fn pressing_the_label_focuses_the_control_it_names() {
    let mut app = start();
    app.press("text:Username").unwrap();
    app.press_char("a").unwrap();
    assert_eq!(
        app.screen().input_text("label:Username").unwrap(),
        Some("a")
    );
}

#[test]
fn help_and_errors_describe_the_control_and_leave_with_the_error() {
    let mut app = start();
    assert_eq!(
        description(&app),
        "Pick a unique name. Too short No spaces"
    );
    assert_eq!(app.screen().count("text:Too short").unwrap(), 1);

    app.press("id:fix").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(!app.screen().shows("Too short"));
    assert_eq!(description(&app), "Pick a unique name.");
}
