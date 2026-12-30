//! `ThinkingSteps` 的行为:开合、受控与 `running`、未到的步骤、链接过滤。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .size_full()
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
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..60 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .expect("部件应当在画面上")
        .center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    settle(cx);
}

fn shows(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

type Log = Rc<RefCell<Vec<bool>>>;

fn steps(changes: &Log) -> ThinkingSteps {
    let changes = changes.clone();
    ThinkingSteps::new("steps")
        .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
        .child(ThinkingStepsHeader::new())
        .child(
            ThinkingStepsContent::new()
                .child(ThinkingStep::new("read", "Read"))
                .child(
                    ThinkingStep::new("next", "Next")
                        .status(ThinkingStepStatus::Pending)
                        .last(true),
                ),
        )
}

#[gpui::test]
fn header_opens_and_closes_and_pending_steps_are_absent(cx: &mut TestAppContext) {
    let changes = Log::default();
    let log = changes.clone();
    let cx = open(cx, move |_, _| steps(&log).into_any_element());
    assert!(shows(cx, "zx-step-read-row"), "默认展开");
    assert!(!shows(cx, "zx-step-next-row"), "未到的步骤不渲染");

    click(cx, "zx-trigger-zx-thinking-header");
    assert!(!shows(cx, "zx-step-read-row"));
    click(cx, "zx-trigger-zx-thinking-header");
    assert!(shows(cx, "zx-step-read-row"));
    assert_eq!(*changes.borrow(), [false, true]);
}

#[gpui::test]
fn controlled_open_only_reports(cx: &mut TestAppContext) {
    let changes = Log::default();
    let log = changes.clone();
    let cx = open(cx, move |_, _| steps(&log).open(true).into_any_element());

    click(cx, "zx-trigger-zx-thinking-header");
    assert!(shows(cx, "zx-step-read-row"));
    assert_eq!(*changes.borrow(), [false]);
}

#[gpui::test]
fn running_opens_until_the_reader_closes_it(cx: &mut TestAppContext) {
    let running = Rc::new(std::cell::Cell::new(true));
    let current = running.clone();
    let cx = open(cx, move |_, _| {
        steps(&Log::default())
            .running(current.get())
            .into_any_element()
    });
    assert!(shows(cx, "zx-step-read-row"), "进行中自动展开");

    running.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    settle(cx);
    assert!(!shows(cx, "zx-step-read-row"), "结束后收起");

    click(cx, "zx-trigger-zx-thinking-header");
    running.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    running.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    settle(cx);
    assert!(shows(cx, "zx-step-read-row"), "读者开过之后以读者为准");
}

#[test]
fn only_web_and_site_links_are_followed() {
    for href in ["https://example.com", "HTTP://example.com", "/docs"] {
        assert_eq!(thinking_step_href(href), Some(href));
    }
    for href in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "//evil.example",
        "/\\evil.example",
        "/a\nb",
        "docs",
        "",
    ] {
        assert_eq!(thinking_step_href(href), None, "{href:?}");
    }
}
