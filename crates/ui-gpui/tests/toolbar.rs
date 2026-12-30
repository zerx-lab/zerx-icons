//! `Toolbar` 的行为测试:开关与分组、禁用项、游走焦点。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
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

fn open(cx: &mut TestAppContext, loop_focus: bool) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let click = |name: &'static str| {
                    let log = log.clone();
                    move |_: &mut Window, _: &mut App| log.borrow_mut().push(name.into())
                };
                let pressed = {
                    let log = log.clone();
                    move |on: bool, _: &mut Window, _: &mut App| {
                        log.borrow_mut().push(format!("bold={on}"))
                    }
                };
                let values = {
                    let log = log.clone();
                    move |value: &[gpui::SharedString], _: &mut Window, _: &mut App| {
                        log.borrow_mut().push(value.join(","))
                    }
                };
                Toolbar::new("toolbar")
                    .loop_focus(loop_focus)
                    .child(ToolbarButton::new("undo").text("Undo").on_click(click("undo")))
                    .child(
                        ToolbarButton::new("redo")
                            .text("Redo")
                            .disabled(true)
                            .on_click(click("redo")),
                    )
                    .child(
                        ToolbarToggle::new("bold")
                            .text("Bold")
                            .on_pressed_change(pressed),
                    )
                    .child(
                        ToolbarGroup::new("alignment")
                            .kind(ToolbarGroupType::Single)
                            .default_value(["left"])
                            .on_value_change(values)
                            .child(ToolbarToggle::new("left").text("Left"))
                            .child(ToolbarToggle::new("right").text("Right")),
                    )
                    .into_any_element()
            }))
        }
    });
    settle(cx);
    (cx, log)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .expect("工具栏项应当在画面上")
        .center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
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
    settle(cx);
}

#[gpui::test]
fn toolbar_toggles_flip_and_single_group_keeps_one_pressed(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, true);
    click(cx, "zx-toolbar-item-bold");
    click(cx, "zx-toolbar-item-bold");
    // 单选组里再点已按下的一项不会清空。
    click(cx, "zx-toolbar-item-left");
    click(cx, "zx-toolbar-item-right");
    assert_eq!(log.borrow().as_slice(), ["bold=true", "bold=false", "right"]);
}

#[gpui::test]
fn toolbar_disabled_button_ignores_clicks(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, true);
    click(cx, "zx-toolbar-item-redo");
    click(cx, "zx-toolbar-item-undo");
    assert_eq!(log.borrow().as_slice(), ["undo"]);
}

#[gpui::test]
fn toolbar_is_one_tab_stop_and_arrows_skip_disabled(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, true);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "enter");
    press(cx, "right");
    press(cx, "enter");
    // 整条只占一个 Tab 停靠点:再走一次绕回自己,停在刚才那一项。
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "space");
    assert_eq!(log.borrow().as_slice(), ["undo", "bold=true", "bold=false"]);
}

#[gpui::test]
fn toolbar_arrows_wrap_only_when_loop_focus(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, true);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "left");
    press(cx, "enter");
    assert_eq!(log.borrow().as_slice(), ["right"]);
}

#[gpui::test]
fn toolbar_arrows_stop_at_the_end_without_loop_focus(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, false);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "left");
    press(cx, "enter");
    assert_eq!(log.borrow().as_slice(), ["undo"]);
}
