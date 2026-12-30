//! `InputGroup` 的行为测试:各字段独立编辑、提交与禁用。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::test_support::{ElementSnapshot, find, scope};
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
    cx
}

/// 某个字段的输入框。
fn input(cx: &mut VisualTestContext, field: &'static str) -> ElementSnapshot {
    cx.update(|window, _| {
        let path = scope(window, &[], &field.into());
        find(window, &path, &"zx-input-field-control".into()).expect("元素应当在画面上")
    })
}

fn click(cx: &mut VisualTestContext, field: &'static str) {
    let at = input(cx, field).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn value(cx: &mut VisualTestContext, field: &'static str) -> String {
    input(cx, field).value().unwrap_or_default().to_owned()
}

type Log = Rc<RefCell<Vec<String>>>;

fn record(log: &Log) -> impl Fn(&str, &mut Window, &mut App) + 'static {
    let log = log.clone();
    move |value, _, _| log.borrow_mut().push(value.to_owned())
}

#[gpui::test]
fn fields_edit_and_submit_independently(cx: &mut TestAppContext) {
    let submits = Log::default();
    let log = submits.clone();
    let cx = open(cx, move |_, _| {
        InputGroup::default()
            .field(InputField::new("first", "First").on_submit(record(&log)))
            .field(InputField::new("last", "Last"))
            .into_any_element()
    });
    assert_eq!(input(cx, "last").label(), Some("Last"));

    click(cx, "first");
    type_text(cx, "Ada");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(value(cx, "first"), "Ada");
    assert_eq!(value(cx, "last"), "");
    assert_eq!(*submits.borrow(), ["Ada"]);

    click(cx, "last");
    type_text(cx, "Lovelace");
    assert_eq!(value(cx, "first"), "Ada");
    assert_eq!(value(cx, "last"), "Lovelace");
}

#[gpui::test]
fn controlled_and_disabled_fields_keep_their_value(cx: &mut TestAppContext) {
    let changes = Log::default();
    let log = changes.clone();
    let cx = open(cx, move |_, _| {
        InputGroup::default()
            .field(
                InputField::new("controlled", "Controlled")
                    .value("fixed")
                    .on_value_change(record(&log)),
            )
            .field(
                InputField::new("off", "Off")
                    .default_value("off")
                    .disabled(true),
            )
            .into_any_element()
    });
    click(cx, "controlled");
    type_text(cx, "x");
    assert!(!changes.borrow().is_empty());
    assert_eq!(value(cx, "controlled"), "fixed");

    click(cx, "off");
    type_text(cx, "x");
    assert_ne!(input(cx, "off").focused(), Some(true));
    assert_eq!(value(cx, "off"), "off");
}
