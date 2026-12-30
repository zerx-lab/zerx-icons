//! `NumberField` 的行为测试:提交草稿、步进、长按、拖动标签与受控值。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div,
    point, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child(div().w(px(176.)).child((self.0)(window, cx)))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

const INPUT: &str = "zx-number-field-input";

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let at = element(cx, id).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

/// 全选框里的文字后打字。
fn retype(cx: &mut VisualTestContext, text: &str) {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    keys(cx, &format!("{modifier}-a"));
    if text.is_empty() {
        keys(cx, "backspace");
    } else {
        cx.simulate_input(text);
        cx.run_until_parked();
    }
}

fn value(cx: &mut VisualTestContext) -> String {
    element(cx, INPUT).value().unwrap_or_default().to_owned()
}

type Log = Rc<RefCell<Vec<Option<f64>>>>;

fn seats(log: &Log, build: impl Fn(NumberField) -> NumberField + 'static) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let log = log.clone();
    move |_, _| {
        let log = log.clone();
        build(
            NumberField::new("seats")
                .default_value(3.)
                .min(1.)
                .max(50.),
        )
        .on_value_change(move |value, _, _| log.borrow_mut().push(value))
        .into_any_element()
    }
}

#[gpui::test]
fn typed_drafts_commit_on_enter_and_blur(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field));
    // 未激活的窗口没有焦点事件。
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    click(cx, INPUT);
    retype(cx, "80");
    keys(cx, "enter");
    assert_eq!(value(cx), "50", "超出上限的输入收回到上限");
    assert_eq!(log.borrow().last(), Some(&Some(50.)));

    retype(cx, "7");
    cx.update(|window, cx| window.blur(cx));
    // 焦点监听在重绘时触发。
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(value(cx), "7");
    assert_eq!(log.borrow().last(), Some(&Some(7.)));
}

#[gpui::test]
fn escape_and_unparsable_drafts_restore_the_value(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field));
    click(cx, INPUT);
    retype(cx, "9");
    keys(cx, "escape");
    assert_eq!(value(cx), "3");

    retype(cx, "..");
    keys(cx, "enter");
    assert_eq!(value(cx), "3");
    assert!(log.borrow().is_empty(), "丢弃和解析失败都不报值");

    retype(cx, "");
    keys(cx, "enter");
    assert_eq!(value(cx), "");
    assert_eq!(log.borrow().last(), Some(&None), "清空就是没有值");
}

#[gpui::test]
fn arrows_step_and_home_end_jump(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field));
    click(cx, INPUT);
    keys(cx, "up");
    assert_eq!(value(cx), "4");
    keys(cx, "shift-up");
    assert_eq!(value(cx), "11", "大步落到以 min 为原点的网格上");
    keys(cx, "end");
    assert_eq!(value(cx), "50");
    keys(cx, "up");
    assert_eq!(value(cx), "50");
    keys(cx, "home");
    assert_eq!(value(cx), "1");
    keys(cx, "down");
    assert_eq!(value(cx), "1");
}

#[gpui::test]
fn steppers_step_once_per_press_and_repeat_while_held(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field));
    click(cx, "Increase");
    assert_eq!(value(cx), "4");

    let at = element(cx, "Increase").bounds().center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(value(cx), "5", "按下即走一步");
    for _ in 0..6 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let held: f64 = value(cx).parse().unwrap();
    assert!(held > 5., "长按连发");
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(value(cx), held.to_string(), "松开即停");
}

#[gpui::test]
fn dragging_the_label_scrubs_and_clicking_it_focuses(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field.scrub_label("Seats")));
    let at = element(cx, "zx-number-field-scrub").bounds().center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    for step in 1..=4 {
        let to = at + point(px(step as f32 * 4.), px(0.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(
        at + point(px(16.), px(0.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert_eq!(value(cx), "7", "每 4px 走一步");
    assert_ne!(element(cx, INPUT).focused(), Some(true));

    click(cx, "zx-number-field-scrub");
    assert_eq!(element(cx, INPUT).focused(), Some(true));
    assert_eq!(value(cx), "7");
}

#[gpui::test]
fn disabled_and_readonly_never_change(cx: &mut TestAppContext) {
    for read_only in [false, true] {
        let log = Log::default();
        let cx = open(
            cx,
            seats(&log, move |field| {
                field.disabled(!read_only).read_only(read_only)
            }),
        );
        click(cx, "Increase");
        click(cx, INPUT);
        keys(cx, "up");
        cx.simulate_input("9");
        keys(cx, "enter");
        assert_eq!(value(cx), "3");
        assert!(log.borrow().is_empty());
        assert_eq!(element(cx, INPUT).focused() == Some(true), read_only);
    }
}

#[gpui::test]
fn controlled_value_wins(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(&log, |field| field.value(Some(8.))));
    click(cx, "Increase");
    assert_eq!(log.borrow().last(), Some(&Some(9.)));
    assert_eq!(value(cx), "8", "父级没收下就保持原值");
}
