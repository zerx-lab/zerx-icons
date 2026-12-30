//! `Slider` 的行为测试:指针、键盘、禁用、受控值、范围限制、点数字输入和提示气泡。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _, Modifiers, MouseButton,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, point, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<SliderValue>>>;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(40.))
            .child(div().w(px(288.)).child((self.0)(window, cx)))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn() -> Slider + 'static,
) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                build()
                    .on_value_change(move |value, _, _| log.borrow_mut().push(value))
                    .into_any_element()
            }))
        }
    });
    cx.run_until_parked();
    (cx, log)
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector)
}

fn hit(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    part(cx, "zx-slider-hit").expect("轨道应当在画面上")
}

/// 紧凑版里滑块中心落在 `percent` 处的坐标。
fn on_track(cx: &mut VisualTestContext, percent: f32) -> gpui::Point<Pixels> {
    let hit = hit(cx);
    let x = 10. + percent * (f32::from(hit.size.width) - 20.);
    point(hit.left() + px(x), hit.center().y)
}

/// 默认版里行内 `percent` 处的坐标。
fn on_row(cx: &mut VisualTestContext, percent: f32) -> gpui::Point<Pixels> {
    let hit = hit(cx);
    let x = 1. + percent * (f32::from(hit.size.width) - 2.);
    point(hit.left() + px(x), hit.center().y)
}

fn down(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

fn drag_to(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
}

fn up(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    down(cx, at);
    up(cx, at);
}

fn focus_next(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    cx.simulate_keystrokes(keystrokes);
    cx.run_until_parked();
}

fn single(value: f64) -> SliderValue {
    SliderValue::Single(value)
}

fn last(log: &Log) -> SliderValue {
    *log.borrow().last().expect("应当回调过")
}

fn pips() -> Slider {
    Slider::new("slider")
        .label("Roundness")
        .max(4.0)
        .default_value(2.0)
}

fn compact() -> Slider {
    Slider::new("slider")
        .default_value(50.0)
        .show_value(false)
}

#[gpui::test]
fn slider_row_press_and_drag_snap_to_pips(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, pips);
    let at = on_row(cx, 0.8);
    down(cx, at);
    assert_eq!(last(&log), single(3.0));
    let at = on_row(cx, 0.0);
    drag_to(cx, at);
    assert_eq!(last(&log), single(0.0));
    // 移出行外仍然跟着。
    drag_to(cx, point(at.x + px(600.), at.y + px(80.)));
    assert_eq!(last(&log), single(4.0));
    up(cx, at);
    let at = on_row(cx, 0.5);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    assert_eq!(last(&log), single(4.0), "松开后移动不再改值");
}

#[gpui::test]
fn slider_keyboard_steps_and_large_steps(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, compact);
    focus_next(cx);
    keys(cx, "right");
    assert_eq!(last(&log), single(51.0));
    keys(cx, "down");
    assert_eq!(last(&log), single(50.0));
    keys(cx, "pageup");
    assert_eq!(last(&log), single(60.0));
    keys(cx, "shift-left");
    assert_eq!(last(&log), single(50.0));
    keys(cx, "end");
    assert_eq!(last(&log), single(100.0));
    let count = log.borrow().len();
    keys(cx, "right");
    assert_eq!(log.borrow().len(), count, "到头不再回调");
    keys(cx, "home");
    assert_eq!(last(&log), single(0.0));
}

#[gpui::test]
fn slider_decimal_steps_report_clean_numbers(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || {
        Slider::new("slider")
            .max(1.0)
            .step(0.1)
            .default_value(0.2)
            .show_value(false)
    });
    focus_next(cx);
    keys(cx, "right");
    assert_eq!(last(&log), single(0.3));
}

#[gpui::test]
fn slider_uneven_steps_move_by_list_position(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || {
        Slider::new("slider")
            .steps([0.1, 0.5, 0.7, 1.1, 1.3])
            .default_value(0.7)
            .show_value(false)
    });
    focus_next(cx);
    keys(cx, "right");
    assert_eq!(last(&log), single(1.1));
    keys(cx, "home");
    assert_eq!(last(&log), single(0.1));
    keys(cx, "pageup");
    assert_eq!(last(&log), single(1.3));
    // 点在 0.5 和 0.7 之间偏左处,吸附到较近的一项。
    let at = on_track(cx, (0.58 - 0.1) / 1.2);
    click(cx, at);
    assert_eq!(last(&log), single(0.5));
}

#[gpui::test]
fn slider_extra_area_beside_the_track_reaches_the_ends(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, compact);
    let hit = hit(cx);
    click(cx, point(hit.left() - px(5.), hit.center().y));
    assert_eq!(last(&log), single(0.0));
    click(cx, point(hit.right() + px(5.), hit.center().y));
    assert_eq!(last(&log), single(100.0));
}

#[gpui::test]
fn slider_disabled_ignores_pointer_and_keyboard(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || compact().disabled(true));
    let at = on_track(cx, 0.9);
    click(cx, at);
    focus_next(cx);
    keys(cx, "right end");
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn slider_controlled_thumb_stays_on_the_parents_value(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || {
        Slider::new("slider").value(20.0).show_value(false)
    });
    let at = on_track(cx, 0.9);
    click(cx, at);
    assert_eq!(last(&log), single(90.0));
    for _ in 0..8 {
        frame(cx, 100);
    }
    let thumb = part(cx, "zx-slider-thumb-0").unwrap().center().x;
    let expected = on_track(cx, 0.2).x;
    assert!((thumb - expected).abs() < px(1.), "滑块回到受控值处");
}

#[gpui::test]
fn slider_range_thumbs_cannot_pass_each_other(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || {
        Slider::new("slider")
            .default_value([25.0, 75.0])
            .show_value(false)
    });
    let from = on_track(cx, 0.25);
    down(cx, from);
    let past = on_track(cx, 0.95);
    drag_to(cx, past);
    up(cx, past);
    // 指针拖动时两个滑块中心至少相距 10px。
    let SliderValue::Range(start, end) = last(&log) else {
        panic!("范围滑块应当回调范围值");
    };
    assert_eq!(end, 75.0);
    assert!((70.0..73.0).contains(&start), "start = {start}");

    focus_next(cx);
    keys(cx, "end");
    assert_eq!(last(&log), SliderValue::Range(75.0, 75.0), "键盘可以相等");
}

#[gpui::test]
fn slider_typing_a_number_commits_clamped_and_escape_cancels(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, || {
        Slider::new("slider")
            .size(ZxSize::Compact)
            .step(5.0)
            .default_value(25.0)
    });
    let number = part(cx, "zx-slider-number-0").unwrap().center();
    click(cx, number);
    frame(cx, 16);
    cx.simulate_input("42");
    keys(cx, "enter");
    assert_eq!(last(&log), single(40.0), "吸附到步进");

    let number = part(cx, "zx-slider-number-0").unwrap().center();
    click(cx, number);
    frame(cx, 16);
    cx.simulate_input("900");
    keys(cx, "enter");
    assert_eq!(last(&log), single(100.0));

    let count = log.borrow().len();
    let number = part(cx, "zx-slider-number-0").unwrap().center();
    click(cx, number);
    frame(cx, 16);
    cx.simulate_input("7");
    keys(cx, "escape");
    assert!(part(cx, "zx-slider-editor").is_none());
    assert_eq!(log.borrow().len(), count);
}

#[gpui::test]
fn slider_bubble_waits_before_showing_and_hides_on_press(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, compact_with_value);
    let at = on_track(cx, 0.3);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
    frame(cx, 60);
    assert!(part(cx, "zx-slider-bubble").is_none(), "扫过时不出现");
    frame(cx, 60);
    frame(cx, 100);
    assert!(part(cx, "zx-slider-bubble").is_some());
    down(cx, at);
    frame(cx, 100);
    frame(cx, 100);
    assert!(part(cx, "zx-slider-bubble").is_none());
}

fn compact_with_value() -> Slider {
    Slider::new("slider")
        .size(ZxSize::Compact)
        .default_value(50.0)
}
