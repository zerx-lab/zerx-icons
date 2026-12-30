//! `Accordion` 的行为测试:展开方式、禁用项、受控值与方向键。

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

#[derive(Clone, Copy, Default)]
struct Options {
    kind: AccordionType,
    fixed: bool,
    controlled: bool,
}

fn open(cx: &mut TestAppContext, options: Options) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                let row = |value: &'static str| {
                    AccordionItem::new(value)
                        .child(AccordionTrigger::new(value))
                        .child(AccordionContent::new().child("Answer"))
                };
                let accordion = AccordionGroup::new("accordion")
                    .kind(options.kind)
                    .collapsible(!options.fixed)
                    .child(row("a"))
                    .child(row("b"))
                    .child(row("c").disabled(true))
                    .on_value_change(move |value, _, _| log.borrow_mut().push(value.join(",")));
                let accordion = if options.controlled {
                    accordion.value(["a"])
                } else {
                    accordion.default_value(["a"])
                };
                div().w(px(360.)).child(accordion).into_any_element()
            }))
        }
    });
    settle(cx);
    (cx, log)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .expect("触发行应当在画面上")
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

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector)
        .is_some_and(|bounds| bounds.size.height > px(0.))
}

#[gpui::test]
fn accordion_single_keeps_one_open_and_collapses_on_reclick(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Options::default());
    assert!(shown(cx, "zx-accordion-panel-a"));
    click(cx, "zx-accordion-trigger-b");
    assert!(shown(cx, "zx-accordion-panel-b"));
    assert!(!shown(cx, "zx-accordion-panel-a"));
    click(cx, "zx-accordion-trigger-b");
    assert!(!shown(cx, "zx-accordion-panel-b"));
    assert_eq!(log.borrow().as_slice(), ["b", ""]);
}

#[gpui::test]
fn accordion_not_collapsible_keeps_the_open_item(cx: &mut TestAppContext) {
    let (cx, log) = open(
        cx,
        Options {
            fixed: true,
            ..Options::default()
        },
    );
    click(cx, "zx-accordion-trigger-a");
    assert!(shown(cx, "zx-accordion-panel-a"));
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn accordion_multiple_keeps_other_items_open(cx: &mut TestAppContext) {
    let (cx, log) = open(
        cx,
        Options {
            kind: AccordionType::Multiple,
            ..Options::default()
        },
    );
    click(cx, "zx-accordion-trigger-b");
    assert!(shown(cx, "zx-accordion-panel-a"));
    assert!(shown(cx, "zx-accordion-panel-b"));
    assert_eq!(log.borrow().as_slice(), ["a,b"]);
}

#[gpui::test]
fn accordion_disabled_item_does_not_open(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Options::default());
    click(cx, "zx-accordion-trigger-c");
    assert!(!shown(cx, "zx-accordion-panel-c"));
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn accordion_controlled_value_is_not_changed_locally(cx: &mut TestAppContext) {
    let (cx, log) = open(
        cx,
        Options {
            controlled: true,
            ..Options::default()
        },
    );
    click(cx, "zx-accordion-trigger-b");
    assert_eq!(log.borrow().as_slice(), ["b"]);
    assert!(shown(cx, "zx-accordion-panel-a"));
    assert!(!shown(cx, "zx-accordion-panel-b"));
}

#[gpui::test]
fn accordion_arrows_skip_disabled_triggers_and_wrap(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Options::default());
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "down");
    press(cx, "enter");
    press(cx, "down");
    press(cx, "space");
    assert_eq!(log.borrow().as_slice(), ["b", "a"]);
}
