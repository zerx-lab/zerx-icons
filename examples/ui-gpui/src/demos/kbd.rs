use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "kbd",
    demos: &[
        ("key", key),
        ("combo", combo),
        ("prose", prose),
        ("inverted", inverted),
        ("listen", listen),
        ("playground", playground),
    ],
};

pub fn key(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(px(12.))
        .child(Kbd::new("Esc"))
        .child(Kbd::new("↵"))
        .child(Kbd::new("Tab"))
        .into_any_element()
}

pub fn combo(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.))
        .child(KbdGroup::new("mod+k"))
        .child(KbdGroup::new("mod+shift+p"))
        .child(KbdGroup::new("alt+↑"))
        .child(KbdGroup::new(["Page Up"]))
        .into_any_element()
}

pub fn prose(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    // gpui 的文字里不能嵌元素,这里按词换行,键帽和词排在同一行盒里。
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(4.))
        .max_w(px(384.))
        .text_size(px(14.))
        .line_height(px(24.))
        .children(["Open", "search", "with"])
        .child(
            div()
                .flex()
                .items_center()
                .child(KbdGroup::new("mod+k"))
                .child(","),
        )
        .children(["or", "tap"])
        .child(Kbd::new("/"))
        .children(["when", "no", "field", "has", "focus."])
        .into_any_element()
}

pub fn inverted(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Button::new("send")
        .text("Send")
        .trailing_icon(
            KbdGroup::new("mod+enter")
                .tone(KbdTone::Inverted)
                .aria_hidden(true)
                .into_any_element(),
        )
        .into_any_element()
}

pub fn listen(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const SAVE: &str = "mod+s";

    let saved = window.use_keyed_state("saved", cx, |_, _| 0usize);
    let scope = window
        .use_keyed_state("scope", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let save = {
        let saved = saved.clone();
        move |cx: &mut App| {
            saved.update(cx, |count, cx| {
                *count += 1;
                cx.notify();
            })
        }
    };

    let on_shortcut = save.clone();
    KeyboardShortcut::new("save", SAVE).scope(&scope).listen(
        move |_, _, cx| on_shortcut(cx),
        window,
        cx,
    );

    let status = SharedString::from(match *saved.read(cx) {
        0 => "Nothing saved yet".to_owned(),
        1 => "Saved 1 time".to_owned(),
        count => format!("Saved {count} times"),
    });
    let muted = color(cx.zx().colors().muted_foreground);

    div()
        .track_focus(&scope)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Input::new("title")
                        .default_value("Weekly notes")
                        .aria_label("Title")
                        // 网页版是默认宽度的 input,13px Inter 下实测 223px。
                        .w(px(223.)),
                )
                .child(
                    Button::new("save")
                        .variant(ButtonVariant::Secondary)
                        .text("Save")
                        .trailing_icon(
                            KbdGroup::new(SAVE).aria_hidden(true).into_any_element(),
                        )
                        .on_click(move |_, _, cx| save(cx)),
                ),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(status.clone())
                .text_size(px(13.))
                .text_color(muted)
                .child(status),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    let keys = SharedString::from(props["keys"].as_str().unwrap_or("mod+shift+p").to_owned());
    let inverted = props["tone"].as_str() == Some("inverted");
    let dark = color(cx.zx().colors().foreground);
    let tone = if inverted {
        KbdTone::Inverted
    } else {
        KbdTone::Default
    };

    // inverted 键帽要放在深色表面上才看得见。
    div()
        .flex()
        .p(px(12.))
        .rounded(px(8.))
        .when(inverted, |this| this.bg(dark))
        .child(KbdGroup::new(keys).tone(tone))
        .into_any_element()
}
