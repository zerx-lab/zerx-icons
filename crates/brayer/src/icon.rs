//! 图标常量的类型。

use std::{fmt, ptr};

use brayer::icons::{IconData, IconSet, IconStyle, Size};

/// 生成的图标都在 16 网格上。
pub(crate) const fn data(name: &'static str, style: IconStyle, source: &'static str) -> IconData {
    IconData { name, source, size: Size::new(16.0, 16.0), style }
}

macro_rules! styles {
    ($($(#[$doc:meta])* $name:ident)*) => {$(
        $(#[$doc])*
        ///
        /// 每个图标一个常量;没有用到的不进二进制。
        #[derive(Clone, Copy)]
        pub struct $name(pub(crate) &'static IconData);

        impl IconSet for $name {
            fn data(self) -> &'static IconData {
                self.0
            }
        }

        // 数据都是静态的,同一个图标总在同一个地址;框架比较 `AnyIcon` 也用地址。
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                ptr::eq(self.0, other.0)
            }
        }

        impl Eq for $name {}

        impl fmt::Debug for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{}({})", stringify!($name), self.0.name)
            }
        }

        brayer::icons::icon_component!($name);
    )*};
}

styles! {
    /// 描边图标,跟随 `stroke` 与 `stroke-width`,与 Brayer 的内置图标一致。
    ZerxLine
    /// 填充图标,跟随文字颜色。
    ZerxSolid
    /// 双色调图标:文字颜色加不透明度。
    ZerxDuotone
    /// 彩色图标,自带颜色。
    ZerxColor
}

/// 状态徽标,取自 [`ZerxBadge`](crate::ZerxBadge)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    pub(crate) name: &'static str,
    pub(crate) color: &'static str,
    pub(crate) glyph: &'static str,
    /// 图形从圆片里镂空,单色时用。
    pub(crate) punched: &'static str,
}

/// 徽标跟随文字颜色,还是用自己的颜色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeTone {
    Mono,
    Color,
}
