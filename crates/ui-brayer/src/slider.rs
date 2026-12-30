//! 滑块,行为见 `components/slider/craft.md`。
//!
//! 两套设计:紧凑版(轨道加圆滑块)与默认版(带边框的一行,`pips` 或 `scrubber`)。语义挂在不接指针的
//! `brayer::base` `Slider` 上,指针、键盘和几何由这里处理,位置的缓动由样式按 `data-motion` 完成。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	base::{Input as BaseInput, Slider as BaseSlider},
	sheet,
	ui::{
		Document, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
		css::Property,
	},
};

use crate::{
	choice::is_rtl,
	primitives::resize,
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("slider.css");

/// 滑块占位盒宽。
const THUMB: f32 = 20.0;
/// 气泡延迟出现与步进气泡的停留时间(ms)。
const BUBBLE_DELAY: f64 = 100.0;
const BUBBLE_LINGER: f64 = 150.0;
/// 步距达到它时用滑动气泡。
const GLIDE_GAP: f32 = 16.0;
/// 步进气泡与锚点的距离。
const BUBBLE_OFFSET: f32 = 8.0;

type Change = Rc<dyn Fn(&mut Document, SliderValue)>;
type Format = Rc<dyn Fn(f64) -> String>;

/// 默认版的样子;紧凑版不看它。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderVariant {
	#[default]
	Pips,
	Scrubber,
}

/// 紧凑版数值的位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderValuePosition {
	#[default]
	Left,
	Right,
	Top,
	Bottom,
	Tooltip,
}

impl SliderValuePosition {
	const fn as_str(self) -> &'static str {
		match self {
			Self::Left => "left",
			Self::Right => "right",
			Self::Top => "top",
			Self::Bottom => "bottom",
			Self::Tooltip => "tooltip",
		}
	}
}

/// 单值或范围值。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
	Single(f64),
	Range(f64, f64),
}

impl From<f64> for SliderValue {
	fn from(value: f64) -> Self {
		Self::Single(value)
	}
}

impl From<[f64; 2]> for SliderValue {
	fn from([low, high]: [f64; 2]) -> Self {
		Self::Range(low, high)
	}
}

/// 滑块。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Slider {
	value:         Option<SliderValue>,
	default_value: Option<SliderValue>,
	min:           Option<f64>,
	max:           Option<f64>,
	step:          Option<f64>,
	steps:         Option<Vec<f64>>,
	size:          Option<Size>,
	variant:       SliderVariant,
	label:         Option<String>,
	format:        Option<Format>,
	disabled:      bool,
	show_steps:    Option<bool>,
	show_value:    Option<bool>,
	position:      Option<SliderValuePosition>,
	hide_fill:     Option<bool>,
	track:         Option<String>,
	fill:          Option<String>,
	thumb:         Option<String>,
	thumb_border:  Option<String>,
	on_change:     Option<Change>,
}

impl Slider {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的值,改动报给 [`Slider::on_change`],由 [`set_value`] 接受。范围值走紧凑版。
	pub fn value(mut self, value: impl Into<SliderValue>) -> Self {
		self.value = Some(value.into());
		self
	}

	/// 非受控时的初始值,缺省为 `min`。
	pub fn default_value(mut self, value: impl Into<SliderValue>) -> Self {
		self.default_value = Some(value.into());
		self
	}

	pub fn min(mut self, min: f64) -> Self {
		self.min = Some(min);
		self
	}

	pub fn max(mut self, max: f64) -> Self {
		self.max = Some(max);
		self
	}

	pub fn step(mut self, step: f64) -> Self {
		self.step = Some(step);
		self
	}

	/// 任意间距的可取值;给了两个以上时 `min`、`max`、`step` 失效。走紧凑版。
	pub fn steps(mut self, steps: impl IntoIterator<Item = f64>) -> Self {
		self.steps = Some(steps.into_iter().collect());
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn variant(mut self, variant: SliderVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
		self.format = Some(Rc::new(format));
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn show_steps(mut self, show: bool) -> Self {
		self.show_steps = Some(show);
		self
	}

	pub fn show_value(mut self, show: bool) -> Self {
		self.show_value = Some(show);
		self
	}

	pub fn value_position(mut self, position: SliderValuePosition) -> Self {
		self.position = Some(position);
		self
	}

	pub fn hide_fill(mut self, hide: bool) -> Self {
		self.hide_fill = Some(hide);
		self
	}

	/// 轨道底色,CSS 颜色。
	pub fn track_background(mut self, color: impl Into<String>) -> Self {
		self.track = Some(color.into());
		self
	}

	pub fn fill_background(mut self, color: impl Into<String>) -> Self {
		self.fill = Some(color.into());
		self
	}

	pub fn thumb_color(mut self, color: impl Into<String>) -> Self {
		self.thumb = Some(color.into());
		self
	}

	pub fn thumb_border_color(mut self, color: impl Into<String>) -> Self {
		self.thumb_border = Some(color.into());
		self
	}

	/// 指针、键盘或数值编辑改变值时调用。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, SliderValue) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let initial = self.value.or(self.default_value);
		let scale = Scale::new(&self);
		let (values, range) = match initial.unwrap_or(SliderValue::Single(scale.min)) {
			SliderValue::Single(v) => ([v, v], false),
			SliderValue::Range(low, high) => ([low, high], true),
		};
		let forced = range
			|| self.steps.is_some()
			|| self.show_steps.is_some()
			|| self.show_value.is_some()
			|| self.position.is_some()
			|| self.track.is_some()
			|| self.fill.is_some()
			|| self.hide_fill.is_some()
			|| self.thumb.is_some()
			|| self.thumb_border.is_some();

		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-slider");
		if let Some(size) = self.size {
			theme::scope_size(doc, root, Some(size));
		}
		if self.disabled {
			doc.set_attr(root, "data-disabled", true);
		}
		if self.thumb_border.is_some() {
			doc.set_attr(root, "data-thumb-border", true);
		}
		let vars: String = [
			("--zx-slider-track", &self.track),
			("--zx-slider-fill", &self.fill),
			("--zx-slider-thumb", &self.thumb),
			("--zx-slider-thumb-border", &self.thumb_border),
		]
		.iter()
		.filter_map(|(name, value)| value.as_ref().map(|value| format!("{name}: {value};")))
		.collect();
		if !vars.is_empty() {
			doc.set_style(root, vars);
		}
		doc.append(parent, root);

		let watch_size = !forced && self.size.is_none();
		let core = Rc::new(Core {
			root,
			scale,
			range,
			forced,
			controlled: self.value.is_some(),
			props: self,
			parts: Cell::default(),
			live: RefCell::new(Live { values, ..Live::default() }),
		});
		doc.set_state(root, Handle(core.clone()));
		let compact = core.wants_compact(doc);
		build(doc, &core, compact);
		if watch_size {
			// 尺寸档改变控件高度:用一个看不见的探针发现运行时切换,换设计即换一套子节点。
			let probe = element(doc, root, Tag::Span, "probe");
			let this = core.clone();
			resize::watch(doc, probe, move |doc| {
				let compact = this.wants_compact(doc);
				if compact != this.live.borrow().compact {
					rebuild(doc, &this, compact);
				}
			});
		}
		root
	}
}

/// 当前的值。
pub fn value_of(doc: &Document, slider: NodeId) -> SliderValue {
	let Some(Handle(core)) = doc.state::<Handle>(slider) else {
		return SliderValue::Single(0.0);
	};
	core.value(core.live.borrow().values)
}

/// 改值(受控时用它接受改动);拖动中不打断指针。
pub fn set_value(doc: &mut Document, slider: NodeId, value: impl Into<SliderValue>) {
	let Some(Handle(core)) = doc.state::<Handle>(slider) else { return };
	let core = core.clone();
	let values = match (value.into(), core.range) {
		(SliderValue::Range(low, high), true) => [low, high],
		(SliderValue::Single(v), false) => [v, v],
		_ => return,
	};
	core.live.borrow_mut().values = values;
	update_text(doc, &core);
	let motion = if core.live.borrow().compact { Motion::Moderate } else { Motion::Fast };
	settle(doc, &core, motion);
}

struct Handle(Rc<Core>);

/// 值与比例的换算。
struct Scale {
	min:      f64,
	max:      f64,
	step:     f64,
	steps:    Option<Vec<f64>>,
	decimals: usize,
}

impl Scale {
	fn new(props: &Slider) -> Self {
		let mut list = props.steps.clone().unwrap_or_default();
		list.sort_by(f64::total_cmp);
		list.dedup();
		let steps = (list.len() >= 2).then_some(list);
		let (min, max) = match &steps {
			Some(list) => (list[0], list[list.len() - 1]),
			None => (props.min.unwrap_or(0.0), props.max.unwrap_or(100.0)),
		};
		let step = props.step.unwrap_or(1.0);
		let decimals = step.to_string().split_once('.').map_or(0, |(_, d)| d.len());
		Self { min, max, step, steps, decimals }
	}

	fn percent(&self, value: f64) -> f32 {
		if self.max == self.min {
			return 0.0;
		}
		((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0) as f32
	}

	fn snap(&self, raw: f64) -> f64 {
		if let Some(list) = &self.steps {
			// 正中间时取较小的。
			return list
				.iter()
				.copied()
				.fold(self.min, |best, item| if (item - raw).abs() < (best - raw).abs() { item } else { best });
		}
		let stepped = if self.step > 0.0 {
			((raw - self.min) / self.step).round() * self.step + self.min
		} else {
			raw
		};
		let factor = 10f64.powi(self.decimals as i32);
		(stepped.max(self.min).min(self.max) * factor).round() / factor
	}

	/// 可取的步值个数。
	fn count(&self) -> usize {
		match &self.steps {
			Some(list) => list.len(),
			None if self.step > 0.0 => ((self.max - self.min) / self.step).round() as usize + 1,
			None => 2,
		}
	}

	fn stop(&self, index: usize) -> f64 {
		match &self.steps {
			Some(list) => list[index.min(list.len() - 1)],
			None => self.snap(self.min + index as f64 * self.step),
		}
	}
}

/// 过渡档,写到根的 `data-motion` 上。
#[derive(Clone, Copy, PartialEq)]
enum Motion {
	Snap,
	/// 默认版 scrubber 拖动:位置直接赋值,最小值补偿仍走过渡。
	Direct,
	Fast,
	Moderate,
}

#[derive(Clone, Copy)]
struct Drag {
	pointer: u32,
	index:   usize,
	/// 从第一下起就直接赋值(scrubber 的抓取条)。
	direct:  bool,
	/// 最后一次回调的值。
	latest:  [f64; 2],
}

struct PendingBubble {
	text:  String,
	x:     f32,
	top:   f32,
	glide: bool,
}

#[derive(Default)]
struct Live {
	values:   [f64; 2],
	compact:  bool,
	/// 轨道布局宽;0 表示还没量到。
	width:    f32,
	drag:     Option<Drag>,
	/// 紧凑版:各滑块正在去的像素位置。
	targets:  [f32; 2],
	/// 默认版:已填充比例与最小值补偿。
	position: f32,
	offset:   f32,
	hovered:  bool,
	/// 悬停气泡是滑动气泡:离开后停留一会儿。
	gliding:  bool,
	pending:  Option<PendingBubble>,
	waiting:  bool,
	/// 作废进行中的延迟定时器。
	timer:    u64,
	/// 已经显示的气泡文字。
	bubbles:  [Option<String>; 2],
}

/// 当前设计里会被改写的节点。
#[derive(Clone, Copy, Default)]
struct Parts {
	hit:          Option<NodeId>,
	/// 紧凑版的轨道区,或默认版的行。
	frame:        Option<NodeId>,
	fill:         Option<NodeId>,
	preview:      Option<NodeId>,
	line:         Option<NodeId>,
	grip:         Option<NodeId>,
	dots:         Option<NodeId>,
	mask_value:   Option<NodeId>,
	number:       Option<NodeId>,
	bubbles:      [Option<NodeId>; 2],
	/// 紧凑版滑块的定位盒。
	thumbs:       [Option<NodeId>; 2],
	sliders:      [Option<NodeId>; 2],
	/// 紧凑版可点击编辑的数值与输入框。
	numbers:      [Option<NodeId>; 2],
	inputs:       [Option<NodeId>; 2],
}

struct Core {
	root:       NodeId,
	props:      Slider,
	scale:      Scale,
	range:      bool,
	/// 范围值或紧凑版专属属性:与尺寸无关,总是紧凑版。
	forced:     bool,
	controlled: bool,
	parts:      Cell<Parts>,
	live:       RefCell<Live>,
}

impl Core {
	fn wants_compact(&self, doc: &Document) -> bool {
		self.forced
			|| self.props.size.unwrap_or_else(|| theme::size_of(doc, self.root)) == Size::Compact
	}

	fn count(&self) -> usize {
		if self.range { 2 } else { 1 }
	}

	fn value(&self, values: [f64; 2]) -> SliderValue {
		if self.range {
			SliderValue::Range(values[0], values[1])
		} else {
			SliderValue::Single(values[0])
		}
	}

	/// 拖动中显示指针正在给出的值。
	fn shown(&self) -> [f64; 2] {
		let live = self.live.borrow();
		live.drag.map_or(live.values, |drag| drag.latest)
	}

	fn format(&self, value: f64) -> String {
		match &self.props.format {
			Some(format) => format(value),
			None => value.to_string(),
		}
	}

	fn position(&self) -> SliderValuePosition {
		self.props.position.unwrap_or_default()
	}

	fn scrubber(&self) -> bool {
		self.props.variant == SliderVariant::Scrubber
	}

	fn thumb_name(&self, index: usize) -> Option<String> {
		let label = self.props.label.as_deref();
		if !self.range {
			return label.map(str::to_owned);
		}
		Some(match (label, index) {
			(Some(label), 0) => format!("{label} minimum"),
			(Some(label), _) => format!("{label} maximum"),
			(None, 0) => "Minimum".to_owned(),
			(None, _) => "Maximum".to_owned(),
		})
	}

	fn base_slider(&self, index: usize, value: f64) -> BaseSlider {
		let props = BaseSlider::default()
			.min(self.scale.min)
			.max(self.scale.max)
			.step(0.0)
			.value(value)
			.disabled(self.props.disabled);
		match self.thumb_name(index) {
			Some(name) => props.label(name),
			None => props,
		}
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

fn text_element(doc: &mut Document, parent: NodeId, part: &'static str, text: &str) -> NodeId {
	let node = element(doc, parent, Tag::Span, part);
	doc.set_text(node, text);
	node
}

fn has_attr(doc: &Document, node: NodeId, name: &str, value: &str) -> bool {
	doc.attr(node, name).and_then(|attr| attr.text()).is_some_and(|text| text == value)
}

/// 只供语义与键盘的 `brayer::base` 滑块;它的默认部件换成 `knob`。
fn mount_slider(doc: &mut Document, parent: NodeId, core: &Rc<Core>, index: usize, knob: bool) -> NodeId {
	let value = core.shown()[index];
	let slider = doc.mount_component::<BaseSlider>(parent, core.base_slider(index, value));
	for child in doc.children(slider).to_vec() {
		doc.remove(child);
	}
	if knob {
		element(doc, slider, Tag::Span, "knob");
	}
	let this = core.clone();
	doc.on_capture(slider, EventKind::KeyDown, move |doc, ev| key(doc, &this, index, ev));
	slider
}

fn mount_bubble(doc: &mut Document, parent: NodeId) -> NodeId {
	let bubble = element(doc, parent, Tag::Div, "bubble");
	doc.set_attr(bubble, "data-zx-size", "default");
	doc.set_attr(bubble, "aria-hidden", "true");
	element(doc, bubble, Tag::Span, "bubble-text");
	element(doc, bubble, Tag::Span, "bubble-previous");
	bubble
}

fn mount_dots(doc: &mut Document, parent: NodeId, core: &Core) -> NodeId {
	let dots = element(doc, parent, Tag::Span, "dots");
	doc.set_attr(dots, "aria-hidden", "true");
	for index in 0..core.scale.count() {
		let dot = element(doc, dots, Tag::Span, "dot");
		let p = core.scale.percent(core.scale.stop(index));
		doc.set_style(dot, format!("--zx-slider-p: {p}"));
	}
	dots
}

fn build(doc: &mut Document, core: &Rc<Core>, compact: bool) {
	core.live.borrow_mut().compact = compact;
	let parts = if compact { build_compact(doc, core) } else { build_row(doc, core) };
	core.parts.set(parts);
	update_text(doc, core);
	pointer_events(doc, core);
	let (frame, hit) = (parts.frame, parts.hit);
	let watched = if compact { hit } else { frame };
	if let Some(node) = watched {
		let this = core.clone();
		resize::watch(doc, node, move |doc| measured(doc, &this, node));
	}
}

fn rebuild(doc: &mut Document, core: &Rc<Core>, compact: bool) {
	{
		let mut live = core.live.borrow_mut();
		*live = Live { values: live.values, timer: live.timer + 1, ..Live::default() };
	}
	for child in doc.children(core.root).to_vec() {
		if !has_attr(doc, child, "data-part", "probe") {
			doc.remove(child);
		}
	}
	for name in ["data-ready", "data-hover", "data-active", "data-editing", "data-value-position", "data-variant"] {
		doc.remove_attr(core.root, name);
	}
	build(doc, core, compact);
}

fn build_compact(doc: &mut Document, core: &Rc<Core>) -> Parts {
	let root = core.root;
	doc.set_attr(root, "data-design", "compact");
	doc.set_attr(root, "data-value-position", core.position().as_str());
	let mut parts = Parts::default();
	let show_value = core.props.show_value.unwrap_or(true);
	let number = show_value && core.position() != SliderValuePosition::Tooltip;
	let before = matches!(core.position(), SliderValuePosition::Left | SliderValuePosition::Top);
	if number && before {
		build_value(doc, core, &mut parts);
	}
	let area = element(doc, root, Tag::Div, "area");
	let hit = element(doc, area, Tag::Div, "hit");
	let track = element(doc, hit, Tag::Span, "track");
	if core.props.hide_fill != Some(true) {
		parts.fill = Some(element(doc, track, Tag::Span, "fill"));
	}
	parts.preview = Some(element(doc, track, Tag::Span, "preview"));
	if core.props.show_steps == Some(true) {
		let dots = mount_dots(doc, hit, core);
		if core.range {
			doc.set_attr(dots, "data-range", true);
		}
		parts.dots = Some(dots);
	}
	for index in 0..core.count() {
		let thumb = element(doc, hit, Tag::Span, "thumb");
		parts.thumbs[index] = Some(thumb);
		parts.sliders[index] = Some(mount_slider(doc, thumb, core, index, true));
	}
	if show_value {
		let bubbles = if core.position() == SliderValuePosition::Tooltip { core.count() } else { 1 };
		for slot in parts.bubbles.iter_mut().take(bubbles) {
			*slot = Some(mount_bubble(doc, area));
		}
	}
	parts.hit = Some(hit);
	parts.frame = Some(area);
	if number && !before {
		build_value(doc, core, &mut parts);
	}
	parts
}

/// 静态数值:两份看不见的 semibold 占位定宽,上层是可点击编辑的文字。
fn build_value(doc: &mut Document, core: &Rc<Core>, parts: &mut Parts) {
	let value = element(doc, core.root, Tag::Div, "value");
	doc.set_attr(value, "data-zx-size", "default");
	let prefix = core.props.label.as_ref().map(|label| format!("{label}: "));
	for end in [core.scale.min, core.scale.max] {
		let sizer = element(doc, value, Tag::Span, "sizer");
		doc.set_attr(sizer, "aria-hidden", "true");
		let text = core.format(end);
		if let Some(prefix) = &prefix {
			text_element(doc, sizer, "prefix", prefix);
		}
		text_element(doc, sizer, "bound", &text);
		if core.range {
			text_element(doc, sizer, "separator", "–");
			text_element(doc, sizer, "bound", &text);
		}
	}
	let text = element(doc, value, Tag::Span, "text");
	if let Some(prefix) = &prefix {
		text_element(doc, text, "prefix", prefix);
	}
	for index in 0..core.count() {
		if index > 0 {
			text_element(doc, text, "separator", "–");
		}
		let number = element(doc, text, Tag::Span, "number");
		doc.set_attr(number, "data-index", index.to_string());
		let name = match (core.range, index) {
			(false, _) => "Edit slider value",
			(true, 0) => "Edit slider value (start)",
			(true, _) => "Edit slider value (end)",
		};
		let input = doc.mount_component::<BaseInput>(text, BaseInput::default().label(name));
		doc.set_attr(input, "data-part", "editor");
		doc.set_attr(input, "data-index", index.to_string());
		doc.set_attr(input, "inputmode", "decimal");
		doc.set_attr(input, "autocomplete", "off");
		editor_events(doc, core, index, number, input);
		parts.numbers[index] = Some(number);
		parts.inputs[index] = Some(input);
	}
}

fn build_row(doc: &mut Document, core: &Rc<Core>) -> Parts {
	let root = core.root;
	doc.set_attr(root, "data-design", "row");
	doc.set_attr(root, "data-variant", if core.scrubber() { "scrubber" } else { "pips" });
	let mut parts = Parts::default();
	let hit = element(doc, root, Tag::Div, "hit");
	let row = element(doc, hit, Tag::Div, "row");
	let label = core.props.label.clone().unwrap_or_default();
	let chars = core.format(core.scale.min).chars().count().max(core.format(core.scale.max).chars().count());
	let width = format!("min-width: {chars}ch");
	if !core.scrubber() {
		parts.dots = Some(mount_dots(doc, row, core));
		let mask = element(doc, row, Tag::Span, "mask");
		doc.set_attr(mask, "aria-hidden", "true");
		text_element(doc, mask, "mask-label", &label);
		let value = element(doc, mask, Tag::Span, "mask-value");
		doc.set_style(value, width.as_str());
		parts.mask_value = Some(value);
	}
	parts.fill = Some(element(doc, row, Tag::Span, "fill"));
	parts.preview = Some(element(doc, row, Tag::Span, "preview"));
	parts.line = Some(element(doc, row, Tag::Span, "line"));
	text_element(doc, row, "label", &label);
	let number = element(doc, row, Tag::Span, "number");
	doc.set_style(number, width.as_str());
	parts.number = Some(number);
	if core.scrubber() {
		parts.grip = Some(element(doc, row, Tag::Span, "grip"));
	}
	parts.bubbles[0] = Some(mount_bubble(doc, root));
	let thumb = element(doc, root, Tag::Span, "thumb");
	parts.sliders[0] = Some(mount_slider(doc, thumb, core, 0, false));
	parts.hit = Some(hit);
	parts.frame = Some(row);
	parts
}

/// 把当前值写进文字、步点和语义。
fn update_text(doc: &mut Document, core: &Rc<Core>) {
	let parts = core.parts.get();
	let values = core.shown();
	for index in 0..core.count() {
		let value = values[index];
		let text = core.format(value);
		if let Some(slider) = parts.sliders[index] {
			doc.patch_component::<BaseSlider>(slider, core.base_slider(index, value));
			if core.props.format.is_some() {
				doc.set_attr(slider, "aria-valuetext", text.clone());
			}
		}
		if let Some(number) = parts.numbers[index] {
			doc.set_text(number, &text);
		}
	}
	for node in [parts.number, parts.mask_value].into_iter().flatten() {
		doc.set_text(node, &core.format(values[0]));
	}
	if let Some(dots) = parts.dots
		&& !core.live.borrow().compact
	{
		let children = doc.children(dots).to_vec();
		for (index, dot) in children.into_iter().enumerate() {
			if core.scale.stop(index) == values[0] {
				doc.set_attr(dot, "data-current", true);
			} else {
				doc.remove_attr(dot, "data-current");
			}
		}
	}
}

fn set_motion(doc: &mut Document, root: NodeId, motion: Motion) {
	let name = match motion {
		Motion::Snap => "snap",
		Motion::Direct => "direct",
		Motion::Fast => "fast",
		Motion::Moderate => "moderate",
	};
	doc.set_attr(root, "data-motion", name);
}

fn measured(doc: &mut Document, core: &Rc<Core>, node: NodeId) {
	let compact = core.live.borrow().compact;
	// 默认版按边框内宽计算。
	let width = doc.box_size(node).w - if compact { 0.0 } else { 2.0 };
	let first = {
		let mut live = core.live.borrow_mut();
		if width <= 0.0 || width == live.width {
			return;
		}
		let first = live.width == 0.0;
		live.width = width;
		first
	};
	doc.set_attr(core.root, "data-ready", true);
	settle(doc, core, if first || !compact { Motion::Snap } else { Motion::Moderate });
}

/// 值从外部、键盘或布局改变时把滑块送过去。
fn settle(doc: &mut Document, core: &Rc<Core>, motion: Motion) {
	{
		let mut live = core.live.borrow_mut();
		if live.width == 0.0 || live.drag.is_some() {
			return;
		}
		let values = live.values;
		if live.compact {
			let room = (live.width - THUMB).max(0.0);
			live.targets = values.map(|v| core.scale.percent(v) * room);
		} else {
			live.position = core.scale.percent(values[0]);
			live.offset = row_offset(core, values[0]);
		}
	}
	paint(doc, core, motion);
}

fn row_offset(core: &Core, value: f64) -> f32 {
	if value > core.scale.min {
		0.0
	} else if core.scrubber() {
		17.0
	} else {
		8.0
	}
}

/// 默认版比例 `p` 处的填充边缘。
fn edge(core: &Core, width: f32, p: f32, z: f32) -> f32 {
	if core.scrubber() { p * width } else { p * width + 20.0 - 20.0 * p - 2.5 * z }
}

fn translate_x(doc: &mut Document, node: NodeId, x: f32) {
	doc.style(node).text(Property::Translate, &format!("{x}px"));
}

/// 步点遮罩的横向位置,见 `slider.css`。
fn mask_at(doc: &mut Document, node: NodeId, positions: &str) {
	doc.style(node).text(Property::MaskPosition, positions);
}

fn paint(doc: &mut Document, core: &Rc<Core>, motion: Motion) {
	let parts = core.parts.get();
	let (width, compact, targets, p, z, hovered, dragging) = {
		let live = core.live.borrow();
		(live.width, live.compact, live.targets, live.position, live.offset, live.hovered, live.drag.is_some())
	};
	if width == 0.0 {
		return;
	}
	set_motion(doc, core.root, motion);
	let sign = if is_rtl(doc, core.root) { -1.0 } else { 1.0 };
	if !compact {
		let filled = edge(core, width, p, z).max(0.0);
		if let Some(fill) = parts.fill {
			doc.style(fill).set(Property::Width, filled);
		}
		if let Some(line) = parts.line {
			let x = if core.scrubber() { p * width - 9.0 } else { p * width + 11.0 - 24.0 * p };
			translate_x(doc, line, sign * x);
			doc.style(line).set(Property::MarginInlineStart, if core.scrubber() { z } else { 0.0 });
		}
		if let Some(grip) = parts.grip {
			translate_x(doc, grip, sign * (p * width - 8.0));
			doc.style(grip).set(Property::MarginInlineStart, z);
		}
		if let Some(dots) = parts.dots {
			mask_at(doc, dots, &format!("{}px 0px", sign * filled));
		}
		return;
	}
	for index in 0..core.count() {
		if let Some(thumb) = parts.thumbs[index] {
			translate_x(doc, thumb, sign * targets[index]);
		}
	}
	let [low, high] = targets;
	if let Some(fill) = parts.fill {
		let (from, size) = if core.range { (low + 9.0, high - low) } else { (0.0, low + 9.0) };
		translate_x(doc, fill, sign * from);
		doc.style(fill).set(Property::Width, size.max(0.0));
	}
	if let Some(dots) = parts.dots {
		// 填充侧的步点藏掉,边缘 2px 羽化,跟着滑块走。
		let from = low + THUMB / 2.0;
		let positions = if core.range {
			let end = high + THUMB / 2.0;
			format!("{}px 0px, {}px 0px", sign * (from - width), sign * end)
		} else {
			format!("{}px 0px", sign * from)
		};
		mask_at(doc, dots, &positions);
	}
	if core.position() == SliderValuePosition::Tooltip {
		let values = core.shown();
		for index in 0..core.count() {
			let Some(bubble) = parts.bubbles[index] else { continue };
			if !(hovered || dragging) {
				hide_bubble(doc, core, index);
				continue;
			}
			let center = targets[index] + THUMB / 2.0;
			let origin = parts.hit.zip(parts.frame).map_or(0.0, |(hit, area)| doc.offset_in(hit, area).x);
			let x = origin + if sign < 0.0 { width - center } else { center };
			let text = core.format(values[index]);
			show_bubble(doc, core, index, bubble, PendingBubble { text, x, top: -16.0, glide: false });
			// 气泡随滑块移动,用同一档过渡。
			doc.set_attr(bubble, "data-motion", "follow");
		}
	}
}

fn show_bubble(doc: &mut Document, core: &Rc<Core>, index: usize, bubble: NodeId, next: PendingBubble) {
	let was = core.live.borrow_mut().bubbles[index].replace(next.text.clone());
	let children = doc.children(bubble).to_vec();
	let [label, previous] = children[..] else { return };
	let glide = match was {
		Some(was) if was != next.text && next.glide => {
			let zoom = doc.current_zoom(bubble);
			let old = doc.box_size(bubble).w;
			doc.style(bubble).text(Property::Width, "auto");
			doc.set_text(previous, &was);
			doc.set_text(label, &next.text);
			let new = doc.rect(bubble).raw().w / zoom;
			// 先回到旧宽度再过渡到新宽度。
			doc.set_attr(bubble, "data-motion", "snap");
			doc.style(bubble).set(Property::Width, old);
			doc.rect(bubble);
			doc.set_attr(bubble, "data-motion", "glide");
			doc.style(bubble).set(Property::Width, new);
			let tick = if has_attr(doc, bubble, "data-tick", "a") { "b" } else { "a" };
			doc.set_attr(bubble, "data-tick", tick);
			true
		},
		was => {
			if was.as_deref() != Some(next.text.as_str()) {
				doc.style(bubble).text(Property::Width, "auto");
				doc.set_text(label, &next.text);
				doc.remove_attr(bubble, "data-tick");
				doc.set_text(previous, "");
			}
			next.glide && was.is_some()
		},
	};
	doc.set_attr(bubble, "data-motion", if glide { "glide" } else { "snap" });
	doc.style(bubble).text(Property::Translate, &format!("{}px {}px", next.x, next.top));
	doc.set_attr(bubble, "data-state", "open");
}

fn hide_bubble(doc: &mut Document, core: &Rc<Core>, index: usize) {
	let Some(bubble) = core.parts.get().bubbles[index] else { return };
	if core.live.borrow_mut().bubbles[index].take().is_some() {
		doc.set_attr(bubble, "data-state", "closed");
	}
}

/// 按下或指针离开:撤掉悬停气泡,滑动气泡离开时停留一会儿。
fn hide_hover(doc: &mut Document, core: &Rc<Core>, immediate: bool) {
	let (timer, linger) = {
		let mut live = core.live.borrow_mut();
		live.timer += 1;
		live.waiting = false;
		live.pending = None;
		(live.timer, !immediate && live.gliding)
	};
	if core.position() == SliderValuePosition::Tooltip && core.live.borrow().compact {
		return;
	}
	if !linger {
		hide_bubble(doc, core, 0);
		return;
	}
	let this = core.clone();
	doc.after_for(core.root, BUBBLE_LINGER, move |doc| {
		if this.live.borrow().timer == timer {
			hide_bubble(doc, &this, 0);
		}
	});
}

/// 气泡已经显示时直接移过去,否则悬停满延迟才出现。
fn hover_bubble(doc: &mut Document, core: &Rc<Core>, next: PendingBubble) {
	let Some(bubble) = core.parts.get().bubbles[0] else { return };
	let mut live = core.live.borrow_mut();
	live.gliding = next.glide;
	if live.bubbles[0].is_some() {
		live.timer += 1;
		drop(live);
		show_bubble(doc, core, 0, bubble, next);
		return;
	}
	live.pending = Some(next);
	if live.waiting {
		return;
	}
	live.waiting = true;
	live.timer += 1;
	let timer = live.timer;
	drop(live);
	let this = core.clone();
	doc.after_for(core.root, BUBBLE_DELAY, move |doc| {
		let next = {
			let mut live = this.live.borrow_mut();
			if live.timer != timer {
				return;
			}
			live.waiting = false;
			live.pending.take()
		};
		if let Some(next) = next {
			show_bubble(doc, &this, 0, bubble, next);
		}
	});
}

/// 步进气泡默认在锚点上方,放不下时翻到下方。
fn beside(doc: &Document, core: &Core, container: NodeId, above: f32, below: f32) -> f32 {
	let height = core.parts.get().bubbles[0]
		.map(|bubble| doc.box_size(bubble).h)
		.filter(|&h| h > 0.0)
		.unwrap_or(24.0);
	let top = above - BUBBLE_OFFSET - height;
	if doc.rect_now(container).raw().y + top >= 0.0 { top } else { below + BUBBLE_OFFSET }
}

/// 视口横坐标换成 `node` 里从起始边量起的布局像素。
fn local_x(doc: &mut Document, core: &Core, node: NodeId, client: f32) -> f32 {
	let zoom = doc.current_zoom(node);
	let x = (client - doc.rect_now(node).raw().x) / zoom;
	let compact = core.live.borrow().compact;
	let (border, width) = if compact { (0.0, doc.box_size(node).w) } else { (1.0, core.live.borrow().width) };
	let x = x - border;
	if is_rtl(doc, core.root) { width - x } else { x }
}

fn clamp_pixel(width: f32, x: f32) -> f32 {
	(x - THUMB / 2.0).max(0.0).min((width - THUMB).max(0.0))
}

fn pixel_value(core: &Core, width: f32, pixel: f32) -> f64 {
	let part = if width > THUMB { f64::from(pixel / (width - THUMB)) } else { 0.0 };
	core.scale.snap(core.scale.min + part * (core.scale.max - core.scale.min))
}

fn emit(doc: &mut Document, core: &Rc<Core>, values: [f64; 2]) {
	if !core.controlled {
		core.live.borrow_mut().values = values;
	}
	if let Some(handler) = &core.props.on_change {
		handler(doc, core.value(values));
	}
}

/// 紧凑版的按下与拖动:像素受范围限制,回调的值由限制后的像素反算。
fn point_compact(doc: &mut Document, core: &Rc<Core>, client: f32, motion: Motion) {
	let Some(hit) = core.parts.get().hit else { return };
	let x = local_x(doc, core, hit, client);
	let changed = {
		let mut live = core.live.borrow_mut();
		let width = live.width;
		let targets = live.targets;
		let Some(mut drag) = live.drag else { return };
		let index = drag.index;
		let mut pixel = core.scale.percent(pixel_value(core, width, clamp_pixel(width, x)))
			* (width - THUMB).max(0.0);
		let mut value = pixel_value(core, width, pixel);
		if core.range {
			let other = targets[1 - index];
			let limit = if index == 0 { other - THUMB / 2.0 } else { other + THUMB / 2.0 };
			if if index == 0 { pixel > limit } else { pixel < limit } {
				pixel = limit.max(0.0).min(width - THUMB);
				value = pixel_value(core, width, pixel);
			}
			let bound = drag.latest[1 - index];
			value = if index == 0 { value.min(bound) } else { value.max(bound) };
		}
		live.targets[index] = pixel;
		let changed = value != drag.latest[index];
		drag.latest[index] = value;
		live.drag = Some(drag);
		changed.then_some(drag.latest)
	};
	paint(doc, core, motion);
	if let Some(values) = changed {
		emit(doc, core, values);
		update_text(doc, core);
	}
}

/// 指针处的步值:pips 按点位取整,scrubber 按比例后吸附。
fn row_value(doc: &mut Document, core: &Core, client: f32) -> f64 {
	let Some(row) = core.parts.get().frame else { return core.scale.min };
	let x = local_x(doc, core, row, client);
	let width = core.live.borrow().width;
	let ratio = f64::from((x / width).clamp(0.0, 1.0));
	if core.scrubber() {
		return core.scale.snap(core.scale.min + ratio * (core.scale.max - core.scale.min));
	}
	core.scale.stop((ratio * (core.scale.count() - 1) as f64).round() as usize)
}

fn point_row(doc: &mut Document, core: &Rc<Core>, client: f32, first: bool) {
	let value = row_value(doc, core, client);
	let (changed, motion) = {
		let mut live = core.live.borrow_mut();
		let Some(mut drag) = live.drag else { return };
		let changed = value != drag.latest[0];
		drag.latest = [value, value];
		live.drag = Some(drag);
		// scrubber 贴着指针;pips 每跨一格弹一次。
		let motion = if first {
			Some(if drag.direct { Motion::Snap } else { Motion::Fast })
		} else {
			changed.then_some(if core.scrubber() { Motion::Direct } else { Motion::Fast })
		};
		if motion.is_some() {
			live.position = core.scale.percent(value);
			live.offset = row_offset(core, value);
		}
		(changed, motion)
	};
	if let Some(motion) = motion {
		paint(doc, core, motion);
	}
	if changed {
		emit(doc, core, [value, value]);
		update_text(doc, core);
	}
}

fn preview(doc: &mut Document, core: &Core, span: Option<(f32, f32)>) {
	let Some(preview) = core.parts.get().preview else { return };
	let Some((from, to)) = span else {
		doc.remove_attr(preview, "data-shown");
		return;
	};
	doc.set_attr(preview, "data-shown", true);
	// 紧凑版的轨道相对命中盒缩进 1px 再加 1px 边框。
	let inset = if core.live.borrow().compact { 2.0 } else { 0.0 };
	doc.style(preview)
		.set(Property::InsetInlineStart, from - inset)
		.set(Property::Width, to - from);
}

fn set_active(doc: &mut Document, core: &Core) {
	let live = core.live.borrow();
	let (name, on) = if live.compact {
		("data-active", live.hovered || live.drag.is_some())
	} else {
		("data-hover", live.hovered)
	};
	drop(live);
	if on {
		doc.set_attr(core.root, name, true);
	} else {
		doc.remove_attr(core.root, name);
	}
}

fn hover(doc: &mut Document, core: &Rc<Core>, client: f32) {
	let parts = core.parts.get();
	let (Some(hit), Some(frame)) = (parts.hit, parts.frame) else { return };
	let (compact, width, targets, position, offset) = {
		let live = core.live.borrow();
		(live.compact, live.width, live.targets, live.position, live.offset)
	};
	let rtl = is_rtl(doc, core.root);
	let mirrored = |x: f32| if rtl { width - x } else { x };
	let steps = (core.scale.count().max(2) - 1) as f32;
	if compact {
		let x = local_x(doc, core, hit, client).clamp(0.0, width);
		let value = pixel_value(core, width, clamp_pixel(width, x));
		let snapped = THUMB / 2.0 + core.scale.percent(value) * (width - THUMB);
		let mut near = targets[0] + THUMB / 2.0;
		if core.range {
			let other = targets[1] + THUMB / 2.0;
			if (other - snapped).abs() < (near - snapped).abs() {
				near = other;
			}
		}
		// 两端直接铺到头,不留缝。
		let end = if value <= core.scale.min {
			0.0
		} else if value >= core.scale.max {
			width
		} else {
			snapped
		};
		preview(doc, core, Some((near.min(end), near.max(end))));
		if let Some(node) = parts.preview {
			doc.set_attr(node, "data-round", if end > near { "end" } else { "start" });
		}
		if core.position() == SliderValuePosition::Tooltip || parts.bubbles[0].is_none() {
			return;
		}
		let glide = (width - THUMB) / steps >= GLIDE_GAP;
		let at = doc.offset_in(hit, frame);
		let top = if glide {
			let height = doc.box_size(hit).h;
			beside(doc, core, frame, at.y + 4.0, at.y + height - 4.0)
		} else {
			at.y - 20.0
		};
		let text = core.format(value);
		hover_bubble(doc, core, PendingBubble { text, x: at.x + mirrored(snapped), top, glide });
		return;
	}
	let value = row_value(doc, core, client);
	let q = core.scale.percent(value);
	let from = edge(core, width, position, offset);
	let to = if q <= 0.0 {
		0.0
	} else if q >= 1.0 {
		width
	} else {
		edge(core, width, q, 0.0)
	};
	preview(doc, core, Some((from.min(to), from.max(to))));
	let anchor = if core.scrubber() { q * width } else { q * width + 12.0 - 24.0 * q };
	let room = core.scale.max - core.scale.min;
	let gap = if room > 0.0 { (core.scale.step / room) as f32 * width } else { width };
	let glide = gap >= GLIDE_GAP;
	let at = doc.offset_in(hit, core.root);
	let top = if glide {
		let height = doc.box_size(frame).h;
		beside(doc, core, core.root, at.y - 6.0, at.y + height + 6.0)
	} else {
		at.y - 30.0
	};
	let text = core.format(value);
	hover_bubble(doc, core, PendingBubble { text, x: at.x + 1.0 + mirrored(anchor), top, glide });
}

fn press(doc: &mut Document, core: &Rc<Core>, ev: &mut Event) {
	if core.props.disabled || ev.button != PointerButton::Primary {
		return;
	}
	let parts = core.parts.get();
	let Some(hit) = parts.hit else { return };
	let (compact, width, targets, values) = {
		let live = core.live.borrow();
		(live.compact, live.width, live.targets, live.values)
	};
	if width <= if compact { THUMB } else { 0.0 } {
		return;
	}
	ev.prevent();
	// 阻止了默认的焦点移动,组件内的焦点(数值输入框)在这里放掉。
	if doc
		.focused()
		.is_some_and(|focused| doc.inclusive_ancestors(focused).any(|n| n == core.root))
	{
		doc.blur();
	}
	doc.set_pointer_capture(hit);
	let mut drag = Drag { pointer: ev.pointer.id, index: 0, direct: false, latest: values };
	if compact {
		let x = local_x(doc, core, hit, ev.x);
		let pixel = clamp_pixel(width, x);
		// 等距取第一个。
		if core.range && (pixel - targets[1]).abs() < (pixel - targets[0]).abs() {
			drag.index = 1;
		}
	} else {
		drag.direct = parts.grip == Some(ev.target);
	}
	core.live.borrow_mut().drag = Some(drag);
	preview(doc, core, None);
	hide_hover(doc, core, true);
	set_active(doc, core);
	if compact {
		point_compact(doc, core, ev.x, Motion::Moderate);
	} else {
		point_row(doc, core, ev.x, true);
	}
}

fn release(doc: &mut Document, core: &Rc<Core>, pointer: u32) {
	let compact = {
		let mut live = core.live.borrow_mut();
		let Some(drag) = live.drag.filter(|drag| drag.pointer == pointer) else { return };
		live.drag = None;
		if live.compact {
			// 快速点击松手时过渡还在途中,要落到最后回调的值上;受控而没接受时回到原值。
			let values = if core.controlled { live.values } else { drag.latest };
			let room = (live.width - THUMB).max(0.0);
			live.targets = values.map(|v| core.scale.percent(v) * room);
		}
		live.compact
	};
	preview(doc, core, None);
	set_active(doc, core);
	update_text(doc, core);
	if compact {
		paint(doc, core, Motion::Moderate);
	} else if core.controlled {
		settle(doc, core, Motion::Fast);
	}
}

fn pointer_events(doc: &mut Document, core: &Rc<Core>) {
	let Some(hit) = core.parts.get().hit else { return };
	let this = core.clone();
	doc.on(hit, EventKind::PointerDown, move |doc, ev| press(doc, &this, ev));
	let this = core.clone();
	doc.on(hit, EventKind::PointerMove, move |doc, ev| {
		let (drag, compact, width, hovered) = {
			let live = this.live.borrow();
			(live.drag, live.compact, live.width, live.hovered)
		};
		if let Some(drag) = drag {
			if drag.pointer == ev.pointer.id {
				if compact {
					point_compact(doc, &this, ev.x, Motion::Snap);
				} else {
					point_row(doc, &this, ev.x, false);
				}
			}
		} else if ev.pointer.kind == PointerType::Mouse && !this.props.disabled && width > 0.0 {
			if !hovered {
				this.live.borrow_mut().hovered = true;
				set_active(doc, &this);
				if compact && this.position() == SliderValuePosition::Tooltip {
					paint(doc, &this, Motion::Snap);
				}
			}
			hover(doc, &this, ev.x);
		}
	});
	let this = core.clone();
	doc.on(hit, EventKind::PointerLeave, move |doc, _| {
		this.live.borrow_mut().hovered = false;
		preview(doc, &this, None);
		hide_hover(doc, &this, false);
		set_active(doc, &this);
		if this.position() == SliderValuePosition::Tooltip && this.live.borrow().drag.is_none() {
			for index in 0..this.count() {
				hide_bubble(doc, &this, index);
			}
		}
	});
	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		let this = core.clone();
		doc.on(hit, kind, move |doc, ev| release(doc, &this, ev.pointer.id));
	}
}

/// 键盘或数值编辑提交一个值:范围值不能越过另一个。
fn commit(doc: &mut Document, core: &Rc<Core>, index: usize, mut next: f64) {
	let mut values = core.live.borrow().values;
	if core.range {
		let other = values[1 - index];
		next = if index == 0 { next.min(other) } else { next.max(other) };
	}
	if next == values[index] {
		return;
	}
	values[index] = next;
	if !core.range {
		values[1] = next;
	}
	emit(doc, core, values);
	update_text(doc, core);
	let motion = if core.live.borrow().compact { Motion::Moderate } else { Motion::Fast };
	settle(doc, core, motion);
}

fn key(doc: &mut Document, core: &Rc<Core>, index: usize, ev: &mut Event) {
	let mods = ev.mods;
	if core.props.disabled || mods.primary || mods.secondary || mods.alt {
		return;
	}
	let rtl = is_rtl(doc, core.root);
	let value = core.live.borrow().values[index];
	let scale = &core.scale;
	let (direction, big) = match ev.key {
		Some(Key::Up) => (1, mods.shift),
		Some(Key::Down) => (-1, mods.shift),
		Some(Key::Right) => (if rtl { -1 } else { 1 }, mods.shift),
		Some(Key::Left) => (if rtl { 1 } else { -1 }, mods.shift),
		Some(Key::PageUp) => (1, true),
		Some(Key::PageDown) => (-1, true),
		Some(Key::Home | Key::End) => (0, false),
		_ => return,
	};
	ev.prevent();
	ev.stop();
	let next = match (ev.key, &scale.steps) {
		(Some(Key::Home), _) => scale.min,
		(Some(Key::End), _) => scale.max,
		// 自定义步值按序号走。
		(_, Some(list)) => {
			let snapped = scale.snap(value);
			let at = list.iter().position(|&item| item == snapped).unwrap_or(0) as isize;
			let jump = direction * if big { 10 } else { 1 };
			list[(at + jump).clamp(0, list.len() as isize - 1) as usize]
		},
		(_, None) => scale.snap(value + direction as f64 * if big { 10.0 } else { scale.step }),
	};
	commit(doc, core, index, next);
}

/// 点数值原地换成输入框;显示哪个由根上的 `data-editing` 决定。
fn editor_events(doc: &mut Document, core: &Rc<Core>, index: usize, number: NodeId, input: NodeId) {
	let this = core.clone();
	doc.on(number, EventKind::Click, move |doc, _| {
		if this.props.disabled {
			return;
		}
		let value = this.live.borrow().values[index].to_string();
		doc.set_input_value(input, &value);
		doc.set_attr(this.root, "data-editing", index.to_string());
		// 输入框刚从 display:none 出来,先布局才能聚焦。
		doc.rect(input);
		doc.focus(input);
		doc.select_input(input);
	});
	let this = core.clone();
	doc.on(input, EventKind::KeyDown, move |doc, ev| {
		let save = match ev.key {
			Some(Key::Enter) => true,
			Some(Key::Escape) => false,
			_ => return,
		};
		ev.prevent();
		ev.stop();
		finish(doc, &this, index, input, save);
	});
	let this = core.clone();
	doc.on(input, EventKind::FocusOut, move |doc, _| finish(doc, &this, index, input, true));
}

fn finish(doc: &mut Document, core: &Rc<Core>, index: usize, input: NodeId, save: bool) {
	if !has_attr(doc, core.root, "data-editing", &index.to_string()) {
		return;
	}
	doc.remove_attr(core.root, "data-editing");
	if !save {
		return;
	}
	let Ok(typed) = doc.input_value(input).trim().parse::<f64>() else { return };
	if !typed.is_finite() {
		return;
	}
	let next = core.scale.snap(typed.clamp(core.scale.min, core.scale.max));
	commit(doc, core, index, next);
}

