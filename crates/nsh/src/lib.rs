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

mod color;
mod duotone;
mod line;
mod solid;

use nsh_core::prelude::*;

pub use color::ZerxColor;
pub use duotone::ZerxDuotone;
pub use line::ZerxLine;
pub use nsh_icon::{Icon, icon, icon_set, labeled_icon};
pub use solid::ZerxSolid;

/// 图标以 TSX 源码导出(见 `nsh.json`);这个入口不注册任何东西,只让本 crate 成为 nshm。
#[native_module("zerx-icons-nsh/native")]
fn native(_registry: &mut Registry) {}
