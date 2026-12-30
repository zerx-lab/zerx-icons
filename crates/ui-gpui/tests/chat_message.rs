//! `ChatMessage` 与 `ThinkingIndicator` 的行为:左右对齐、操作可点、读屏名称不随换词变化。

use std::cell::Cell;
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
            .size_full()
            .p(px(20.))
            .child(div().w(px(400.)).child((self.0)(window, cx)))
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

#[gpui::test]
fn sides_follow_the_sender_and_actions_are_clickable(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let cx = open(cx, move |_, _| {
        let count = count.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ChatMessage::new("user", ChatFrom::User)
                    .text("Hi")
                    .animate_entrance(false),
            )
            .child(
                ChatMessage::new("bot", ChatFrom::Assistant)
                    .text("Hi")
                    .action(
                        Button::new("copy")
                            .size(ButtonSize::IconCompact)
                            .label("Copy message")
                            .on_click(move |_, _, _| count.set(count.get() + 1)),
                    )
                    .animate_entrance(false),
            )
            .into_any_element()
    });

    let user = cx.debug_bounds("zx-chat-user-body").unwrap();
    let bot = cx.debug_bounds("zx-chat-bot-body").unwrap();
    assert!(user.right() > bot.right(), "用户消息靠右");
    assert!(bot.left() < user.left(), "助手消息靠左");

    // 操作行没悬停时透明,但仍占位、可点。
    let at = cx.update(|window, _| {
        find(window, &[], &"copy".into())
            .expect("操作按钮应当在画面上")
            .bounds()
            .center()
    });
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn thinking_indicator_keeps_one_accessible_name(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .child(ThinkingIndicator::new("thinking"))
            .child(ThinkingIndicator::new("plain").show_icon(false))
            .into_any_element()
    });
    let name = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            find(window, &[], &"thinking".into())
                .expect("指示器应当在画面上")
                .label()
                .map(str::to_owned)
        })
    };
    let first = name(cx);
    assert!(first.is_some());
    for _ in 0..400 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    assert_eq!(name(cx), first);
}
