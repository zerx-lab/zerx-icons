use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;
use super::sample_files::{brief, photo};

pub const COMPONENT: Component = Component {
    name: "input-message",
    demos: &[
        ("basic", basic),
        ("suggestions", suggestions),
        ("attachments", attachments),
        ("queued-messages", queued_messages),
        ("transcript", transcript),
        ("left-slot", left_slot),
        ("right-slot", right_slot),
        ("send-handler", send_handler),
        ("disabled", disabled),
        ("playground", playground),
    ],
};

const SUGGESTIONS: [&str; 4] = [
    "Summarize the last release notes",
    "Draft a reply to the design review",
    "Explain how the spring tiers differ",
    "Plan the next sprint in five bullets",
];

fn column() -> Div {
    div().flex().flex_col().w(px(520.)).max_w_full()
}

#[derive(Default)]
struct Draft {
    value: SharedString,
    sent: Vec<SharedString>,
    files: Vec<Attachment>,
}

/// 草稿由示例持有的输入框:改动和发送都写回 `state`。
fn composer(id: impl Into<ElementId>, state: &Entity<Draft>, cx: &App) -> InputMessage {
    let (typed, sent) = (state.clone(), state.clone());
    InputMessage::new(id)
        .value(state.read(cx).value.clone())
        .on_value_change(move |value, _, cx| {
            typed.update(cx, |draft, cx| {
                draft.value = value.to_string().into();
                cx.notify();
            })
        })
        .on_send(move |text, _, _, _, cx| {
            sent.update(cx, |draft, cx| {
                draft.sent.push(text.to_string().into());
                draft.value = "".into();
                cx.notify();
            })
        })
}

fn draft(window: &mut Window, cx: &mut App, sent: &[&'static str]) -> Entity<Draft> {
    let sent: Vec<SharedString> = sent.iter().map(|&text| text.into()).collect();
    window.use_keyed_state("draft", cx, |_, _| Draft {
        sent,
        ..Draft::default()
    })
}

pub fn basic(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = draft(window, cx, &[]);
    let status: SharedString = match state.read(cx).sent.last() {
        Some(text) => format!("You sent: {text}").into(),
        None => "Nothing sent yet.".into(),
    };
    column()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(13.))
                .text_color(color(cx.zx().colors().muted_foreground))
                .child(status),
        )
        .child(composer("basic", &state, cx))
        .into_any_element()
}

pub fn suggestions(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = draft(window, cx, &["Make this composer feel lighter"]);
    let history = state.read(cx).sent.clone();
    column()
        .h(px(320.))
        .justify_start()
        .child(
            composer("suggestions", &state, cx)
                .placeholder_suggestion("What changed since yesterday?")
                .suggestions(SUGGESTIONS)
                .history(history),
        )
        .into_any_element()
}

#[derive(Default)]
struct Outbox {
    value: SharedString,
    files: Vec<Attachment>,
    sent: Vec<(SharedString, Vec<Attachment>)>,
}

impl Outbox {
    fn new() -> Self {
        Self {
            files: vec![photo(), brief()],
            ..Self::default()
        }
    }
}

pub fn attachments(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("outbox", cx, |_, _| Outbox::new());
    let outbox = state.read(cx);
    let (value, files) = (outbox.value.clone(), outbox.files.clone());
    let mut content = MessageScrollerContent::new().gap(px(12.)).py(px(4.));
    for (index, (text, files)) in outbox.sent.iter().enumerate() {
        content = content.item(
            MessageScrollerItem::new(("sent", index))
                .anchor(true)
                .child(
                    ChatMessage::new(("sent", index), ChatFrom::User)
                        .text(text.clone())
                        .files(files.clone()),
                ),
        );
    }
    let (reset, typed, filed, sent) = (state.clone(), state.clone(), state.clone(), state.clone());
    column()
        .gap(px(8.))
        .h(px(400.))
        .child(
            div().flex().justify_end().child(
                Button::new("reset")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Compact)
                    .text("Reset")
                    .on_click(move |_, _, cx| {
                        reset.update(cx, |outbox, cx| {
                            *outbox = Outbox::new();
                            cx.notify();
                        })
                    }),
            ),
        )
        .child(
            MessageScroller::new("messages")
                .flex_1()
                .child(content)
                .child(MessageScrollerButton::new()),
        )
        .child(
            InputMessage::new("composer")
                .value(value)
                .files(files)
                .left_slot(InputMessageAttach::new("attach"))
                .on_value_change(move |value, _, cx| {
                    typed.update(cx, |outbox, cx| {
                        outbox.value = value.to_string().into();
                        cx.notify();
                    })
                })
                .on_files_change(move |files, _, cx| {
                    filed.update(cx, |outbox, cx| {
                        outbox.files = files.to_vec();
                        cx.notify();
                    })
                })
                .on_send(move |text, files, _, _, cx| {
                    sent.update(cx, |outbox, cx| {
                        outbox.sent.push((text.to_string().into(), files.to_vec()));
                        outbox.value = "".into();
                        outbox.files.clear();
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

struct Turn {
    from: ChatFrom,
    text: SharedString,
    files: Vec<Attachment>,
}

fn turn(from: ChatFrom, text: impl Into<SharedString>) -> Turn {
    Turn {
        from,
        text: text.into(),
        files: Vec::new(),
    }
}

/// 假对话:`Submitted` 后先想一会,再一个词一个词地回复。
struct Chat {
    turns: Vec<Turn>,
    status: InputMessageStatus,
    words: usize,
    queue: Vec<QueuedMessage>,
    value: SharedString,
    files: Vec<Attachment>,
    reply: &'static str,
    think: Duration,
    word: Duration,
    playing: bool,
    /// 重置次数,换了就整个重建。
    run: usize,
    task: Option<Task<()>>,
}

impl Chat {
    fn schedule(&mut self, cx: &mut Context<Self>) {
        let delay = match self.status {
            InputMessageStatus::Submitted => self.think,
            InputMessageStatus::Streaming => self.word,
            _ => {
                self.task = None;
                return;
            }
        };
        self.task = self.playing.then(|| {
            cx.spawn(async move |chat, cx| {
                cx.background_executor().timer(delay).await;
                let _ = chat.update(cx, |chat, cx| chat.step(cx));
            })
        });
    }

    fn step(&mut self, cx: &mut Context<Self>) {
        let total = self.reply.split(' ').count();
        let next = if self.status == InputMessageStatus::Submitted {
            1
        } else {
            self.words + 1
        };
        if next > total {
            self.status = InputMessageStatus::Idle;
        } else {
            let text: SharedString = self
                .reply
                .split(' ')
                .take(next)
                .collect::<Vec<_>>()
                .join(" ")
                .into();
            match self.turns.last_mut() {
                Some(last) if self.status == InputMessageStatus::Streaming => last.text = text,
                _ => self.turns.push(turn(ChatFrom::Assistant, text)),
            }
            self.status = InputMessageStatus::Streaming;
            self.words = next;
        }
        self.schedule(cx);
        cx.notify();
    }

    fn set_status(&mut self, status: InputMessageStatus, cx: &mut Context<Self>) {
        self.status = status;
        self.schedule(cx);
        cx.notify();
    }
}

fn transcript_of(id: &'static str, chat: &Chat, padding_bottom: Pixels) -> MessageScroller {
    let mut content = MessageScrollerContent::new()
        .gap(px(12.))
        .pt(px(4.))
        .pb(padding_bottom);
    for (index, turn) in chat.turns.iter().enumerate() {
        content = content.item(
            MessageScrollerItem::new(("turn", index))
                .anchor(turn.from == ChatFrom::User)
                .child(
                    ChatMessage::new(("turn", index), turn.from)
                        .text(turn.text.clone())
                        .files(turn.files.clone()),
                ),
        );
    }
    if chat.status == InputMessageStatus::Submitted {
        content = content.child(ThinkingIndicator::new("thinking"));
    }
    MessageScroller::new((id, chat.run))
        .flex_1()
        .child(content)
        .child(MessageScrollerButton::new())
}

/// 对话下面的输入框:发送追加一条用户消息并开始回复。
fn chat_composer(chat: &Entity<Chat>, cx: &App) -> InputMessage {
    let state = chat.read(cx);
    let (typed, stopped, sent) = (chat.clone(), chat.clone(), chat.clone());
    InputMessage::new(("composer", state.run))
        .value(state.value.clone())
        .status(state.status)
        .on_value_change(move |value, _, cx| {
            typed.update(cx, |chat, cx| {
                chat.value = value.to_string().into();
                cx.notify();
            })
        })
        .on_stop(move |_, cx| {
            stopped.update(cx, |chat, cx| chat.set_status(InputMessageStatus::Idle, cx))
        })
        .on_send(move |text, files, queued, _, cx| {
            sent.update(cx, |chat, cx| {
                chat.turns.push(Turn {
                    from: ChatFrom::User,
                    text: text.to_string().into(),
                    files: files.to_vec(),
                });
                // 出队的消息不动输入框里的草稿。
                if queued.is_none() {
                    chat.value = "".into();
                    chat.files.clear();
                }
                chat.set_status(InputMessageStatus::Submitted, cx);
            })
        })
}

fn waiting() -> Vec<QueuedMessage> {
    vec![
        QueuedMessage::new("mockups", "Match these mockups").files([photo(), brief()]),
        QueuedMessage::new("spacing", "Tighten the spacing"),
        QueuedMessage::new(
            "contrast",
            "Check color contrast across the dashboard and propose token values that pass",
        ),
    ]
}

fn queued_chat(run: usize) -> Chat {
    Chat {
        turns: vec![turn(ChatFrom::User, "Make this composer feel lighter")],
        status: InputMessageStatus::Submitted,
        words: 0,
        queue: waiting(),
        value: "".into(),
        files: Vec::new(),
        reply: "Sure. I will start with the frame, then tune the spacing between the field and the action row so the composer reads as one surface.",
        think: Duration::from_millis(4000),
        word: Duration::from_millis(150),
        playing: false,
        run,
        task: None,
    }
}

pub fn queued_messages(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let chat = window.use_keyed_state("queued", cx, |_, _| queued_chat(0));
    let state = chat.read(cx);
    let (run, playing) = (state.run, state.playing);
    let queue = state.queue.clone();
    let files = state.files.clone();
    let padding = queued_stack_height(queue.len(), ZxSize::Default) + px(16.);
    let scroller = transcript_of("transcript", state, padding);

    let (play, reset) = (chat.clone(), chat.clone());
    let (reordered, edited, removed) = (chat.clone(), chat.clone(), chat.clone());
    let (filed, queued) = (chat.clone(), chat.clone());
    let without = |chat: &mut Chat, id: &str| chat.queue.retain(|item| item.id != id);
    column()
        .h(px(408.))
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(4.))
                .pb(px(8.))
                .child(
                    Button::new("play")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text(if playing { "Pause" } else { "Play" })
                        .on_click(move |_, _, cx| {
                            play.update(cx, |chat, cx| {
                                chat.playing = !chat.playing;
                                chat.schedule(cx);
                                cx.notify();
                            })
                        }),
                )
                .child(
                    Button::new("reset")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text("Reset")
                        .on_click(move |_, _, cx| {
                            reset.update(cx, |chat, cx| {
                                *chat = queued_chat(chat.run + 1);
                                cx.notify();
                            })
                        }),
                ),
        )
        .child(scroller)
        // 零高的定位行:叠在输入框上方 8px。
        .child(
            div().relative().w_full().child(
                QueuedStack::new(("stack", run), queue.clone())
                    .bottom(px(8.))
                    .morph_to_message(true)
                    .on_queue_change(move |queue, _, cx| {
                        reordered.update(cx, |chat, cx| {
                            chat.queue = queue.to_vec();
                            cx.notify();
                        })
                    })
                    .on_edit(move |item, _, cx| {
                        edited.update(cx, |chat, cx| {
                            without(chat, &item.id);
                            chat.value = item.text.clone();
                            chat.files = item.files.clone();
                            cx.notify();
                        })
                    })
                    .on_remove(move |item, _, cx| {
                        removed.update(cx, |chat, cx| {
                            without(chat, &item.id);
                            cx.notify();
                        })
                    }),
            ),
        )
        .child(
            chat_composer(&chat, cx)
                .files(files)
                .queue(queue)
                .show_queue(false)
                .left_slot(InputMessageAttach::new("attach"))
                .on_files_change(move |files, _, cx| {
                    filed.update(cx, |chat, cx| {
                        chat.files = files.to_vec();
                        cx.notify();
                    })
                })
                .on_queue_change(move |queue, _, cx| {
                    queued.update(cx, |chat, cx| {
                        chat.queue = queue.to_vec();
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

pub fn transcript(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let chat = window.use_keyed_state("chat", cx, |_, _| Chat {
        turns: vec![
            turn(ChatFrom::User, "What changed since yesterday?"),
            turn(
                ChatFrom::Assistant,
                "Two fixes landed: the composer keeps focus after sending, and long file names no longer push the buttons out.",
            ),
            turn(ChatFrom::User, "Anything left before the release?"),
            turn(
                ChatFrom::Assistant,
                "Only the release notes. The checks are green and the icons have been reviewed in both themes.",
            ),
        ],
        status: InputMessageStatus::Idle,
        words: 0,
        queue: Vec::new(),
        value: "".into(),
        files: Vec::new(),
        reply: "The spring tiers are picked by the size of the moving surface. Small things such as hover fills and tooltips use the fast tier. Selection indicators and switches use the moderate tier. Dialogs use the slow tier, because a large surface needs more time to read as one object. Exits are shorter than entrances and never bounce, and with reduced motion only the fades remain.",
        think: Duration::from_millis(600),
        word: Duration::from_millis(45),
        playing: true,
        run: 0,
        task: None,
    });
    let scroller = transcript_of("transcript", chat.read(cx), px(4.));
    column()
        .gap(px(8.))
        .h(px(440.))
        .child(scroller)
        .child(chat_composer(&chat, cx))
        .into_any_element()
}

pub fn left_slot(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = draft(window, cx, &[]);
    let files = state.read(cx).files.clone();
    let (filed, sent) = (state.clone(), state.clone());
    column()
        .child(
            composer("left-slot", &state, cx)
                .files(files)
                .left_slot(InputMessageAttach::new("attach"))
                .on_files_change(move |files, _, cx| {
                    filed.update(cx, |draft, cx| {
                        draft.files = files.to_vec();
                        cx.notify();
                    })
                })
                .on_send(move |_, _, _, _, cx| {
                    sent.update(cx, |draft, cx| {
                        draft.value = "".into();
                        draft.files.clear();
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

pub fn right_slot(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const MODELS: [&str; 3] = ["Fast", "Balanced", "Thorough"];
    let state = draft(window, cx, &[]);
    let model = window.use_keyed_state("model", cx, |_, _| 1usize);
    let current = *model.read(cx);
    column()
        .child(composer("right-slot", &state, cx).right_slot(
            Button::new("model")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .text(MODELS[current])
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| {
                        *model = (*model + 1) % MODELS.len();
                        cx.notify();
                    })
                }),
        ))
        .into_any_element()
}

pub fn send_handler(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = draft(window, cx, &[]);
    let sent = state.read(cx).sent.clone();
    let clear = state.clone();
    column()
        .gap(px(8.))
        .h(px(240.))
        .justify_end()
        .child(
            div()
                .id("sent")
                .flex()
                .flex_col()
                .gap(px(8.))
                .min_h_0()
                .overflow_y_scroll()
                .children(sent.iter().enumerate().map(|(index, text)| {
                    ChatMessage::new(("sent", index), ChatFrom::User).text(text.clone())
                })),
        )
        .when(!sent.is_empty(), |column| {
            column.child(
                div().flex().justify_end().child(
                    Button::new("clear")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text("Clear")
                        .on_click(move |_, _, cx| {
                            clear.update(cx, |draft, cx| {
                                draft.sent.clear();
                                cx.notify();
                            })
                        }),
                ),
            )
        })
        .child(composer("send-handler", &state, cx))
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            InputMessage::new("disabled")
                .disabled(true)
                .default_value("This conversation has been archived."),
        )
        .into_any_element()
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let rows = |name: &str, default: usize| {
        props[name]
            .as_u64()
            .map_or(default, |rows| rows as usize)
    };
    let attached = flag("attachments", false);
    let key = if attached { "with-files" } else { "empty" };
    // 预置附件只在挂载时生效,切换开关要重建。
    let state = window.use_keyed_state((key, 0usize), cx, |_, _| Draft {
        files: if attached {
            vec![photo(), brief()]
        } else {
            Vec::new()
        },
        sent: vec!["Make this composer feel lighter".into()],
        ..Draft::default()
    });
    let current = state.read(cx);
    let (files, history) = (current.files.clone(), current.sent.clone());
    let status = match props["status"].as_str() {
        Some("idle") => Some(InputMessageStatus::Idle),
        Some("streaming") => Some(InputMessageStatus::Streaming),
        _ => None,
    };
    let (filed, sent) = (state.clone(), state.clone());
    let mut input = composer(key, &state, cx)
        .size(match props["size"].as_str() {
            Some("compact") => Some(ZxSize::Compact),
            Some("default") => Some(ZxSize::Default),
            _ => None,
        })
        .files(files)
        .on_files_change(move |files, _, cx| {
            filed.update(cx, |draft, cx| {
                draft.files = files.to_vec();
                cx.notify();
            })
        })
        .default_queue([])
        .status(status)
        .min_rows(rows("minRows", 1))
        .max_rows(rows("maxRows", 8))
        .placeholder(
            props["placeholder"]
                .as_str()
                .unwrap_or("Ask anything…")
                .to_owned(),
        )
        .disabled(flag("disabled", false))
        .on_send(move |text, _, _, _, cx| {
            sent.update(cx, |draft, cx| {
                if !text.is_empty() {
                    draft.sent.push(text.to_string().into());
                }
                draft.value = "".into();
                draft.files.clear();
                cx.notify();
            })
        });
    if status.is_some() {
        input = input.on_stop(|_, _| {});
    }
    if flag("suggestion", true) {
        input = input.placeholder_suggestion("What changed since yesterday?");
    }
    if flag("suggestions", true) {
        input = input.suggestions(SUGGESTIONS);
    }
    if flag("history", true) {
        input = input.history(history);
    }
    if flag("leftSlot", true) {
        input = input.left_slot(InputMessageAttach::new("attach"));
    }
    if flag("rightSlot", false) {
        input = input.right_slot(
            Button::new("model")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .text("Balanced"),
        );
    }
    column().child(input).into_any_element()
}
