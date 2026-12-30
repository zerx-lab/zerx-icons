use std::time::{Duration, SystemTime};

use nsh_core::element::desktop::current_window;
use nsh_core::geometry::{point, px};
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, TouchAction, TouchPointer, windowed_root};

use super::*;
use crate::theme::{ThemeConfig, set_theme};
use crate::tokens;

const FRAME: Duration = Duration::from_micros(16_667);

#[component]
fn DragApp() -> impl IntoElement {
    let log = signal(String::new());
    let presses = signal(0_u32);
    let report = signal(String::new());
    let snap = signal(DragSnap::default());
    let bounds = signal(DragBounds::default());
    let target = component_ref::<Drag>();
    let window = current_window();
    on_key("m", move |_| {
        // 最小化让窗口失去焦点,过一会儿恢复,屏幕上才读得到结果
        window.minimize();
        let shown = window.clone();
        set_timeout(Duration::from_millis(100), move || shown.restore());
    });
    on_key("1", move |_| {
        snap.set(DragSnap {
            x: vec![0.0, 200.0, 400.0],
            y: Vec::new(),
        });
    });
    on_key("2", move |_| {
        snap.set(DragSnap {
            x: vec![60.0],
            y: Vec::new(),
        });
    });
    on_key("b", move |_| {
        bounds.set(DragBounds {
            x: Some(DragRange {
                min: 0.0,
                max: 100.0,
            }),
            y: None,
        });
    });
    on_key("r", move |_| {
        set_theme(ThemeConfig {
            reduced_motion: Some(true),
            ..ThemeConfig::default()
        });
    });
    on_key("p", move |_| {
        let Some(api) = target.api::<DragApi>() else {
            return;
        };
        let (x, y) = api.translate();
        spawn(async move {
            let (x, y) = (x.value().await, y.value().await);
            report.set(format!("{x} {y}"));
        });
    });
    view()
        .items_start()
        .child(
            drag()
                .axis(DragAxis::X)
                .snap(move || snap.get())
                .bounds(move || bounds.get())
                .on_release(move |o: &DragOffset| {
                    log.update(|log| log.push_str(&format!("release {};", o.x.round())));
                })
                .on_cancel(move || log.update(|log| log.push_str("cancel;")))
                .component_ref(&target)
                .child(
                    view()
                        .test_id("box")
                        .w(px(100.0))
                        .h(px(40.0))
                        .on_press(move || presses.update(|n| *n += 1))
                        .child(text("box")),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
        .child(text(move || format!("presses {}", presses.get())))
        .child(text(move || report.get()).test_id("report"))
}

fn start(environment: Environment) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment,
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<DragApp>())
    })
    .unwrap();
    app.wait_for("id:box").unwrap();
    app
}

fn touch_app() -> Headless {
    start(Environment::default())
}

fn mouse_app() -> Headless {
    start(Environment {
        os: Os::MacOs,
        ..Environment::default()
    })
}

fn x(app: &mut Headless) -> f32 {
    app.press_key("p").unwrap();
    let report = app.screen().match_texts("id:report").unwrap().remove(0);
    report.split(' ').next().unwrap().parse().unwrap()
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().remove(0)
}

fn step(app: &mut Headless, action: TouchAction) {
    app.touch(&[TouchPointer::new(1, vec![action])]).unwrap();
}

fn down(app: &mut Headless) {
    step(
        app,
        TouchAction::Down {
            target: "id:box".into(),
            position: None,
        },
    );
}

/// 手指移到按下处右边 `dx` 的位置(盒子中心是 50, 20)。
fn move_to(app: &mut Headless, dx: f32) {
    step(
        app,
        TouchAction::Move {
            position: point(px(50.0 + dx), px(20.0)),
        },
    );
}

fn pause(app: &mut Headless, millis: u64) {
    step(
        app,
        TouchAction::Pause {
            duration: Some(Duration::from_millis(millis)),
        },
    );
}

fn close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.6,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn a_mouse_click_below_the_start_distance_still_clicks() {
    let mut app = mouse_app();
    app.drag_and_hold("id:box", point(px(3.0), px(0.0)), DragOptions::default())
        .unwrap();
    close(x(&mut app), 0.0);
    app.drop_held().unwrap();
    app.wait_for("presses 1").unwrap();

    app.drag_and_hold("id:box", point(px(30.0), px(0.0)), DragOptions::default())
        .unwrap();
    close(x(&mut app), 30.0);
    app.drop_held().unwrap();
    app.wait_for("presses 1").unwrap();
    assert_eq!(log(&app), "release 30;");
}

#[test]
fn the_start_distance_is_4_for_a_mouse_and_8_for_a_finger() {
    let mut app = mouse_app();
    app.drag_and_hold("id:box", point(px(5.0), px(0.0)), DragOptions::default())
        .unwrap();
    close(x(&mut app), 5.0);
    app.drop_held().unwrap();

    let mut app = touch_app();
    down(&mut app);
    move_to(&mut app, 6.0);
    close(x(&mut app), 0.0);
    move_to(&mut app, 10.0);
    // 越过后补上已走的距离
    close(x(&mut app), 10.0);
}

#[test]
fn a_fast_throw_lands_on_the_snap_nearest_the_projection() {
    let mut app = touch_app();
    app.press_key("1").unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    step(&mut app, TouchAction::Up);
    assert_eq!(log(&app), "release 400;");
    close(x(&mut app), 400.0);
}

#[test]
fn resting_before_the_release_picks_the_snap_nearest_the_current_place() {
    let mut app = touch_app();
    app.press_key("1").unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    pause(&mut app, 50);
    step(&mut app, TouchAction::Up);
    assert_eq!(log(&app), "release 0;");
    close(x(&mut app), 0.0);
}

#[test]
fn the_first_frames_after_release_carry_the_release_velocity() {
    let mut app = touch_app();
    // 停靠点就在松手处:之后的位移全部来自松手速度
    app.press_key("2").unwrap();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 30.0);
    move_to(&mut app, 60.0);
    step(&mut app, TouchAction::Up);
    let velocity = 30.0 / FRAME.as_secs_f32();
    // 临界阻尼弹簧:x(t) = v·t·e^(-ωt)
    let omega = tokens::Spring::MODERATE.stiffness.sqrt();
    let after = |frames: f32| {
        let t = frames * FRAME.as_secs_f32();
        60.0 + velocity * t * (-omega * t).exp()
    };
    let first = x(&mut app);
    app.run_for(FRAME).unwrap();
    let second = x(&mut app);
    // 抬起那一帧时钟可能已经走了一帧
    let base = if (first - 60.0).abs() < 0.6 { 0.0 } else { 1.0 };
    close(first, after(base));
    close(second, after(base + 1.0));
}

#[test]
fn a_release_without_snaps_glides_at_the_release_velocity() {
    let mut app = touch_app();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 30.0);
    move_to(&mut app, 60.0);
    step(&mut app, TouchAction::Up);
    let first = x(&mut app);
    app.run_for(FRAME).unwrap();
    let second = x(&mut app);
    // 1800pt/s,一帧内衰减很少
    let frame = 30.0;
    assert!((second - first - frame).abs() < 1.5, "{first} -> {second}");
    // 速度 × 0.5s
    assert_eq!(log(&app), "release 960;");
}

#[test]
fn grabbing_again_in_flight_stops_where_it_is() {
    let mut app = touch_app();
    app.press_key("1").unwrap();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    step(&mut app, TouchAction::Up);
    app.run_for(FRAME * 3).unwrap();
    let flying = x(&mut app);
    assert!(flying > 80.0 && flying < 390.0, "{flying}");

    down(&mut app);
    let held = x(&mut app);
    // 停下的指令过一帧才到原生端
    assert!(held >= flying && held - flying < 60.0, "{flying} -> {held}");
    app.run_for(FRAME * 5).unwrap();
    close(x(&mut app), held);
    move_to(&mut app, 20.0);
    close(x(&mut app), held + 20.0);
}

#[test]
fn a_tap_on_a_flying_object_releases_it_without_clicking() {
    let mut app = touch_app();
    app.press_key("1").unwrap();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    step(&mut app, TouchAction::Up);
    app.run_for(FRAME * 2).unwrap();
    app.press("id:box").unwrap();
    let held = x(&mut app);
    app.run_for(Duration::from_secs(1)).unwrap();
    // 零速度松手:停到离停住处最近的停靠点
    let nearest = if held < 100.0 {
        0.0
    } else if held < 300.0 {
        200.0
    } else {
        400.0
    };
    close(x(&mut app), nearest);
    assert_eq!(log(&app), format!("release 400;release {nearest};"));
    app.wait_for("presses 0").unwrap();
    // 停稳以后的点按照常是点击
    app.press("id:box").unwrap();
    app.wait_for("presses 1").unwrap();
}

#[test]
fn escape_returns_to_the_start_and_only_reports_a_cancel() {
    let mut app = mouse_app();
    app.drag_and_hold("id:box", point(px(50.0), px(0.0)), DragOptions::default())
        .unwrap();
    close(x(&mut app), 50.0);
    app.press_key("escape").unwrap();
    close(x(&mut app), 0.0);
    app.drop_held().unwrap();
    close(x(&mut app), 0.0);
    assert_eq!(log(&app), "cancel;");
    app.wait_for("presses 0").unwrap();
}

#[test]
fn a_cancelled_touch_returns_to_the_start() {
    let mut app = touch_app();
    down(&mut app);
    move_to(&mut app, 50.0);
    step(&mut app, TouchAction::Cancel);
    close(x(&mut app), 0.0);
    assert_eq!(log(&app), "cancel;");
}

#[test]
fn a_window_losing_focus_cancels() {
    let mut app = mouse_app();
    app.drag_and_hold("id:box", point(px(50.0), px(0.0)), DragOptions::default())
        .unwrap();
    close(x(&mut app), 50.0);
    // 最小化让窗口失去焦点
    app.press_key("m").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    close(x(&mut app), 0.0);
    assert_eq!(log(&app), "cancel;");
}

#[test]
fn reduced_motion_tracks_the_pointer_and_lands_at_once() {
    let mut app = start(Environment {
        reduce_motion: true,
        ..Environment::default()
    });
    app.press_key("1").unwrap();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    close(x(&mut app), 70.0);
    step(&mut app, TouchAction::Up);
    close(x(&mut app), 400.0);
}

#[test]
fn the_theme_can_turn_reduced_motion_on_by_itself() {
    let mut app = touch_app();
    app.press_key("r").unwrap();
    app.press_key("1").unwrap();
    app.pause_clock().unwrap();
    down(&mut app);
    move_to(&mut app, 40.0);
    move_to(&mut app, 70.0);
    step(&mut app, TouchAction::Up);
    let landed = x(&mut app);
    assert!([0.0, 200.0, 400.0].contains(&landed), "停在途中 {landed}");
}

#[test]
fn past_the_bounds_it_resists_and_returns_to_the_edge() {
    let mut app = touch_app();
    app.press_key("b").unwrap();
    down(&mut app);
    move_to(&mut app, 200.0);
    // (1 - 1/(0.55·100/100 + 1))·100
    close(x(&mut app), 100.0 + (1.0 - 1.0 / 1.55) * 100.0);
    pause(&mut app, 50);
    step(&mut app, TouchAction::Up);
    close(x(&mut app), 100.0);
    assert_eq!(log(&app), "release 100;");
}
