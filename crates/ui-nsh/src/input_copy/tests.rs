use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn CopyApp() -> impl IntoElement {
    let copies = signal(0_u32);
    view()
        .w(px(288.0))
        .child(
            input_copy()
                .label("Link")
                .value("https://example.com")
                .on_copy(move || copies.update(|n| *n += 1)),
        )
        .child(
            input_copy()
                .label("Invite")
                .value("SECRET")
                .disabled(true)
                .on_copy(move || copies.update(|n| *n += 1)),
        )
        .child(text(move || format!("copies {}", copies.get())))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<CopyApp>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app
}

fn wait(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

#[test]
fn pressing_the_row_copies_and_the_confirmation_reverts() {
    let mut app = start();
    app.press("label:Copy Link").unwrap();
    wait(&mut app, 50);
    assert_eq!(app.screen().clipboard(), Some("https://example.com"));
    assert!(app.screen().shows("copies 1"));
    assert_eq!(app.screen().count("label:Copied").unwrap(), 1);

    wait(&mut app, 2100);
    assert_eq!(app.screen().count("label:Copy Link").unwrap(), 1);
}

#[test]
fn a_disabled_row_copies_nothing() {
    let mut app = start();
    assert!(app.press("text:SECRET").is_err());
    wait(&mut app, 50);
    assert_eq!(app.screen().clipboard(), None);
    assert!(app.screen().shows("copies 0"));
}
