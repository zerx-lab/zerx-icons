//! 字体与六个文字角色。字体随库内置:Inter(400 / 550 / 700 三个静态实例)与 JetBrains Mono。

use std::borrow::Cow;

use gpui_kit::{App, Div, FontWeight, ParentElement as _, IntoElement, Styled, div, px};

use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};
use crate::tokens::{FontWeight as WeightToken, TypeRole};

/// 正文字体族名(Inter 的子集)。
pub const SANS: &str = "Zx Inter";
/// 等宽字体族名(JetBrains Mono 的子集)。
pub const MONO: &str = "Zx Mono";

/// 文字角色:字号与行高,随尺寸档位变化。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextRole {
    /// 页面标题。
    Display,
    /// 区块标题、对话框标题。
    Title,
    /// 卡片标题、强调的行。
    Subtitle,
    /// 控件文字与正文。
    #[default]
    Body,
    /// 说明、元信息、错误、分组标题。
    Caption,
    /// 键帽、计数、小徽标,只用于单行。
    Micro,
}

impl TextRole {
    pub const fn metrics(self, size: ZxSize) -> TypeRole {
        let sizes = size.sizes();
        match self {
            Self::Display => sizes.display,
            Self::Title => sizes.title,
            Self::Subtitle => sizes.subtitle,
            Self::Body => sizes.body,
            Self::Caption => sizes.caption,
            Self::Micro => sizes.micro,
        }
    }
}

/// 字重:正文用 `Normal`,标题与选中项用 `Semibold`,`Bold` 只给 `Display`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weight {
    #[default]
    Normal,
    Semibold,
    Bold,
}

impl Weight {
    pub const fn font_weight(self) -> FontWeight {
        let token = match self {
            Self::Normal => WeightToken::NORMAL,
            Self::Semibold => WeightToken::SEMIBOLD,
            Self::Bold => WeightToken::BOLD,
        };
        FontWeight(token.wght)
    }
}

pub trait TextExt: Styled + Sized {
    /// 字体族、字号与行高。`size` 通常来自 [`resolve_size`]。
    fn zx_text(self, role: TextRole, size: ZxSize) -> Self {
        let metrics = role.metrics(size);
        self.font_family(SANS)
            .text_size(px(metrics.size))
            .line_height(px(metrics.line_height))
    }

    fn zx_weight(self, weight: Weight) -> Self {
        self.font_weight(weight.font_weight())
    }

    /// 换成等宽字体,字号行高不变。
    fn zx_mono(self) -> Self {
        self.font_family(MONO)
    }
}

impl<T: Styled> TextExt for T {}

/// 一段文字:当前区域的尺寸、前景色、常规字重。颜色和字重可以接着改。
pub fn text(content: impl IntoElement, role: TextRole, cx: &App) -> Div {
    div()
        .zx_text(role, resolve_size(None, cx))
        .zx_weight(Weight::Normal)
        .text_color(color(cx.zx().colors().foreground))
        .child(content)
}

pub(crate) fn load_fonts(cx: &App) {
    let fonts = [
        include_bytes!("../../fonts/ZxInter-Regular.ttf").as_slice(),
        include_bytes!("../../fonts/ZxInter-SemiBold.ttf"),
        include_bytes!("../../fonts/ZxInter-Bold.ttf"),
        include_bytes!("../../fonts/ZxMono-Regular.ttf"),
    ];
    cx.text_system()
        .add_fonts(fonts.into_iter().map(Cow::Borrowed).collect())
        .expect("bundled fonts are valid");
}
