//! `Autocomplete` 的行为测试。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<String>>>;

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
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn center(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    cx.debug_bounds(selector).expect(selector).center()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = center(cx, selector);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    cx.simulate_keystrokes(keystrokes);
    settle(cx);
}

fn entries(log: &Log) -> Vec<String> {
    log.borrow().clone()
}

fn city(log: &Log) -> Autocomplete {
    let log = log.clone();
    Autocomplete::new("city")
        .items(["Amsterdam", "Berlin", "Porto"])
        .on_value_change(move |value, _, _| log.borrow_mut().push(value.to_owned()))
        .child(AutocompleteInput::new().aria_label("City").w(px(280.)))
        .child(AutocompleteContent::new().empty("Nothing"))
}

fn last(log: &Log) -> String {
    log.borrow().last().cloned().unwrap_or_default()
}

#[gpui_kit::test]
fn suggestion_fills_the_input(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| city(&log).into_any_element()
    });
    click(cx, "zx-autocomplete-control");
    cx.simulate_input("lin");
    settle(cx);
    assert!(shown(cx, "zx-menu-row-Berlin"));
    assert!(!shown(cx, "zx-menu-row-Porto"));
    keys(cx, "down");
    keys(cx, "enter");
    assert_eq!(last(&log), "Berlin");
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn free_text_is_kept_after_escape(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| city(&log).into_any_element()
    });
    click(cx, "zx-autocomplete-control");
    cx.simulate_input("Oslo");
    settle(cx);
    keys(cx, "escape");
    assert_eq!(last(&log), "Oslo");
}

#[gpui_kit::test]
fn disabled_autocomplete_ignores_typing(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| city(&log).disabled(true).into_any_element()
    });
    click(cx, "zx-autocomplete-control");
    cx.simulate_input("ber");
    settle(cx);
    assert!(entries(&log).is_empty());
    assert!(!shown(cx, "zx-menu-panel"));
}
