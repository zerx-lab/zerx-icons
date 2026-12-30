use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;
use crate::theme::Size;

const SETTLE: Duration = Duration::from_millis(600);
/// 轨道宽度;命中盒两端各外扩 8px。
const WIDE: f32 = 220.0;

fn record(log: Signal<String>) -> impl Fn(&SliderValue) + 'static {
    move |next: &SliderValue| {
        log.update(|log| {
            match *next {
                SliderValue::Single(v) => log.push_str(&format!("{v};")),
                SliderValue::Range(a, b) => log.push_str(&format!("{a}-{b};")),
            };
        })
    }
}

fn frame(log: Signal<String>, child: impl IntoElement) -> impl IntoElement {
    view()
        .w(px(WIDE))
        .child(child)
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn CompactApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        slider()
            .size(Size::Compact)
            .value_position(SliderValuePosition::Top)
            .default_value(SliderValue::Single(50.0))
            .on_value_change(record(log)),
    )
}

#[component]
fn RangeApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        slider()
            .value_position(SliderValuePosition::Tooltip)
            .default_value(SliderValue::Range(20.0, 60.0))
            .on_value_change(record(log)),
    )
}

#[component]
fn ListApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        slider()
            .steps(vec![0.1, 0.5, 0.7, 1.1, 1.3])
            .default_value(SliderValue::Single(0.7))
            .on_value_change(record(log)),
    )
}

#[component]
fn PipsApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        slider()
            .size(Size::Default)
            .label("Roundness")
            .max(4.0)
            .default_value(SliderValue::Single(2.0))
            .on_value_change(record(log)),
    )
}

#[component]
fn DisabledApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        slider()
            .show_value(true)
            .disabled(true)
            .default_value(SliderValue::Single(50.0))
            .on_value_change(record(log)),
    )
}

fn start<C: Component<Props: Default>>() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

/// 最后一次报告的值。
fn last(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
        .split_terminator(';')
        .next_back()
        .unwrap_or_default()
        .to_owned()
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

/// 从轨道中点按下,横移 `dx` 后松手。
fn drag_track(app: &mut Headless, dx: f32) {
    // 禁用时找不到可拖的目标
    let _ = app.drag(
        "id:zx-slider-track",
        point(px(dx), px(0.0)),
        DragOptions::default(),
    );
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn arrows_step_shift_steps_by_ten_and_home_end_reach_the_edges() {
    let mut app = start::<CompactApp>();
    key(&mut app, "tab");
    key(&mut app, "right");
    assert_eq!(last(&app), "51");
    key(&mut app, "shift+right");
    assert_eq!(last(&app), "61");
    key(&mut app, "end");
    assert_eq!(last(&app), "100");
    key(&mut app, "right");
    key(&mut app, "home");
    assert_eq!(last(&app), "0");
}

#[test]
fn a_drag_on_the_track_follows_and_clamps_at_both_ends() {
    let mut app = start::<CompactApp>();
    drag_track(&mut app, WIDE);
    assert_eq!(last(&app), "100");
    drag_track(&mut app, -WIDE);
    assert_eq!(last(&app), "0");
    // 原地按一下即跳到按下处
    drag_track(&mut app, 0.0);
    assert_eq!(last(&app), "50");
}

#[test]
fn a_range_drag_moves_only_the_nearer_thumb() {
    let mut app = start::<RangeApp>();
    drag_track(&mut app, WIDE);
    assert_eq!(last(&app), "20-100");
}

#[test]
fn a_value_list_steps_between_its_values() {
    let mut app = start::<ListApp>();
    key(&mut app, "tab");
    key(&mut app, "right");
    assert_eq!(last(&app), "1.1");
    key(&mut app, "home");
    assert_eq!(last(&app), "0.1");
}

#[test]
fn the_row_design_snaps_presses_to_its_dots() {
    let mut app = start::<PipsApp>();
    drag_track(&mut app, WIDE);
    assert_eq!(last(&app), "4");
    drag_track(&mut app, -WIDE / 4.0);
    assert_eq!(last(&app), "1");
}

#[test]
fn typing_a_value_clamps_and_snaps_and_bad_input_is_dropped() {
    let mut app = start::<CompactApp>();
    // 数值本身就是编辑入口,`shown` 是它现在显示的文字
    let mut enter = |shown: &str, typed: &str| {
        app.press(shown).unwrap();
        app.fast_forward(SETTLE).unwrap();
        app.type_text("label:Edit slider value", typed).unwrap();
        key(&mut app, "enter");
        last(&app)
    };
    assert_eq!(enter("50", "nope"), "");
    assert_eq!(enter("50", "500"), "100");
    assert_eq!(enter("100", "72.4"), "72");
}

#[test]
fn disabled_ignores_pointer_and_keys() {
    let mut app = start::<DisabledApp>();
    drag_track(&mut app, -WIDE);
    key(&mut app, "tab");
    key(&mut app, "right");
    assert_eq!(last(&app), "");
}
