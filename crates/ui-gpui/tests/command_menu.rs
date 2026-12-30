//! `CommandMenu` 的行为测试。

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

fn actions(log: &Log) -> CommandMenu {
    let log = log.clone();
    CommandMenu::new("actions")
        .items([
            CommandMenuItem::new("new", "New file"),
            CommandMenuItem::new("export", "Export").disabled(true),
            CommandMenuItem::new("search", "Search files"),
        ])
        .on_select(move |value, _, _| log.borrow_mut().push(value.to_owned()))
        .child(CommandMenuInput::new())
        .child(CommandMenuList::new().empty("Nothing"))
}

#[gpui_kit::test]
fn query_filters_and_enter_runs_the_first_match(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| actions(&log).into_any_element()
    });
    click(cx, "zx-command-input-row");
    cx.simulate_input("sea");
    settle(cx);
    assert!(!shown(cx, "zx-menu-row-new"));
    keys(cx, "enter");
    assert_eq!(entries(&log), ["search"]);
}

#[gpui_kit::test]
fn arrows_skip_disabled_commands(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| actions(&log).into_any_element()
    });
    click(cx, "zx-command-input-row");
    keys(cx, "down");
    keys(cx, "enter");
    assert_eq!(entries(&log), ["search"]);
    click(cx, "zx-menu-row-export");
    assert_eq!(entries(&log), ["search"]);
}

#[gpui_kit::test]
fn shortcut_opens_the_dialog_and_escape_closes_it(cx: &mut TestAppContext) {
    let log = Log::default();
    let changes = Log::default();
    let cx = open(cx, {
        let (log, changes) = (log.clone(), changes.clone());
        move |window, cx| {
            let shown = window.use_keyed_state("dialog-open", cx, |_, _| false);
            let changes = changes.clone();
            let open = *shown.read(cx);
            CommandMenuDialog::new("dialog")
                .open(open)
                .shortcut(gpui::SharedString::from("mod+k"))
                .on_open_change(move |next, _, cx| {
                    changes.borrow_mut().push(next.to_string());
                    shown.update(cx, |shown, cx| {
                        *shown = next;
                        cx.notify();
                    });
                })
                .child(actions(&log))
                .into_any_element()
        }
    });
    keys(cx, "secondary-k");
    assert!(shown(cx, "zx-command-input-row"));
    // 打开即聚焦输入框。
    keys(cx, "enter");
    assert_eq!(entries(&log), ["new"]);
    keys(cx, "secondary-k");
    keys(cx, "escape");
    assert_eq!(entries(&changes).last().map(String::as_str), Some("false"));
}
