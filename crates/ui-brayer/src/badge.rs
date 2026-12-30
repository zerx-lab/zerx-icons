//! 标签,行为见 `components/badge/craft.md`。纯展示,没有交互状态与动画。

use brayer::{
	sheet,
	ui::{Document, NodeId, Sheet, Tag},
};

use crate::theme::{self, Size};

const SHEET: Sheet = sheet!("badge.css");

/// 样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
	/// 颜色的浅色底。
	#[default]
	Solid,
	/// 中性描边,只有圆点带颜色。
	Dot,
	/// 无描边、无左右内边距,文字沿用所在处的颜色。
	Ghost,
}

impl BadgeVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Solid => "solid",
			Self::Dot => "dot",
			Self::Ghost => "ghost",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"solid" => Some(Self::Solid),
			"dot" => Some(Self::Dot),
			"ghost" => Some(Self::Ghost),
			_ => None,
		}
	}
}

macro_rules! colors {
	($($variant:ident $name:literal),+ $(,)?) => {
		/// 底色或圆点的颜色。
		#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
		pub enum BadgeColor {
			#[default]
			Gray,
			$($variant,)+
		}

		impl BadgeColor {
			pub const fn as_str(self) -> &'static str {
				match self {
					Self::Gray => "gray",
					$(Self::$variant => $name,)+
				}
			}

			pub fn parse(value: &str) -> Option<Self> {
				match value {
					"gray" => Some(Self::Gray),
					$($name => Some(Self::$variant),)+
					_ => None,
				}
			}
		}
	};
}

colors! {
	Accent "accent", Red "red", Orange "orange", Amber "amber", Yellow "yellow", Lime "lime",
	Green "green", Emerald "emerald", Teal "teal", Cyan "cyan", Blue "blue", Indigo "indigo",
	Violet "violet", Purple "purple", Fuchsia "fuchsia", Pink "pink", Rose "rose",
}

impl BadgeColor {
	/// 全部颜色,顺序即手感记录里色表的顺序。
	pub const ALL: [Self; 18] = [
		Self::Accent,
		Self::Gray,
		Self::Red,
		Self::Orange,
		Self::Amber,
		Self::Yellow,
		Self::Lime,
		Self::Green,
		Self::Emerald,
		Self::Teal,
		Self::Cyan,
		Self::Blue,
		Self::Indigo,
		Self::Violet,
		Self::Purple,
		Self::Fuchsia,
		Self::Pink,
		Self::Rose,
	];
}

/// 标签。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug, Default)]
pub struct Badge {
	text:    String,
	variant: BadgeVariant,
	color:   BadgeColor,
	size:    Option<Size>,
}

/// 文字部件。
struct State {
	label: NodeId,
}

impl Badge {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	pub fn variant(mut self, variant: BadgeVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn color(mut self, color: BadgeColor) -> Self {
		self.color = color;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 装到 `parent` 下,返回根元素(`<span>`)。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Span);
		doc.add_class(root, "zx-badge");
		doc.set_attr(root, "data-variant", self.variant.as_str());
		doc.set_attr(root, "data-color", self.color.as_str());
		theme::scope_size(doc, root, self.size);
		if self.variant != BadgeVariant::Solid {
			let dot = doc.create(Tag::Span);
			doc.set_attr(dot, "data-part", "dot");
			doc.set_attr(dot, "aria-hidden", "true");
			doc.append(root, dot);
		}
		let label = doc.create(Tag::Span);
		doc.set_attr(label, "data-part", "label");
		doc.set_text(label, &self.text);
		doc.append(root, label);
		doc.set_state(root, State { label });
		doc.append(parent, root);
		root
	}
}

/// 换标签文字。
pub fn set_text(doc: &mut Document, badge: NodeId, text: &str) {
	if let Some(label) = doc.state::<State>(badge).map(|state| state.label) {
		doc.set_text(label, text);
	}
}
