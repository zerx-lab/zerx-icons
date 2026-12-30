//! `CheckboxGroup` 的行为测试:整行点击、行间缝隙、方向键、受控值与取值顺序。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, ElementId, IntoElement as _, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, ParentElement as _, Pixels, Render, SharedString, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<Vec<SharedString>>>>;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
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

fn row(cx: &mut VisualTestContext, value: &'static str) -> ElementSnapshot {
    let id = ElementId::NamedChild(std::sync::Arc::new("group".into()), value.into());
    cx.update(|window, _| find(window, &[], &id).expect("行应当在画面上"))
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    cx.run_until_parked();
}

fn group(log: &Log, value: Option<&'static str>) -> AnyElement {
    let log = log.clone();
    let group = CheckboxGroup::new("group")
        .aria_label("Channels")
        .default_value(["sms"])
        .child(CheckboxItem::new("email").label("Email"))
        .child(CheckboxItem::new("push").label("Push"))
        .child(CheckboxItem::new("sms").label("SMS"))
        .on_value_change(move |value, _, _| log.borrow_mut().push(value));
    match value {
        Some(value) => group.value([value]),
        None => group,
    }
    .into_any_element()
}

fn checked(cx: &mut VisualTestContext) -> [bool; 3] {
    ["email", "push", "sms"].map(|value| row(cx, value).checked() == Some(true))
}

#[gpui::test]
fn checkbox_group_row_click_toggles_and_keeps_item_order(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| group(&log, None)
    });
    let email = row(cx, "email").bounds();
    // 整行可点,不只是方框。
    click(cx, point(email.right() - px(12.), email.center().y));
    assert_eq!(checked(cx), [true, false, true]);
    assert_eq!(log.borrow().last().unwrap().as_slice(), ["email", "sms"]);
    let sms = row(cx, "sms").bounds().center();
    click(cx, sms);
    assert_eq!(checked(cx), [true, false, false]);
}

#[gpui::test]
fn checkbox_group_gap_click_toggles_a_neighbour(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| group(&log, None)
    });
    let email = row(cx, "email").bounds();
    cx.simulate_mouse_move(email.center(), None, Modifiers::default());
    click(cx, point(email.center().x, email.bottom() + px(1.)));
    assert_eq!(log.borrow().len(), 1, "缝隙里的点击算给最近的行");
}

#[gpui::test]
fn checkbox_group_arrows_wrap_and_space_toggles_the_focused_row(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| group(&log, None)
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    assert_eq!(row(cx, "sms").focused(), Some(true), "首行向上回到末行");
    cx.simulate_keystrokes("down down");
    cx.run_until_parked();
    assert_eq!(row(cx, "push").focused(), Some(true));
    assert!(log.borrow().is_empty(), "移动焦点不改变选中");
    press(cx, "space");
    assert_eq!(checked(cx), [false, true, true]);
    press(cx, "enter");
    assert_eq!(checked(cx), [false, false, true], "Enter 和 Space 一样切换");
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    assert_eq!(row(cx, "email").focused(), Some(true));
}

#[gpui::test]
fn checkbox_group_controlled_value_is_not_changed_locally(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| group(&log, Some("push"))
    });
    let email = row(cx, "email").bounds().center();
    click(cx, email);
    assert_eq!(checked(cx), [false, true, false]);
    assert_eq!(log.borrow().last().unwrap().as_slice(), ["email", "push"]);
}
