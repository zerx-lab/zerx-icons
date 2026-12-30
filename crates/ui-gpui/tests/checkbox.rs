//! `Checkbox` 的行为测试:指针、键盘、禁用、受控、半选,以及与 `Field` 标签、选择卡片的配合。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<bool>>>;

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

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let at = element(cx, id).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

/// Enter 与 Space 的点击在松开时触发,要成对发送。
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

fn focus_first(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
}

fn logged(log: &Log) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    let log = log.clone();
    move |checked, _, _| log.borrow_mut().push(checked)
}

#[gpui::test]
fn checkbox_click_and_space_toggle_but_enter_does_not(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Checkbox::new("box")
                .aria_label("Remember")
                .on_checked_change(logged(&log))
                .into_any_element()
        }
    });
    click(cx, "box");
    assert_eq!(element(cx, "box").checked(), Some(true));
    focus_first(cx);
    press(cx, "space");
    assert_eq!(element(cx, "box").checked(), Some(false));
    press(cx, "enter");
    assert_eq!(element(cx, "box").checked(), Some(false), "Enter 留给表单");
    assert_eq!(log.borrow().as_slice(), [true, false]);
}

#[gpui::test]
fn checkbox_disabled_ignores_pointer_and_keyboard(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Checkbox::new("box")
                .aria_label("Remember")
                .default_checked(true)
                .disabled(true)
                .on_checked_change(logged(&log))
                .into_any_element()
        }
    });
    click(cx, "box");
    focus_first(cx);
    press(cx, "space");
    settle(cx);
    assert_eq!(element(cx, "box").checked(), Some(true));
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn checkbox_controlled_value_stays_until_the_parent_changes_it(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Checkbox::new("box")
                .aria_label("Remember")
                .checked(false)
                .on_checked_change(logged(&log))
                .into_any_element()
        }
    });
    click(cx, "box");
    click(cx, "box");
    assert_eq!(element(cx, "box").checked(), Some(false));
    assert_eq!(log.borrow().as_slice(), [true, true]);
}

#[gpui::test]
fn checkbox_indeterminate_click_asks_for_checked(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Checkbox::new("box")
                .aria_label("All")
                .checked(true)
                .indeterminate(true)
                .on_checked_change(logged(&log))
                .into_any_element()
        }
    });
    assert_eq!(element(cx, "box").indeterminate(), Some(true));
    click(cx, "box");
    assert_eq!(log.borrow().as_slice(), [true]);
}

#[gpui::test]
fn checkbox_field_label_click_toggles_and_focuses(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Field::new("field")
                .orientation(FieldOrientation::Horizontal)
                .w_auto()
                .child(Checkbox::new("box").on_checked_change(logged(&log)))
                .child(FieldLabel::new("Remember this device").html_for("box"))
                .into_any_element()
        }
    });
    // 标签在方框右边 8px 之外。
    let square = element(cx, "box").bounds();
    let at = gpui::point(square.right() + px(40.), square.center().y);
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(element(cx, "box").checked(), Some(true));
    assert_eq!(element(cx, "box").focused(), Some(true));
    assert_eq!(log.borrow().as_slice(), [true]);
}

#[gpui::test]
fn checkbox_in_a_choice_card_also_toggles_with_enter(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            div()
                .w(px(320.))
                .child(FieldLabel::card(
                    Field::new("card")
                        .orientation(FieldOrientation::Horizontal)
                        .child(FieldTitle::new("Pro"))
                        .child(Checkbox::new("box").on_checked_change(logged(&log))),
                ))
                .into_any_element()
        }
    });
    focus_first(cx);
    press(cx, "enter");
    assert_eq!(element(cx, "box").checked(), Some(true));
    assert_eq!(log.borrow().as_slice(), [true]);
}
