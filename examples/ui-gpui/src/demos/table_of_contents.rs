use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "table-of-contents",
    demos: &[
        ("basic", basic),
        ("headings", headings),
        ("playground", playground),
    ],
};

/// 正文里的一节:标题级别 1–3、id、标题、段落。
struct Section {
    level: u8,
    id: &'static str,
    title: &'static str,
}

const fn section(level: u8, id: &'static str, title: &'static str) -> Section {
    Section { level, id, title }
}

/// 一页正文和页边距里的目录。`paragraphs` 按章节下标给出段落。
fn page(
    name: &'static str,
    sections: &[Section],
    paragraphs: impl Fn(usize) -> Vec<&'static str>,
    side: TocSide,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let scroll = window.use_keyed_state(name, cx, |_, _| TableOfContentsScroll::default());
    let scroll = scroll.read(cx).clone();
    let colors = cx.zx().colors();
    let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
    let size = resolve_size(None, cx);
    let right = side == TocSide::Right;

    let article = div()
        .id(SharedString::from(format!("{name}-article")))
        .size_full()
        .overflow_y_scroll()
        .track_scroll(scroll.handle())
        .pl(px(if right { 24. } else { 72. }))
        .pr(px(if right { 72. } else { 24. }))
        .children(sections.iter().enumerate().map(|(index, section)| {
            div()
                .child(
                    TableOfContentsAnchor::new(section.id, &scroll)
                        .pt(px(24.))
                        .pb(px(8.))
                        .child(
                            div()
                                .text_size(px(if section.level == 1 { 16. } else { 14. }))
                                .line_height(px(20.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(foreground)
                                .child(section.title),
                        ),
                )
                .children(
                    paragraphs(index)
                        .into_iter()
                        .enumerate()
                        .map(|(paragraph, text)| {
                            div()
                                .zx_text(TextRole::Body, size)
                                .text_color(muted)
                                .when(paragraph > 0, |this| this.my(px(14.)))
                                .child(text)
                        }),
                )
        }));

    let toc = TableOfContents::new(SharedString::from(format!("{name}-toc")), &scroll)
        .items(
            sections
                .iter()
                .map(|section| TocItem::new(section.id, section.title).level(section.level)),
        )
        .side(side);

    div()
        .relative()
        .w_full()
        .h(px(380.))
        .child(article)
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .map(|this| {
                    if right {
                        this.right(px(24.))
                    } else {
                        this.left(px(24.))
                    }
                })
                .flex()
                .items_center()
                .child(toc),
        )
        .into_any_element()
}

pub fn basic(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const SECTIONS: [Section; 6] = [
        section(1, "toc-basic-overview", "Overview"),
        section(1, "toc-basic-branches", "Branches and reviews"),
        section(1, "toc-basic-checks", "Automated checks"),
        section(1, "toc-basic-previews", "Preview builds"),
        section(1, "toc-basic-rollout", "Staged rollout"),
        section(1, "toc-basic-rollback", "Rolling back"),
    ];
    const TEXT: [&str; 6] = [
        "A short tour of how releases move from a branch to your users.",
        "Every change starts on a branch and needs one approval.",
        "Types, tests and size budgets run before anything can merge.",
        "Each pull request gets its own address that lives for a week.",
        "Releases reach five percent of traffic first, then everyone.",
        "One command restores the previous release in under a minute.",
    ];
    page(
        "toc-basic",
        &SECTIONS,
        |index| {
            vec![
                TEXT[index],
                "Teams usually adjust this step to match how often they ship. Keep the defaults until a release actually hurts, then change one thing at a time and write down why.",
            ]
        },
        TocSide::Left,
        window,
        cx,
    )
}

pub fn headings(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const HEADINGS: [Section; 7] = [
        section(1, "toc-headings-install", "Installation"),
        section(2, "toc-headings-packages", "Package managers"),
        section(2, "toc-headings-manual", "Manual setup"),
        section(1, "toc-headings-theming", "Theming"),
        section(2, "toc-headings-tokens", "Color tokens"),
        section(
            2,
            "toc-headings-dark",
            "Following the system color scheme and overriding it per region",
        ),
        section(1, "toc-headings-upgrading", "Upgrading"),
    ];
    page(
        "toc-headings",
        &HEADINGS,
        |_| {
            vec![
                "Add the package, import the stylesheet once and render a component. Nothing else needs configuring, and every value you might want to change is a CSS variable.",
                "The defaults are chosen to look right on their own, so start there and adjust only what your product actually needs.",
            ]
        },
        TocSide::Right,
        window,
        cx,
    )
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let levels = if props["levels"] == "2" { 2 } else { 3 };
    let side = if props["side"] == "right" {
        TocSide::Right
    } else {
        TocSide::Left
    };
    let sections = [
        section(1, "toc-playground-intro", "Introduction"),
        section(1, "toc-playground-concepts", "Core concepts"),
        section(2, "toc-playground-projects", "Projects"),
        section(2, "toc-playground-members", "Members and roles"),
        section(3, "toc-playground-guests", "Guest access"),
        section(1, "toc-playground-billing", "Billing"),
        section(2, "toc-playground-invoices", "Invoices"),
        section(3, "toc-playground-tax", "Tax numbers"),
        section(1, "toc-playground-support", "Support"),
    ]
    .map(|entry| section(entry.level.min(levels), entry.id, entry.title));
    page(
        "toc-playground",
        &sections,
        |_| {
            vec![
                "Everything in this section applies to every workspace. Settings made on a project take priority over the workspace defaults, and members see the change the next time the page loads.",
            ]
        },
        side,
        window,
        cx,
    )
}
