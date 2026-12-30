//! 状态、分类、元数据的短标签。纯展示,手感记录见 `components/badge/craft.md`。

use nsh_core::prelude::*;

use crate::theme::{Size, color, palette, radius, scope_size};
use crate::tokens::{FontWeight as Weight, Palette};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BadgeVariant {
    #[default]
    Solid,
    Dot,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BadgeColor {
    Accent,
    #[default]
    Gray,
    Red,
    Orange,
    Amber,
    Yellow,
    Lime,
    Green,
    Emerald,
    Teal,
    Cyan,
    Blue,
    Indigo,
    Violet,
    Purple,
    Fuchsia,
    Pink,
    Rose,
}

impl BadgeColor {
    /// 属性里写的颜色名。
    pub(crate) fn name(self) -> &'static str {
        match self {
            BadgeColor::Accent => "accent",
            BadgeColor::Gray => "gray",
            BadgeColor::Red => "red",
            BadgeColor::Orange => "orange",
            BadgeColor::Amber => "amber",
            BadgeColor::Yellow => "yellow",
            BadgeColor::Lime => "lime",
            BadgeColor::Green => "green",
            BadgeColor::Emerald => "emerald",
            BadgeColor::Teal => "teal",
            BadgeColor::Cyan => "cyan",
            BadgeColor::Blue => "blue",
            BadgeColor::Indigo => "indigo",
            BadgeColor::Violet => "violet",
            BadgeColor::Purple => "purple",
            BadgeColor::Fuchsia => "fuchsia",
            BadgeColor::Pink => "pink",
            BadgeColor::Rose => "rose",
        }
    }
    /// `(浅色底, 圆点)`。
    pub(crate) fn pick(self, p: &Palette) -> (u32, u32) {
        match self {
            BadgeColor::Accent => (p.badge_accent_bg, p.badge_accent_dot),
            BadgeColor::Gray => (p.badge_gray_bg, p.badge_gray_dot),
            BadgeColor::Red => (p.badge_red_bg, p.badge_red_dot),
            BadgeColor::Orange => (p.badge_orange_bg, p.badge_orange_dot),
            BadgeColor::Amber => (p.badge_amber_bg, p.badge_amber_dot),
            BadgeColor::Yellow => (p.badge_yellow_bg, p.badge_yellow_dot),
            BadgeColor::Lime => (p.badge_lime_bg, p.badge_lime_dot),
            BadgeColor::Green => (p.badge_green_bg, p.badge_green_dot),
            BadgeColor::Emerald => (p.badge_emerald_bg, p.badge_emerald_dot),
            BadgeColor::Teal => (p.badge_teal_bg, p.badge_teal_dot),
            BadgeColor::Cyan => (p.badge_cyan_bg, p.badge_cyan_dot),
            BadgeColor::Blue => (p.badge_blue_bg, p.badge_blue_dot),
            BadgeColor::Indigo => (p.badge_indigo_bg, p.badge_indigo_dot),
            BadgeColor::Violet => (p.badge_violet_bg, p.badge_violet_dot),
            BadgeColor::Purple => (p.badge_purple_bg, p.badge_purple_dot),
            BadgeColor::Fuchsia => (p.badge_fuchsia_bg, p.badge_fuchsia_dot),
            BadgeColor::Pink => (p.badge_pink_bg, p.badge_pink_dot),
            BadgeColor::Rose => (p.badge_rose_bg, p.badge_rose_dot),
        }
    }
}

/// 高、左右内边距、间距、圆点直径。
fn metrics(size: Size) -> (f32, f32, f32, f32) {
    match size {
        Size::Default => (24.0, 10.0, 6.0, 7.0),
        Size::Compact => (20.0, 8.0, 4.0, 6.0),
    }
}

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// `solid` tints the background, `dot` keeps a neutral outline with a colored dot,
    /// `ghost` drops the outline and side padding.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// 24px or 20px tall. Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
    /// Color of the tint or dot.
    #[prop(default)]
    pub color: Prop<BadgeColor>,
    /// Label text; truncates when space runs out.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Short label for status, category or metadata.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let variant = props.variant;
    let hue = props.color;
    let metric = move || metrics(size());
    view()
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(metric().2).into() })
        .min_w(px(0.0))
        .max_w_full()
        .h(move || -> Length { px(metric().0).into() })
        .px(move || -> Length {
            px(if variant.get() == BadgeVariant::Ghost {
                0.0
            } else {
                metric().1
            })
            .into()
        })
        .rounded(radius(|r| r.item))
        .style_when(
            move || variant.get() == BadgeVariant::Solid,
            move |s| {
                s.bg(move || -> AdaptiveColor { rgba(hue.get().pick(&palette()).0).into() })
            },
        )
        .style_when(
            move || variant.get() == BadgeVariant::Dot,
            |s| s.border_1().border_color(color(|p| p.border)),
        )
        // ghost 的文字颜色跟随所在处
        .style_when(
            move || variant.get() != BadgeVariant::Ghost,
            |s| s.text_color(color(|p| p.foreground)),
        )
        .child(when(
            move || variant.get() != BadgeVariant::Solid,
            move || {
                view()
                    .flex_shrink_0()
                    .size(move || -> Length { px(metric().3).into() })
                    .rounded_full()
                    .bg(move || -> AdaptiveColor { rgba(hue.get().pick(&palette()).1).into() })
                    .accessibility_elements_hidden(true)
            },
        ))
        .child(
            typed(text("").child(props.children), TextRole::Caption, Weight::NORMAL)
                .truncate()
                // 默认不收缩,放不下时要让文字让出宽度才会截断
                .flex_shrink(1.0)
                .min_w(px(0.0)),
        )
}
