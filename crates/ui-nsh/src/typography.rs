//! 字号档与内置字体。

use nsh_core::LineHeight;
use nsh_core::prelude::*;

use crate::theme::{palette, sizes};
use crate::tokens::{FontWeight as Weight, TypeRole};

/// Inter 可变字体(OFL,许可证在同目录)。
pub const SANS: FontAsset = asset!("fonts/InterVariable.ttf");
/// 基于 JetBrains Mono 的等宽字体(OFL)。
pub const MONO: FontAsset = asset!("fonts/ZxMono-Regular.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum TextRole {
    Display,
    Title,
    Subtitle,
    #[default]
    Body,
    Caption,
    Micro,
}

/// 当前尺寸档下某个字号档的字号与行高。
pub fn type_role(role: TextRole) -> TypeRole {
    let sizes = sizes(None);
    match role {
        TextRole::Display => sizes.display,
        TextRole::Title => sizes.title,
        TextRole::Subtitle => sizes.subtitle,
        TextRole::Body => sizes.body,
        TextRole::Caption => sizes.caption,
        TextRole::Micro => sizes.micro,
    }
}

/// 给文字或容器套上字体、字号、行高、字重和光学尺寸。颜色另行指定。
pub fn typed<S: Styled>(styled: S, role: TextRole, weight: Weight) -> S {
    styled
        .font_family(SANS.family)
        .text_size(move || -> Length { px(type_role(role).size).into() })
        .line_height(move || -> LineHeight { px(type_role(role).line_height).into() })
        .font_weight(FontWeight(weight.wght as u16))
        .font_variation_settings(SharedString::from(format!("\"opsz\" {}", weight.opsz)))
}

/// The props of [`Typography`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypographyProps {
    /// The text.
    pub text: Prop<SharedString>,
    /// The type role. Read once.
    #[prop(default)]
    pub variant: Prop<TextRole>,
    /// Secondary text color.
    #[prop(default)]
    pub muted: Prop<bool>,
}

/// Themed text.
#[component]
pub fn Typography(props: TypographyProps) -> impl IntoElement {
    let role = props.variant.get_untracked();
    let weight = match role {
        TextRole::Display => Weight::BOLD,
        TextRole::Title | TextRole::Subtitle => Weight::SEMIBOLD,
        _ => Weight::NORMAL,
    };
    typed(text(props.text), role, weight).text_color(move || -> AdaptiveColor {
        let palette = palette();
        rgba(if props.muted.get() {
            palette.muted_foreground
        } else {
            palette.foreground
        })
        .into()
    })
}
