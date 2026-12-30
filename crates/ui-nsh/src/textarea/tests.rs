use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn TextareaApp() -> impl IntoElement {
    view()
        .w(px(384.0))
        .child(textarea().aria_label("Message"))
        .child(textarea().aria_label("Comment").disabled(true))
        .child(textarea().aria_label("Note").value(Some("kept".into())))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<TextareaApp>())
    })
    .unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn height(app: &Headless, label: &str) -> f32 {
    app.screen()
        .layout(&format!("label:{label}"))
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0
}

#[test]
fn it_grows_with_the_text_from_three_lines_to_ten() {
    let mut app = start();
    let least = height(&app, "Message");
    app.type_text("label:Message", "a\nb").unwrap();
    assert_eq!(height(&app, "Message"), least);
    app.type_text("label:Message", "\nc\nd\ne").unwrap();
    let grown = height(&app, "Message");
    assert!(grown > least, "{grown} <= {least}");
    app.type_text("label:Message", &"\nx".repeat(20)).unwrap();
    let most = height(&app, "Message");
    app.type_text("label:Message", "\ny\ny").unwrap();
    assert_eq!(height(&app, "Message"), most);
    assert!(most > grown);
}

#[test]
fn disabled_and_controlled_textareas_keep_their_text() {
    let mut app = start();
    assert!(app.type_text("label:Comment", "x").is_err());
    app.type_text("label:Note", "x").unwrap();
    let text = |label: &str| {
        app.screen()
            .input_text(&format!("label:{label}"))
            .unwrap()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text("Comment"), "");
    assert_eq!(text("Note"), "kept");
}
