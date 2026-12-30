use std::sync::{Arc, LazyLock};

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "card",
    demos: &[
        ("basic", basic),
        ("grid", grid),
        ("outlined", outlined),
        ("separated", separated),
        ("promo", promo),
        ("selected", selected),
        ("playground", playground),
    ],
};

/// 图片与 logo 用 React 示例附带的、按品牌色着色的 SVG。
static ART: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../../ui-react/src/demos/card/art.svg").to_vec(),
    ))
});
static LOGO: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../../ui-react/src/demos/card/logo.svg").to_vec(),
    ))
});

/// 四张功能卡,各示例共用:(标题, 描述, 图标)。
const FEATURES: [(&str, &str, Glyph); 4] = [
    (
        "Spring motion",
        "Three speed tiers shared by every component",
        Glyph::Custom(&["M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"]),
    ),
    (
        "Keyboard ready",
        "Focus rings and ARIA roles built into each part",
        Glyph::Custom(&["M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.500-7-10V6z"]),
    ),
    (
        "Themeable",
        "Change radius, size and accent while it runs",
        Glyph::Custom(&[
            "M12 3a9 9 0 0 0 0 18c1.2 0 1.8-.8 1.8-1.7 0-1.2-1-1.6-1-2.6s.8-1.7 1.8-1.7H17a4 4 0 0 0 4-4c0-4.4-4-8-9-8z",
            "M7.5 11.5h.01",
            "M10 7.5h.01",
            "M14.5 7.5h.01",
        ]),
    ),
    (
        "Dark theme",
        "Colors follow light and dark without extra work",
        Glyph::Custom(&["M20 14.5A8.5 8.5 0 0 1 9.5 4a8.500 8.500 0 1 0 10.500 10.500z"]),
    ),
];

const BRUSH: Glyph = Glyph::Custom(&[
    "M14.5 4.5l5 5-7 7-5-5z",
    "M7.5 11.5L4 17a2 2 0 0 0 3 3l5.500-3.500",
]);

const GRID: Glyph = Glyph::Custom(&[
    "M4 4h7v7H4z",
    "M13 4h7v7h-7z",
    "M4 13h7v7H4z",
    "M13 13h7v7h-7z",
]);

/// 组里的最大宽度。
fn frame(width: f32, group: CardGroup) -> AnyElement {
    div()
        .w_full()
        .max_w(px(width))
        .child(group)
        .into_any_element()
}

/// 标题加描述的头部。
fn header(title: &'static str, description: &'static str) -> CardHeader {
    CardHeader::new()
        .child(CardTitle::new(title))
        .child(CardDescription::new(description))
}

fn button(id: &'static str, variant: CardButtonVariant, text: &'static str) -> CardButton {
    CardButton::new(id)
        .variant(variant)
        .text(text)
        .on_click(|_, _, _| {})
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let cards = FEATURES.map(|(title, description, icon)| {
        Card::new(title)
            .on_click(|_, _, _| {})
            .child(CardMedia::new().icon(icon))
            .child(header(title, description))
            .child(CardFooter::new().child(button(title, CardButtonVariant::Ghost, "Open")))
    });
    frame(
        520.,
        CardGroup::new("basic")
            .orientation(CardOrientation::Inline)
            .children(cards),
    )
}

pub fn grid(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let cards = FEATURES.map(|(title, description, _)| {
        Card::new(title)
            .on_click(|_, _, _| {})
            .child(CardImage::new(ART.clone()))
            .child(header(title, description))
            .child(
                CardFooter::new()
                    .child(button(title, CardButtonVariant::Primary, "Start"))
                    .child(button(description, CardButtonVariant::Secondary, "Details")),
            )
    });
    frame(
        560.,
        CardGroup::new("grid")
            .columns(2)
            .separated(true)
            .border(CardBorder::Outlined)
            .children(cards),
    )
}

pub fn outlined(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let cards = FEATURES.map(|(title, description, _)| {
        Card::new(title)
            .on_click(|_, _, _| {})
            .child(CardMedia::new().logo(LOGO.clone()))
            .child(header(title, description))
            .child(CardFooter::new().child(button(title, CardButtonVariant::Primary, "Start")))
    });
    frame(
        520.,
        CardGroup::new("outlined")
            .orientation(CardOrientation::Inline)
            .border(CardBorder::Outlined)
            .children(cards),
    )
}

pub fn separated(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let cards = FEATURES.map(|(title, description, _)| {
        Card::new(title)
            .on_click(|_, _, _| {})
            .child(CardImage::new(ART.clone()))
            .child(header(title, description))
            .child(
                CardFooter::new()
                    .child(button(title, CardButtonVariant::Primary, "Start"))
                    .child(button(description, CardButtonVariant::Secondary, "Details"))
                    .child(button("open", CardButtonVariant::Ghost, "Open")),
            )
    });
    frame(
        560.,
        CardGroup::new("separated")
            .orientation(CardOrientation::Inline)
            .separated(true)
            .children(cards),
    )
}

pub fn promo(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let visible = window.use_keyed_state("visible", cx, |_, _| true);

    if !*visible.read(cx) {
        return CardButton::new("restore")
            .variant(CardButtonVariant::Link)
            .text("Restore card")
            .underline()
            .on_click(move |_, _, cx| {
                visible.update(cx, |visible, cx| {
                    *visible = true;
                    cx.notify();
                })
            })
            .into_any_element();
    }

    let line = color_alpha(cx.zx().colors().border, 0.6);
    div()
        .w_full()
        .max_w(px(300.))
        .child(
            Card::new("promo")
                .dismissible(true)
                .on_dismiss(move |_, cx| {
                    visible.update(cx, |visible, cx| {
                        *visible = false;
                        cx.notify();
                    })
                })
                .border_1()
                .border_color(line)
                .child(CardImage::new(ART.clone()))
                .child(CardHeader::new().child(CardTitle::new("Try the new Card")))
                .child(
                    CardContent::new()
                        .child(
                            CardFeature::new()
                                .icon(BRUSH)
                                .title("Sharp at any size")
                                .description(
                                    "Built from tokens, so light, dark and every radius match",
                                ),
                        )
                        .child(
                            CardFeature::new()
                                .icon(GRID)
                                .title("Three layouts")
                                .description("Stacked, inline or grid from one set of parts"),
                        ),
                )
                .child(
                    CardFooter::new()
                        .child(button("start", CardButtonVariant::Primary, "Start"))
                        .child(button("details", CardButtonVariant::Ghost, "Details")),
                ),
        )
        .into_any_element()
}

pub fn selected(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let selected = window.use_keyed_state("selected", cx, |_, _| 1usize);
    let current = *selected.read(cx);

    let cards = FEATURES
        .into_iter()
        .enumerate()
        .map(|(index, (title, description, icon))| {
            let selected = selected.clone();
            Card::new(title)
                .label(title)
                .selected(index == current)
                .on_click(move |_, _, cx| {
                    selected.update(cx, |selected, cx| {
                        *selected = index;
                        cx.notify();
                    })
                })
                .child(CardMedia::new().icon(icon))
                .child(header(title, description))
        });
    frame(
        520.,
        CardGroup::new("selection")
            .orientation(CardOrientation::Inline)
            .children(cards),
    )
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = window.use_keyed_state("chosen", cx, |_, _| vec![1usize]);
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let media = props["media"].as_str().unwrap_or("icon");
    let inline = props["orientation"].as_str() == Some("inline");
    let columns = match props["columns"].as_str() {
        Some("1") => 1,
        Some("3") => 3,
        _ => 2,
    };
    let fluid_hover = flag("fluidHover", true);
    let selectable = flag("selected", false);

    let mut buttons = Vec::new();
    if flag("primaryButton", false) {
        buttons.push((CardButtonVariant::Primary, "Start"));
    }
    if flag("secondaryButton", false) {
        buttons.push((CardButtonVariant::Secondary, "Details"));
    }
    if flag("ghostButton", false) {
        buttons.push((CardButtonVariant::Ghost, "Open"));
    }
    // 横向且无图时按钮在行尾:primary 贴末端。
    if inline && media != "image" {
        buttons.reverse();
    }

    let cards = (0..if columns == 3 { 6 } else { 4 }).map(|index| {
        let (title, description, icon) = FEATURES[index % FEATURES.len()];
        let accent = flag("coloredIcon", false) && !fluid_hover;
        let media_part = match media {
            "icon" => Some(CardMedia::new().icon(icon).accent(accent)),
            "logo" => Some(CardMedia::new().logo(LOGO.clone()).size(32.)),
            _ => None,
        };
        let chosen_at = chosen.clone();
        let mut card = Card::new(("card", index))
            .selected(selectable && chosen.read(cx).contains(&index))
            .on_click(move |_, _, cx| {
                if selectable {
                    chosen_at.update(cx, |chosen, cx| {
                        match chosen.iter().position(|&at| at == index) {
                            Some(at) => {
                                chosen.remove(at);
                            }
                            None => chosen.push(index),
                        }
                        cx.notify();
                    })
                }
            });
        if media == "image" {
            card = card.child(CardImage::new(ART.clone()));
        }
        let mut head = CardHeader::new();
        if let Some(media_part) = media_part {
            if inline {
                card = card.child(media_part);
            } else {
                head = head.child(media_part);
            }
        }
        head = head.child(CardTitle::new(title));
        if flag("description", true) {
            head = head.child(CardDescription::new(description));
        }
        card = card.child(head);
        if !buttons.is_empty() {
            let footer = CardFooter::new().children(buttons.iter().map(|&(variant, text)| {
                button(text, variant, text)
            }));
            card = card.child(footer);
        }
        card
    });

    frame(
        560.,
        CardGroup::new("playground")
            .orientation(if inline {
                CardOrientation::Inline
            } else {
                CardOrientation::Card
            })
            .columns(if inline { 1 } else { columns })
            .border(if props["border"].as_str() == Some("outlined") {
                CardBorder::Outlined
            } else {
                CardBorder::None
            })
            .separated(flag("separated", false) || media == "image")
            .fluid_hover(fluid_hover)
            .children(cards),
    )
}
