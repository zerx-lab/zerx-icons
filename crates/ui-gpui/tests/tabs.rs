//! `Tabs` 的行为测试:点击、手动激活的方向键、受控值与收起文字的模式。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, SharedString, Styled as _, TestAppContext,
    VisualTestContext, Window, div, px,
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
    active_label: bool,
) -> (&'a mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                let values = ["one", "two", "three"];
                let tabs = Tabs::new("tabs")
                    .default_value("one")
                    .active_label(active_label)
                    .child(TabsList::new().children(values.map(|value| {
                        TabsItem::new(value)
                            .label(value)
                            .icon(glyph(Glyph::Custom(&["M4 4h16v16H4z"])))
                    })))
                    .children(values.map(|value| TabsPanel::new(value).child(value)))
                    .on_value_change(move |value, _, _| log.borrow_mut().push(value));
                match controlled {
                    Some(value) => tabs.value(value),
                    None => tabs,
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

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).expect("标签应当在画面上").center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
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
    cx.run_until_parked();
}

#[gpui::test]
fn tabs_click_selects_and_reclick_is_silent(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None, false);
    click(cx, "zx-tab-two");
    click(cx, "zx-tab-two");
    assert_eq!(log.borrow().as_slice(), ["two"]);
    assert!(cx.debug_bounds("zx-tabs-panel").is_some());
}

#[gpui::test]
fn tabs_arrows_move_focus_and_only_enter_or_space_selects(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, None, false);
    // roving tabindex 要到下一帧才挑出停靠点。
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    assert!(log.borrow().is_empty(), "移动焦点不切换面板");
    press(cx, "enter");
    assert_eq!(log.borrow().as_slice(), ["two"]);
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    press(cx, "space");
    assert_eq!(log.borrow().as_slice(), ["two", "three"]);
}

#[gpui::test]
fn tabs_controlled_value_is_not_changed_locally(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Some("one"), true);
    click(cx, "zx-tab-three");
    settle(cx);
    assert_eq!(log.borrow().as_slice(), ["three"]);
    assert!(cx.debug_bounds("zx-tabs-label-one").is_some());
    assert!(cx.debug_bounds("zx-tabs-label-three").is_none());
}

#[gpui::test]
fn tabs_active_label_shows_only_the_selected_text(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, None, true);
    assert!(cx.debug_bounds("zx-tabs-label-one").is_some());
    assert!(cx.debug_bounds("zx-tabs-label-two").is_none());
    click(cx, "zx-tab-two");
    settle(cx);
    assert!(cx.debug_bounds("zx-tabs-label-one").is_none());
    assert!(cx.debug_bounds("zx-tabs-label-two").is_some());
}
