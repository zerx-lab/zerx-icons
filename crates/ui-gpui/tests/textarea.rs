//! `Textarea` 的行为测试:回放指针与键盘输入。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child(div().w(px(320.)).child((self.0)(window, cx)))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let at = element(cx, id).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

fn value(cx: &mut VisualTestContext, id: &'static str) -> String {
    element(cx, id).value().unwrap_or_default().to_owned()
}

fn height(cx: &mut VisualTestContext, id: &'static str) -> gpui::Pixels {
    // 高度跟着上一帧量到的内容走,多画一帧再读。
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    element(cx, id).bounds().size.height
}

#[gpui::test]
fn enter_adds_lines_and_height_stops_at_the_maximum(cx: &mut TestAppContext) {
    let changes = Rc::new(RefCell::new(Vec::<String>::new()));
    let log = changes.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        Textarea::new("note")
            .aria_label("Note")
            .on_value_change(move |value, _, _| log.borrow_mut().push(value.to_owned()))
            .into_any_element()
    });
    let empty = height(cx, "note");

    click(cx, "note");
    type_text(cx, "a");
    keys(cx, "enter");
    type_text(cx, "b");
    assert_eq!(value(cx, "note"), "a\nb");
    assert_eq!(changes.borrow().last().map(String::as_str), Some("a\nb"));
    assert_eq!(height(cx, "note"), empty, "不到最少行数时高度不变");

    for _ in 0..5 {
        keys(cx, "enter");
    }
    let grown = height(cx, "note");
    assert!(grown > empty, "超过最少行数后长高");

    for _ in 0..5 {
        keys(cx, "enter");
    }
    let capped = height(cx, "note");
    for _ in 0..5 {
        keys(cx, "enter");
    }
    assert_eq!(height(cx, "note"), capped, "到最大行数后内部滚动");
}

#[gpui::test]
fn tab_leaves_the_textarea(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .child(Textarea::new("first"))
            .child(Textarea::new("second"))
            .into_any_element()
    });
    click(cx, "first");
    keys(cx, "tab");
    assert_eq!(element(cx, "second").focused(), Some(true));
    assert_eq!(value(cx, "first"), "");
}

#[gpui::test]
fn controlled_disabled_and_readonly_keep_their_value(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .child(Textarea::new("controlled").value("fixed"))
            .child(Textarea::new("off").default_value("off").disabled(true))
            .child(Textarea::new("ro").default_value("ro").read_only(true))
            .into_any_element()
    });
    for id in ["controlled", "off", "ro"] {
        click(cx, id);
        type_text(cx, "x");
        keys(cx, "enter");
    }
    assert_eq!(value(cx, "controlled"), "fixed");
    assert_eq!(value(cx, "off"), "off");
    assert_eq!(value(cx, "ro"), "ro");
    assert_eq!(element(cx, "ro").focused(), Some(true));
}
