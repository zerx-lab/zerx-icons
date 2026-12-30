//! `Combobox` 的行为测试。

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

fn combobox(log: &Log) -> Combobox {
    let log = log.clone();
    Combobox::new("framework")
        .items(["Astro", "Nuxt", "SvelteKit"])
        .on_value_change(move |value, _, _| log.borrow_mut().push(value.join(",")))
        .child(ComboboxInput::new().aria_label("Framework").w(px(320.)))
        .child(ComboboxContent::new().empty("Nothing"))
}

/// 点输入区的左侧,避开右边的按钮。
fn focus_input(cx: &mut VisualTestContext) {
    let control = cx.debug_bounds("zx-combobox-control").expect("control");
    cx.simulate_click(
        gpui::point(control.right() - px(70.), control.center().y),
        Modifiers::default(),
    );
    settle(cx);
}

#[gpui_kit::test]
fn typing_filters_and_enter_picks(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| combobox(&log).into_any_element()
    });
    focus_input(cx);
    cx.simulate_input("sv");
    settle(cx);
    assert!(shown(cx, "zx-menu-row-SvelteKit"));
    assert!(!shown(cx, "zx-menu-row-Astro"));
    keys(cx, "enter");
    assert_eq!(entries(&log), ["SvelteKit"]);
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn multiple_keeps_open_and_backspace_removes_the_last(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| combobox(&log).multiple(true).into_any_element()
    });
    focus_input(cx);
    keys(cx, "down");
    click(cx, "zx-menu-row-Astro");
    click(cx, "zx-menu-row-Nuxt");
    assert!(shown(cx, "zx-menu-panel"));
    assert!(shown(cx, "zx-chip-Astro"));
    keys(cx, "backspace");
    assert_eq!(entries(&log), ["Astro", "Astro,Nuxt", "Astro"]);
}

#[gpui_kit::test]
fn create_from_query_selects_the_new_item(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            combobox(&log)
                .on_create(|query, _, _| Some(query.to_owned().into()))
                .into_any_element()
        }
    });
    focus_input(cx);
    cx.simulate_input("Remix");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(entries(&log), ["Remix"]);
}

#[gpui_kit::test]
fn disabled_combobox_does_not_open(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| combobox(&log).disabled(true).into_any_element()
    });
    focus_input(cx);
    keys(cx, "down");
    assert!(!shown(cx, "zx-menu-panel"));
}
