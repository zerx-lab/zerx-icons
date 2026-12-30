//! `InputCopy` 的行为测试:指针与键盘复制、禁用、提示复位。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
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
            .p(px(60.))
            .child(div().w(px(320.)).child((self.0)(window, cx)))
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

fn button(cx: &mut VisualTestContext) -> ElementSnapshot {
    cx.update(|window, _| {
        find(window, &[], &"zx-input-copy-button".into()).expect("元素应当在画面上")
    })
}

fn click(cx: &mut VisualTestContext) {
    let at = button(cx).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn copies(count: &Rc<Cell<usize>>) -> impl Fn(&mut Window, &mut App) + 'static {
    let count = count.clone();
    move |_, _| count.set(count.get() + 1)
}

#[gpui::test]
fn click_copies_then_the_confirmation_resets(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(0));
    let seen = count.clone();
    let cx = open(cx, move |_, _| {
        InputCopy::new("install", "npm i zerx")
            .label("command")
            .on_copy(copies(&seen))
            .into_any_element()
    });
    assert_eq!(button(cx).label(), Some("Copy command"));

    click(cx);
    assert_eq!(clipboard(cx).as_deref(), Some("npm i zerx"));
    assert_eq!(count.get(), 1);
    assert_eq!(button(cx).label(), Some("Copied command"));

    cx.executor().advance_clock(Duration::from_millis(2100));
    cx.run_until_parked();
    assert_eq!(button(cx).label(), Some("Copy command"));
}

#[gpui::test]
fn keyboard_copies(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(0));
    let seen = count.clone();
    let cx = open(cx, move |_, _| {
        InputCopy::new("install", "secret")
            .on_copy(copies(&seen))
            .into_any_element()
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some("secret"));
    assert_eq!(count.get(), 1);
}

#[gpui::test]
fn disabled_copies_nothing(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(0));
    let seen = count.clone();
    let cx = open(cx, move |_, _| {
        InputCopy::new("install", "secret")
            .disabled(true)
            .on_copy(copies(&seen))
            .into_any_element()
    });
    click(cx);
    assert_eq!(clipboard(cx), None);
    assert_eq!(count.get(), 0);
}
