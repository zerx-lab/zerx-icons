//! 会动的图标。动作写在 `motion.css`,由框架的样式引擎播放;这里只有带 `data-zx` 标记的图形。

mod color;
mod duotone;
mod line;
mod solid;

use brayer::icons::IconData;
pub use color::ZerxColorMotion;
pub use duotone::ZerxDuotoneMotion;
pub use line::ZerxLineMotion;
pub use solid::ZerxSolidMotion;

use crate::{ZerxColor, ZerxDuotone, ZerxLine, ZerxSolid};

/// 交给 [`ZerxIcon`](crate::ZerxIcon) 的图标:`Zerx<风格>Motion` 的常量,或任一静态图标。
#[derive(Clone, Copy, Debug)]
pub struct MotionIcon {
    pub(crate) still: &'static IconData,
    /// 部件带 `data-zx` 标记的 SVG;不会动的图标没有。
    pub(crate) moving: Option<&'static str>,
}

impl MotionIcon {
    const fn new(still: &'static IconData, moving: &'static str) -> Self {
        Self { still, moving: Some(moving) }
    }

    const fn still(still: &'static IconData) -> Self {
        Self { still, moving: None }
    }
}

macro_rules! from_still {
    ($($name:ident)*) => {$(
        impl From<$name> for MotionIcon {
            fn from(icon: $name) -> Self {
                Self::still(icon.0)
            }
        }
    )*};
}

from_still!(ZerxLine ZerxSolid ZerxDuotone ZerxColor);
