//! Zerx Icons 图标,用于 [Native Shell](https://nsh.dev) 应用,由 [`nsh_icon`] 绘制。
//!
//! ```
//! use nsh_core::prelude::*;
//! use zerx_icons_nsh::{ZerxColor, ZerxLine, icon, labeled_icon};
//!
//! #[component]
//! fn Toolbar() -> impl IntoElement {
//!     view()
//!         .child(icon(ZerxLine::Folder))
//!         .child(labeled_icon(ZerxColor::Folder, "文件夹"))
//! }
//! ```
//!
//! TSX(先 `nsh add nsh-icon`,再 `nsh add --path <仓库>/crates/nsh`):
//!
//! ```tsx
//! import { Icon } from "nsh-icon";
//! import { Folder } from "zerx-icons-nsh/line";
//!
//! <Icon icon={Folder} size={24} class="text-foreground" />
//! ```
//!
//! 每个图标都是常量,应用只包含用到的那些。
//!
//! # 动画与徽标
//!
//! 悬停动画和右下角的状态徽标用 [`motion_icon`],图标取自 `Zerx<风格>Motion`:
//!
//! ```
//! use nsh_core::prelude::*;
//! use zerx_icons_nsh::{BadgeTone, ZerxBadge, ZerxLine, ZerxLineMotion, motion_icon};
//!
//! #[component]
//! fn Actions() -> impl IntoElement {
//!     let hover = signal(false);
//!     view()
//!         // 跟随鼠标。
//!         .child(motion_icon().icon(ZerxLineMotion::Folder).badge(ZerxBadge::Plus).label("新建文件夹"))
//!         // 由外层决定:整行悬停时播放。
//!         .child(
//!             view()
//!                 .on_mouse_enter(move |_: &MouseEvent| hover.set(true))
//!                 .on_mouse_leave(move |_: &MouseEvent| hover.set(false))
//!                 .child(motion_icon().icon(ZerxLineMotion::FileCheck).hover(Some(hover.get()))),
//!         )
//!         // 静态图标也能叠徽标。
//!         .child(motion_icon().icon(ZerxLine::File.data_uri()).size(24.0).badge(ZerxBadge::Check).badge_tone(BadgeTone::Color))
//! }
//! ```
//!
//! TSX:
//!
//! ```tsx
//! import { MotionIcon } from "zerx-icons-nsh/motion";
//! import { Plus } from "zerx-icons-nsh/badges";
//! import { Folder } from "zerx-icons-nsh/motion/line";
//!
//! <MotionIcon icon={Folder} badge={Plus} size={24} class="text-foreground" />
//! ```
//!
//! # 特效
//!
//! 粒子、光与材质由着色器绘制,用 [`effect_icon`] 播放,取自 [`ZerxEffect`]:
//!
//! ```
//! use nsh_core::prelude::*;
//! use zerx_icons_nsh::{ZerxEffect, effect_icon};
//!
//! #[component]
//! fn Thinking() -> impl IntoElement {
//!     effect_icon().effect(ZerxEffect::SpectrumOrb).size(64.0).label("思考中")
//! }
//! ```
//!
//! TSX:
//!
//! ```tsx
//! import { EffectIcon } from "zerx-icons-nsh/motion";
//! import { SpectrumOrb } from "zerx-icons-nsh/effects";
//!
//! <EffectIcon effect={SpectrumOrb} size={64} label="思考中" />
//! ```

mod badges;
mod color;
mod duotone;
mod effect;
mod line;
mod motion;
mod solid;

use nsh_core::prelude::*;

pub use badges::ZerxBadge;
pub use color::ZerxColor;
pub use duotone::ZerxDuotone;
pub use effect::{EffectIcon, EffectIconElement, EffectIconProps, ZerxEffect, effect_icon};
pub use line::ZerxLine;
pub use motion::{
    BadgeTone, MotionIcon, MotionIconElement, MotionIconProps, ZerxColorMotion, ZerxDuotoneMotion, ZerxLineMotion,
    ZerxSolidMotion, motion_icon,
};
pub use nsh_icon::{Icon, icon, icon_set, labeled_icon};
pub use solid::ZerxSolid;

/// 静态图标以 TSX 源码导出(见 `nsh.json`);这里注册 TSX 的 `<MotionIcon>` 与 `<EffectIcon>`。
#[native_module("zerx-icons-nsh/motion")]
fn native(registry: &mut Registry) {
    registry.register::<MotionIcon>();
    registry.register::<EffectIcon>();
}
