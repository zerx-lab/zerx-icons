//! `InputMessage` 的行为:发送与换行、输入法组合、排队与停止、建议列表、禁用。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::TextareaState;
use gpui_kit::{
    self as gpui, AnyElement, App, Context, Entity, EntityInputHandler as _, IntoElement as _,
    Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .justify_end()
            .size_full()
            .p(px(20.))
            .child(div().w(px(520.)).child((self.0)(window, cx)))
    }
}

type Field = Rc<RefCell<Option<Entity<TextareaState>>>>;

/// 打开窗口并记下输入框内部的文本实体。
fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (Field, &mut VisualTestContext) {
    let field = Field::default();
    let created = field.clone();
    cx.update(|cx| {
        zerx_ui_gpui::init(cx);
        cx.observe_new::<TextareaState>(move |_, _, cx| {
            *created.borrow_mut() = Some(cx.entity());
        })
        .detach();
    });
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    (field, cx)
}

fn text(field: &Field, cx: &mut VisualTestContext) -> String {
    let field = field.borrow().clone().expect("应当建立了文本实体");
    field.update(cx, |state, _| state.value().to_string())
}

fn focus(field: &Field, cx: &mut VisualTestContext) {
    let field = field.borrow().clone().expect("应当建立了文本实体");
    cx.update(|window, cx| field.update(cx, |state, cx| state.focus(window, cx)));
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

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .expect("部件应当在画面上")
        .center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

type Log = Rc<RefCell<Vec<String>>>;

fn composer(sent: &Log) -> InputMessage {
    let sent = sent.clone();
    InputMessage::new("composer")
        .on_send(move |text, _, _, _, _| sent.borrow_mut().push(text.to_owned()))
}

#[gpui::test]
fn enter_sends_trimmed_text_and_shift_enter_breaks_the_line(cx: &mut TestAppContext) {
    let sent = Log::default();
    let log = sent.clone();
    let (field, cx) = open(cx, move |_, _| composer(&log).into_any_element());
    focus(&field, cx);

    keys(cx, "enter");
    type_text(cx, "   ");
    keys(cx, "enter");
    assert!(sent.borrow().is_empty(), "空白草稿不发送");

    type_text(cx, "one");
    keys(cx, "shift-enter");
    type_text(cx, "two ");
    assert!(sent.borrow().is_empty());
    assert_eq!(text(&field, cx), "   one\ntwo ");

    keys(cx, "enter");
    assert_eq!(*sent.borrow(), ["one\ntwo"]);
}

#[gpui::test]
fn enter_during_composition_does_not_send(cx: &mut TestAppContext) {
    let sent = Log::default();
    let log = sent.clone();
    let (field, cx) = open(cx, move |_, _| composer(&log).into_any_element());
    focus(&field, cx);
    let entity = field.borrow().clone().unwrap();

    entity.update_in(cx, |state, window, cx| {
        state.replace_and_mark_text_in_range(None, "nihao", None, window, cx)
    });
    cx.run_until_parked();
    keys(cx, "enter");
    assert!(sent.borrow().is_empty(), "组合中的 Enter 归输入法");

    entity.update_in(cx, |state, window, cx| {
        state.replace_text_in_range(None, "你好", window, cx)
    });
    cx.run_until_parked();
    keys(cx, "enter");
    assert_eq!(*sent.borrow(), ["你好"]);
}

#[gpui::test]
fn busy_composer_queues_and_stops(cx: &mut TestAppContext) {
    let sent = Log::default();
    let queued = Log::default();
    let stopped = Log::default();
    let (send, queue, stop) = (sent.clone(), queued.clone(), stopped.clone());
    let (field, cx) = open(cx, move |_, _| {
        let (queue, stop) = (queue.clone(), stop.clone());
        composer(&send)
            .status(InputMessageStatus::Streaming)
            .default_queue([])
            .on_queue_change(move |items, _, _| {
                *queue.borrow_mut() = items.iter().map(|item| item.text.to_string()).collect();
            })
            .on_stop(move |_, _| stop.borrow_mut().push("stop".into()))
            .into_any_element()
    });
    focus(&field, cx);

    click(cx, "zx-composer-send");
    assert_eq!(*stopped.borrow(), ["stop"], "草稿为空时按钮是停止");

    // 点过按钮,焦点回到输入区再打字。
    focus(&field, cx);
    type_text(cx, "later");
    keys(cx, "enter");
    assert!(sent.borrow().is_empty(), "忙时不直接发送");
    assert_eq!(*queued.borrow(), ["later"]);
    assert_eq!(text(&field, cx), "");
}

#[gpui::test]
fn queue_dispatches_one_message_when_the_reply_ends(cx: &mut TestAppContext) {
    let sent = Log::default();
    let status = Rc::new(std::cell::Cell::new(InputMessageStatus::Streaming));
    let (log, current) = (sent.clone(), status.clone());
    let (_, cx) = open(cx, move |_, _| {
        composer(&log)
            .status(current.get())
            .default_queue([
                QueuedMessage::new("a", "first"),
                QueuedMessage::new("b", "second"),
            ])
            .into_any_element()
    });
    frame(cx);
    assert!(sent.borrow().is_empty());

    status.set(InputMessageStatus::Idle);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    frame(cx);
    assert_eq!(*sent.borrow(), ["first"]);
}

#[gpui::test]
fn suggestions_are_picked_with_arrows(cx: &mut TestAppContext) {
    let sent = Log::default();
    let log = sent.clone();
    let (field, cx) = open(cx, move |_, _| {
        composer(&log)
            .suggestions(["Alpha", "Beta"])
            .into_any_element()
    });
    focus(&field, cx);

    keys(cx, "down down down enter");
    assert_eq!(text(&field, cx), "Beta", "到底不回绕,Enter 只填入");
    assert!(sent.borrow().is_empty());
    keys(cx, "enter");
    assert_eq!(*sent.borrow(), ["Beta"]);
}

#[gpui::test]
fn history_recalls_and_restores_the_draft(cx: &mut TestAppContext) {
    let (field, cx) = open(cx, |_, _| {
        InputMessage::new("composer")
            .history(["older", "newer"])
            .into_any_element()
    });
    focus(&field, cx);

    keys(cx, "up");
    assert_eq!(text(&field, cx), "newer");
    keys(cx, "up");
    assert_eq!(text(&field, cx), "older");
    keys(cx, "down down");
    assert_eq!(text(&field, cx), "");
}

#[gpui::test]
fn disabled_composer_neither_types_nor_sends(cx: &mut TestAppContext) {
    let sent = Log::default();
    let log = sent.clone();
    let (field, cx) = open(cx, move |_, _| {
        composer(&log)
            .disabled(true)
            .default_value("archived")
            .into_any_element()
    });
    focus(&field, cx);

    click(cx, "zx-composer-send");
    type_text(cx, "x");
    keys(cx, "enter");
    assert!(sent.borrow().is_empty());
    assert_eq!(text(&field, cx), "archived");
}
