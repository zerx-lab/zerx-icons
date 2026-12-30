//! Input,行为见 `components/input/craft.md`。
//!
//! 文本编辑(输入法、选区、剪贴板、撤销)全部来自框架的原生输入框,语义来自 `brayer::base` 的
//! `Input`。[`Input::mount`] 返回 `<input>` 本身(`type="file"` 时是代替它的按钮),调用方的类名、
//! 样式与属性写在它上面。
//!
//! ```ignore
//! let email = Input::new().input_type(InputType::Email).aria_label("Email").mount(doc, parent);
//! let value = doc.input_value(email);
//! ```

use std::rc::Rc;

use brayer::{
	base::Input as BaseInput,
	sheet,
	ui::{Document, EventKind, Key, Modifiers, NodeId, Sheet, Tag, input::FieldIdentity},
};

use crate::{
	glyphs::Glyph,
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("input.css");

const NO_FILE: &str = "No file chosen";

/// 输入类型。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputType {
	#[default]
	Text,
	Email,
	Password,
	Number,
	/// 框架没有文件对话框:显示成按钮,由应用在 [`Input::on_browse`] 里选文件,再调
	/// [`set_file`]。
	File,
}

impl InputType {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Text => "text",
			Self::Email => "email",
			Self::Password => "password",
			Self::Number => "number",
			Self::File => "file",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"text" => Some(Self::Text),
			"email" => Some(Self::Email),
			"password" => Some(Self::Password),
			"number" => Some(Self::Number),
			"file" => Some(Self::File),
			_ => None,
		}
	}
}

type OnValue = Rc<dyn Fn(&mut Document, &str)>;
type OnBrowse = Rc<dyn Fn(&mut Document, NodeId)>;

/// 单行输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Input {
	kind:            InputType,
	size:            Option<Size>,
	id:              Option<String>,
	value:           Option<String>,
	default_value:   String,
	placeholder:     String,
	label:           Option<String>,
	invalid:         bool,
	disabled:        bool,
	read_only:       bool,
	min:             Option<f64>,
	max:             Option<f64>,
	step:            Option<f64>,
	any_step:        bool,
	on_value_change: Option<OnValue>,
	on_browse:       Option<OnBrowse>,
}

impl Input {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn input_type(mut self, kind: InputType) -> Self {
		self.kind = kind;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	/// 受控的值:每次编辑后回到它,由 [`Input::on_value_change`] 里的 [`set_value`] 接受改动。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = placeholder.into();
		self
	}

	/// 可访问名称,没有可见标签时用。
	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn invalid(mut self, invalid: bool) -> Self {
		self.invalid = invalid;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn read_only(mut self, read_only: bool) -> Self {
		self.read_only = read_only;
		self
	}

	/// 只对 `number` 有效。
	pub fn min(mut self, min: f64) -> Self {
		self.min = Some(min);
		self
	}

	/// 只对 `number` 有效。
	pub fn max(mut self, max: f64) -> Self {
		self.max = Some(max);
		self
	}

	/// 只对 `number` 有效,默认 1。
	pub fn step(mut self, step: f64) -> Self {
		self.step = Some(step);
		self
	}

	/// 同原生的 `step="any"`:步长 1,不对齐网格。
	pub fn any_step(mut self) -> Self {
		self.any_step = true;
		self
	}

	/// 用户改了文字(打字、粘贴、撤销、步进按钮)时调用;[`set_value`] 不触发。
	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(handler));
		self
	}

	/// `file` 类型被点击或按下 Enter、Space 时调用,参数是 `mount` 返回的元素。
	pub fn on_browse(mut self, handler: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.on_browse = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		match self.kind {
			InputType::File => self.mount_file(doc, parent),
			InputType::Number => self.mount_number(doc, parent),
			_ => {
				let size = self.size;
				let node = self.mount_field(doc, parent);
				theme::scope_size(doc, node, size);
				node
			},
		}
	}

	/// 装原生输入框。
	fn mount_field(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let initial = self.value.as_deref().unwrap_or(&self.default_value);
		let mut props = BaseInput::default()
			.default_value(initial)
			.placeholder(self.placeholder)
			.disabled(self.disabled)
			.invalid(self.invalid);
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let node = doc.mount_component::<BaseInput>(parent, props);
		decorate(doc, node, self.kind.as_str(), self.id);
		if self.read_only {
			doc.set_attr(node, "readonly", true);
		}
		bind(doc, node, self.value, self.on_value_change);
		node
	}

	/// 加减按钮叠在输入框行尾。
	fn mount_number(mut self, doc: &mut Document, parent: NodeId) -> NodeId {
		let wrapper = wrapper(doc, parent, "input-number", self.size.take());
		let locked = self.disabled || self.read_only;
		let range = Range {
			min:  self.min,
			max:  self.max,
			step: self.step,
			any:  self.any_step,
			base: parse_finite(self.value.as_deref().unwrap_or(&self.default_value)),
		};
		let input = self.mount_field(doc, wrapper);
		let steps = part(doc, wrapper, Tag::Span, "input-steps");
		for (direction, glyph, label) in
			[(-1.0, Glyph::Minus, "Decrease"), (1.0, Glyph::Plus, "Increase")]
		{
			let button = part(doc, steps, Tag::Button, "input-step");
			doc.set_attr(button, "type", "button");
			doc.set_attr(button, "tabindex", "-1");
			doc.set_attr(button, "aria-label", label);
			doc.set_attr(button, "disabled", locked);
			glyph.mount(doc, button);
			// 焦点原来在输入框上就留在那里。
			doc.on(button, EventKind::PointerDown, |_, ev| ev.keep_focus());
			doc.on(button, EventKind::Click, move |doc, _| step(doc, input, range, direction));
		}
		doc.on(input, EventKind::KeyDown, move |doc, ev| {
			let direction = match ev.key {
				Some(Key::Up) => 1.0,
				Some(Key::Down) => -1.0,
				_ => return,
			};
			if ev.mods == Modifiers::default() {
				ev.prevent();
				step(doc, input, range, direction);
			}
		});
		input
	}

	/// 框架没有 file input:一个长成输入框的按钮,写着 `Choose File` 和文件名。
	fn mount_file(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let wrapper = wrapper(doc, parent, "input-file", self.size);
		let icon = part(doc, wrapper, Tag::Span, "input-icon");
		doc.set_attr(icon, "aria-hidden", "true");
		Glyph::File.mount(doc, icon);
		let control = part(doc, wrapper, Tag::Button, "input");
		decorate(doc, control, "button", self.id);
		doc.set_attr(control, "disabled", self.disabled || self.read_only);
		if let Some(label) = self.label {
			doc.set_attr(control, "aria-label", label);
		}
		if self.invalid {
			doc.set_attr(control, "aria-invalid", "true");
		}
		let choose = part(doc, control, Tag::Span, "file-button");
		doc.set_text(choose, "Choose File");
		let name = part(doc, control, Tag::Span, "file-name");
		doc.set_text(name, NO_FILE);
		if let Some(handler) = self.on_browse {
			doc.on(control, EventKind::Click, move |doc, _| {
				if doc.attr(control, "disabled").is_none() {
					handler(doc, control);
				}
			});
		}
		control
	}
}

/// 类名、`data-part`、类型与 id。
fn decorate(doc: &mut Document, node: NodeId, kind: &'static str, id: Option<String>) {
	doc.add_class(node, "zx-input");
	doc.set_attr(node, "data-part", "input");
	doc.set_attr(node, "type", kind);
	if let Some(id) = id {
		doc.set_attr(node, "id", id);
	}
}

fn wrapper(doc: &mut Document, parent: NodeId, name: &'static str, size: Option<Size>) -> NodeId {
	let node = part(doc, parent, Tag::Div, name);
	doc.add_class(node, "zx-input");
	theme::scope_size(doc, node, size);
	node
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

/// 装载后仍会变的部分,挂在原生输入框上。
struct State {
	/// 受控时父级认定的值。
	model:     Option<String>,
	on_change: Option<OnValue>,
}

/// 把受控值与改动回调接到文本框上,Input 与 Textarea 共用。
pub(crate) fn bind(
	doc: &mut Document,
	node: NodeId,
	model: Option<String>,
	on_change: Option<OnValue>,
) {
	if model.is_none() && on_change.is_none() {
		return;
	}
	if let Some(model) = &model {
		doc.sync_input_value(node, FieldIdentity::Stable, model);
	}
	doc.set_state(node, State { model, on_change });
	doc.on(node, EventKind::Input, move |doc, _| {
		let Some(on_change) = doc.state::<State>(node).map(|state| state.on_change.clone()) else {
			return;
		};
		if let Some(on_change) = on_change {
			let value = doc.input_value(node).to_owned();
			on_change(doc, &value);
		}
		// 父级没接受的改动退回。框架的 `sync_input_value` 在模型没变时保留草稿,这里要直接写;
		// 接受了的值与框里相同,不会走到这里,输入法组字与撤销不受影响。
		if let Some(model) = doc.state::<State>(node).and_then(|state| state.model.clone())
			&& doc.input_value(node) != model
		{
			doc.set_input_value(node, &model);
		}
	});
}

/// 由程序改 Input 或 Textarea 的值,不触发 `on_value_change`。
pub fn set_value(doc: &mut Document, node: NodeId, value: &str) {
	match doc
		.state_mut::<State>(node)
		.and_then(|state| state.model.as_mut())
	{
		Some(model) => {
			value.clone_into(model);
			doc.sync_input_value(node, FieldIdentity::Stable, value);
		},
		None => doc.set_input_value(node, value),
	}
}

/// 切换 Input、Textarea 的校验状态。
pub fn set_invalid(doc: &mut Document, node: NodeId, invalid: bool) {
	if invalid {
		doc.set_attr(node, "aria-invalid", "true");
	} else {
		doc.remove_attr(node, "aria-invalid");
	}
}

/// 写入 `file` 类型选中的文件名;`None` 清空。`node` 是 `mount` 返回的元素。
pub fn set_file(doc: &mut Document, node: NodeId, name: Option<&str>) {
	let Some(wrapper) = doc.parent(node) else { return };
	let Some(&text) = doc.children(node).get(1) else { return };
	doc.set_text(text, name.unwrap_or(NO_FILE));
	if name.is_some() {
		doc.set_attr(wrapper, "data-filled", true);
	} else {
		doc.remove_attr(wrapper, "data-filled");
	}
}

/// 文档内唯一的 id,组件之间做 ARIA 关联用。
pub(crate) fn unique_id(doc: &mut Document) -> String {
	#[derive(Default)]
	struct Ids(u64);
	let ids = doc.ext::<Ids>();
	ids.0 += 1;
	format!("zx-id-{}", ids.0)
}

/// `number` 类型的步进范围。
#[derive(Clone, Copy)]
struct Range {
	min:  Option<f64>,
	max:  Option<f64>,
	step: Option<f64>,
	any:  bool,
	/// 没有 `min` 时的步进基点:初始值。
	base: Option<f64>,
}

/// 走一步,作为一次编辑写进去:触发 `Input` 事件,能撤销。
fn step(doc: &mut Document, input: NodeId, range: Range, direction: f64) {
	if doc.attr(input, "disabled").is_some() || doc.attr(input, "readonly").is_some() {
		return;
	}
	let Some(next) = step_value(doc.input_value(input), range, direction) else {
		return;
	};
	doc.select_input(input);
	doc.insert_input_text(input, &next);
}

/// 语义同原生 `stepUp()` / `stepDown()`;不该变时返回 `None`。
fn step_value(value: &str, range: Range, direction: f64) -> Option<String> {
	let Range { min, max, step, any, base } = range;
	let amount = step.filter(|s| !any && *s > 0.0).unwrap_or(1.0);
	if let (Some(low), Some(high)) = (min, max)
		&& low > high
	{
		return None;
	}
	let origin = min.or(base).unwrap_or(0.0);
	let current = parse_finite(value);
	let from = current.unwrap_or(0.0);
	let mut next = if any {
		round_to(from + direction * amount, decimals(from))
	} else {
		step_on_grid(from, direction, amount, origin)
	};
	if let Some(low) = min {
		next = next.max(low);
	}
	if let Some(high) = max
		&& next > high
	{
		next = if any {
			high
		} else {
			round_to(origin + ((high - origin) / amount + 1e-9).floor() * amount, decimals(amount))
		};
	}
	// 与原生一致:超出范围的值不会被反方向拉回来。
	if current.is_some_and(|c| if direction > 0.0 { next < c } else { next > c }) {
		return None;
	}
	let text = next.to_string();
	(text != value).then_some(text)
}

fn parse_finite(text: &str) -> Option<f64> {
	text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// `x` 的小数位数;`0.1 + 0.2` 这类浮点尾巴按误差处理。
pub(crate) fn decimals(x: f64) -> i32 {
	(0..15)
		.find(|&places| (x - round_to(x, places)).abs() <= x.abs() * 1e-12)
		.unwrap_or(15)
}

/// 四舍五入到 `places` 位小数。
pub(crate) fn round_to(x: f64, places: i32) -> f64 {
	let scale = 10_f64.powi(places);
	(x * scale).round() / scale
}

/// 沿 `base + n * amount` 的网格朝 `direction`(±1)走一格;不在网格上时先对齐到那个方向的下一格。
/// 结果舍入到 `amount` 与 `base` 中较多的小数位。
pub(crate) fn step_on_grid(from: f64, direction: f64, amount: f64, base: f64) -> f64 {
	let k = (from - base) / amount;
	let n = if direction > 0.0 {
		(k + 1e-9).floor() + 1.0
	} else {
		(k - 1e-9).ceil() - 1.0
	};
	round_to(base + n * amount, decimals(amount).max(decimals(base)))
}
