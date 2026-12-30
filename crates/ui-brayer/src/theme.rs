//! 主题、强调色、圆角、尺寸与表面层级。
//!
//! 设置全部走 `data-zx-*` 属性,与 Web 版相同:写在根元素上作用于整个文档,写在任意元素上只作用于它的子树。
//! 减少动态效果跟随系统(`Document::reduced_motion`),框架与原语自行处理。

use brayer::{
	sheet,
	ui::{Document, NodeId, Sheet, css::Scheme, text::Family},
};

use crate::tokens::{Palette, Radii, Sizes};

const TOKENS: Sheet = sheet!("tokens.css");
const BASE: Sheet = sheet!("base.css");

/// 正文字体的 CSS family。
pub const FONT_SANS: &str = "Inter";
/// 等宽字体的 CSS family(框架自带的 Ioskeley Mono)。
pub const FONT_MONO: &str = "Ioskeley Mono Term";

static INTER: &[u8] = include_bytes!("../fonts/InterVariable.ttf");
static MONO: &[u8] = include_bytes!("../fonts/IoskeleyMonoTerm-Regular.ttf");

/// 弹层比它所在的表面高几级。
pub const POPUP_OFFSET: u8 = 2;
/// 对话框比它所在的表面高几级。
pub const DIALOG_OFFSET: u8 = 4;
/// 最高的表面层级。
pub const MAX_SURFACE: u8 = 8;
/// 弹层的阴影层级固定不变:嵌套再深,弹层看起来仍是同一种弹层。
pub const POPUP_SHADOW: u8 = 3;

/// 固定的主题;不固定时跟随系统。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
	Light,
	Dark,
}

/// 圆角风格。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Radius {
	Sharp,
	#[default]
	Rounded,
	Pill,
}

/// 尺寸档。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
	#[default]
	Default,
	Compact,
}

impl Mode {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Light => "light",
			Self::Dark => "dark",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"light" => Some(Self::Light),
			"dark" => Some(Self::Dark),
			_ => None,
		}
	}
}

impl Radius {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Sharp => "sharp",
			Self::Rounded => "rounded",
			Self::Pill => "pill",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"sharp" => Some(Self::Sharp),
			"rounded" => Some(Self::Rounded),
			"pill" => Some(Self::Pill),
			_ => None,
		}
	}

	pub const fn radii(self) -> &'static Radii {
		match self {
			Self::Sharp => &Radii::SHARP,
			Self::Rounded => &Radii::ROUNDED,
			Self::Pill => &Radii::PILL,
		}
	}
}

impl Size {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Default => "default",
			Self::Compact => "compact",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"default" => Some(Self::Default),
			"compact" => Some(Self::Compact),
			_ => None,
		}
	}

	pub const fn sizes(self) -> &'static Sizes {
		match self {
			Self::Default => &Sizes::DEFAULT,
			Self::Compact => &Sizes::COMPACT,
		}
	}
}

/// 当前文档已经装过的样式表。
#[derive(Default)]
struct Loaded(Vec<&'static str>);

/// 装一次样式表,重复调用没有效果。组件在挂载时用它装自己的 CSS:
/// `theme::use_sheet(doc, &SHEET)`,其中 `const SHEET: Sheet = sheet!("button.css");`。
pub fn use_sheet(doc: &mut Document, sheet: &Sheet) {
	let loaded = &mut doc.ext::<Loaded>().0;
	if loaded.contains(&sheet.name) {
		return;
	}
	loaded.push(sheet.name);
	doc.add_style(sheet);
}

/// 注册字体并装上 token 与基础样式。应用启动时调用一次;重复调用没有效果。
///
/// # Panics
/// 内置字体解析失败时。
pub fn install(doc: &mut Document) {
	if doc.ext::<Loaded>().0.contains(&TOKENS.name) {
		return;
	}
	let fonts = &mut doc.fonts;
	fonts
		.add_face_data(FONT_SANS, INTER, (100.0, 900.0), false)
		.expect("bundled Inter parses");
	fonts
		.add_face_data(FONT_MONO, MONO, (400.0, 400.0), false)
		.expect("bundled Ioskeley Mono parses");
	// Inter 缺的字形(部分键位符号、制表符)落到等宽字体上,否则网页里显示成方框。
	// 原生平台有系统字体兜底,框架也只在没有系统字体的目标上提供这个方法。
	#[cfg(target_arch = "wasm32")]
	fonts
		.add_fallback_data(FONT_MONO, MONO, 0)
		.expect("bundled Ioskeley Mono parses");
	fonts.alias(Family::SystemUi, FONT_SANS);
	fonts.alias(Family::Monospace, FONT_MONO);
	fonts.alias(Family::Named("monospace".to_owned()), FONT_MONO);
	use_sheet(doc, &TOKENS);
	use_sheet(doc, &BASE);
}

/// 固定主题;`None` 跟随系统。
pub fn set_theme(doc: &mut Document, mode: Option<Mode>) {
	let root = doc.root();
	match mode {
		Some(mode) => doc.set_attr(root, "data-zx-theme", mode.as_str()),
		None => doc.remove_attr(root, "data-zx-theme"),
	}
}

/// 文档当前是否用深色。
pub fn is_dark(doc: &Document) -> bool {
	match doc.attr(doc.root(), "data-zx-theme").and_then(|v| v.text()) {
		Some(mode) => mode == "dark",
		None => doc.color_scheme == Scheme::Dark,
	}
}

/// 当前主题的颜色与阴影,供需要在代码里取值的绘制使用;能写在 CSS 里的一律用 `var(--zx-*)`。
pub fn palette(doc: &Document) -> &'static Palette {
	if is_dark(doc) { &Palette::DARK } else { &Palette::LIGHT }
}

/// 强调色,任意 CSS 颜色;`None` 恢复默认。
pub fn set_accent(doc: &mut Document, color: Option<&str>) {
	let root = doc.root();
	let mut style = doc.style(root);
	match color {
		Some(color) => style.var("--zx-accent", color),
		None => style.clear_var("--zx-accent"),
	};
}

/// 整个文档的圆角风格。
pub fn set_radius(doc: &mut Document, radius: Radius) {
	let root = doc.root();
	doc.set_attr(root, "data-zx-radius", radius.as_str());
}

/// 整个文档的尺寸档。
pub fn set_size(doc: &mut Document, size: Size) {
	let root = doc.root();
	doc.set_attr(root, "data-zx-size", size.as_str());
}

/// 让 `node` 的子树使用指定尺寸;`None` 跟随外层。组件的 `size` 属性写在自己的根元素上。
pub fn scope_size(doc: &mut Document, node: NodeId, size: Option<Size>) {
	match size {
		Some(size) => doc.set_attr(node, "data-zx-size", size.as_str()),
		None => doc.remove_attr(node, "data-zx-size"),
	}
}

/// `node` 生效的尺寸档。
pub fn size_of(doc: &Document, node: NodeId) -> Size {
	inherited(doc, node, "data-zx-size", Size::parse).unwrap_or_default()
}

/// `node` 生效的圆角风格。
pub fn radius_of(doc: &Document, node: NodeId) -> Radius {
	inherited(doc, node, "data-zx-radius", Radius::parse).unwrap_or_default()
}

/// `node` 所在表面的层级;没有任何表面时是页面的 1 级。
pub fn surface_of(doc: &Document, node: NodeId) -> u8 {
	inherited(doc, node, "data-zx-surface", |v| v.parse().ok()).unwrap_or(1)
}

/// 把 `node` 设为 `level` 级表面(背景色),子元素由此累加。
pub fn set_surface(doc: &mut Document, node: NodeId, level: u8) {
	let level = level.clamp(1, MAX_SURFACE);
	doc.set_attr(node, "data-zx-surface", u32::from(level).to_string());
}

/// 把 `node` 设为从 `substrate` 弹出的弹层:背景高 2 级,阴影固定 3 级。返回层级。
///
/// `substrate` 是触发元素(或它所在的容器):弹层常挂在别处,不能从自己的父节点推算。
pub fn popup_surface(doc: &mut Document, node: NodeId, substrate: NodeId) -> u8 {
	let level = raise(doc, node, substrate, POPUP_OFFSET);
	doc.set_attr(node, "data-zx-shadow", u32::from(POPUP_SHADOW).to_string());
	level
}

/// 把 `node` 设为盖在 `substrate` 上的对话框:背景与阴影都高 4 级。返回层级。
pub fn dialog_surface(doc: &mut Document, node: NodeId, substrate: NodeId) -> u8 {
	let level = raise(doc, node, substrate, DIALOG_OFFSET);
	doc.set_attr(node, "data-zx-shadow", u32::from(level).to_string());
	level
}

fn raise(doc: &mut Document, node: NodeId, substrate: NodeId, offset: u8) -> u8 {
	let level = surface_of(doc, substrate).saturating_add(offset).min(MAX_SURFACE);
	set_surface(doc, node, level);
	level
}

fn inherited<T>(
	doc: &Document,
	node: NodeId,
	name: &str,
	parse: impl Fn(&str) -> Option<T>,
) -> Option<T> {
	doc.inclusive_ancestors(node)
		.find_map(|n| doc.attr(n, name)?.text().and_then(|v| parse(&v)))
}
