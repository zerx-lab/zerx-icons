use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "dialog",
    demos: &[
        ("basic", basic),
        ("sizes", sizes),
        ("with-sidebar", with_sidebar),
        ("playground", playground),
    ],
};

fn close_button(id: &'static str, button: Button) -> DialogClose {
    DialogClose::new(id).as_child(true).child(button)
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Dialog::new("basic")
        .child(
            DialogTrigger::new("trigger").as_child(true).child(
                Button::new("open")
                    .variant(ButtonVariant::Secondary)
                    .text("New project"),
            ),
        )
        .child(
            DialogContent::new()
                .child(
                    DialogHeader::new()
                        .child(DialogTitle::new("Create project"))
                        .child(DialogDescription::new(
                            "A project keeps related files and people together.",
                        )),
                )
                .child(
                    DialogFooter::new()
                        .child(close_button(
                            "cancel",
                            Button::new("cancel-button")
                                .variant(ButtonVariant::Ghost)
                                .text("Cancel"),
                        ))
                        .child(close_button(
                            "create",
                            Button::new("create-button").text("Create"),
                        )),
                ),
        )
        .into_any_element()
}

pub fn sizes(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let sizes = [
        (DialogSize::Sm, "Small", 400),
        (DialogSize::Lg, "Large", 540),
        (DialogSize::Xl, "Extra large", 880),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .children(sizes.map(|(size, label, width)| {
            Dialog::new(label)
                .child(
                    DialogTrigger::new("trigger").as_child(true).child(
                        Button::new("open")
                            .variant(ButtonVariant::Tertiary)
                            .text(label),
                    ),
                )
                .child(
                    DialogContent::new()
                        .size(size)
                        .child(
                            DialogHeader::new()
                                .child(DialogTitle::new(format!("{label} dialog")))
                                .child(DialogDescription::new(format!("Up to {width}px wide."))),
                        )
                        .child(
                            DialogFooter::new().child(close_button(
                                "done",
                                Button::new("done-button")
                                    .variant(ButtonVariant::Secondary)
                                    .text("Done"),
                            )),
                        ),
                )
        }))
        .into_any_element()
}

/// 分区名、说明和设置行。
const SECTIONS: [(&str, &str, [(&str, &str); 3]); 3] = [
    (
        "General",
        "How the app starts and behaves.",
        [
            ("Launch at login", "Open the app when you sign in."),
            ("Restore windows", "Reopen what you had open last time."),
            ("Spell checking", "Underline misspelled words as you type."),
        ],
    ),
    (
        "Notifications",
        "What is worth interrupting you for.",
        [
            ("Mentions", "Someone writes your name."),
            ("Replies", "Someone answers one of your threads."),
            ("Weekly digest", "A summary every Monday morning."),
        ],
    ),
    (
        "Privacy",
        "What others can see about you.",
        [
            ("Read receipts", "Show when you have read a message."),
            ("Online status", "Show when you are active."),
            ("Usage data", "Share anonymous statistics."),
        ],
    ),
];

pub fn with_sidebar(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let section = window.use_keyed_state("section", cx, |_, _| 0usize);
    let current = *section.read(cx);
    let (name, summary, rows) = SECTIONS[current];
    let off = window.use_keyed_state("off", cx, |_, _| Vec::<&'static str>::new());
    let scroll = window
        .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();

    let viewport = window.viewport_size();
    let narrow = viewport.width < px(640.);
    let height = (viewport.height - px(64.)).min(px(640.));
    let colors = cx.zx().colors();
    let panel = color(colors.surface(dialog_level(PAGE_SURFACE)));
    let rail = color_alpha(colors.overlay, 0.03);
    let border = color(colors.border);
    let muted = color(colors.muted_foreground);
    let radius = px(cx.zx().radii().container);

    // 宽屏在左栏切换分区,窄屏在面板头里切换。
    let tabs = |prefix: &'static str| {
        SECTIONS.iter().enumerate().map({
            let section = section.clone();
            move |(index, &(name, ..))| {
                let section = section.clone();
                Button::new((prefix, index))
                    .variant(ButtonVariant::Ghost)
                    .text(name)
                    .justify_start()
                    .active(index == current)
                    .on_click(move |_, _, cx| {
                        section.update(cx, |section, cx| {
                            *section = index;
                            cx.notify();
                        })
                    })
            }
        })
    };

    let sidebar = (!narrow).then(|| {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(rems(13.))
            .bg(rail)
            .rounded_l(radius)
            .child(
                div()
                    .px(px(16.))
                    .pt(px(20.))
                    .pb(px(8.))
                    // 栏里的标题不抢导航。
                    .child(DialogTitle::new("Settings").zx_weight(Weight::Normal))
                    .child(
                        DialogDescription::new("Preferences for this workspace.")
                            .visually_hidden(true),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .p(px(8.))
                    .children(tabs("section")),
            )
    });

    let header = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(4.))
        .pl(px(24.))
        .pr(px(48.))
        .pt(px(20.))
        .pb(px(16.))
        .map(|header| {
            if narrow {
                header
                    .child(
                        DialogTitle::new("Settings")
                            .zx_weight(Weight::Normal)
                            .mb(px(8.)),
                    )
                    .child(div().flex().gap(px(4.)).children(tabs("narrow")))
            } else {
                header
                    .child(text(name, TextRole::Title, cx))
                    .child(text(summary, TextRole::Body, cx).text_color(muted))
            }
        });

    let settings = rows.into_iter().enumerate().map(|(index, (label, description))| {
        let checked = !off.read(cx).contains(&label);
        let off = off.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(24.))
            .py(px(16.))
            .when(index < 2, |row| row.border_b_1().border_color(border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .min_w_0()
                    .child(text(label, TextRole::Body, cx))
                    .child(text(description, TextRole::Caption, cx).text_color(muted)),
            )
            .child(
                Switch::new(label)
                    .aria_label(label)
                    .checked(checked)
                    .on_checked_change(move |next, _, cx| {
                        off.update(cx, |off, cx| {
                            off.retain(|other| *other != label);
                            if !next {
                                off.push(label);
                            }
                            cx.notify();
                        })
                    }),
            )
    });

    let fade = |angle: f32| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .h(px(24.))
            .bg(linear_gradient(
                angle,
                linear_color_stop(panel.opacity(0.), 0.),
                linear_color_stop(panel, 1.),
            ))
    };
    let body = div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("settings")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .px(px(24.))
                .pb(px(24.))
                .flex()
                .flex_col()
                .children(settings),
        )
        .when(scroll.offset().y < px(0.), |body| {
            body.child(fade(0.).top_0())
        })
        .when(-scroll.offset().y < scroll.max_offset().y, |body| {
            body.child(fade(180.).bottom_0())
        })
        .child(wheel_area(&scroll));

    Dialog::new("settings")
        .child(
            DialogTrigger::new("trigger").as_child(true).child(
                Button::new("open")
                    .variant(ButtonVariant::Secondary)
                    .text("Open settings"),
            ),
        )
        .child(
            DialogContent::new()
                .size(DialogSize::Xl)
                .p(px(0.))
                .flex_row()
                .h(height)
                .overflow_hidden()
                .children(sidebar)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(header)
                        .child(body),
                ),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let size = match props["size"].as_str() {
        Some("lg") => DialogSize::Lg,
        Some("xl") => DialogSize::Xl,
        _ => DialogSize::Sm,
    };
    let position = match props["position"].as_str() {
        Some("top") => DialogPosition::Top,
        _ => DialogPosition::Center,
    };
    let show_close_button = props["showCloseButton"].as_bool().unwrap_or(true);
    let modal = props["modal"].as_bool().unwrap_or(true);

    Dialog::new("playground")
        .modal(modal)
        .child(
            DialogTrigger::new("trigger").as_child(true).child(
                Button::new("open")
                    .variant(ButtonVariant::Secondary)
                    .text("Open dialog"),
            ),
        )
        .child(
            DialogContent::new()
                .size(size)
                .position(position)
                .show_close_button(show_close_button)
                .child(
                    DialogHeader::new()
                        .child(DialogTitle::new("Invite your team"))
                        .child(DialogDescription::new(
                            "Everyone you invite can view and edit this project.",
                        )),
                )
                .child(
                    DialogFooter::new()
                        .child(close_button(
                            "cancel",
                            Button::new("cancel-button")
                                .variant(ButtonVariant::Ghost)
                                .text("Cancel"),
                        ))
                        .child(close_button(
                            "send",
                            Button::new("send-button").text("Send invites"),
                        )),
                ),
        )
        .into_any_element()
}
