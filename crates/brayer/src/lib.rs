//! Zerx Icons 图标,用于 [Brayer](https://brayer.pages.dev) 应用。
//!
//! 每个图标都是常量,应用只包含用到的那些。
//!
//! # 交给组件
//!
//! 四种风格都实现了 Brayer 的 `IconSet`,凡是收图标的组件都能直接用:参数是 `impl IconSet` 时传常量,是 `AnyIcon` 时加 `.any()`。
//! 尺寸、颜色与线宽由组件的样式决定,与内置图标一致:
//!
//! ```
//! use brayer::{icons::IconSet, kit::{Button, ListboxRow, TreeItem}, ui::{Document, NodeId}};
//! use zerx_icons_brayer::{ZerxColor, ZerxLine};
//!
//! fn toolbar(doc: &mut Document, parent: NodeId) {
//!     doc.mount_component::<Button>(parent, Button::default().label("打开").icon(Some(ZerxLine::Folder)));
//! }
//!
//! fn rows() -> (TreeItem, ListboxRow) {
//!     let row = ListboxRow { icon: Some(ZerxColor::File.any()), label: "文件".into(), ..ListboxRow::default() };
//!     (TreeItem::new("src", "src").icon(ZerxColor::Folder), row)
//! }
//! ```
//!
//! 组件自带的图形(下拉箭头、勾、关闭等)由主题的 `Glyphs` 决定,同样可以换:
//!
//! ```
//! use std::sync::LazyLock;
//! use brayer::{icons::IconSet, kit::{self, Glyphs, ThemePack}, theme, ui::Document};
//! use zerx_icons_brayer::ZerxLine;
//!
//! static GLYPHS: LazyLock<Glyphs> = LazyLock::new(|| Glyphs { check: ZerxLine::FileCheck.any(), ..Glyphs::DEFAULT });
//!
//! fn install(doc: &mut Document) {
//!     kit::install(doc, &[&ThemePack { glyphs: &GLYPHS, ..theme::GEIST }]);
//! }
//! ```
//!
//! # 写在标记里
//!
//! `ui!` 的 `<i:folder/>` 取当前作用域里的 `Icon`,把一种风格引入为 `Icon` 即可:
//!
//! ```
//! use brayer::ui::{Document, NodeId, ui};
//! use zerx_icons_brayer::ZerxLine as Icon;
//!
//! fn row(doc: &mut Document, parent: NodeId) {
//!     ui!(retain doc, parent => <button><i:folder/>"打开"</button>);
//! }
//! ```
//!
//! # 动画与徽标
//!
//! [`ZerxIcon`] 是单独的组件。指向或聚焦图标本身、所在的按钮、链接、菜单项时播放:
//!
//! ```
//! use brayer::ui::{Document, NodeId};
//! use zerx_icons_brayer::{ZerxBadge, ZerxColor, ZerxIcon, ZerxLineMotion};
//!
//! fn actions(doc: &mut Document, button: NodeId) {
//!     doc.mount_component::<ZerxIcon>(button, ZerxIcon::new(ZerxLineMotion::Folder).badge(ZerxBadge::Plus));
//!     // 静态图标也能叠徽标;`any()` 把结果交给只收图标的组件,如树的一行。
//!     let icon = ZerxIcon::new(ZerxColor::Folder).badge(ZerxBadge::Lock).any();
//! }
//! ```
//!
//! # 特效
//!
//! 开启 `effects` 后,[`EffectIcon`] 持续播放粒子、光与材质,用于加载、思考、聆听等状态:
//!
//! ```
//! # #[cfg(feature = "effects")] mod effects {
//! use brayer::ui::{Document, NodeId};
//! use zerx_icons_brayer::{EffectIcon, ZerxEffect};
//!
//! fn listening(doc: &mut Document, parent: NodeId, volume: f32) {
//!     doc.mount_component::<EffectIcon>(parent, EffectIcon::new(ZerxEffect::SpectrumOrb).size(64.0).level(volume).label("正在聆听"));
//! }
//! # }
//! ```

mod badges;
mod color;
mod duotone;
#[cfg(feature = "effects")]
mod effect;
mod element;
mod icon;
mod line;
mod markup;
mod motion;
mod solid;
#[cfg(test)]
mod tests;

pub use badges::ZerxBadge;
#[cfg(feature = "effects")]
pub use effect::{Effect, EffectIcon, ZerxEffect};
pub use element::ZerxIcon;
pub use icon::{Badge, BadgeTone, ZerxColor, ZerxDuotone, ZerxLine, ZerxSolid};
pub use motion::{MotionIcon, ZerxColorMotion, ZerxDuotoneMotion, ZerxLineMotion, ZerxSolidMotion};
