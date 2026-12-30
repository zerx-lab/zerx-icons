//! ColorPicker(内嵌面板)、ColorPickerPopover(触发器 + 弹层)、ColorSwatch 与 ColorTile。
//! 手感记录见 `components/color-picker/craft.md`;颜色换算在 [`crate::color`]。
//!
//! 框架没有屏幕取色接口,所以取色器按钮不出现,右列留空。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	sheet,
	ui::{
		Document, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
	},
};

use crate::{
	color::{
		ChannelSpec, ColorFormat, ColorState, DEFAULT_COLOR, Hsva, ParsedColor, channel_text,
		channel_value, format_color, format_hex, format_hex_alpha, limit_channel, normalize_color,
		parse_color, parse_css_color, parse_hsva, parsed_color, rgb255, set_channel, to_hsva,
	},
	dropdown::{DropdownContent, DropdownMenu, DropdownTrigger, MenuItem},
	glyphs::Glyph,
	menu,
	popover::Popover,
	primitives::{Highlight, press},
	slider::{self, Slider, SliderValue},
	theme::{self, Size},
	tooltip::{Tooltip, TooltipGroup},
};

const SHEET: Sheet = sheet!("color_picker.css");

/// 数值框开始横向拖改数之前要移动的距离。
const SCRUB_START: f32 = 3.0;
/// 格式菜单与触发器同宽:面板内容区两列中的一列。
const FORMAT_MENU_WIDTH: f32 = 124.0;

/// 色板里的一项:任意 CSS 颜色,可带名称。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorSwatchItem {
	color: String,
	label: Option<String>,
}

impl ColorSwatchItem {
	pub fn new(color: impl Into<String>) -> Self {
		Self { color: color.into(), label: None }
	}

	/// 悬停气泡与读屏用的名称。
	#[must_use]
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}
}

impl From<&str> for ColorSwatchItem {
	fn from(color: &str) -> Self {
		Self::new(color)
	}
}

impl From<String> for ColorSwatchItem {
	fn from(color: String) -> Self {
		Self::new(color)
	}
}

/// 触发器上文字标签相对色块的位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerLabelPosition {
	#[default]
	Left,
	Right,
}

type OnValue = Rc<dyn Fn(&mut Document, &str, &ParsedColor)>;
type OnFormat = Rc<dyn Fn(&mut Document, ColorFormat)>;
type OnOpen = Rc<dyn Fn(&mut Document, bool)>;
type Action = Rc<dyn Fn(&mut Document)>;

#[derive(Clone, Default)]
struct Options {
	value:               Option<String>,
	default_value:       Option<String>,
	on_value_change:     Option<OnValue>,
	format:              Option<ColorFormat>,
	default_format:      ColorFormat,
	on_format_change:    Option<OnFormat>,
	swatches:            Vec<ColorSwatchItem>,
	format_open:         Option<bool>,
	default_format_open: bool,
	size:                Option<Size>,
}

/// 两种形态共有的设置。
macro_rules! color_options {
	($type:ty) => {
		impl $type {
			/// 受控颜色;之后用 [`set_value`] 改。
			pub fn value(mut self, value: impl Into<String>) -> Self {
				self.options.value = Some(value.into());
				self
			}

			/// 非受控时的初始颜色,默认 `#6B97FF`。
			pub fn default_value(mut self, value: impl Into<String>) -> Self {
				self.options.default_value = Some(value.into());
				self
			}

			/// 每次变化时给出当前格式的字符串和各格式的解析结果。
			pub fn on_value_change(
				mut self,
				handler: impl Fn(&mut Document, &str, &ParsedColor) + 'static,
			) -> Self {
				self.options.on_value_change = Some(Rc::new(handler));
				self
			}

			/// 受控格式;之后用 [`set_format`] 改。
			pub fn format(mut self, format: ColorFormat) -> Self {
				self.options.format = Some(format);
				self
			}

			pub fn default_format(mut self, format: ColorFormat) -> Self {
				self.options.default_format = format;
				self
			}

			/// 用户切换格式时调用。
			pub fn on_format_change(
				mut self,
				handler: impl Fn(&mut Document, ColorFormat) + 'static,
			) -> Self {
				self.options.on_format_change = Some(Rc::new(handler));
				self
			}

			/// 面板底部的预设色板。
			pub fn swatches(
				mut self,
				swatches: impl IntoIterator<Item = impl Into<ColorSwatchItem>>,
			) -> Self {
				self.options.swatches = swatches.into_iter().map(Into::into).collect();
				self
			}

			/// 受控的格式菜单开合,忽略用户操作。
			pub fn format_open(mut self, open: bool) -> Self {
				self.options.format_open = Some(open);
				self
			}

			/// 格式菜单初始打开,不抢页面焦点。
			pub fn default_format_open(mut self, open: bool) -> Self {
				self.options.default_format_open = open;
				self
			}

			pub fn size(mut self, size: Size) -> Self {
				self.options.size = Some(size);
				self
			}
		}
	};
}

/// 内嵌的取色面板。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ColorPicker {
	options: Options,
}

color_options!(ColorPicker);
color_options!(ColorPickerPopover);

impl ColorPicker {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let core = Core::new(self.options);
		let panel = mount_panel(doc, parent, &core);
		let level = theme::surface_of(doc, parent).max(3);
		theme::set_surface(doc, panel, level);
		doc.set_state(panel, Handle(core));
		panel
	}
}

/// 一个色块触发器,点开后弹出同一个面板。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ColorPickerPopover {
	options:        Options,
	label:          Option<String>,
	label_position: TriggerLabelPosition,
	show_value:     bool,
	on_remove:      Option<Action>,
	show_remove:    bool,
	open:           Option<bool>,
	default_open:   bool,
	on_open_change: Option<OnOpen>,
}

impl Default for ColorPickerPopover {
	fn default() -> Self {
		Self {
			options:        Options::default(),
			label:          None,
			label_position: TriggerLabelPosition::Left,
			show_value:     true,
			on_remove:      None,
			show_remove:    false,
			open:           None,
			default_open:   false,
			on_open_change: None,
		}
	}
}

impl ColorPickerPopover {
	pub fn new() -> Self {
		Self::default()
	}

	/// 色块旁的文字。
	pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into()).filter(|label: &String| !label.is_empty());
		self
	}

	pub fn trigger_label_position(mut self, position: TriggerLabelPosition) -> Self {
		self.label_position = position;
		self
	}

	/// 色块旁的 6 位 hex,默认显示。
	pub fn trigger_show_value(mut self, show: bool) -> Self {
		self.show_value = show;
		self
	}

	/// 触发器里加一个移除按钮,点它不打开面板。
	pub fn trigger_show_remove(mut self, show: bool) -> Self {
		self.show_remove = show;
		self
	}

	pub fn on_trigger_remove(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_remove = Some(Rc::new(handler));
		self
	}

	/// 受控开合:按触发器只经 `on_open_change` 上报,之后用 [`set_open`] 改。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = open;
		self
	}

	pub fn on_open_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let core = Core::new(self.options.clone());
		let root = element(doc, parent, Tag::Div, "zx-color-popover-root");
		let field = self.show_remove.then(|| {
			let field = element(doc, root, Tag::Div, "zx-color-field");
			theme::scope_size(doc, field, self.options.size);
			field
		});

		let trigger = element(doc, field.unwrap_or(root), Tag::Button, "zx-color-trigger");
		doc.set_attr(trigger, "type", "button");
		doc.set_attr(trigger, "data-part", "trigger");
		doc.set_attr(trigger, "aria-haspopup", "dialog");
		doc.set_attr(trigger, "aria-expanded", "false");
		theme::scope_size(doc, trigger, self.options.size);
		let label = |doc: &mut Document| {
			if let Some(text) = &self.label {
				let node = part(doc, trigger, Tag::Span, "label");
				doc.set_text(node, text);
			}
		};
		if self.label_position == TriggerLabelPosition::Left {
			label(doc);
		}
		let tile = element(doc, trigger, Tag::Span, "zx-color-tile");
		doc.set_attr(tile, "aria-hidden", "true");
		let hex = self.show_value.then(|| part(doc, trigger, Tag::Span, "hex"));
		if self.label_position == TriggerLabelPosition::Right {
			label(doc);
		}

		let remove = field.map(|field| {
			let remove = part(doc, field, Tag::Button, "remove");
			doc.set_attr(remove, "type", "button");
			doc.set_attr(remove, "aria-label", "Remove color");
			Glyph::Close.mount(doc, remove);
			let highlight = Highlight::attach(doc, field);
			highlight.add(doc, trigger);
			highlight.add(doc, remove);
			remove
		});
		if let (Some(remove), Some(handler)) = (remove, self.on_remove) {
			doc.on(remove, EventKind::Click, move |doc, _| handler(doc));
		}

		let anchor = field.unwrap_or(trigger);
		let weak = Rc::downgrade(&core);
		let popover = Popover::mount(doc, root, anchor, "zx-color-popover", move |doc| {
			if let Some(core) = weak.upgrade() {
				request_open(doc, &core, false);
			}
		});
		theme::scope_size(doc, popover.panel, self.options.size);
		let panel = mount_panel(doc, popover.panel, &core);
		doc.set_attr(panel, "data-popover", true);
		let square = core.square.get();
		*core.pop.borrow_mut() = Some(Pop {
			popover,
			trigger,
			square,
			tile,
			hex,
			controlled: self.open.is_some(),
			on_open_change: self.on_open_change,
		});
		refresh(doc, &core);
		let weak = Rc::downgrade(&core);
		doc.on(trigger, EventKind::Click, move |doc, _| {
			if let Some(core) = weak.upgrade() {
				let open = is_core_open(&core);
				request_open(doc, &core, !open);
			}
		});
		doc.set_state(root, Handle(core.clone()));
		if self.open.unwrap_or(self.default_open) {
			// 定位要等触发器排好版。
			doc.after_layout(root, move |doc| apply_open(doc, &core, true));
		}
		root
	}
}

/// 颜色与同步状态。
#[derive(Clone, Debug)]
struct Model {
	state:   ColorState,
	/// 使用者给的最后一个受控值。
	seen:    Option<String>,
	/// 面板自己刚发出的字符串,回传时不重新解析。
	emitted: Option<String>,
}

struct Field {
	input: NodeId,
	/// `None` 是 HEX 文本框。
	spec:  Option<ChannelSpec>,
	dirty: Cell<bool>,
}

#[derive(Clone, Copy)]
struct Scrub {
	pointer:   u32,
	input:     NodeId,
	x:         f32,
	total:     f32,
	/// 还不够一个像素的位移。
	carry:     f32,
	raw:       f64,
	scrubbing: bool,
}

struct Pop {
	popover:        Rc<Popover>,
	trigger:        NodeId,
	square:         NodeId,
	tile:           NodeId,
	hex:            Option<NodeId>,
	controlled:     bool,
	on_open_change: Option<OnOpen>,
}

struct Core {
	model:      RefCell<Model>,
	format:     Cell<ColorFormat>,
	options:    Options,
	root:       Cell<NodeId>,
	square:     Cell<NodeId>,
	ghost:      Cell<NodeId>,
	sliders:    Cell<Option<[NodeId; 2]>>,
	format_text: Cell<NodeId>,
	row:        Cell<NodeId>,
	fields_box: Cell<NodeId>,
	fields:     RefCell<Vec<Rc<Field>>>,
	swatches:   RefCell<Vec<NodeId>>,
	drag:       Cell<Option<u32>>,
	scrub:      Cell<Option<Scrub>>,
	pop:        RefCell<Option<Pop>>,
}

impl Core {
	fn new(options: Options) -> Rc<Self> {
		let initial = options.value.as_deref().or(options.default_value.as_deref());
		let color = parse_hsva(initial.unwrap_or(DEFAULT_COLOR), 0.0)
			.or_else(|| parse_hsva("#FF0000", 0.0))
			.unwrap_or(Hsva { h: 0.0, s: 1.0, v: 1.0, a: 1.0 });
		let model = Model {
			state:   ColorState { color, ok_hue: None },
			seen:    options.value.clone(),
			emitted: None,
		};
		let none = NodeId::default();
		Rc::new(Self {
			model: RefCell::new(model),
			format: Cell::new(options.format.unwrap_or(options.default_format)),
			options,
			root: Cell::new(none),
			square: Cell::new(none),
			ghost: Cell::new(none),
			sliders: Cell::new(None),
			format_text: Cell::new(none),
			row: Cell::new(none),
			fields_box: Cell::new(none),
			fields: RefCell::default(),
			swatches: RefCell::default(),
			drag: Cell::new(None),
			scrub: Cell::new(None),
			pop: RefCell::new(None),
		})
	}

	fn state(&self) -> ColorState {
		self.model.borrow().state
	}
}

struct Handle(Rc<Core>);

fn core_of(doc: &Document, picker: NodeId) -> Option<Rc<Core>> {
	doc.state::<Handle>(picker).map(|handle| handle.0.clone())
}

/// 当前颜色在当前格式下的字符串。
pub fn value_of(doc: &Document, picker: NodeId) -> String {
	core_of(doc, picker).map_or_else(String::new, |core| {
		let state = core.state();
		format_color(state.color, core.format.get(), state.ok_hue)
	})
}

/// 受控改值,不触发回调;解析不了的值忽略,自己刚发出的字符串不重新解析。
pub fn set_value(doc: &mut Document, picker: NodeId, value: &str) {
	let Some(core) = core_of(doc, picker) else { return };
	{
		let mut model = core.model.borrow_mut();
		if model.seen.as_deref() == Some(value) {
			return;
		}
		model.seen = Some(value.to_owned());
		if model.emitted.as_deref() != Some(value)
			&& let Some(color) = parse_hsva(value, model.state.color.h)
		{
			model.state = ColorState { color, ok_hue: None };
			model.emitted = None;
		}
	}
	refresh(doc, &core);
}

/// 受控改格式,不触发回调。
pub fn set_format(doc: &mut Document, picker: NodeId, format: ColorFormat) {
	if let Some(core) = core_of(doc, picker) {
		apply_format(doc, &core, format);
	}
}

/// 打开或关闭弹出形态的面板,不触发 `on_open_change`。
pub fn set_open(doc: &mut Document, picker: NodeId, open: bool) {
	if let Some(core) = core_of(doc, picker) {
		apply_open(doc, &core, open);
	}
}

/// 弹出形态的面板是否打开。
pub fn is_open(doc: &Document, picker: NodeId) -> bool {
	core_of(doc, picker).is_some_and(|core| is_core_open(&core))
}

fn is_core_open(core: &Core) -> bool {
	core.pop.borrow().as_ref().is_some_and(|pop| pop.popover.is_open())
}

fn request_open(doc: &mut Document, core: &Rc<Core>, open: bool) {
	let (controlled, handler) = match core.pop.borrow().as_ref() {
		Some(pop) if pop.popover.is_open() != open => (pop.controlled, pop.on_open_change.clone()),
		_ => return,
	};
	if !controlled {
		apply_open(doc, core, open);
	}
	if let Some(handler) = handler {
		handler(doc, open);
	}
}

fn apply_open(doc: &mut Document, core: &Rc<Core>, open: bool) {
	let Some((popover, trigger, square)) =
		core.pop.borrow().as_ref().map(|p| (p.popover.clone(), p.trigger, p.square))
	else {
		return;
	};
	if popover.is_open() == open {
		return;
	}
	doc.set_attr(trigger, "aria-expanded", if open { "true" } else { "false" });
	if open {
		doc.set_attr(trigger, "data-open", true);
		popover.open(doc);
		doc.focus(square);
	} else {
		doc.remove_attr(trigger, "data-open");
		popover.close(doc, Some(trigger));
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

fn mount_panel(doc: &mut Document, parent: NodeId, core: &Rc<Core>) -> NodeId {
	let root = element(doc, parent, Tag::Div, "zx-color-picker");
	theme::scope_size(doc, root, core.options.size);
	core.root.set(root);

	let square = part(doc, root, Tag::Div, "square");
	doc.set_attr(square, "role", "application");
	doc.set_attr(square, "tabindex", "0");
	doc.set_attr(square, "aria-label", "Saturation and brightness");
	let thumb = part(doc, square, Tag::Span, "thumb");
	doc.set_attr(thumb, "aria-hidden", "true");
	let ghost = part(doc, square, Tag::Span, "ghost");
	doc.set_attr(ghost, "aria-hidden", "true");
	core.square.set(square);
	core.ghost.set(ghost);
	listen_square(doc, core, square);

	let state = core.state();
	let weak = Rc::downgrade(core);
	let hue = Slider::new()
		.label("Hue")
		.size(Size::Compact)
		.min(0.0)
		.max(360.0)
		.step(1.0)
		.hide_fill(true)
		.value(state.color.h.round())
		.track_background("var(--zx-color-hue-track)")
		.thumb_color("hsl(var(--zx-color-hue) 100% 50%)")
		.thumb_border_color("rgb(255 255 255 / 0.9)")
		.on_change(move |doc, next| {
			if let (Some(core), SliderValue::Single(h)) = (weak.upgrade(), next) {
				let color = Hsva { h, ..core.state().color };
				change(doc, &core, ColorState { color, ok_hue: None });
			}
		})
		.mount(doc, root);
	doc.set_attr(hue, "data-part", "hue");
	let weak = Rc::downgrade(core);
	let alpha = Slider::new()
		.label("Alpha")
		.size(Size::Compact)
		.min(0.0)
		.max(100.0)
		.step(1.0)
		.hide_fill(true)
		.value((state.color.a * 100.0).round())
		.track_background("var(--zx-color-alpha-track)")
		.thumb_color("rgb(var(--zx-color-rgb))")
		.thumb_border_color("rgb(255 255 255 / 0.9)")
		.on_change(move |doc, next| {
			if let (Some(core), SliderValue::Single(a)) = (weak.upgrade(), next) {
				let ColorState { color, ok_hue } = core.state();
				let color = Hsva { a: a / 100.0, ..color };
				change(doc, &core, ColorState { color, ok_hue });
			}
		})
		.mount(doc, root);
	doc.set_attr(alpha, "data-part", "alpha");
	core.sliders.set(Some([hue, alpha]));

	mount_format(doc, root, core);

	let fields = part(doc, root, Tag::Div, "fields");
	core.fields_box.set(fields);
	mount_fields(doc, core);

	if !core.options.swatches.is_empty() {
		mount_swatches(doc, root, core);
	}
	refresh(doc, core);
	root
}

/* ── 色彩方块 ── */

fn listen_square(doc: &mut Document, core: &Rc<Core>, square: NodeId) {
	let weak = Rc::downgrade(core);
	doc.on(square, EventKind::PointerDown, move |doc, ev| {
		let Some(core) = weak.upgrade() else { return };
		if ev.button != PointerButton::Primary {
			return;
		}
		ev.prevent();
		core.drag.set(Some(ev.pointer.id));
		doc.set_pointer_capture(square);
		doc.focus(square);
		doc.set_attr(square, "data-pointer", true);
		doc.remove_attr(core.ghost.get(), "data-shown");
		pick_point(doc, &core, ev);
	});
	let weak = Rc::downgrade(core);
	doc.on(square, EventKind::PointerMove, move |doc, ev| {
		let Some(core) = weak.upgrade() else { return };
		if core.drag.get() == Some(ev.pointer.id) {
			pick_point(doc, &core, ev);
		} else if ev.pointer.kind != PointerType::Touch {
			let (x, y) = point_in(doc, square, ev);
			let ghost = core.ghost.get();
			let mut style = doc.style(ghost);
			style.var("--zx-ghost-x", &x.to_string());
			style.var("--zx-ghost-y", &y.to_string());
			doc.set_attr(ghost, "data-shown", true);
		}
	});
	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		let weak = Rc::downgrade(core);
		doc.on(square, kind, move |_, ev| {
			if let Some(core) = weak.upgrade()
				&& core.drag.get() == Some(ev.pointer.id)
			{
				core.drag.set(None);
			}
		});
	}
	let weak = Rc::downgrade(core);
	doc.on(square, EventKind::PointerLeave, move |doc, _| {
		if let Some(core) = weak.upgrade() {
			doc.remove_attr(core.ghost.get(), "data-shown");
		}
	});
	let weak = Rc::downgrade(core);
	doc.on(square, EventKind::KeyDown, move |doc, ev| {
		let Some(core) = weak.upgrade() else { return };
		let step = if ev.mods.shift { 0.1 } else { 0.01 };
		let ColorState { mut color, ok_hue } = core.state();
		match ev.key {
			Some(Key::Left) => color.s -= step,
			Some(Key::Right) => color.s += step,
			Some(Key::Up) => color.v += step,
			Some(Key::Down) => color.v -= step,
			_ => return,
		}
		ev.prevent();
		doc.remove_attr(square, "data-pointer");
		color.s = color.s.clamp(0.0, 1.0);
		color.v = color.v.clamp(0.0, 1.0);
		change(doc, &core, ColorState { color, ok_hue });
	});
	doc.on(square, EventKind::Blur, move |doc, _| doc.remove_attr(square, "data-pointer"));
}

/// 指针在方块里的位置,夹到 0–1。
fn point_in(doc: &mut Document, square: NodeId, ev: &Event) -> (f64, f64) {
	let rect = doc.rect_now(square).raw();
	let unit = |at: f32, start: f32, size: f32| f64::from((at - start) / size.max(1.0)).clamp(0.0, 1.0);
	(unit(ev.x, rect.x, rect.w), unit(ev.y, rect.y, rect.h))
}

fn pick_point(doc: &mut Document, core: &Rc<Core>, ev: &Event) {
	let (x, y) = point_in(doc, core.square.get(), ev);
	let ColorState { color, ok_hue } = core.state();
	let color = Hsva { s: x, v: 1.0 - y, ..color };
	change(doc, core, ColorState { color, ok_hue });
}

/* ── 状态 ── */

/// 用户改了颜色:按当前格式上报。
fn change(doc: &mut Document, core: &Rc<Core>, next: ColorState) {
	let value = format_color(next.color, core.format.get(), next.ok_hue);
	{
		let mut model = core.model.borrow_mut();
		model.state = next;
		model.emitted = Some(value.clone());
	}
	refresh(doc, core);
	if let Some(handler) = &core.options.on_value_change {
		handler(doc, &value, &parsed_color(next.color, next.ok_hue));
	}
}

/// 整色写入(色板):灰阶保留当前色相。
fn pick(doc: &mut Document, core: &Rc<Core>, input: &str) {
	let Some(mut parsed) = parse_css_color(input) else { return };
	parsed.hue = None;
	let color = to_hsva(parsed, core.state().color.h);
	change(doc, core, ColorState { color, ok_hue: None });
}

/// 把当前颜色写进方块、滑轨、字段、色板与触发器。
fn refresh(doc: &mut Document, core: &Rc<Core>) {
	let state = core.state();
	let color = state.color;
	let (r, g, b) = rgb255(color);
	let root = core.root.get();
	{
		let mut style = doc.style(root);
		style.var("--zx-color-hue", &color.h.to_string());
		style.var("--zx-color-s", &color.s.to_string());
		style.var("--zx-color-v", &color.v.to_string());
		style.var("--zx-color-rgb", &format!("{r} {g} {b}"));
	}
	if let Some([hue, alpha]) = core.sliders.get() {
		slider::set_value(doc, hue, color.h.round());
		slider::set_value(doc, alpha, (color.a * 100.0).round());
	}
	let fields: Vec<_> = core.fields.borrow().clone();
	for field in fields {
		if field.dirty.get() {
			continue;
		}
		let text = field_text(state, field.spec);
		if doc.input_value(field.input) != text {
			doc.set_input_value(field.input, &text);
		}
	}
	let swatches = core.swatches.borrow().clone();
	if !swatches.is_empty() {
		let current = format_hex_alpha(color, true);
		for (cell, item) in swatches.into_iter().zip(&core.options.swatches) {
			let selected = normalize_color(&item.color).is_some_and(|hex| hex == current);
			if selected {
				doc.set_attr(cell, "data-active", true);
			} else {
				doc.remove_attr(cell, "data-active");
			}
			doc.set_attr(cell, "aria-pressed", if selected { "true" } else { "false" });
		}
	}
	let Some((tile, hex)) = core.pop.borrow().as_ref().map(|pop| (pop.tile, pop.hex)) else {
		return;
	};
	doc.style(tile).var("--zx-swatch", &format_hex(color));
	if let Some(hex) = hex {
		// 解析不了的受控值原样显示。
		let raw = core.model.borrow().seen.clone().filter(|raw| parse_color(raw).is_none());
		let text = raw.unwrap_or_else(|| format_hex_alpha(color, false)[1..].to_uppercase());
		doc.set_text(hex, &text);
	}
}

fn field_text(state: ColorState, spec: Option<ChannelSpec>) -> String {
	match spec {
		None => format_hex(state.color)[1..].to_uppercase(),
		Some(spec) => {
			let mut text = channel_text(channel_value(state, spec.channel), spec);
			if spec.channel == crate::color::Channel::A {
				text.push('%');
			}
			text
		},
	}
}

/* ── 格式 ── */

fn mount_format(doc: &mut Document, root: NodeId, core: &Rc<Core>) {
	let row = part(doc, root, Tag::Div, "row");
	core.row.set(row);
	let menu = DropdownMenu::new();
	let menu = match core.options.format_open {
		Some(open) => menu.open(open),
		None => menu,
	};
	let menu = menu.mount(doc, row);
	let button = part(doc, menu, Tag::Button, "format");
	doc.set_attr(button, "type", "button");
	doc.set_attr(button, "aria-label", "Color format");
	let text = doc.create(Tag::Span);
	doc.append(button, text);
	doc.set_text(text, core.format.get().label());
	core.format_text.set(text);
	Glyph::ChevronDown.mount(doc, button);
	DropdownTrigger::new().attach(doc, button);

	let weak = Rc::downgrade(core);
	let content = DropdownContent::new(move |rows| {
		let Some(core) = weak.upgrade() else { return };
		let current = core.format.get();
		for format in ColorFormat::ALL {
			let weak = Rc::downgrade(&core);
			rows.add(
				MenuItem::new(format.label())
					.value(format.as_str())
					.checked(format == current)
					.on_select(move |doc| {
						if let Some(core) = weak.upgrade() {
							select_format(doc, &core, format);
						}
					}),
			);
		}
	})
	.width(FORMAT_MENU_WIDTH)
	.mount(doc, menu);
	doc.add_class(content, "zx-color-format-menu");
	if core.options.default_format_open && core.options.format_open.is_none() {
		doc.after_layout(menu, move |doc| menu::open_quietly(doc, menu));
	}
}

/// 用户选了格式:非受控时切换,再按新格式上报一次颜色。
fn select_format(doc: &mut Document, core: &Rc<Core>, format: ColorFormat) {
	if core.options.format.is_none() {
		apply_format(doc, core, format);
	}
	if let Some(handler) = &core.options.on_format_change {
		handler(doc, format);
	}
	let state = core.state();
	let value = format_color(state.color, format, state.ok_hue);
	core.model.borrow_mut().emitted = Some(value.clone());
	if let Some(handler) = &core.options.on_value_change {
		handler(doc, &value, &parsed_color(state.color, state.ok_hue));
	}
}

fn apply_format(doc: &mut Document, core: &Rc<Core>, format: ColorFormat) {
	if core.format.replace(format) == format {
		return;
	}
	doc.set_text(core.format_text.get(), format.label());
	mount_fields(doc, core);
	refresh(doc, core);
}

/* ── 通道输入 ── */

fn mount_fields(doc: &mut Document, core: &Rc<Core>) {
	let boxed = core.fields_box.get();
	for child in doc.children(boxed).to_vec() {
		doc.remove(child);
	}
	core.fields.borrow_mut().clear();
	core.scrub.set(None);
	let format = core.format.get();
	doc.set_attr(boxed, "data-format", format.as_str());
	let group = TooltipGroup::new().delay_duration(300.0).mount(doc, boxed);

	if format == ColorFormat::Hex {
		let label = part(doc, group, Tag::Label, "hex");
		let sign = doc.create(Tag::Span);
		doc.set_attr(sign, "aria-hidden", "true");
		doc.append(label, sign);
		doc.set_text(sign, "#");
		let field = mount_field(doc, core, label, "Hex", None);
		doc.on(label, EventKind::Click, move |doc, ev| {
			if ev.target != field {
				doc.focus(field);
			}
		});
		Tooltip::new("Hex").attach(doc, label);
	}
	for spec in format.channels() {
		let label = part(doc, group, Tag::Label, "channel");
		mount_field(doc, core, label, spec.label, Some(*spec));
		Tooltip::new(spec.label).attach(doc, label);
	}
}

fn mount_field(
	doc: &mut Document,
	core: &Rc<Core>,
	label: NodeId,
	name: &str,
	spec: Option<ChannelSpec>,
) -> NodeId {
	let input = part(doc, label, Tag::Input, "input");
	doc.set_attr(input, "type", "text");
	doc.set_attr(input, "autocomplete", "off");
	doc.set_attr(input, "spellcheck", "false");
	doc.set_attr(input, "aria-label", name.to_owned());
	if spec.is_some() {
		doc.set_attr(input, "inputmode", "decimal");
	}
	let field = Rc::new(Field { input, spec, dirty: Cell::new(false) });
	core.fields.borrow_mut().push(field.clone());

	let this = field.clone();
	doc.on(input, EventKind::Input, move |_, _| this.dirty.set(true));
	doc.on(input, EventKind::Focus, move |doc, _| doc.select_input(input));
	let (weak, this) = (Rc::downgrade(core), field.clone());
	doc.on(input, EventKind::Blur, move |doc, _| {
		if let Some(core) = weak.upgrade() {
			commit(doc, &core, &this);
		}
	});
	let (weak, this) = (Rc::downgrade(core), field.clone());
	doc.on(input, EventKind::KeyDown, move |doc, ev| {
		if let Some(core) = weak.upgrade() {
			field_key(doc, &core, &this, ev);
		}
	});
	if spec.is_some() {
		listen_scrub(doc, core, &field);
	}
	input
}

/// 提交打到一半的文字;读不懂就丢弃、还原显示。
fn commit(doc: &mut Document, core: &Rc<Core>, field: &Rc<Field>) {
	if !field.dirty.replace(false) {
		return;
	}
	let text = doc.input_value(field.input).to_owned();
	match field.spec {
		None => {
			let hex = text.trim();
			let digits = hex.strip_prefix('#').unwrap_or(hex);
			if matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
				pick(doc, core, &format!("#{digits}"));
			}
		},
		Some(spec) => {
			if let Some(number) = leading_number(&text) {
				let next = set_channel(core.state(), spec, limit_channel(number, spec));
				change(doc, core, next);
			}
		},
	}
	show(doc, core, field);
}

fn show(doc: &mut Document, core: &Core, field: &Field) {
	field.dirty.set(false);
	let text = field_text(core.state(), field.spec);
	doc.set_input_value(field.input, &text);
}

/// 开头能读成数的那一段,`50%` 读作 50。
fn leading_number(text: &str) -> Option<f64> {
	let text = text.trim_start();
	let end = text
		.char_indices()
		.take_while(|&(at, c)| c.is_ascii_digit() || c == '.' || (at == 0 && matches!(c, '-' | '+')))
		.map(|(at, c)| at + c.len_utf8())
		.last()?;
	text[..end].parse().ok()
}

/// 直接写一个通道值(方向键、拖动):不经过草稿。
fn apply_channel(doc: &mut Document, core: &Rc<Core>, field: &Rc<Field>, value: f64) {
	let Some(spec) = field.spec else { return };
	field.dirty.set(false);
	let next = set_channel(core.state(), spec, limit_channel(value, spec));
	change(doc, core, next);
}

fn field_key(doc: &mut Document, core: &Rc<Core>, field: &Rc<Field>, ev: &mut Event) {
	let input = field.input;
	match (ev.key, field.spec) {
		(Some(key @ (Key::Up | Key::Down)), Some(spec)) => {
			ev.prevent();
			let step = if ev.mods.shift { spec.big } else { spec.step };
			let drafted =
				field.dirty.get().then(|| leading_number(doc.input_value(input))).flatten();
			let current = drafted.unwrap_or_else(|| channel_value(core.state(), spec.channel));
			apply_channel(doc, core, field, current + if key == Key::Up { step } else { -step });
			doc.select_input(input);
		},
		(Some(key @ (Key::Home | Key::End)), Some(spec)) if !spec.wrap => {
			ev.prevent();
			apply_channel(doc, core, field, if key == Key::Home { 0.0 } else { spec.max });
		},
		(Some(Key::Enter), _) => {
			ev.prevent();
			commit(doc, core, field);
			doc.select_input(input);
		},
		(Some(Key::Escape), _) => {
			// 丢弃草稿;不传给外层弹层。
			ev.prevent();
			ev.stop();
			show(doc, core, field);
			doc.blur();
		},
		_ => {},
	}
}

/// 静止时按住横向拖改数,不拖就松开进入编辑。
fn listen_scrub(doc: &mut Document, core: &Rc<Core>, field: &Rc<Field>) {
	let input = field.input;
	let (weak, this) = (Rc::downgrade(core), field.clone());
	doc.on(input, EventKind::PointerDown, move |doc, ev| {
		let (Some(core), Some(spec)) = (weak.upgrade(), this.spec) else { return };
		// 已经在编辑:让输入框定位插入点。
		if ev.button != PointerButton::Primary || doc.focused() == Some(input) {
			return;
		}
		ev.prevent();
		doc.set_pointer_capture(input);
		core.scrub.set(Some(Scrub {
			pointer: ev.pointer.id,
			input,
			x: ev.x,
			total: 0.0,
			carry: 0.0,
			raw: channel_value(core.state(), spec.channel),
			scrubbing: false,
		}));
	});
	let (weak, this) = (Rc::downgrade(core), field.clone());
	doc.on(input, EventKind::PointerMove, move |doc, ev| {
		let (Some(core), Some(spec)) = (weak.upgrade(), this.spec) else { return };
		let Some(mut scrub) =
			core.scrub.get().filter(|s| s.input == input && s.pointer == ev.pointer.id)
		else {
			return;
		};
		let delta = ev.x - scrub.x;
		scrub.x = ev.x;
		scrub.total += delta;
		if !scrub.scrubbing {
			if scrub.total.abs() < SCRUB_START {
				core.scrub.set(Some(scrub));
				return;
			}
			scrub.scrubbing = true;
			doc.set_attr(input, "data-scrubbing", true);
		}
		scrub.carry += delta;
		let pixels = scrub.carry.trunc();
		scrub.carry -= pixels;
		scrub.raw += f64::from(pixels) * if ev.mods.shift { spec.big } else { spec.step };
		if !spec.wrap {
			scrub.raw = scrub.raw.clamp(0.0, spec.max);
		}
		core.scrub.set(Some(scrub));
		apply_channel(doc, &core, &this, scrub.raw);
	});
	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		let weak = Rc::downgrade(core);
		doc.on(input, kind, move |doc, ev| {
			let Some(core) = weak.upgrade() else { return };
			let Some(scrub) =
				core.scrub.get().filter(|s| s.input == input && s.pointer == ev.pointer.id)
			else {
				return;
			};
			core.scrub.set(None);
			doc.remove_attr(input, "data-scrubbing");
			if !scrub.scrubbing {
				doc.focus(input);
				doc.select_input(input);
			}
		});
	}
}

/* ── 色板 ── */

fn mount_swatches(doc: &mut Document, root: NodeId, core: &Rc<Core>) {
	let grid = part(doc, root, Tag::Div, "swatches");
	let highlight = Highlight::attach(doc, grid);
	let group = TooltipGroup::new().delay_duration(300.0).mount(doc, grid);
	let cells = core
		.options
		.swatches
		.iter()
		.map(|item| {
			let cell = part(doc, group, Tag::Button, "swatch");
			doc.set_attr(cell, "type", "button");
			let name = item
				.label
				.clone()
				.unwrap_or_else(|| format!("Select color {}", item.color));
			doc.set_attr(cell, "aria-label", name);
			let chip = part(doc, cell, Tag::Span, "chip");
			// 省略 `#` 的 hex 不是合法 CSS,归一后再画。
			let paint = normalize_color(&item.color).unwrap_or_else(|| item.color.clone());
			doc.style(chip).var("--zx-swatch", &paint);
			highlight.add(doc, cell);
			press::attach(doc, cell);
			let weak = Rc::downgrade(core);
			let color = item.color.clone();
			doc.on(cell, EventKind::Click, move |doc, _| {
				if let Some(core) = weak.upgrade() {
					pick(doc, &core, &color);
				}
			});
			if let Some(label) = &item.label {
				Tooltip::new(label.clone()).side_offset(2.0).attach(doc, cell);
			}
			cell
		})
		.collect();
	*core.swatches.borrow_mut() = cells;
}

/* ── 独立色块 ── */

/// 可点击的色块。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ColorSwatch {
	color:    String,
	size:     f32,
	selected: bool,
	on_click: Option<Action>,
}

impl ColorSwatch {
	pub fn new(color: impl Into<String>) -> Self {
		Self { color: color.into(), size: 28.0, selected: false, on_click: None }
	}

	/// 边长(px),默认 28。
	pub fn size(mut self, size: f32) -> Self {
		self.size = size;
		self
	}

	/// 在 2px 间隙外画强调色圆环。
	pub fn selected(mut self, selected: bool) -> Self {
		self.selected = selected;
		self
	}

	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = element(doc, parent, Tag::Button, "zx-color-swatch");
		doc.set_attr(node, "type", "button");
		doc.set_attr(node, "aria-label", format!("Select color {}", self.color));
		paint(doc, node, &self.color, self.size);
		set_selected(doc, node, self.selected);
		if let Some(handler) = self.on_click {
			doc.on(node, EventKind::Click, move |doc, _| handler(doc));
		}
		node
	}
}

/// 改一个 [`ColorSwatch`] 的选中状态。
pub fn set_selected(doc: &mut Document, swatch: NodeId, selected: bool) {
	if selected {
		doc.set_attr(swatch, "data-selected", true);
	} else {
		doc.remove_attr(swatch, "data-selected");
	}
	doc.set_attr(swatch, "aria-pressed", if selected { "true" } else { "false" });
}

/// 只展示的色块。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ColorTile {
	color: String,
	size:  f32,
}

impl ColorTile {
	pub fn new(color: impl Into<String>) -> Self {
		Self { color: color.into(), size: 24.0 }
	}

	/// 边长(px),默认 24。
	pub fn size(mut self, size: f32) -> Self {
		self.size = size;
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = element(doc, parent, Tag::Span, "zx-color-tile");
		doc.set_attr(node, "aria-hidden", "true");
		paint(doc, node, &self.color, self.size);
		node
	}
}

fn paint(doc: &mut Document, node: NodeId, color: &str, size: f32) {
	let size = format!("{size}px");
	let mut style = doc.style(node);
	style.var("--zx-swatch", color);
	style.var("--zx-swatch-size", &size);
}
