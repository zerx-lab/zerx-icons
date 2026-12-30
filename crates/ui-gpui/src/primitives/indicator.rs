//! `Indicator`:当前选中项的背景或下划线,整组共用一个,在选项之间滑动(`moderate`)。

use gpui_kit::{BoxShadow, Hsla, Pixels};

#[derive(Clone, Copy, Debug)]
pub(super) enum IndicatorShape {
    Fill,
    Underline(Pixels),
}

/// 指示器的外观。颜色默认 `selected`,圆角默认 `radius-item`。
/// 画在 [`super::Group`] 里 `selected` 的那一项上。
#[derive(Clone, Debug)]
pub struct Indicator {
    pub(super) shape: IndicatorShape,
    pub(super) color: Option<Hsla>,
    pub(super) radius: Option<Pixels>,
    pub(super) shadows: Vec<BoxShadow>,
    pub(super) instant: bool,
}

impl Indicator {
    /// 铺满选中项的背景。
    pub fn fill() -> Self {
        Self {
            shape: IndicatorShape::Fill,
            color: None,
            radius: None,
            shadows: Vec::new(),
            instant: false,
        }
    }

    /// 从无到有、从有到无都直接换,不淡入淡出;换项仍然滑过去。
    pub fn instant(mut self) -> Self {
        self.instant = true;
        self
    }

    /// 贴着选中项底边的横线。
    pub fn underline(thickness: Pixels) -> Self {
        Self {
            shape: IndicatorShape::Underline(thickness),
            ..Self::fill()
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    /// 浮起样式的指示器(分段控件)用,如 `box_shadows(colors.shadow(2))`。
    pub fn shadows(mut self, shadows: Vec<BoxShadow>) -> Self {
        self.shadows = shadows;
        self
    }
}
