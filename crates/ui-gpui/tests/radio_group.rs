//! `RadioGroup` 的行为测试:点击、重复点击、方向键与受控值。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, ElementId, IntoElement as _, Modifiers,
    ParentElement as _, Render, SharedString, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<SharedString>>>;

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

fn open<'a>(
    cx: &'a mut TestAppContext,
    controlled: Option<&'static str>,
) -> (&'a mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                let group = RadioGroup::new("group")
                    .aria_label("Digest")
                    .default_value("daily")
                    .child(RadioItem::new("daily").label("Daily"))
                    .child(RadioItem::new("weekly").label("Weekly"))
                    .child(RadioItem::new("monthly").label("Monthly"))
                    .on_value_change(move |value, _, _| log.borrow_mut().push(value));
                match controlled {
                    Some(value) => group.value(value),
                    None => group,
                }
                .into_any_element()
            }))
        }
    });
    cx.run_until_parked();
    (cx, log)
}

fn row(cx: &mut VisualTestContext, value: &'static str) -> ElementSnapshot {
    let id = ElementId::NamedChild(std::sync::Arc::new("group".into()), value.into());
    cx.update(|window, _| find(window, &[], &id).expect("行应当在画面上"))
}

fn click(cx: &mut VisualTestContext, value: &'static str) {
    let at = row(cx, value).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn selected(cx: &mut VisualTestContext) -> Vec<&'static str> {
    ["daily", "weekly", "monthly"]
        .into_iter()
        .filter(|value| row(cx, value).checked() == Some(true))
        .collect()
}

#[gpui::test]
fn radio_group_click_selects_one_and_reclick_is_silent(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None);
    click(cx, "weekly");
    click(cx, "weekly");
    assert_eq!(selected(cx), ["weekly"]);
    assert_eq!(log.borrow().as_slice(), ["weekly"]);
}

#[gpui::test]
fn radio_group_arrows_and_home_end_move_the_selection(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None);
    // roving tabindex 要到下一帧才挑出停靠点。
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    assert_eq!(selected(cx), ["weekly"]);
    assert_eq!(row(cx, "weekly").focused(), Some(true));
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    assert_eq!(selected(cx), ["monthly"]);
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    assert_eq!(selected(cx), ["daily"], "末项向下回到首项");
    assert_eq!(log.borrow().as_slice(), ["weekly", "monthly", "daily"]);
}

#[gpui::test]
fn radio_group_controlled_value_is_not_changed_locally(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Some("monthly"));
    click(cx, "weekly");
    assert_eq!(selected(cx), ["monthly"]);
    assert_eq!(log.borrow().as_slice(), ["weekly"]);
}
