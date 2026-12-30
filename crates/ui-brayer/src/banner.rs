//! 状态横幅与确认条,行为见 `components/banner/craft.md`。
//!
//! 装载后用 [`set_open`] 开合;部件用 [`BannerTitle`]、[`BannerDescription`]、[`BannerActions`]
//! 装到横幅上,操作按钮是 [`BannerAction`]。
//!
//! 开合用 `Document::animate`:行的高度是单行 grid 的 `fr` 轨道,横幅本体的不透明度与缩放在关闭时
//! 是行高的函数,所以和行用同一条曲线、按行高分段写关键帧,两者始终同帧。

use std::{f64::consts::TAU, rc::Rc, time::Duration};

use brayer::{
	base::Button as BaseButton,
	icons::{AnyIcon, IconHandle, IconSet},
	kit::motion,
	sheet,
	ui::{
		Document, EventKind, NodeId, Sheet, SvgElement, Tag,
		anim::{AnimId, Fill, Keyframe},
		css::{Keyword, Property, TimingFunction, Value},
	},
};

use crate::{
	Button, ButtonSize, ButtonVariant,
	glyphs::Glyph,
	theme::{self, Size},
	tokens::{Curve, EASE_EXIT, Spring, Timing},
};

const SHEET: Sheet = sheet!("banner.css");

/// 决定颜色和图标。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerStatus {
	#[default]
	Default,
	Info,
	Success,
	Warning,
	Error,
}

impl BannerStatus {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Default => "default",
			Self::Info => "info",
			Self::Success => "success",
			Self::Warning => "warning",
			Self::Error => "error",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"default" => Some(Self::Default),
			"info" => Some(Self::Info),
			"success" => Some(Self::Success),
			"warning" => Some(Self::Warning),
			"error" => Some(Self::Error),
			_ => None,
		}
	}
}

/// `Low` 只给图标着色;`High` 整条铺状态色的浅底。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerContrast {
	#[default]
	Low,
	High,
}

impl BannerContrast {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Low => "low",
			Self::High => "high",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"low" => Some(Self::Low),
			"high" => Some(Self::High),
			_ => None,
		}
	}
}

/// `Fixed` 为通栏并吸附在顶部。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerVariant {
	#[default]
	Inline,
	Fixed,
}

impl BannerVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Inline => "inline",
			Self::Fixed => "fixed",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"inline" => Some(Self::Inline),
			"fixed" => Some(Self::Fixed),
			_ => None,
		}
	}
}

/// 出现与关闭的时序和缩放值。默认值来自 token,动画开始时读取。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerMotion {
	/// 出现时的占位高度。
	pub appear_row:    Timing,
	/// 出现时的横幅本体(只用于 inline)。
	pub appear_banner: Timing,
	pub appear_delay:  Duration,
	pub from_scale:    f32,
	/// 关闭时的占位高度。
	pub dismiss_row:   Timing,
	/// 行收到这个比例时横幅已经看不见,最大按 0.99 处理。
	pub shrink_to:     f32,
}

impl Default for BannerMotion {
	fn default() -> Self {
		let slow = Spring::SLOW;
		Self {
			appear_row:    Timing::BANNER_OPEN,
			appear_banner: Timing {
				duration: slow.duration,
				curve:    Curve::Spring {
					bounce:    slow.bounce,
					stiffness: slow.stiffness,
					damping:   slow.damping,
				},
			},
			appear_delay:  Spring::FAST.duration,
			from_scale:    0.4,
			dismiss_row:   Timing::BANNER_CLOSE,
			shrink_to:     0.6,
		}
	}
}

fn ms(duration: Duration) -> f64 {
	duration.as_secs_f64() * 1000.0
}

/// token 曲线换成框架的缓动。弹簧按周期与回弹描述,由刚度、阻尼换算。
fn easing(curve: Curve) -> TimingFunction {
	match curve {
		Curve::Bezier([x1, y1, x2, y2]) => TimingFunction::CubicBezier(x1, y1, x2, y2),
		Curve::Spring { stiffness, damping, .. } => {
			let w = f64::from(stiffness).sqrt();
			TimingFunction::Spring {
				duration: (TAU / w) as f32,
				bounce:   (1.0 - f64::from(damping) / (2.0 * w)).max(0.0) as f32,
			}
		},
	}
}

type Handler = Rc<dyn Fn(&mut Document)>;
type OpenChange = Rc<dyn Fn(&mut Document, bool)>;

/// 横幅。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Banner {
	status:         BannerStatus,
	contrast:       BannerContrast,
	variant:        BannerVariant,
	size:           Option<Size>,
	icon:           Option<AnyIcon>,
	dismissible:    bool,
	dismiss_label:  Option<String>,
	open:           Option<bool>,
	default_closed: bool,
	role:           Option<String>,
	motion:         BannerMotion,
	on_open_change: Option<OpenChange>,
	on_dismiss:     Option<Handler>,
}

struct State {
	surface:        NodeId,
	layer:          NodeId,
	dismiss:        Option<NodeId>,
	variant:        BannerVariant,
	open:           bool,
	controlled:     bool,
	motion:         BannerMotion,
	/// 进行中的行动画与横幅动画。
	anims:          [Option<AnimId>; 2],
	on_open_change: Option<OpenChange>,
}

impl Banner {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn status(mut self, status: BannerStatus) -> Self {
		self.status = status;
		self
	}

	pub fn contrast(mut self, contrast: BannerContrast) -> Self {
		self.contrast = contrast;
		self
	}

	pub fn variant(mut self, variant: BannerVariant) -> Self {
		self.variant = variant;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 替换状态图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 显示关闭按钮。
	pub fn dismissible(mut self, dismissible: bool) -> Self {
		self.dismissible = dismissible;
		self
	}

	/// 关闭按钮的可访问名称,默认 `Dismiss`。
	pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
		self.dismiss_label = Some(label.into());
		self
	}

	/// 受控显隐:关闭按钮只回调,显隐由 [`set_open`] 决定。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	/// 非受控时的初始显隐,默认显示。
	pub fn default_open(mut self, open: bool) -> Self {
		self.default_closed = !open;
		self
	}

	/// 默认 `warning`、`error` 为 `alert`,其余为 `status`。
	pub fn role(mut self, role: impl Into<String>) -> Self {
		self.role = Some(role.into());
		self
	}

	/// 整体替换默认的时序与缩放值。
	pub fn motion(mut self, motion: BannerMotion) -> Self {
		self.motion = motion;
		self
	}

	/// 横幅请求关闭时调用。
	pub fn on_open_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(handler));
		self
	}

	/// 按下关闭按钮时调用。
	pub fn on_dismiss(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_dismiss = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回根元素。首次就打开的横幅直接到位。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-banner");
		doc.set_attr(root, "data-status", self.status.as_str());
		doc.set_attr(root, "data-contrast", self.contrast.as_str());
		doc.set_attr(root, "data-variant", self.variant.as_str());
		theme::scope_size(doc, root, self.size);
		let track = part(doc, root, Tag::Div, "track");
		let layer = part(doc, track, Tag::Div, "motion");
		let surface = part(doc, layer, Tag::Div, "surface");
		let role = self.role.unwrap_or_else(|| {
			match self.status {
				BannerStatus::Warning | BannerStatus::Error => "alert",
				_ => "status",
			}
			.to_owned()
		});
		doc.set_attr(surface, "role", role);

		let icon = part(doc, surface, Tag::Span, "icon");
		doc.set_attr(icon, "aria-hidden", "true");
		match (self.icon, self.status) {
			(Some(glyph), _) => {
				IconHandle::mount(glyph, doc, icon);
			},
			(None, BannerStatus::Default) => {
				Glyph::Info.mount(doc, icon);
			},
			(None, status) => status_icon(doc, icon, status),
		}

		let dismiss = self.dismissible.then(|| {
			let props =
				BaseButton::default().label(self.dismiss_label.unwrap_or_else(|| "Dismiss".to_owned()));
			let dismiss = doc.mount_component::<BaseButton>(surface, props);
			doc.set_attr(dismiss, "type", "button");
			doc.set_attr(dismiss, "data-part", "dismiss");
			Glyph::Close.mount(doc, dismiss);
			let on_dismiss = self.on_dismiss;
			doc.on(dismiss, EventKind::Click, move |doc, _| {
				if let Some(handler) = &on_dismiss {
					handler(doc);
				}
				let Some(state) = doc.state::<State>(root) else { return };
				let (controlled, change) = (state.controlled, state.on_open_change.clone());
				if !controlled {
					set_open(doc, root, false);
				}
				if let Some(change) = change {
					change(doc, false);
				}
			});
			dismiss
		});

		let open = self.open.unwrap_or(!self.default_closed);
		if !open {
			doc.set_attr(root, "hidden", true);
			doc.set_attr(layer, "inert", true);
		}
		doc.set_state(root, State {
			surface,
			layer,
			dismiss,
			variant: self.variant,
			open,
			controlled: self.open.is_some(),
			motion: self.motion,
			anims: [None; 2],
			on_open_change: self.on_open_change,
		});
		doc.append(parent, root);
		root
	}
}

/// 显示或收起。收起的横幅在退场结束后离开布局(`hidden`)。
pub fn set_open(doc: &mut Document, banner: NodeId, open: bool) {
	let Some(state) = doc.state_mut::<State>(banner) else { return };
	if state.open == open {
		return;
	}
	state.open = open;
	if open {
		enter(doc, banner);
	} else {
		leave(doc, banner);
	}
}

/// 当前是否打开(收起途中算关闭)。
pub fn is_open(doc: &Document, banner: NodeId) -> bool {
	doc.state::<State>(banner).is_some_and(|state| state.open)
}

/// 换时序与缩放值,下一次开合生效。
pub fn set_motion(doc: &mut Document, banner: NodeId, motion: BannerMotion) {
	if let Some(state) = doc.state_mut::<State>(banner) {
		state.motion = motion;
	}
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

/// 四种状态自带的实心图形,不随图标库变化。
fn status_icon(doc: &mut Document, slot: NodeId, status: BannerStatus) {
	const DISC: &str = "M22.5 12a10.5 10.5 0 1 1-21 0 10.5 10.5 0 0 1 21 0z";
	const TRIANGLE: &str =
		"m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z";
	let (shape, marks): (&str, &[&str]) = match status {
		BannerStatus::Default | BannerStatus::Info => (DISC, &["M12 16.5v-5", "M12 7.5h.01"]),
		BannerStatus::Success => (DISC, &["M8.5 12.25L11 14.75l4.5-5"]),
		BannerStatus::Error => (DISC, &["M12 7.5v5", "M12 16.5h.01"]),
		BannerStatus::Warning => (TRIANGLE, &["M12 9.5V13", "M12 17h.01"]),
	};
	let svg = doc.create(Tag::Svg);
	doc.set_attr(svg, "viewBox", "0 0 24 24");
	doc.set_attr(svg, "aria-hidden", "true");
	doc.append(slot, svg);
	for (index, d) in [shape].into_iter().chain(marks.iter().copied()).enumerate() {
		let path = doc.create(Tag::SvgElement(SvgElement::Path));
		doc.set_attr(path, "data-part", if index == 0 { "shape" } else { "mark" });
		if index == 0 && status == BannerStatus::Warning {
			doc.set_attr(path, "data-stroked", true);
		}
		doc.set_attr(path, "d", d);
		doc.append(svg, path);
	}
}

fn opacity(doc: &Document, node: NodeId) -> f32 {
	doc.node(node)
		.style()
		.computed
		.number(Property::Opacity)
		.unwrap_or(1.0)
}

fn scale(doc: &Document, node: NodeId) -> f32 {
	match doc.node(node).style().computed.get(Property::Scale) {
		Value::Transforms(transform) => transform.as_scale().map_or(1.0, |v| v.x),
		_ => 1.0,
	}
}

/// 行此刻打开了多少。
fn row(doc: &Document, root: NodeId, surface: NodeId) -> f32 {
	let full = doc.box_size(surface).h;
	if full > 0.0 {
		(doc.box_size(root).h / full).clamp(0.0, 1.0)
	} else {
		1.0
	}
}

/// 父级纵向 flex 的 `row-gap`,行收起时一起收掉,下方内容在挂载和卸载时不跳。
fn flex_gap(doc: &Document, root: NodeId) -> f32 {
	let Some(parent) = doc.parent(root) else { return 0.0 };
	let elements = doc
		.children(parent)
		.iter()
		.filter(|&&n| doc.node(n).tag().is_some())
		.count();
	let style = &doc.node(parent).style().computed;
	let column = matches!(style.get(Property::Display), Value::Keyword(Keyword::Flex | Keyword::InlineFlex))
		&& matches!(
			style.get(Property::FlexDirection),
			Value::Keyword(Keyword::Column | Keyword::ColumnReverse)
		);
	if column && elements > 1 {
		style.px(Property::RowGap, 0.0)
	} else {
		0.0
	}
}

/// 行动画的一个端点。
fn row_frame(open: f32, gap: f32) -> Keyframe {
	let frame = Keyframe::new().text(Property::GridTemplateRows, &format!("{open}fr"));
	if gap > 0.0 {
		frame.set(Property::MarginBottom, (open - 1.0) * gap)
	} else {
		frame
	}
}

fn layer_frame(opacity: f32, scale: f32) -> Keyframe {
	Keyframe::new()
		.set(Property::Opacity, opacity)
		.text(Property::Scale, &scale.to_string())
}

/// 通栏随行滑下。
fn slide_frame(open: f32) -> Keyframe {
	Keyframe::new()
		.set(Property::Opacity, open)
		.text(Property::Translate, &format!("0 {}%", (open - 1.0) * 100.0))
}

fn cancel(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	for anim in std::mem::take(&mut state.anims).into_iter().flatten() {
		doc.anim_cancel(anim);
	}
}

fn keep(doc: &mut Document, root: NodeId, anims: [Option<AnimId>; 2]) {
	if let Some(state) = doc.state_mut::<State>(root) {
		state.anims = anims;
	}
}

fn enter(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let (surface, layer, variant, timing) =
		(state.surface, state.layer, state.variant, state.motion);
	let fresh = doc.attr(root, "hidden").is_some();
	// 收到一半重新打开时从当前值继续,不再等。
	let (from_row, from_opacity, from_scale) = if fresh {
		(0.0, 0.0, timing.from_scale)
	} else {
		(row(doc, root, surface), opacity(doc, layer), scale(doc, layer))
	};
	cancel(doc, root);
	doc.remove_attr(root, "hidden");
	doc.remove_attr(root, "data-clip");
	doc.remove_attr(layer, "inert");

	if doc.reduced_motion {
		let fade = motion::timing(
			ms(Spring::FAST.duration),
			TimingFunction::CubicBezier(0.0, 0.0, 1.0, 1.0),
			Fill::None,
		);
		let frames = vec![
			Keyframe::new().set(Property::Opacity, from_opacity),
			Keyframe::new().set(Property::Opacity, 1.0_f32),
		];
		let anim = doc.animate_exact(layer, frames, fade);
		keep(doc, root, [None, Some(anim)]);
		return;
	}

	let gap = flex_gap(doc, root);
	let row_timing = motion::timing(
		ms(timing.appear_row.duration),
		easing(timing.appear_row.curve),
		Fill::None,
	);
	let rows =
		doc.animate(root, vec![row_frame(from_row, gap), row_frame(1.0, gap)], row_timing);
	let banner = match variant {
		BannerVariant::Inline => {
			let mut banner_timing = motion::timing(
				ms(timing.appear_banner.duration),
				easing(timing.appear_banner.curve),
				Fill::Backwards,
			);
			if fresh {
				banner_timing.delay = ms(timing.appear_delay);
			}
			let frames = vec![layer_frame(from_opacity, from_scale), layer_frame(1.0, 1.0)];
			doc.animate(layer, frames, banner_timing)
		},
		// 通栏不缩放(两端会离开窗口边)。
		BannerVariant::Fixed => {
			doc.animate(layer, vec![slide_frame(from_row), slide_frame(1.0)], row_timing)
		},
	};
	keep(doc, root, [Some(rows), Some(banner)]);

	// 出现中的不抢下面内容的点击。
	if from_opacity <= 0.5 {
		doc.set_attr(layer, "data-faded", true);
		doc.on_refresh(move |doc| {
			if !doc.contains(layer) || doc.attr(layer, "data-faded").is_none() {
				return true;
			}
			let shown = opacity(doc, layer) > 0.5;
			if shown {
				doc.remove_attr(layer, "data-faded");
			}
			shown
		});
	}
}

fn leave(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let (surface, layer, variant, timing) =
		(state.surface, state.layer, state.variant, state.motion);
	move_focus_out(doc, root);
	let from_row = row(doc, root, surface);
	let (from_opacity, from_scale) = (opacity(doc, layer), scale(doc, layer));
	cancel(doc, root);
	doc.set_attr(layer, "inert", true);
	doc.remove_attr(layer, "data-faded");
	doc.set_attr(root, "data-clip", true);

	if doc.reduced_motion {
		let [x1, y1, x2, y2] = EASE_EXIT;
		let fade = motion::timing(
			ms(Spring::FAST.exit),
			TimingFunction::CubicBezier(x1, y1, x2, y2),
			Fill::Forwards,
		);
		let frames = vec![
			Keyframe::new().set(Property::Opacity, from_opacity),
			Keyframe::new().set(Property::Opacity, 0.0_f32),
		];
		let anim = doc.animate_exact(layer, frames, fade);
		keep(doc, root, [None, Some(anim)]);
		doc.on_finish(anim, move |doc| finish(doc, root));
		return;
	}
	if from_row <= 0.001 {
		finish(doc, root);
		return;
	}

	let gap = flex_gap(doc, root);
	let row_timing = motion::timing(
		ms(timing.dismiss_row.duration),
		easing(timing.dismiss_row.curve),
		Fill::Forwards,
	);
	let rows =
		doc.animate(root, vec![row_frame(from_row, gap), row_frame(0.0, gap)], row_timing);
	let frames = match variant {
		BannerVariant::Fixed => vec![slide_frame(from_row), slide_frame(0.0)],
		BannerVariant::Inline => {
			// 行从当前值收到 `floor` 的过程中淡出,缩放不超过正在收的行:可见高度等于行高。
			// 效果整体用行的缓动,行高是进度的一次函数,按进度分段即可。
			let limit = timing.shrink_to.min(0.99);
			let floor = if from_row > limit { limit } else { 0.0 };
			let gone = 1.0 - floor / from_row;
			let mut frames =
				vec![layer_frame(from_opacity, from_scale.min(from_row.max(floor))).at(0.0)];
			if from_scale < from_row && from_scale > floor {
				let meets = 1.0 - from_scale / from_row;
				frames.push(layer_frame(from_opacity * (1.0 - meets / gone), from_scale).at(meets));
			}
			frames.push(layer_frame(0.0, from_scale.min(floor)).at(gone));
			if gone < 1.0 {
				frames.push(layer_frame(0.0, from_scale.min(floor)).at(1.0));
			}
			frames
		},
	};
	let banner = doc.animate(layer, frames, row_timing);
	keep(doc, root, [Some(rows), Some(banner)]);
	doc.on_finish(rows, move |doc| finish(doc, root));
}

/// 退场结束。
fn finish(doc: &mut Document, root: NodeId) {
	doc.set_attr(root, "hidden", true);
	doc.remove_attr(root, "data-clip");
	cancel(doc, root);
}

/// 焦点在将要关闭的横幅里:交给文档中其后第一个可聚焦元素,没有则之前最后一个。
fn move_focus_out(doc: &mut Document, root: NodeId) {
	let within = |doc: &Document, node| doc.inclusive_ancestors(node).any(|n| n == root);
	if !doc.focused().is_some_and(|f| within(doc, f)) {
		return;
	}
	let stops = doc.tab_stops(doc.root());
	let first = stops.iter().position(|&n| within(doc, n));
	let last = stops.iter().rposition(|&n| within(doc, n));
	let next = first.zip(last).and_then(|(first, last)| {
		stops
			.get(last + 1)
			.or_else(|| stops[..first].last())
			.copied()
	});
	match next {
		Some(next) => doc.focus(next),
		None => doc.blur(),
	}
}

/// 部件装进横幅的内容区,排在关闭按钮之前。
fn content(doc: &mut Document, banner: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	match doc.state::<State>(banner).map(|s| (s.surface, s.dismiss)) {
		Some((surface, dismiss)) => doc.insert_before(surface, node, dismiss),
		None => doc.append(banner, node),
	}
	node
}

/// 有描述时操作区换到文字下方。
fn mark_described(doc: &mut Document, banner: NodeId) {
	if let Some(surface) = doc.state::<State>(banner).map(|s| s.surface) {
		doc.set_attr(surface, "data-described", true);
	}
}

/// 消息内容。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct BannerTitle {
	text: String,
}

impl BannerTitle {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, banner: NodeId) -> NodeId {
		let node = content(doc, banner, Tag::Div, "title");
		doc.set_text(node, &self.text);
		node
	}
}

/// 标题下的说明;有它时操作区移到文字下方。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct BannerDescription {
	text: String,
}

impl BannerDescription {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, banner: NodeId) -> NodeId {
		let node = content(doc, banner, Tag::Div, "description");
		doc.set_text(node, &self.text);
		mark_described(doc, banner);
		node
	}
}

/// 操作区,最多放三个 [`BannerAction`],primary 写在最前。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct BannerActions;

impl BannerActions {
	pub const fn new() -> Self {
		Self
	}

	/// 返回操作区元素,按钮装在它下面。
	pub fn mount(self, doc: &mut Document, banner: NodeId) -> NodeId {
		content(doc, banner, Tag::Div, "actions")
	}
}

/// 横幅里的操作按钮:compact 的 [`Button`],默认 `secondary`,样式同时决定排列位置。
#[derive(Clone, Copy, Debug)]
pub struct BannerAction;

impl BannerAction {
	#[expect(clippy::new_ret_no_self, reason = "它就是一个预设好的 Button")]
	pub fn new(text: impl Into<String>) -> Button {
		Button::new(text)
			.variant(ButtonVariant::Secondary)
			.size(ButtonSize::Compact)
	}
}

/// 工具审批的三个状态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConfirmationState {
	#[default]
	Requested,
	Approved,
	Denied,
}

/// 是或否的确认条:回答后按钮换成结果,高度不变。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Confirmation {
	banner:         Banner,
	title:          String,
	description:    Option<String>,
	state:          ConfirmationState,
	approve_label:  Option<String>,
	deny_label:     Option<String>,
	approved_label: Option<String>,
	denied_label:   Option<String>,
	on_approve:     Option<Handler>,
	on_deny:        Option<Handler>,
}

struct Question {
	state:    ConfirmationState,
	actions:  NodeId,
	announce: NodeId,
	labels:   [String; 4],
	handlers: [Option<Handler>; 2],
}

impl Confirmation {
	/// `title` 是能用批准或拒绝回答的问题。
	pub fn new(title: impl Into<String>) -> Self {
		Self { title: title.into(), ..Self::default() }
	}

	/// 批准后会做什么。
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	/// 表示操作的图标,代替 info 图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.banner = self.banner.icon(icon);
		self
	}

	pub fn state(mut self, state: ConfirmationState) -> Self {
		self.state = state;
		self
	}

	pub fn status(mut self, status: BannerStatus) -> Self {
		self.banner = self.banner.status(status);
		self
	}

	pub fn contrast(mut self, contrast: BannerContrast) -> Self {
		self.banner = self.banner.contrast(contrast);
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.banner = self.banner.size(size);
		self
	}

	pub fn approve_label(mut self, label: impl Into<String>) -> Self {
		self.approve_label = Some(label.into());
		self
	}

	pub fn deny_label(mut self, label: impl Into<String>) -> Self {
		self.deny_label = Some(label.into());
		self
	}

	pub fn approved_label(mut self, label: impl Into<String>) -> Self {
		self.approved_label = Some(label.into());
		self
	}

	pub fn denied_label(mut self, label: impl Into<String>) -> Self {
		self.denied_label = Some(label.into());
		self
	}

	pub fn on_approve(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_approve = Some(Rc::new(handler));
		self
	}

	pub fn on_deny(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_deny = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回横幅根元素;状态用 [`set_confirmation_state`] 改。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = self.banner.mount(doc, parent);
		let title = BannerTitle::new(self.title).mount(doc, root);
		let title_id = format!("zx-confirmation-title-{title:?}");
		doc.set_attr(title, "id", title_id.clone());
		// 它是一个问题,不是要播报的状态。
		let surface = doc.state::<State>(root).map(|s| s.surface);
		if let Some(surface) = surface {
			doc.set_attr(surface, "role", "group");
			doc.set_attr(surface, "aria-labelledby", title_id);
		}
		if let Some(text) = self.description.filter(|d| !d.is_empty()) {
			let description = BannerDescription::new(text).mount(doc, root);
			let id = format!("zx-confirmation-description-{description:?}");
			doc.set_attr(description, "id", id.clone());
			if let Some(surface) = surface {
				doc.set_attr(surface, "aria-describedby", id);
			}
		}
		let actions = BannerActions::new().mount(doc, root);
		let announce = content(doc, root, Tag::Span, "announce");
		doc.set_attr(announce, "role", "status");
		let label = |label: Option<String>, default: &str| label.unwrap_or_else(|| default.to_owned());
		doc.set_state(announce, Question {
			state: self.state,
			actions,
			announce,
			labels: [
				label(self.approve_label, "Approve"),
				label(self.deny_label, "Deny"),
				label(self.approved_label, "Approved"),
				label(self.denied_label, "Denied"),
			],
			handlers: [self.on_approve, self.on_deny],
		});
		doc.set_state(root, Asked(announce));
		answer(doc, announce, false);
		root
	}
}

/// 挂在横幅根上:确认条的状态存在哪个元素。
struct Asked(NodeId);

/// 改确认条的状态;回到 `Requested` 时按钮重新出现。
pub fn set_confirmation_state(doc: &mut Document, confirmation: NodeId, state: ConfirmationState) {
	let Some(&Asked(node)) = doc.state::<Asked>(confirmation) else { return };
	let Some(question) = doc.state_mut::<Question>(node) else { return };
	if question.state == state {
		return;
	}
	// 只有亲眼见过提问的结果才播进场。
	let asked = question.state == ConfirmationState::Requested;
	question.state = state;
	answer(doc, node, asked);
}

fn answer(doc: &mut Document, node: NodeId, appear: bool) {
	let Some(question) = doc.state::<Question>(node) else { return };
	let (state, actions, announce) = (question.state, question.actions, question.announce);
	let labels = question.labels.clone();
	let [approve, deny] = question.handlers.clone();
	for child in doc.children(actions).to_vec() {
		doc.remove(child);
	}
	let [approve_label, deny_label, approved_label, denied_label] = labels;
	let (glyph, text) = match state {
		ConfirmationState::Requested => {
			doc.set_text(announce, "");
			for (text, variant, handler) in [
				(approve_label, ButtonVariant::Primary, approve),
				(deny_label, ButtonVariant::Ghost, deny),
			] {
				let mut button = BannerAction::new(text).variant(variant);
				if let Some(handler) = handler {
					button = button.on_click(move |doc| handler(doc));
				}
				button.mount(doc, actions);
			}
			return;
		},
		ConfirmationState::Approved => (Glyph::Check, approved_label),
		ConfirmationState::Denied => (Glyph::Close, denied_label),
	};
	let result = doc.create(Tag::Div);
	doc.set_attr(result, "data-part", "result");
	doc.set_attr(result, "aria-hidden", "true");
	if appear {
		doc.set_attr(result, "data-appear", true);
	}
	glyph.mount(doc, result);
	let label = doc.create(Tag::Span);
	doc.set_text(label, &text);
	doc.append(result, label);
	doc.append(actions, result);
	doc.set_text(announce, &text);
}
