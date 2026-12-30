//! `AskUserQuestions` 的行为:单选即进、多选确认、键盘、跳过与返回、自由输入校验、受控。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::test_support::find;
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
            .child(div().w(px(520.)).child((self.0)(window, cx)))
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

/// 等切题和高度过渡走完。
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

/// 按元素 id 点按钮。
fn press_button(cx: &mut VisualTestContext, id: &'static str) {
    let at = cx.update(|window, _| {
        find(window, &[], &id.into())
            .expect("按钮应当在画面上")
            .bounds()
            .center()
    });
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
    settle(cx);
}

/// 每次回调记成一行:`题号=选项,选项|文字|skipped`,按题号排序。
type Log = Rc<RefCell<Vec<String>>>;

fn describe(answers: &AskUserAnswers) -> String {
    let mut lines: Vec<String> = answers
        .iter()
        .map(|(id, answer)| {
            if answer.skipped {
                format!("{id}=skipped")
            } else if answer.selected_ids.is_empty() {
                format!("{id}={}", answer.other_text.as_deref().unwrap_or_default())
            } else {
                format!("{id}={}", answer.selected_ids.join(","))
            }
        })
        .collect();
    lines.sort();
    lines.join(";")
}

fn choice(id: &'static str) -> AskUserQuestion {
    AskUserQuestion::new(id).id(id).options([
        AskUserOption::new("First").id("first"),
        AskUserOption::new("Second").id("second"),
        AskUserOption::new("Third").id("third"),
    ])
}

fn survey(done: &Log, questions: Vec<AskUserQuestion>) -> AskUserQuestions {
    let done = done.clone();
    AskUserQuestions::new("survey", questions)
        .on_complete(move |answers, _, _| done.borrow_mut().push(describe(answers)))
}

#[gpui::test]
fn single_select_advances_and_multi_select_waits_for_submit(cx: &mut TestAppContext) {
    let done = Log::default();
    let log = done.clone();
    let cx = open(cx, move |_, _| {
        survey(&log, vec![choice("one"), choice("two").multi_select(true)]).into_any_element()
    });

    click(cx, "zx-ask-row-1");
    assert!(done.borrow().is_empty());
    click(cx, "zx-ask-row-0");
    click(cx, "zx-ask-row-2");
    assert!(done.borrow().is_empty(), "多选要按提交");
    press_button(cx, "zx-ask-submit");
    assert_eq!(*done.borrow(), ["one=second;two=first,third"]);
}

#[gpui::test]
fn keyboard_moves_between_rows_and_picks(cx: &mut TestAppContext) {
    let done = Log::default();
    let log = done.clone();
    let cx = open(cx, move |_, _| {
        survey(&log, vec![choice("one")]).into_any_element()
    });

    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    // 上移从第一行回绕到最后一行。
    keys(cx, "up enter");
    assert_eq!(*done.borrow(), ["one=third"]);
}

#[gpui::test]
fn skipped_questions_are_reported_as_skipped(cx: &mut TestAppContext) {
    let done = Log::default();
    let log = done.clone();
    let cx = open(cx, move |_, _| {
        survey(&log, vec![choice("one"), choice("two")]).into_any_element()
    });

    press_button(cx, "zx-ask-skip");
    click(cx, "zx-ask-row-0");
    assert_eq!(*done.borrow(), ["one=skipped;two=first"]);
}

#[gpui::test]
fn free_text_is_validated_before_it_completes(cx: &mut TestAppContext) {
    let done = Log::default();
    let log = done.clone();
    let cx = open(cx, move |_, _| {
        let question = AskUserQuestion::new("Email")
            .id("email")
            .free_text(true)
            .free_text_multiline(false)
            .free_text_validate(|value| (!value.contains('@')).then(|| "Invalid".into()));
        survey(&log, vec![question]).into_any_element()
    });

    click(cx, "zx-ask-free");
    cx.simulate_input("ada");
    keys(cx, "enter");
    assert!(done.borrow().is_empty());
    assert!(cx.debug_bounds("zx-ask-error").is_some());

    cx.simulate_input("@example.com");
    keys(cx, "enter");
    assert_eq!(*done.borrow(), ["email=ada@example.com"]);
}

#[gpui::test]
fn controlled_index_stays_until_the_owner_moves_it(cx: &mut TestAppContext) {
    let moves: Rc<RefCell<Vec<usize>>> = Rc::default();
    let changes = Log::default();
    let (moved, changed) = (moves.clone(), changes.clone());
    let cx = open(cx, move |_, _| {
        let (moved, changed) = (moved.clone(), changed.clone());
        AskUserQuestions::new("survey", [choice("one"), choice("two")])
            .current_index(0)
            .answers(AskUserAnswers::default())
            .on_current_index_change(move |index, _, _| moved.borrow_mut().push(index))
            .on_answers_change(move |answers, _, _| changed.borrow_mut().push(describe(answers)))
            .into_any_element()
    });

    click(cx, "zx-ask-row-0");
    assert_eq!(*changes.borrow(), ["one=first"]);
    assert_eq!(*moves.borrow(), [1]);
    // 使用者没有写回下标,仍停在第一题。
    click(cx, "zx-ask-row-1");
    assert_eq!(*moves.borrow(), [1, 1]);
}
