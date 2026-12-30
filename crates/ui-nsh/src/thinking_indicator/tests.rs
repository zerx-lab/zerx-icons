use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn IndicatorApp() -> impl IntoElement {
    view()
        .w(px(300.0))
        .items_start()
        .child(view().test_id("box").child(thinking_indicator()))
        .child(
            view()
                .test_id("bare")
                .child(thinking_indicator().show_icon(false)),
        )
}

fn start(reduce_motion: bool) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            reduce_motion,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<IndicatorApp>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn wait(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

/// 第一个指示器当前显示的词。
fn visible(app: &Headless) -> Vec<&'static str> {
    WORDS
        .into_iter()
        .filter(|word| {
            app.screen()
                .selected(&format!("id:box >> id:thinking-{word}"))
                .unwrap()
        })
        .collect()
}

fn width(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0
}

#[test]
fn the_word_rotates_every_four_seconds_without_moving_the_line() {
    let mut app = start(false);
    assert_eq!(visible(&app), ["Thinking"]);
    let line = width(&app, "id:box");
    wait(&mut app, 3000);
    assert_eq!(visible(&app), ["Thinking"]);
    wait(&mut app, 1500);
    assert_eq!(visible(&app), ["Pondering"]);
    assert_eq!(width(&app, "id:box"), line);
    wait(&mut app, 12_000);
    assert_eq!(visible(&app), ["Thinking"]);
}

#[test]
fn it_announces_one_status_and_the_glyph_is_optional() {
    let app = start(false);
    assert_eq!(app.screen().count("label:Thinking…").unwrap(), 2);
    assert_eq!(app.screen().count("id:box >> id:thinking-glyph").unwrap(), 1);
    assert_eq!(app.screen().count("id:bare >> id:thinking-glyph").unwrap(), 0);
}

#[test]
fn reduced_motion_keeps_the_first_word() {
    let mut app = start(true);
    wait(&mut app, 9000);
    assert_eq!(visible(&app), ["Thinking"]);
}
