//! NumberField,行为见 `components/number-field/craft.md`。
//!
//! 外框与 Input 相同;值是 `Option<f64>`(`None` 是空字段)。输入框语义来自 `brayer::base` 的
//! `Input`,步进、草稿与格式化在这里。格式化与解析按 en-US 规则。
//!
//! ```ignore
//! let seats = NumberField::new().default_value(3.0).min(1.0).aria_label("Seats").mount(doc, parent);
//! let value = number_field::value(doc, seats);
//! ```

use std::rc::Rc;

use brayer::{
	base::Input as BaseInput,
	sheet,
	ui::{
		Document, Event, EventKind, Key, Modifiers, NodeId, PointerButton, Sheet, Tag, TimerId,
	},
};

use crate::{
	glyphs::Glyph,
	input::{decimals, round_to, step_on_grid, unique_id},
	primitives::{Highlight, press},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("number_field.css");

/// 按住步进按钮多久开始连发(ms)。
const HOLD_DELAY_MS: f64 = 400.0;
/// 连发间隔(ms)。
const HOLD_INTERVAL_MS: f64 = 60.0;
/// scrub 标签默认每多少像素走一步。
const PIXELS_PER_STEP: f32 = 4.0;

/// 数值的写法。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberFormat {
	/// 分组,最多 3 位小数。
	#[default]
	Decimal,
	/// `$24.00`。
	Usd,
	/// `25%`,值是 0.25。
	Percent,
	/// 数字、空格、单位,如 `Unit("ms")` 得 `200 ms`。
	Unit(&'static str),
}

impl NumberFormat {
	/// 格式最多显示的小数位。
	const fn places(self) -> usize {
		match self {
			Self::Decimal | Self::Unit(_) => 3,
			Self::Usd => 2,
			Self::Percent => 0,
		}
	}
}

/// [`parse_number`] 的结果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParsedNumber {
	/// 空文字。
	Empty,
	Value(f64),
	/// 读不懂。
	Invalid,
}

/// 读用户打的文字:忽略分组符、货币与单位,认 `-` 与 `−`;`percent` 时除以 100。
pub fn parse_number(text: &str, percent: bool) -> ParsedNumber {
	let text = text.trim();
	if text.is_empty() {
		return ParsedNumber::Empty;
	}
	let negative = text.contains(['-', '−']);
	let digits: String = text
		.chars()
		.filter(|c| c.is_ascii_digit() || *c == '.')
		.collect();
	match digits.parse::<f64>() {
		Ok(value) if value.is_finite() => {
			let value = if negative { -value } else { value };
			ParsedNumber::Value(if percent { value / 100.0 } else { value })
		},
		_ => ParsedNumber::Invalid,
	}
}

/// 显示用的文字;空值是空串。
pub fn format_number(value: Option<f64>, format: NumberFormat) -> String {
	let Some(value) = value else { return String::new() };
	let value = if format == NumberFormat::Percent { value * 100.0 } else { value };
	let places = format.places();
	let rounded = round_to(value.abs(), places as i32);
	let mut number = format!("{rounded:.places$}");
	if format != NumberFormat::Usd && places > 0 {
		number.truncate(number.trim_end_matches('0').trim_end_matches('.').len());
	}
	group(&mut number);
	let sign = if value < 0.0 && rounded != 0.0 { "-" } else { "" };
	match format {
		NumberFormat::Decimal => format!("{sign}{number}"),
		NumberFormat::Usd => format!("{sign}${number}"),
		NumberFormat::Percent => format!("{sign}{number}%"),
		NumberFormat::Unit(unit) => format!("{sign}{number} {unit}"),
	}
}

/// 给整数部分插入分组逗号。
fn group(number: &mut String) {
	let mut at = number.find('.').unwrap_or(number.len());
	while at > 3 {
		at -= 3;
		number.insert(at, ',');
	}
}

type OnValue = Rc<dyn Fn(&mut Document, Option<f64>)>;
type OnKey = Rc<dyn Fn(&mut Document, &mut Event)>;

#[derive(Clone, Default)]
struct Options {
	min:             Option<f64>,
	max:             Option<f64>,
	step:            Option<f64>,
	large_step:      Option<f64>,
	small_step:      Option<f64>,
	format:          NumberFormat,
	disabled:        bool,
	read_only:       bool,
	pixels_per_step: Option<f32>,
	on_value_change: Option<OnValue>,
	on_key_down:     Option<OnKey>,
}

impl Options {
	const fn locked(&self) -> bool {
		self.disabled || self.read_only
	}

	fn clamp(&self, value: f64) -> f64 {
		let value = self.max.map_or(value, |max| value.min(max));
		self.min.map_or(value, |min| value.max(min))
	}

	/// 本次步长:Shift 大步,Alt 小步,同时按取大步。
	fn amount(&self, mods: Modifiers) -> f64 {
		let base = self.step.unwrap_or(if self.format == NumberFormat::Percent {
			0.01
		} else {
			1.0
		});
		if mods.shift {
			self.large_step.unwrap_or_else(|| round_to(base * 10.0, decimals(base)))
		} else if mods.alt {
			self.small_step.unwrap_or_else(|| round_to(base / 10.0, decimals(base) + 1))
		} else {
			base
		}
	}

	/// 走一步,落到以 `min`(没有则 0)为原点的网格上;空值按 0 起步。
	fn stepped(&self, value: Option<f64>, direction: f64, amount: f64) -> f64 {
		self.clamp(step_on_grid(
			value.unwrap_or(0.0),
			direction,
			amount,
			self.min.unwrap_or(0.0),
		))
	}

	/// 这个方向的按钮是否禁用。
	fn bounded(&self, value: Option<f64>, direction: f64) -> bool {
		self.locked()
			|| value.is_some_and(|value| {
				if direction > 0.0 {
					self.max.is_some_and(|max| value >= max)
				} else {
					self.min.is_some_and(|min| value <= min)
				}
			})
	}

	/// 移动键盘:不会输负号的场景给数字键盘。
	fn input_mode(&self) -> &'static str {
		if self.min.is_none_or(|min| min < 0.0) {
			return "text";
		}
		let integer = self.step.unwrap_or(1.0).fract() == 0.0 && self.format != NumberFormat::Percent;
		if integer { "numeric" } else { "decimal" }
	}
}

/// 数字输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct NumberField {
	options:       Options,
	value:         Option<f64>,
	controlled:    bool,
	size:          Option<Size>,
	no_steppers:   bool,
	invalid:       bool,
	id:            Option<String>,
	label:         Option<String>,
	placeholder:   String,
	required:      bool,
	scrub_label:   Option<String>,
}

impl NumberField {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的值:改动先报给 [`NumberField::on_value_change`],由 [`set_value`] 接受。
	pub fn value(mut self, value: Option<f64>) -> Self {
		self.value = value;
		self.controlled = true;
		self
	}

	pub fn default_value(mut self, value: f64) -> Self {
		self.value = Some(value);
		self
	}

	pub fn min(mut self, min: f64) -> Self {
		self.options.min = Some(min);
		self
	}

	pub fn max(mut self, max: f64) -> Self {
		self.options.max = Some(max);
		self
	}

	/// 默认 1;百分比默认 0.01。
	pub fn step(mut self, step: f64) -> Self {
		self.options.step = Some(step);
		self
	}

	/// 默认 `step × 10`。
	pub fn large_step(mut self, step: f64) -> Self {
		self.options.large_step = Some(step);
		self
	}

	/// 默认 `step / 10`。
	pub fn small_step(mut self, step: f64) -> Self {
		self.options.small_step = Some(step);
		self
	}

	pub fn format(mut self, format: NumberFormat) -> Self {
		self.options.format = format;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 默认有加减按钮。
	pub fn steppers(mut self, steppers: bool) -> Self {
		self.no_steppers = !steppers;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.options.disabled = disabled;
		self
	}

	pub fn read_only(mut self, read_only: bool) -> Self {
		self.options.read_only = read_only;
		self
	}

	pub fn invalid(mut self, invalid: bool) -> Self {
		self.invalid = invalid;
		self
	}

	/// 输入框的 id。
	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = placeholder.into();
		self
	}

	pub fn required(mut self, required: bool) -> Self {
		self.required = required;
		self
	}

	/// 在输入框上方放可以横向拖动改值的标签。
	pub fn scrub_label(mut self, label: impl Into<String>) -> Self {
		self.scrub_label = Some(label.into());
		self
	}

	/// scrub 标签每拖过多少像素走一步,默认 4。
	pub fn pixels_per_step(mut self, pixels: f32) -> Self {
		self.options.pixels_per_step = Some(pixels);
		self
	}

	/// 步进、拖动或提交输入改了值时调用。
	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, Option<f64>) + 'static) -> Self {
		self.options.on_value_change = Some(Rc::new(handler));
		self
	}

	/// 先于内置按键处理执行;阻止默认行为即跳过内置处理。
	pub fn on_key_down(mut self, handler: impl Fn(&mut Document, &mut Event) + 'static) -> Self {
		self.options.on_key_down = Some(Rc::new(handler));
		self
	}

	/// 返回根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = part(doc, parent, Tag::Div, "number-field");
		doc.add_class(root, "zx-number-field");
		theme::scope_size(doc, root, self.size);
		let options = Rc::new(self.options);
		if !self.no_steppers {
			doc.set_attr(root, "data-steppers", true);
		}
		if options.disabled {
			doc.set_attr(root, "data-disabled", true);
		}
		if options.read_only {
			doc.set_attr(root, "data-readonly", true);
		}
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		let scrub = self.scrub_label.map(|text| mount_scrub(doc, root, &text, &id, &options));
		let group = part(doc, root, Tag::Div, "number-field-group");

		let mut props = BaseInput::default()
			.default_value(format_number(self.value, options.format))
			.placeholder(self.placeholder)
			.disabled(options.disabled)
			.invalid(self.invalid);
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let input = doc.mount_component::<BaseInput>(group, props);
		doc.set_attr(input, "data-part", "number-field-input");
		doc.set_attr(input, "id", id.clone());
		doc.set_attr(input, "type", "text");
		doc.set_attr(input, "role", "spinbutton");
		doc.set_attr(input, "inputmode", options.input_mode());
		doc.set_attr(input, "autocomplete", "off");
		doc.set_attr(input, "autocorrect", "off");
		doc.set_attr(input, "spellcheck", "false");
		if let Some(min) = options.min {
			doc.set_attr(input, "aria-valuemin", min.to_string());
		}
		if let Some(max) = options.max {
			doc.set_attr(input, "aria-valuemax", max.to_string());
		}
		if options.read_only {
			doc.set_attr(input, "readonly", true);
		}
		if self.required {
			doc.set_attr(input, "required", true);
		}

		let steppers = (!self.no_steppers).then(|| mount_steppers(doc, root, group, &id));
		doc.set_state(root, State {
			input,
			buttons: steppers.as_ref().map(|(buttons, _)| *buttons),
			highlight: steppers.map(|(_, highlight)| highlight),
			options,
			value: self.value,
			controlled: self.controlled,
			dirty: false,
			hold: None,
			drag: None,
		});
		refresh(doc, root);

		doc.on(input, EventKind::Input, move |doc, _| {
			if let Some(state) = doc.state_mut::<State>(root) {
				state.dirty = true;
			}
		});
		doc.on(input, EventKind::Blur, move |doc, _| commit(doc, root));
		doc.on(input, EventKind::KeyDown, move |doc, ev| key_down(doc, root, ev));
		if let Some(label) = scrub {
			listen_scrub(doc, root, label);
		}
		root
	}
}

/// 装载后仍会变的部分,挂在根上。
struct State {
	input:      NodeId,
	/// 减、加。
	buttons:    Option<[NodeId; 2]>,
	highlight:  Option<Highlight>,
	options:    Rc<Options>,
	value:      Option<f64>,
	controlled: bool,
	/// 输入框里有还没提交的文字。
	dirty:      bool,
	hold:       Option<TimerId>,
	drag:       Option<Scrub>,
}

#[derive(Clone, Copy)]
struct Scrub {
	x:       f32,
	/// 还不够一步的位移。
	rest:    f32,
	stepped: bool,
}

/// 当前的值。
pub fn value(doc: &Document, field: NodeId) -> Option<f64> {
	doc.state::<State>(field).and_then(|state| state.value)
}

/// 由程序改值,不触发 `on_value_change`。
pub fn set_value(doc: &mut Document, field: NodeId, value: Option<f64>) {
	if let Some(state) = doc.state_mut::<State>(field) {
		state.value = value;
		refresh(doc, field);
	}
}

/// 把值写进输入框(有草稿时不动)、ARIA 与按钮的禁用状态。
fn refresh(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let (input, value, dirty) = (state.input, state.value, state.dirty);
	let (options, buttons, highlight) =
		(state.options.clone(), state.buttons, state.highlight.clone());
	let text = format_number(value, options.format);
	if let Some(value) = value {
		doc.set_attr(input, "aria-valuenow", value.to_string());
		doc.set_attr(input, "aria-valuetext", text.clone());
	} else {
		doc.remove_attr(input, "aria-valuenow");
		doc.remove_attr(input, "aria-valuetext");
	}
	if !dirty && doc.input_value(input) != text {
		doc.set_input_value(input, &text);
	}
	for (button, direction) in buttons.into_iter().flatten().zip([-1.0, 1.0]) {
		let disabled = options.bounded(value, direction);
		doc.set_attr(button, "disabled", disabled);
		// 高亮不落在禁用的按钮上。
		if disabled
			&& let Some(highlight) = &highlight
			&& highlight.active() == Some(button)
		{
			highlight.clear(doc);
		}
	}
}

/// 认下一个新值:丢掉草稿,值变了才通知。
fn emit(doc: &mut Document, root: NodeId, next: Option<f64>) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	state.dirty = false;
	let changed = next != state.value;
	if changed && !state.controlled {
		state.value = next;
	}
	let handler = changed.then(|| state.options.on_value_change.clone()).flatten();
	refresh(doc, root);
	if let Some(handler) = handler {
		handler(doc, next);
	}
}

/// 草稿的值;没有草稿或读不懂时是 `None`。
fn draft(doc: &Document, state: &State) -> Option<Option<f64>> {
	if !state.dirty {
		return None;
	}
	let percent = state.options.format == NumberFormat::Percent;
	match parse_number(doc.input_value(state.input), percent) {
		ParsedNumber::Empty => Some(None),
		ParsedNumber::Value(value) => Some(Some(value)),
		ParsedNumber::Invalid => None,
	}
}

/// 提交打到一半的文字:四舍五入到格式允许的小数位,再限制到范围内。
fn commit(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	if !state.dirty {
		return;
	}
	let next = match draft(doc, state) {
		// 读不懂:回到原值。
		None => state.value,
		Some(typed) => typed.map(|value| {
			let format = state.options.format;
			let places = format.places() + if format == NumberFormat::Percent { 2 } else { 0 };
			state.options.clamp(round_to(value, places as i32))
		}),
	};
	emit(doc, root, next);
}

/// 走 `times` 步,从草稿或当前值起步;返回值有没有变。
fn step(doc: &mut Document, root: NodeId, direction: f64, mods: Modifiers, times: u32) -> bool {
	let Some(state) = doc.state::<State>(root) else { return false };
	if state.options.locked() {
		return false;
	}
	let from = draft(doc, state).unwrap_or(state.value);
	let amount = state.options.amount(mods);
	let mut next = from;
	for _ in 0..times {
		next = Some(state.options.stepped(next, direction, amount));
	}
	emit(doc, root, next);
	next != from
}

fn key_down(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(options) = doc.state::<State>(root).map(|state| state.options.clone()) else {
		return;
	};
	if let Some(handler) = &options.on_key_down {
		handler(doc, ev);
		if ev.is_prevented() {
			return;
		}
	}
	let mods = ev.mods;
	match ev.key {
		Some(key @ (Key::Up | Key::Down)) => {
			step(doc, root, if key == Key::Up { 1.0 } else { -1.0 }, mods, 1);
		},
		Some(key @ (Key::PageUp | Key::PageDown)) => {
			let direction = if key == Key::PageUp { 1.0 } else { -1.0 };
			step(doc, root, direction, Modifiers { shift: true, ..Modifiers::default() }, 1);
		},
		Some(key @ (Key::Home | Key::End)) => {
			let bound = if key == Key::Home { options.min } else { options.max };
			// 没有边界或只读时照常移动光标。
			let Some(bound) = bound.filter(|_| !options.locked()) else { return };
			emit(doc, root, Some(bound));
		},
		// 不阻止默认行为:表单继续提交。
		Some(Key::Enter) => {
			commit(doc, root);
			return;
		},
		Some(Key::Escape) => {
			// 没有草稿时放行,比如用来关闭对话框。
			let Some(state) = doc.state_mut::<State>(root).filter(|state| state.dirty) else {
				return;
			};
			state.dirty = false;
			refresh(doc, root);
		},
		_ => return,
	}
	ev.prevent();
	ev.stop();
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

fn mount_steppers(
	doc: &mut Document,
	root: NodeId,
	group: NodeId,
	input_id: &str,
) -> ([NodeId; 2], Highlight) {
	let steppers = part(doc, group, Tag::Span, "number-field-steppers");
	let highlight = Highlight::attach(doc, steppers);
	highlight.add_class(doc, "zx-number-field-highlight");
	let buttons = [
		(-1.0, "number-field-decrement", Glyph::Minus, "Decrease"),
		(1.0, "number-field-increment", Glyph::Plus, "Increase"),
	]
	.map(|(direction, name, glyph, label)| {
		let button = part(doc, steppers, Tag::Button, name);
		doc.set_attr(button, "type", "button");
		doc.set_attr(button, "tabindex", "-1");
		doc.set_attr(button, "aria-label", label);
		doc.set_attr(button, "aria-controls", input_id.to_owned());
		glyph.mount(doc, button);
		press::attach(doc, button);
		highlight.add(doc, button);
		doc.on(button, EventKind::PointerDown, move |doc, ev| {
			// 焦点留在原处。
			ev.keep_focus();
			if ev.button != PointerButton::Primary {
				return;
			}
			release(doc, root);
			step(doc, root, direction, ev.mods, 1);
			repeat(doc, root, direction, ev.mods, HOLD_DELAY_MS);
		});
		for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
			doc.on(button, kind, move |doc, _| release(doc, root));
		}
		// 鼠标点击在按下时已经走过;这里只认辅助技术与键盘的点击。
		doc.on(button, EventKind::Click, move |doc, ev| {
			if ev.clicks == 0 {
				step(doc, root, direction, ev.mods, 1);
			}
		});
		button
	});
	(buttons, highlight)
}

/// `ms` 之后走一步并继续连发,直到松开、窗口失焦或到达边界。
fn repeat(doc: &mut Document, root: NodeId, direction: f64, mods: Modifiers, ms: f64) {
	let timer = doc.after_for(root, ms, move |doc| {
		if doc.window_focused() && step(doc, root, direction, mods, 1) {
			repeat(doc, root, direction, mods, HOLD_INTERVAL_MS);
		}
	});
	if let Some(state) = doc.state_mut::<State>(root) {
		state.hold = Some(timer);
	}
}

fn release(doc: &mut Document, root: NodeId) {
	if let Some(timer) = doc.state_mut::<State>(root).and_then(|state| state.hold.take()) {
		doc.cancel_timer_for(root, timer);
	}
}

fn mount_scrub(
	doc: &mut Document,
	root: NodeId,
	text: &str,
	input_id: &str,
	options: &Options,
) -> NodeId {
	let label = part(doc, root, Tag::Label, "number-field-scrub");
	doc.set_attr(label, "for", input_id.to_owned());
	if options.locked() {
		doc.set_attr(label, "data-disabled", true);
	} else {
		// 触屏:横向滑动归标签,竖向仍滚页面。
		doc.set_attr(label, "data-gesture-drag", "x");
	}
	// 垫一份粗体文字占宽,拖动时加粗不挪动下面的字段。
	let sizer = part(doc, label, Tag::Span, "number-field-scrub-sizer");
	doc.set_attr(sizer, "aria-hidden", "true");
	doc.set_text(sizer, text);
	let visible = part(doc, label, Tag::Span, "number-field-scrub-text");
	doc.set_text(visible, text);
	label
}

fn listen_scrub(doc: &mut Document, root: NodeId, label: NodeId) {
	doc.on(label, EventKind::PointerDown, move |doc, ev| {
		let locked = doc
			.state::<State>(root)
			.is_none_or(|state| state.options.locked());
		if locked || ev.button != PointerButton::Primary {
			return;
		}
		// 按下时不聚焦:拖动不该弹键盘,单击再聚焦。
		ev.keep_focus();
		commit(doc, root);
		if let Some(state) = doc.state_mut::<State>(root) {
			state.drag = Some(Scrub { x: ev.x, rest: 0.0, stepped: false });
		}
	});
	doc.on(label, EventKind::PointerMove, move |doc, ev| {
		let Some(state) = doc.state_mut::<State>(root) else { return };
		let pixels = state.options.pixels_per_step.unwrap_or(PIXELS_PER_STEP).max(1.0);
		let Some(drag) = &mut state.drag else { return };
		drag.rest += ev.x - drag.x;
		drag.x = ev.x;
		let count = (drag.rest / pixels).trunc();
		if count == 0.0 {
			return;
		}
		drag.rest -= count * pixels;
		let first = !std::mem::replace(&mut drag.stepped, true);
		if first {
			doc.deny_click();
			doc.set_attr(label, "data-scrubbing", true);
		}
		step(doc, root, f64::from(count.signum()), ev.mods, count.abs() as u32);
	});
	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		doc.on(label, kind, move |doc, _| {
			if let Some(state) = doc.state_mut::<State>(root) {
				state.drag = None;
			}
			doc.remove_attr(label, "data-scrubbing");
		});
	}
	doc.on(label, EventKind::Click, move |doc, _| {
		if let Some(input) = doc.state::<State>(root).map(|state| state.input)
			&& doc.attr(input, "disabled").is_none()
		{
			doc.focus(input);
		}
	});
}
