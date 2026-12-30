//! 组件动效与手感的公用原语,行为见 `docs/component-design.md`。
//!
//! 组件只选原语与速度档,不写时长、曲线与弹簧参数。原语的样式在 `base.css`。

pub mod collapse;
pub mod drag;
pub mod height;
pub mod highlight;
pub mod indicator;
pub mod layout;
pub mod merge;
pub(crate) mod place;
pub mod presence;
pub mod press;
pub mod resize;
pub(crate) mod scalar;
pub mod swap;

pub use drag::{Drag, DragOptions};
pub use highlight::Highlight;
pub use indicator::Indicator;
pub use layout::{Layout, LayoutItem};
pub use merge::Merge;
pub use presence::Kind as PresenceKind;
pub use swap::Kind as SwapKind;

use std::time::Duration;

use crate::tokens::Spring;

/// 速度档,按移动物体的大小选。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
	/// 悬停、按压、淡入淡出、tooltip、勾选、菜单打开。
	#[default]
	Fast,
	/// 选中指示器、开关滑块、抽屉等要准确停位的面板。
	Moderate,
	/// 对话框等大面积表面。
	Slow,
}

impl Tier {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Fast => "fast",
			Self::Moderate => "moderate",
			Self::Slow => "slow",
		}
	}

	pub const fn spring(self) -> Spring {
		match self {
			Self::Fast => Spring::FAST,
			Self::Moderate => Spring::MODERATE,
			Self::Slow => Spring::SLOW,
		}
	}

	/// 退场时长。
	pub const fn exit(self) -> Duration {
		self.spring().exit
	}

	fn parse(value: &str) -> Option<Self> {
		match value {
			"fast" => Some(Self::Fast),
			"moderate" => Some(Self::Moderate),
			"slow" => Some(Self::Slow),
			_ => None,
		}
	}
}
