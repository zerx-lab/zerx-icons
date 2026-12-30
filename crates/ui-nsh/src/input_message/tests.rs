use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::scroller::{
    message_scroller, message_scroller_button, message_scroller_content, message_scroller_item,
};
use super::stack::queued_stack;
use super::*;
use crate::button::button;

const SETTLE: Duration = Duration::from_millis(800);

fn start(config: EngineConfig) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..config
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

macro_rules! mount {
    ($root:ident) => {
        start(EngineConfig::new(windowed_root::<$root>()))
    };
}

/// 受控草稿;状态由按钮切换,发出的消息记成文字。
#[component]
fn Busy() -> impl IntoElement {
    let status = signal(InputMessageStatus::Streaming);
    let draft = signal(SharedString::default());
    let log = signal(String::new());
    let set = move |label: &'static str, next: InputMessageStatus| {
        button()
            .label(Some(SharedString::from(label)))
            .on_click(move || status.set(next))
    };
    view()
        .w(px(420.0))
        .child(set("finish", InputMessageStatus::Idle))
        .child(set("fail", InputMessageStatus::Error))
        .child(
            input_message()
                .status(move || Some(status.get()))
                .value(move || Some(draft.get()))
                .on_value_change(move |value: &SharedString| draft.set(value.clone()))
                .default_queue(Some(Vec::new()))
                .history(vec![SharedString::from("first"), SharedString::from("second")])
                .on_send(move |event: &InputMessageEvent| {
                    if let InputMessageEvent::Send {
                        value, queued_id, ..
                    } = event
                    {
                        let kind = if queued_id.is_some() {
                            "queued"
                        } else {
                            "typed"
                        };
                        log.update(|log| log.push_str(&format!("{kind}:{value};")));
                    }
                }),
        )
        .child(text(move || format!("log={}", log.get())))
}

fn send(app: &mut Headless, value: &str) {
    app.type_text("label:Message", value).unwrap();
    app.press_key("enter").unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn draft(app: &Headless) -> String {
    app.screen()
        .input_text("label:Message")
        .unwrap()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn a_busy_reply_queues_and_releases_one_per_turn() {
    let mut app = mount!(Busy);
    send(&mut app, "one");
    send(&mut app, "two");
    assert_eq!(draft(&app), "");
    assert!(app.screen().shows("log="), "nothing goes out while busy");
    assert!(
        app.screen()
            .matches("label:Queued message 2 of 2: two")
            .unwrap()
    );

    app.press("finish").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().shows("log=queued:one;"));
    assert!(
        app.screen()
            .matches("label:Queued message 1 of 1: two")
            .unwrap()
    );
}

#[test]
fn an_error_holds_the_queue_until_the_next_idle() {
    let mut app = mount!(Busy);
    send(&mut app, "one");
    app.press("fail").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().shows("log="));
    app.press("finish").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().shows("log=queued:one;"));
}

#[test]
fn queue_rows_remove_and_edit_from_the_keyboard() {
    let mut app = mount!(Busy);
    send(&mut app, "one");
    send(&mut app, "two");
    // 文本框往前依次是:第二行的移除按钮、第二行
    app.press_key("shift+tab").unwrap();
    app.press_key("shift+tab").unwrap();
    app.press_key("delete").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(app.screen().count("Queued message 2 of 2").unwrap(), 0);
    assert!(
        !app.screen()
            .matches("label:Queued message 1 of 1: two")
            .unwrap()
    );
    // 焦点落在剩下的行上,回车把它放回输入框
    app.press_key("enter").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "one");
    assert!(
        !app.screen()
            .matches("label:Queued message 1 of 1: one")
            .unwrap()
    );
}

#[test]
fn history_recall_restores_the_draft() {
    let mut app = mount!(Busy);
    app.type_text("label:Message", "mine").unwrap();
    app.press_key("up").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "second");
    app.press_key("up").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "first");
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "mine");
}

#[test]
fn the_send_button_becomes_stop_or_queue_while_busy() {
    let mut app = mount!(Busy);
    assert!(app.screen().matches("label:Stop").unwrap());
    app.type_text("label:Message", "x").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().matches("label:Queue message").unwrap());
    app.press("finish").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().matches("label:Send").unwrap());
}

#[component]
fn Prompts() -> impl IntoElement {
    let sent = signal(0_u32);
    view()
        .w(px(420.0))
        .child(
            input_message()
                .placeholder_suggestion(Some(SharedString::from("What changed?")))
                .suggestions(vec![
                    SharedString::from("alpha"),
                    SharedString::from("beta"),
                ])
                .on_send(move |_: &InputMessageEvent| sent.update(|count| *count += 1)),
        )
        .child(text(move || format!("sent={}", sent.get())))
}

#[test]
fn tab_fills_the_suggestion_only_into_an_empty_draft() {
    let mut app = mount!(Prompts);
    app.type_text("label:Message", "").unwrap();
    app.press_key("tab").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "What changed?");
    app.press_key("tab").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "What changed?");
}

#[test]
fn arrows_walk_the_list_and_enter_fills_without_sending() {
    let mut app = mount!(Prompts);
    app.type_text("label:Message", "").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(draft(&app), "beta");
    assert!(app.screen().shows("sent=0"));
    assert!(!app.screen().matches("label:alpha").unwrap(), "list closes");
}

#[component]
fn Transcript() -> impl IntoElement {
    let rows = signal(20_usize);
    view()
        .w(px(400.0))
        .h(px(300.0))
        .child(
            button()
                .label(Some(SharedString::from("add")))
                .on_click(move || rows.update(|rows| *rows += 1)),
        )
        .child(
            message_scroller()
                .flex_1()
                .child(
                    message_scroller_content().child(each(
                        move || (0..rows.get()).collect::<Vec<_>>(),
                        |row| *row,
                        |row, _| {
                            message_scroller_item().child(
                                view()
                                    .h(px(40.0))
                                    .child(text(format!("row {}", row.get_untracked()))),
                            )
                        },
                    )),
                )
                .child(message_scroller_button()),
        )
}

#[test]
fn the_back_to_end_button_exists_only_away_from_the_end() {
    let mut app = mount!(Transcript);
    assert!(!app.screen().matches("label:Scroll to latest").unwrap());
    app.scroll("row 19", px(-200.0)).unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().matches("label:Scroll to latest").unwrap());
    app.press("label:Scroll to latest").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(!app.screen().matches("label:Scroll to latest").unwrap());
}

#[component]
fn Stacked() -> impl IntoElement {
    let queue = signal(
        ["one", "two", "three", "four"]
            .map(|text| QueuedMessage {
                id: text.into(),
                text: text.into(),
                files: Vec::new(),
            })
            .to_vec(),
    );
    let edited = signal(SharedString::default());
    view()
        .w(px(400.0))
        .h(px(400.0))
        .justify_end()
        .child(
            view().relative().child(
                queued_stack()
                    .test_id("stack")
                    .queue(queue)
                    .on_queue_change(move |next: &Vec<QueuedMessage>| queue.set(next.clone()))
                    .on_edit(move |item: &QueuedMessage| edited.set(item.text.clone().into()))
                    .on_remove(move |item: &QueuedMessage| {
                        let id = item.id.clone();
                        queue.update(|queue| queue.retain(|item| item.id != id));
                    }),
            ),
        )
        .child(text(move || format!("edited={}", edited.get())))
}

#[test]
fn stacked_cards_peek_out_and_fan_out_on_hover() {
    let mut app = mount!(Stacked);
    let height = |app: &Headless| {
        app.screen()
            .layout("id:stack")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0
    };
    assert_eq!(height(&app), 68.0);
    app.hover("label:Queued message 1 of 4: one").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(height(&app), 200.0);
}

#[test]
fn a_focused_card_takes_the_keyboard() {
    let mut app = mount!(Stacked);
    // 哪张卡先拿到焦点取决于平台的叠放顺序,这里只看键盘对它起作用
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(!app.screen().shows("edited="), "enter edits the card");
    app.press_key("delete").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(
        app.screen()
            .matches("label:Queued message 1 of 3: one")
            .unwrap()
    );
}
