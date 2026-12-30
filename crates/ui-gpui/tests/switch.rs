//! `Switch` 的行为测试:整行点击、拖动、按键、禁用与受控值。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px,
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
    controlled: Option<bool>,
    disabled: bool,
) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                let switch = Switch::new("sync")
                    .label("Sync in background")
                    .disabled(disabled)
                    .on_checked_change(move |on, _, _| log.borrow_mut().push(on));
                match controlled {
                    Some(on) => switch.checked(on),
                    None => switch,
                }
                .into_any_element()
            }))
        }
    });
    cx.run_until_parked();
    (cx, log)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..5 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

/// 滑块是否停在开的一端。
fn thumb_is_on(cx: &mut VisualTestContext) -> bool {
    settle(cx);
    part(cx, "zx-switch-thumb").center().x > part(cx, "zx-switch-track").center().x
}

fn drag(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, by: f32) {
    let to = point(from.x + px(by), from.y);
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

fn key(cx: &mut VisualTestContext, key: &'static str, down: bool) {
    let keystroke = Keystroke::parse(key).unwrap();
    if down {
        cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
    } else {
        cx.simulate_event(KeyUpEvent { keystroke });
    }
    cx.run_until_parked();
}

#[gpui::test]
fn switch_clicking_anywhere_on_the_row_toggles(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None, false);
    let row = part(cx, "zx-switch");
    let label = point(row.right() - px(20.), row.center().y);
    cx.simulate_click(label, Modifiers::default());
    cx.run_until_parked();
    assert!(thumb_is_on(cx));
    let thumb = part(cx, "zx-switch-track").center();
    cx.simulate_click(thumb, Modifiers::default());
    cx.run_until_parked();
    assert!(!thumb_is_on(cx));
    assert_eq!(log.borrow().as_slice(), [true, false]);
}

#[gpui::test]
fn switch_drag_past_the_middle_toggles_once_and_a_short_drag_back_does_not(
    cx: &mut TestAppContext,
) {
    let (cx, log) = open(cx, None, false);
    let start = part(cx, "zx-switch-thumb").center();
    drag(cx, start, 40.);
    assert!(thumb_is_on(cx));
    let start = part(cx, "zx-switch-thumb").center();
    drag(cx, start, -4.);
    assert!(thumb_is_on(cx), "没过中点,滑回原处");
    assert_eq!(log.borrow().as_slice(), [true]);
}

#[gpui::test]
fn switch_space_toggles_on_release_and_enter_on_press(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None, false);
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    key(cx, "space", true);
    assert!(log.borrow().is_empty());
    key(cx, "space", false);
    assert_eq!(log.borrow().as_slice(), [true]);
    key(cx, "enter", true);
    assert_eq!(log.borrow().as_slice(), [true, false]);
    key(cx, "enter", false);
    assert_eq!(log.borrow().as_slice(), [true, false]);
}

#[gpui::test]
fn switch_disabled_ignores_click_drag_and_keys(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None, true);
    let start = part(cx, "zx-switch-thumb").center();
    cx.simulate_click(start, Modifiers::default());
    drag(cx, start, 40.);
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    key(cx, "enter", true);
    assert!(!thumb_is_on(cx));
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn switch_controlled_thumb_returns_when_the_parent_keeps_the_value(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Some(false), false);
    let start = part(cx, "zx-switch-thumb").center();
    drag(cx, start, 40.);
    assert!(!thumb_is_on(cx));
    assert_eq!(log.borrow().as_slice(), [true]);
}
