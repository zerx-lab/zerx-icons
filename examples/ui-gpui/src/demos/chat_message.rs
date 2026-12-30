use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;
use super::sample_files::photo;

pub const COMPONENT: Component = Component {
    name: "chat-message",
    demos: &[
        ("conversation", conversation),
        ("roles", roles),
        ("attachments", attachments),
        ("playground", playground),
    ],
};

const COPY: &[&str] = &[
    "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1",
];
const EDIT: &[&str] = &["M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"];
const REGENERATE: &[&str] = &["M20 12a8 8 0 1 1-2.3-5.7M20 4v4.5h-4.5"];

fn column(width: f32) -> Div {
    div().flex().flex_col().gap(px(8.)).w(px(width)).max_w_full()
}

fn action(id: &'static str, label: &'static str, paths: &'static [&'static str]) -> Button {
    Button::new(id)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconCompact)
        .label(label)
        .w(px(24.))
        .h(px(24.))
        .child(glyph(Glyph::Custom(paths)).size(px(13.)))
}

pub fn conversation(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const MESSAGES: [(ChatFrom, &str, &str); 5] = [
        (
            ChatFrom::User,
            "Monday 9:12 AM",
            "What makes a design feel good?",
        ),
        (
            ChatFrom::Assistant,
            "Monday 9:13 AM",
            "It answers before you wonder. Every control sits where you expect it and responds the moment you touch it.",
        ),
        (
            ChatFrom::User,
            "Monday 9:14 AM",
            "So is it more about form or function?",
        ),
        (
            ChatFrom::Assistant,
            "Monday 9:15 AM",
            "They are the same question asked twice. Form is how function explains itself, so a change to one usually moves the other.",
        ),
        (ChatFrom::User, "Monday 9:16 AM", "That helps, thanks."),
    ];
    column(576.)
        .children(
            MESSAGES
                .into_iter()
                .enumerate()
                .map(|(index, (from, time, text))| {
                    let second = match from {
                        ChatFrom::User => action("edit", "Edit message", EDIT),
                        ChatFrom::Assistant => {
                            action("regenerate", "Regenerate response", REGENERATE)
                        }
                    };
                    ChatMessage::new(("message", index), from)
                        .text(text)
                        .time(time)
                        .action(action("copy", "Copy message", COPY))
                        .action(second)
                        .animate_entrance(false)
                }),
        )
        .into_any_element()
}

pub fn roles(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(480.)
        .child(ChatMessage::new("user", ChatFrom::User).text("This one is from you."))
        .child(
            ChatMessage::new("assistant", ChatFrom::Assistant)
                .text("This one is from the assistant."),
        )
        .into_any_element()
}

pub fn attachments(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(480.)
        .child(
            ChatMessage::new("user", ChatFrom::User)
                .files([photo()])
                .text("Can you use this as my avatar?"),
        )
        .child(
            ChatMessage::new("assistant", ChatFrom::Assistant)
                .text("Yes, it crops cleanly into a circle."),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let from = match props["from"].as_str() {
        Some("assistant") => ChatFrom::Assistant,
        _ => ChatFrom::User,
    };
    let animate = props["animateEntrance"].as_bool().unwrap_or(true);
    // 进场只在挂载时播放,换了开关或发送方就重新挂载。
    let key = usize::from(from == ChatFrom::User) * 2 + usize::from(animate);
    let text = props["text"].as_str().unwrap_or("This one is from you.");
    let time = props["time"].as_str().unwrap_or("Monday 9:12 AM");
    let mut message = ChatMessage::new(("message", key), from)
        .text(text.to_owned())
        .time(time.to_owned())
        .thumbnail_size(px(props["thumbnailSize"].as_f64().unwrap_or(64.) as f32))
        .animate_entrance(animate);
    if props["files"].as_bool().unwrap_or(false) {
        message = message.files([photo()]);
    }
    if props["actions"].as_bool().unwrap_or(true) {
        message = message.action(action("copy", "Copy message", COPY));
    }
    column(480.).child(message).into_any_element()
}
