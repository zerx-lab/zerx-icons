//! CarouselDots 的行为:点击、键盘、受控值、自动播放与边界。

use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::carousel_dots::{CarouselAutoplay, JsFn, carousel_dots};

/// 一页的停留时间,由使用者传入。
const DWELL: f64 = 1000.0;

fn record(log: Signal<String>) -> impl Fn(&u32) + 'static {
    move |index: &u32| log.update(|log| log.push_str(&format!("{index};")))
}

fn autoplay(looped: bool, paused: bool) -> CarouselAutoplay {
    CarouselAutoplay {
        enabled: true,
        duration: DWELL,
        paused,
        looped,
    }
}

#[component]
fn UncontrolledApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            carousel_dots()
                .count(3)
                .default_value(1)
                .on_value_change(record(log)),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn ControlledApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            carousel_dots()
                .count(3)
                .value(Some(0))
                .get_label(JsFn::new(|index| format!("Show {index}")))
                .autoplay(autoplay(true, false))
                .on_value_change(record(log)),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn AutoplayApp() -> impl IntoElement {
    let log = signal(String::new());
    let paused = signal(true);
    view()
        .items_start()
        .child(
            carousel_dots()
                .count(2)
                .autoplay(move || autoplay(false, paused.get()))
                .on_value_change(record(log)),
        )
        .child(text("resume").on_press(move || paused.set(false)))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn LoopApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            carousel_dots()
                .count(2)
                .autoplay(autoplay(true, false))
                .on_value_change(record(log)),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn EmptyApp() -> impl IntoElement {
    view()
        .items_start()
        .child(carousel_dots().count(0))
        .child(carousel_dots().count(2).value(Some(5)))
}

/// 时钟暂停:自动播放一直要帧,不暂停的话每步会被推进到应用空闲为止。
fn start_with<C: Component<Props: Default>>(reduce_motion: bool) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            reduce_motion,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    run(&mut app, 32);
    app
}

fn run(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn selected(app: &Headless, label: &str) -> bool {
    app.screen().selected(&format!("label:{label}")).unwrap()
}

#[test]
fn click_selects_a_dot() {
    let mut app = start_with::<UncontrolledApp>(false);
    assert!(selected(&app, "Go to slide 2"));
    app.press("label:Go to slide 3").unwrap();
    run(&mut app, 100);
    assert!(selected(&app, "Go to slide 3"));
    assert!(!selected(&app, "Go to slide 2"));
    // 点当前点也回调
    app.press("label:Go to slide 3").unwrap();
    run(&mut app, 100);
    assert_eq!(log(&app), "2;2;");
}

#[test]
fn keyboard_tabs_through_dots_and_selects() {
    let mut app = start_with::<UncontrolledApp>(false);
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    run(&mut app, 100);
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    run(&mut app, 100);
    assert_eq!(log(&app), "0;2;");
    assert!(selected(&app, "Go to slide 3"));
}

#[test]
fn controlled_value_waits_for_the_owner_and_autoplay_reports_once() {
    let mut app = start_with::<ControlledApp>(false);
    run(&mut app, 3000);
    assert_eq!(log(&app), "1;");
    assert!(selected(&app, "Show 0"));
    app.press("label:Show 2").unwrap();
    run(&mut app, 100);
    assert!(selected(&app, "Show 0"));
    assert_eq!(log(&app), "1;2;");
}

#[test]
fn autoplay_holds_while_paused_and_stops_on_the_last_slide() {
    let mut app = start_with::<AutoplayApp>(false);
    run(&mut app, 3000);
    assert_eq!(log(&app), "");
    app.press("resume").unwrap();
    run(&mut app, 500);
    assert_eq!(log(&app), "");
    run(&mut app, 4000);
    assert_eq!(log(&app), "1;");
    assert!(selected(&app, "Go to slide 2"));
}

#[test]
fn autoplay_wraps_to_the_first_slide() {
    let mut app = start_with::<LoopApp>(false);
    run(&mut app, 2500);
    assert_eq!(log(&app), "1;0;");
}

#[test]
fn reduced_motion_never_advances() {
    let mut app = start_with::<LoopApp>(true);
    run(&mut app, 5000);
    assert_eq!(log(&app), "");
}

#[test]
fn empty_and_out_of_range_render_without_a_current_dot() {
    let app = start_with::<EmptyApp>(false);
    assert_eq!(app.screen().count("role:button").unwrap(), 2);
    assert!(!selected(&app, "Go to slide 1"));
    assert!(!selected(&app, "Go to slide 2"));
}
