//! Zerx Icons 图标,用于 [gpui](https://gpui.rs) 与 [gpui-kit](https://gpui-kit.com) 应用。
//!
//! 每个图标都是常量,应用只包含用到的那些。
//!
//! # 直接绘制
//!
//! [`ZerxIcon`] 画任意风格,不需要登记资源。没有设尺寸时与文字一样高,单色风格跟随文字颜色:
//!
//! ```
//! # #[cfg(feature = "gpui-fast")] extern crate gpui_fast as gpui;
//! use gpui::{IntoElement, ParentElement, Styled, div, px};
//! use zerx_icons_gpui::{ZerxColor, ZerxIcon, ZerxLine};
//!
//! fn toolbar() -> impl IntoElement {
//!     div()
//!         .child(ZerxLine::Folder)
//!         .child(ZerxIcon::new(ZerxColor::Folder).size(px(24.0)).label("文件夹"))
//! }
//! ```
//!
//! # gpui-kit 的 `Icon`
//!
//! 开启 `kit` 后,`line`、`solid`、`duotone` 实现了 `IconNamed`,可以交给 `Icon` 和 `Button::icon()` 之类的组件。
//! `Icon` 按路径向应用的资源源取图形,所以这样用到的图标要在启动时登记到 [`ZerxAssets`]:
//!
//! ```ignore
//! gpui_kit::application()
//!     .with_assets(ZerxAssets::new(&[ZerxLine::Folder, ZerxSolid::FileCheck]).fallback(gpui_kit::assets::Assets))
//!     .run(|cx| { /* … */ });
//!
//! Button::new("open").icon(ZerxLine::Folder)
//! ```
//!
//! `Icon` 只画单色,所以 [`ZerxColor`] 没有实现 `IconNamed`,用 [`ZerxIcon`] 画。
//!
//! # 动画与徽标
//!
//! ```
//! # #[cfg(feature = "gpui-fast")] extern crate gpui_fast as gpui;
//! use gpui::{IntoElement, ParentElement, Styled, div, px};
//! use zerx_icons_gpui::{BadgeTone, ZerxBadge, ZerxIcon, ZerxLine, ZerxLineMotion};
//!
//! fn actions(row_hovered: bool) -> impl IntoElement {
//!     div()
//!         // 跟随鼠标。
//!         .child(ZerxIcon::animated("new-folder", ZerxLineMotion::Folder).badge(ZerxBadge::Plus))
//!         // 由外层决定:整行悬停时播放。
//!         .child(ZerxIcon::animated("done", ZerxLineMotion::FileCheck).hover(row_hovered))
//!         // 静态图标也能叠徽标。
//!         .child(ZerxIcon::new(ZerxLine::File).size(px(24.0)).badge(ZerxBadge::Check).badge_tone(BadgeTone::Color))
//! }
//! ```
//!
//! # 特效
//!
//! 开启 `effects` 后,[`EffectIcon`] 持续播放粒子、光与材质,用于加载、思考、聆听等状态:
//!
//! ```
//! # #[cfg(feature = "effects")] mod effects {
//! # #[cfg(feature = "gpui-fast")] extern crate gpui_fast as gpui;
//! use gpui::{IntoElement, Styled, px};
//! use zerx_icons_gpui::{EffectIcon, ZerxEffect};
//!
//! fn listening(volume: f32) -> impl IntoElement {
//!     EffectIcon::new("listening", ZerxEffect::SpectrumOrb).size(px(64.0)).level(volume).label("正在聆听")
//! }
//! # }
//! ```

#[cfg(not(any(feature = "gpui-pre", feature = "gpui-fast")))]
compile_error!("zerx-icons-gpui: 需要开启 `gpui-pre` 或 `gpui-fast`");

#[cfg(all(feature = "effects", target_family = "wasm"))]
compile_error!("zerx-icons-gpui: `effects` 不支持 wasm");

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

mod assets;
mod badges;
mod color;
mod duotone;
#[cfg(feature = "effects")]
mod effect;
mod element;
mod icon;
mod line;
mod motion;
mod solid;
#[cfg(test)]
mod tests;

pub use assets::ZerxAssets;
pub use badges::ZerxBadge;
pub use color::ZerxColor;
pub use duotone::ZerxDuotone;
#[cfg(feature = "effects")]
pub use effect::{Effect, EffectIcon, ZerxEffect};
pub use element::ZerxIcon;
pub use icon::{Art, Badge, BadgeTone, ColorIcon, MonoIcon};
pub use line::ZerxLine;
pub use motion::{MotionIcon, ZerxColorMotion, ZerxDuotoneMotion, ZerxLineMotion, ZerxSolidMotion};
pub use solid::ZerxSolid;
