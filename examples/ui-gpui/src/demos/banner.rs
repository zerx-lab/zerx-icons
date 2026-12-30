use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "banner",
    demos: &[
        ("statuses", statuses),
        ("actions", actions),
        ("fixed", fixed),
        ("icon", icon),
        ("confirmation", confirmation),
        ("confirmation-ai-sdk", confirmation_ai_sdk),
        ("playground", playground),
    ],
};

pub fn statuses(_: Value, _: &mut Window, cx: &mut App) -> AnyElement {
    const STATUSES: [(BannerStatus, &str); 5] = [
        (BannerStatus::Default, "Default"),
        (BannerStatus::Info, "Info"),
        (BannerStatus::Success, "Success"),
        (BannerStatus::Warning, "Warning"),
        (BannerStatus::Error, "Error"),
    ];
    let muted = color(cx.zx().colors().muted_foreground);
    let columns = [
        (BannerContrast::Low, "low", "Low contrast"),
        (BannerContrast::High, "high", "High contrast"),
    ];

    div()
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .w_full()
        .max_w(px(560.))
        .children(columns.map(|(contrast, key, heading)| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(240.))
                .gap(px(8.))
                .child(text(heading, TextRole::Caption, cx).text_color(muted))
                .children(STATUSES.map(|(status, label)| {
                    Banner::new((key, status as usize))
                        .status(status)
                        .contrast(contrast)
                        .child(BannerTitle::new(label))
                }))
        }))
        .into_any_element()
}

fn action(id: &'static str, variant: ButtonVariant, text: &'static str) -> BannerAction {
    BannerAction::new(id).variant(variant).text(text)
}

pub fn actions(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    use ButtonVariant::{Ghost, Primary, Secondary};

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .max_w(px(520.))
        .child(
            Banner::new("like")
                .status(BannerStatus::Info)
                .child(BannerTitle::new("Like the new components?"))
                .child(
                    BannerActions::new()
                        .child(action("star", Primary, "Star the repo"))
                        .child(action("share", Secondary, "Share"))
                        .child(action("later", Ghost, "Later")),
                ),
        )
        .child(
            Banner::new("update")
                .status(BannerStatus::Info)
                .child(BannerTitle::new("New components are available"))
                .child(BannerDescription::new(
                    "Run the install command again to get the latest versions.",
                ))
                .child(
                    BannerActions::new()
                        .child(action("copy", Primary, "Copy command"))
                        .child(action("changes", Secondary, "Changes"))
                        .child(action("later", Ghost, "Later")),
                ),
        )
        .into_any_element()
}

/// 骨架条,代表页面内容。
fn bars(count: usize, cx: &App) -> Div {
    const WIDTHS: [f32; 4] = [0.92, 0.76, 0.84, 0.6];
    let muted = color(cx.zx().colors().muted);
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w_full()
        .children((0..count).map(|index| {
            div()
                .flex_none()
                .h(px(12.))
                .w(relative(WIDTHS[index % 4]))
                .rounded(px(4.))
                .bg(muted)
        }))
}

/// 模拟页面:页头、吸顶横幅、单独滚动的内容。
fn mock_page(
    height: f32,
    action: impl IntoElement,
    banner: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let scroll = window
        .use_keyed_state("page-scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let colors = cx.zx().colors();
    let line = color_alpha(colors.border, 0.6);
    let (background, foreground) = (color(colors.background), color(colors.foreground));
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(560.))
        .h(px(height))
        .overflow_hidden()
        .border_1()
        .border_color(line)
        .rounded(px(cx.zx().radii().container))
        .bg(background)
        .text_color(foreground)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .h(px(44.))
                .px(px(16.))
                .border_b_1()
                .border_color(line)
                .child(text("Dashboard", TextRole::Subtitle, cx))
                .child(action),
        )
        .child(banner)
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .id("page-content")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .p(px(16.))
                        .child(bars(18, cx)),
                )
                .child(wheel_area(&scroll)),
        )
        .into_any_element()
}

pub fn fixed(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = window.use_keyed_state("open", cx, |_, _| true);
    let shown = *open.read(cx);
    let replay = open.clone();

    mock_page(
        300.,
        Button::new("replay")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Compact)
            .text("Replay")
            .on_click(move |_, _, cx| {
                replay.update(cx, |open, cx| {
                    *open = true;
                    cx.notify();
                })
            }),
        Banner::new("maintenance")
            .variant(BannerVariant::Fixed)
            .status(BannerStatus::Warning)
            .dismissible(true)
            .open(shown)
            .on_open_change(move |value, _, cx| {
                open.update(cx, |open, cx| {
                    *open = value;
                    cx.notify();
                })
            })
            .child(BannerTitle::new(
                "Scheduled maintenance tonight at 22:00 UTC",
            ))
            .child(BannerActions::new().child(action(
                "details",
                ButtonVariant::Secondary,
                "Details",
            ))),
        window,
        cx,
    )
}

pub fn icon(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const BELL: Glyph = Glyph::Custom(&["M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 21h4"]);

    div()
        .w_full()
        .max_w(px(520.))
        .child(
            Banner::new("bell")
                .status(BannerStatus::Info)
                .icon(BELL)
                .child(BannerTitle::new(
                    "3 components added since your last visit",
                )),
        )
        .into_any_element()
}

pub fn confirmation(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("state", cx, |_, _| ConfirmationState::Requested);
    let current = *state.read(cx);
    let answer = |next: ConfirmationState| {
        let state = state.clone();
        move |_: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                *state = next;
                cx.notify();
            })
        }
    };
    let ask = answer(ConfirmationState::Requested);

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .w_full()
        .max_w(px(480.))
        .child(
            Confirmation::new("build", "Run cargo build?")
                .description("Compiles the whole workspace. Takes about a minute.")
                .state(current)
                .on_approve(answer(ConfirmationState::Approved))
                .on_deny(answer(ConfirmationState::Denied)),
        )
        .child(
            div()
                .when(current == ConfirmationState::Requested, |slot| {
                    slot.invisible()
                })
                .child(
                    Button::new("ask-again")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text("Ask again")
                        .disabled(current == ConfirmationState::Requested)
                        .on_click(move |_, window, cx| ask(window, cx)),
                ),
        )
        .into_any_element()
}

pub fn confirmation_ai_sdk(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    // AI SDK 里需要审批的工具调用:`None` 是 approval-requested,`Some(approved)` 是 approval-responded。
    let approval = window.use_keyed_state("approval", cx, |_, _| None::<bool>);
    let state = match *approval.read(cx) {
        None => ConfirmationState::Requested,
        Some(true) => ConfirmationState::Approved,
        Some(false) => ConfirmationState::Denied,
    };
    let respond = |approved: bool| {
        let approval = approval.clone();
        move |_: &mut Window, cx: &mut App| {
            approval.update(cx, |approval, cx| {
                *approval = Some(approved);
                cx.notify();
            })
        }
    };

    div()
        .w_full()
        .max_w(px(480.))
        .child(
            Confirmation::new("search", "Run searchDocs?")
                .icon(Glyph::Search)
                .description("Searches the project documentation.")
                .state(state)
                .on_approve(respond(true))
                .on_deny(respond(false)),
        )
        .into_any_element()
}

/// 每个状态一组标题、描述和三个按钮文字。
fn copy(status: BannerStatus) -> (&'static str, &'static str, [&'static str; 3]) {
    match status {
        BannerStatus::Default => (
            "A new version is ready",
            "Restart the app to finish updating.",
            ["Restart", "Release notes", "Later"],
        ),
        BannerStatus::Info => (
            "New components are available",
            "Run the install command again to get the latest versions.",
            ["Copy command", "Changes", "Later"],
        ),
        BannerStatus::Success => (
            "Your changes are live",
            "The site was published two minutes ago.",
            ["View site", "Share", "Undo"],
        ),
        BannerStatus::Warning => (
            "Scheduled maintenance tonight at 22:00 UTC",
            "The API will be read only for about fifteen minutes.",
            ["Review plan", "Status page", "Remind me"],
        ),
        BannerStatus::Error => (
            "The build failed",
            "Type errors in two files stopped the deploy.",
            ["View logs", "Retry", "Ignore"],
        ),
    }
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = window.use_keyed_state("open", cx, |_, _| true);
    // 记住当前宽度下出现过的最大高度:横幅关掉后页面不缩。宽度变了折行也会变,要重新量。
    let tallest = window.use_keyed_state("tallest", cx, |_, _| (px(0.), px(0.)));
    let shown = *open.read(cx);
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let fixed = props["variant"].as_str() == Some("fixed");
    let status = match props["status"].as_str() {
        Some("default") => BannerStatus::Default,
        Some("info") => BannerStatus::Info,
        Some("warning") => BannerStatus::Warning,
        Some("error") => BannerStatus::Error,
        _ => BannerStatus::Success,
    };
    let (title, description, labels) = copy(status);

    let mut actions = BannerActions::new();
    let mut any = false;
    for (name, default, id, variant, label) in [
        (
            "primaryAction",
            true,
            "primary",
            ButtonVariant::Primary,
            labels[0],
        ),
        (
            "secondaryAction",
            true,
            "secondary",
            ButtonVariant::Secondary,
            labels[1],
        ),
        (
            "ghostAction",
            false,
            "ghost",
            ButtonVariant::Ghost,
            labels[2],
        ),
    ] {
        if flag(name, default) {
            actions = actions.child(action(id, variant, label));
            any = true;
        }
    }

    let change = open.clone();
    let mut banner = Banner::new("playground")
        .variant(if fixed {
            BannerVariant::Fixed
        } else {
            BannerVariant::Inline
        })
        .status(status)
        .contrast(if props["contrast"].as_str() == Some("high") {
            BannerContrast::High
        } else {
            BannerContrast::Low
        })
        .dismissible(flag("dismissible", true))
        // 横幅下方的间距随它收放;上方的间距由父级给。
        .spacing(if fixed { 0. } else { 12. })
        .open(shown)
        .on_open_change(move |value, _, cx| {
            change.update(cx, |open, cx| {
                *open = value;
                cx.notify();
            })
        })
        .child(BannerTitle::new(title));
    if flag("description", true) {
        banner = banner.child(BannerDescription::new(description));
    }
    if any {
        banner = banner.child(actions);
    }
    let show = div().when(shown, |slot| slot.invisible()).child(
        Button::new("show")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Compact)
            .text("Show banner")
            .disabled(shown)
            .on_click(move |_, _, cx| {
                open.update(cx, |open, cx| {
                    *open = true;
                    cx.notify();
                })
            }),
    );

    if fixed {
        return mock_page(280., show, banner, window, cx);
    }

    let held = tallest.read(cx).1;
    let measure = canvas(
        move |bounds, window, cx| {
            let size = bounds.size;
            let (width, height) = *tallest.read(cx);
            let next = if size.width != width {
                (size.width, px(0.))
            } else if size.height > height {
                (width, size.height)
            } else {
                return;
            };
            let tallest = tallest.clone();
            window.defer(cx, move |_, cx| {
                tallest.update(cx, |tallest, cx| {
                    *tallest = next;
                    cx.notify();
                })
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();

    div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(560.))
        .min_h(held)
        .child(bars(2, cx).mb(px(12.)))
        .child(banner)
        .child(bars(2, cx))
        .child(div().mt(px(12.)).flex().justify_center().child(show))
        .child(measure)
        .into_any_element()
}
