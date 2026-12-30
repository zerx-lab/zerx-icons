//! `ContextMenu` 的行为测试。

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

/// Enter 与 Space 在菜单行上的点击在松开时触发,要成对发送。
fn tap(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = gpui::Keystroke::parse(key).unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    settle(cx);
}

fn entries(log: &Log) -> Vec<String> {
    log.borrow().clone()
}

fn menu(log: &Log, disabled: bool) -> AnyElement {
    let item = |value: &'static str| {
        let log = log.clone();
        zerx_ui_gpui::MenuItem::new(value)
            .on_select(move |_, _| log.borrow_mut().push(value.to_owned()))
    };
    ContextMenu::new("menu")
        .disabled(disabled)
        .child(
            ContextMenuTrigger::new("area")
                .tab_stop(true)
                .w(px(200.))
                .h(px(100.)),
        )
        .content(ContextMenuContent::new().child(item("Copy")).child(item("Paste")))
        .into_any_element()
}

/// 触发区从 (20, 20) 起。
fn press(cx: &mut VisualTestContext, button: MouseButton) {
    let at = gpui::point(px(80.), px(60.));
    cx.simulate_mouse_down(at, button, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(at, button, Modifiers::default());
    settle(cx);
}

#[gpui_kit::test]
fn right_click_opens_at_the_pointer_and_picks(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| menu(&log, false)
    });
    press(cx, MouseButton::Left);
    assert!(!shown(cx, "zx-menu-panel"));
    press(cx, MouseButton::Right);
    let panel = cx.debug_bounds("zx-menu-panel").expect("panel");
    assert!((panel.left() - px(80.)).abs() < px(12.));
    click(cx, "zx-menu-row-Paste");
    assert_eq!(entries(&log), ["Paste"]);
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn keyboard_opens_and_escape_closes(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| menu(&log, false)
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    keys(cx, "shift-f10");
    assert!(shown(cx, "zx-menu-panel"));
    tap(cx, "enter");
    assert_eq!(entries(&log), ["Copy"]);
    keys(cx, "shift-f10");
    keys(cx, "escape");
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn disabled_area_does_not_open(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| menu(&log, true)
    });
    press(cx, MouseButton::Right);
    assert!(!shown(cx, "zx-menu-panel"));
}
