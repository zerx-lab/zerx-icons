//! 图标常量的类型。

use gpui::{App, IntoElement, RenderOnce, Window};

use crate::ZerxIcon;

/// 单色图标:`line`、`solid`、`duotone` 的常量,跟随文字颜色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoElement)]
pub struct MonoIcon {
    pub(crate) path: &'static str,
    pub(crate) svg: &'static str,
}

impl MonoIcon {
    pub(crate) const fn new(path: &'static str, svg: &'static str) -> Self {
        Self { path, svg }
    }

    /// 资源路径,如 `zerx/line/folder.svg`。按路径取用的图标要登记到 [`ZerxAssets`](crate::ZerxAssets)。
    pub const fn path(self) -> &'static str {
        self.path
    }

    pub(crate) const fn art(self) -> Art {
        Art { path: self.path, svg: self.svg, mono: true }
    }
}

impl RenderOnce for MonoIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ZerxIcon::new(self)
    }
}

#[cfg(feature = "kit")]
impl gpui_kit_assets::IconNamed for MonoIcon {
    fn path(self) -> gpui::SharedString {
        gpui::SharedString::new_static(self.path)
    }
}

/// 彩色图标:`color` 的常量,自带颜色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoElement)]
pub struct ColorIcon {
    path: &'static str,
    svg: &'static str,
}

impl ColorIcon {
    pub(crate) const fn new(path: &'static str, svg: &'static str) -> Self {
        Self { path, svg }
    }

    pub(crate) const fn art(self) -> Art {
        Art { path: self.path, svg: self.svg, mono: false }
    }
}

impl RenderOnce for ColorIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ZerxIcon::new(self)
    }
}

/// 任意风格的静态图标,由 [`MonoIcon`] 或 [`ColorIcon`] 转换而来。
#[derive(Clone, Copy, Debug)]
pub struct Art {
    /// 也是缓存的键:同一路径总是同一份图形。
    pub(crate) path: &'static str,
    pub(crate) svg: &'static str,
    pub(crate) mono: bool,
}

impl From<MonoIcon> for Art {
    fn from(icon: MonoIcon) -> Self {
        icon.art()
    }
}

impl From<ColorIcon> for Art {
    fn from(icon: ColorIcon) -> Self {
        icon.art()
    }
}

/// 状态徽标,取自 [`ZerxBadge`](crate::ZerxBadge)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    pub(crate) name: &'static str,
    pub(crate) color: &'static str,
    pub(crate) glyph: &'static str,
}

/// 徽标跟随文字颜色,还是用自己的颜色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeTone {
    Mono,
    Color,
}
