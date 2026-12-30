//! `Badge`:状态、分类或元数据的短标签。纯展示,没有交互与动画。
//! 手感记录见 `components/badge/craft.md`。

use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, px,
};

use crate::primitives::{TextExt as _, TextRole, Weight};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};
use crate::tokens::Palette;

/// 强调色浅色底里强调色的占比。
const ACCENT_TINT: f32 = 0.15;

/// 标签样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// 浅色底。
    #[default]
    Solid,
    /// 中性描边加彩色圆点。
    Dot,
    /// 只有圆点和文字,用于表格。
    Ghost,
}

/// 底色或圆点的颜色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeColor {
    /// 跟随品牌色。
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
    /// 全部颜色,顺序即手感记录里色表的顺序。
    pub const ALL: [Self; 18] = [
        Self::Accent,
        Self::Gray,
        Self::Red,
        Self::Orange,
        Self::Amber,
        Self::Yellow,
        Self::Lime,
        Self::Green,
        Self::Emerald,
        Self::Teal,
        Self::Cyan,
        Self::Blue,
        Self::Indigo,
        Self::Violet,
        Self::Purple,
        Self::Fuchsia,
        Self::Pink,
        Self::Rose,
    ];

    /// 小写色名。
    pub const fn name(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Gray => "gray",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Amber => "amber",
            Self::Yellow => "yellow",
            Self::Lime => "lime",
            Self::Green => "green",
            Self::Emerald => "emerald",
            Self::Teal => "teal",
            Self::Cyan => "cyan",
            Self::Blue => "blue",
            Self::Indigo => "indigo",
            Self::Violet => "violet",
            Self::Purple => "purple",
            Self::Fuchsia => "fuchsia",
            Self::Pink => "pink",
            Self::Rose => "rose",
        }
    }

    /// (浅色底, 圆点)。
    pub(crate) fn tints(self, p: &Palette) -> (Hsla, Hsla) {
        let (tint, mark) = match self {
            // 强调色能在运行时改,浅色底现场混出来。
            Self::Accent => {
                return (
                    color(p.background).blend(color_alpha(p.accent, ACCENT_TINT)),
                    color(p.accent),
                );
            }
            Self::Gray => (p.badge_gray_bg, p.badge_gray_dot),
            Self::Red => (p.badge_red_bg, p.badge_red_dot),
            Self::Orange => (p.badge_orange_bg, p.badge_orange_dot),
            Self::Amber => (p.badge_amber_bg, p.badge_amber_dot),
            Self::Yellow => (p.badge_yellow_bg, p.badge_yellow_dot),
            Self::Lime => (p.badge_lime_bg, p.badge_lime_dot),
            Self::Green => (p.badge_green_bg, p.badge_green_dot),
            Self::Emerald => (p.badge_emerald_bg, p.badge_emerald_dot),
            Self::Teal => (p.badge_teal_bg, p.badge_teal_dot),
            Self::Cyan => (p.badge_cyan_bg, p.badge_cyan_dot),
            Self::Blue => (p.badge_blue_bg, p.badge_blue_dot),
            Self::Indigo => (p.badge_indigo_bg, p.badge_indigo_dot),
            Self::Violet => (p.badge_violet_bg, p.badge_violet_dot),
            Self::Purple => (p.badge_purple_bg, p.badge_purple_dot),
            Self::Fuchsia => (p.badge_fuchsia_bg, p.badge_fuchsia_dot),
            Self::Pink => (p.badge_pink_bg, p.badge_pink_dot),
            Self::Rose => (p.badge_rose_bg, p.badge_rose_dot),
        };
        (color(tint), color(mark))
    }
}

/// 短标签。空间不足时文字单行省略,圆点不收缩。
///
/// ```ignore
/// Badge::new("Design").variant(BadgeVariant::Dot).color(BadgeColor::Violet)
/// ```
#[derive(IntoElement)]
pub struct Badge {
    text: SharedString,
    variant: BadgeVariant,
    size: Option<ZxSize>,
    color: BadgeColor,
    style: StyleRefinement,
}

impl Badge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::default(),
            size: None,
            color: BadgeColor::default(),
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = color;
        self
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let (height, pad, gap, dot) = match size {
            ZxSize::Default => (24.0, 10.0, 6.0, 7.0),
            ZxSize::Compact => (20.0, 8.0, 4.0, 6.0),
        };
        let palette = cx.zx().colors();
        let (tint, mark) = self.color.tints(palette);
        let (foreground, border) = (color(palette.foreground), color(palette.border));
        let variant = self.variant;

        let mut root = div()
            .debug_selector(|| "zx-badge".into())
            .flex_row_dir(cx)
            .items_center()
            .gap(px(gap))
            .min_w_0()
            .max_w_full()
            .h(px(height))
            .px(px(pad))
            .rounded(px(cx.zx().radii().item))
            .zx_text(TextRole::Caption, size)
            .zx_weight(Weight::Normal)
            .whitespace_nowrap()
            .map(|root| match variant {
                BadgeVariant::Solid => root.bg(tint).text_color(foreground),
                BadgeVariant::Dot => root.border_1().border_color(border).text_color(foreground),
                // 文字色继承所在处。
                BadgeVariant::Ghost => root.px_0(),
            });
        root.style().refine(&self.style);

        root.when(variant != BadgeVariant::Solid, |root| {
            root.child(
                div()
                    .debug_selector(|| "zx-badge-dot".into())
                    .flex_none()
                    .size(px(dot))
                    .rounded_full()
                    .bg(mark),
            )
        })
        .child(
            div()
                .debug_selector(|| "zx-badge-label".into())
                .min_w_0()
                .overflow_x_hidden()
                .text_ellipsis()
                .child(self.text),
        )
    }
}
