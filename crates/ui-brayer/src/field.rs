//! Field,行为见 `components/field/craft.md`。
//!
//! 只管布局、文字和一条无障碍关联;控件是装进去的任意组件。框架没有 `fieldset` / `legend`
//! 元素,[`FieldSet`] 是带 `role="group"` 的 `div`。
//!
//! ```ignore
//! let field = Field::new().mount(doc, parent);
//! FieldLabel::new("Username").html_for("user").mount(doc, field);
//! Input::new().id("user").mount(doc, field);
//! FieldDescription::new("Choose a unique username.").mount(doc, field);
//! ```
//!
//! Field 在自己的尺寸变化时(说明与错误出现、消失都会)重新把它们的 id 写进控件的
//! `aria-describedby`。

use brayer::{
	sheet,
	ui::{Document, Event, EventKind, NodeId, Sheet, Tag},
};

use crate::{glyphs::Glyph, input::unique_id, primitives::resize, theme};

const SHEET: Sheet = sheet!("field.css");

const FIELD: &str = ".zx-field[data-part='field']";
const DESCRIPTIONS: &str = "[data-part='field-description'], [data-part='field-error']";
/// 按优先级找控件:先库控件,再原生控件。
const CONTROLS: [&str; 2] = [
	".zx-input[data-part='input'], .zx-textarea, [role='checkbox'], [role='switch'], [role='slider'], \
	 [role='combobox'], [role='spinbutton']",
	"input:not([type='hidden']), textarea",
];
/// 在标签里点到这些元素时不再转发。
const INTERACTIVE: &str = "button, input, textarea, a, [role='slider']";

/// 排列方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldOrientation {
	#[default]
	Vertical,
	Horizontal,
	/// 外层 [`FieldGroup`] 宽 448px 以上时横排。
	Responsive,
}

impl FieldOrientation {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Vertical => "vertical",
			Self::Horizontal => "horizontal",
			Self::Responsive => "responsive",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"vertical" => Some(Self::Vertical),
			"horizontal" => Some(Self::Horizontal),
			"responsive" => Some(Self::Responsive),
			_ => None,
		}
	}
}

/// [`FieldLegend`] 的样子。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldLegendVariant {
	#[default]
	Legend,
	Label,
}

/// 挂在 Field 根上。
#[derive(Default)]
struct State {
	control: Option<NodeId>,
	/// 上次写进控件 `aria-describedby` 的 id。
	written: Vec<String>,
}

/// 一个字段。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Field {
	orientation:     FieldOrientation,
	invalid:         bool,
	aria_label:      Option<String>,
	aria_labelledby: Option<String>,
}

impl Field {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn orientation(mut self, orientation: FieldOrientation) -> Self {
		self.orientation = orientation;
		self
	}

	/// 只让标签变红;控件要另外设 `invalid`。
	pub fn invalid(mut self, invalid: bool) -> Self {
		self.invalid = invalid;
		self
	}

	/// 给了名称才有 `role="group"`。
	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.aria_label = Some(label.into());
		self
	}

	pub fn aria_labelledby(mut self, id: impl Into<String>) -> Self {
		self.aria_labelledby = Some(id.into());
		self
	}

	/// 返回字段元素,部件与控件装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = part(doc, parent, Tag::Div, "field");
		doc.set_attr(node, "data-orientation", self.orientation.as_str());
		if self.aria_label.is_some() || self.aria_labelledby.is_some() {
			doc.set_attr(node, "role", "group");
		}
		if let Some(label) = self.aria_label {
			doc.set_attr(node, "aria-label", label);
		}
		if let Some(id) = self.aria_labelledby {
			doc.set_attr(node, "aria-labelledby", id);
		}
		doc.set_state(node, State::default());
		set_invalid(doc, node, self.invalid);
		// 第一次布局后与之后每次尺寸变化都重新关联。
		resize::watch(doc, node, move |doc| sync(doc, node));
		node
	}
}

/// 切换字段的校验状态(标签变红)。
pub fn set_invalid(doc: &mut Document, field: NodeId, invalid: bool) {
	if invalid {
		doc.set_attr(field, "data-invalid", "true");
	} else {
		doc.remove_attr(field, "data-invalid");
	}
}

/// 按现在的部件与控件重做无障碍关联。结构变了而字段尺寸没变时才需要手动调。
pub fn sync(doc: &mut Document, field: NodeId) {
	let Some(state) = doc.state::<State>(field) else { return };
	let (previous, written) = (state.control, state.written.clone());
	let control = CONTROLS
		.iter()
		.find_map(|selector| own(doc, field, selector).into_iter().find(|&n| !concealed(doc, n)));
	let ids: Vec<String> = own(doc, field, DESCRIPTIONS)
		.into_iter()
		.filter(|&n| doc.attr(n, "hidden").is_none())
		.filter_map(|n| attr(doc, n, "id"))
		.collect();
	if let Some(old) = previous
		&& Some(old) != control
		&& doc.contains(old)
	{
		describe(doc, old, &written, &[]);
	}
	let written = control.map_or_else(Vec::new, |control| {
		let previous = if previous == Some(control) { written.as_slice() } else { &[] };
		name_control(doc, field, control);
		describe(doc, control, previous, &ids)
	});
	if let Some(state) = doc.state_mut::<State>(field) {
		state.control = control;
		state.written = written;
	}
}

/// 直接属于 `field`(不在嵌套字段里)的匹配元素,按文档顺序。
fn own(doc: &Document, field: NodeId, selector: &str) -> Vec<NodeId> {
	let mut found = doc
		.query_all_in(field, selector)
		.expect("field selectors parse");
	found.retain(|&n| n != field && doc.closest(n, FIELD) == Some(field));
	found
}

/// 表单用的隐藏镜像不算控件。
fn concealed(doc: &Document, node: NodeId) -> bool {
	doc.attr(node, "hidden").is_some() || attr(doc, node, "aria-hidden").is_some_and(|v| v == "true")
}

fn attr(doc: &Document, node: NodeId, name: &str) -> Option<String> {
	doc.attr(node, name)
		.and_then(|v| v.text())
		.map(|v| v.to_string())
}

/// 换掉上次写的 id,保留别人写的;返回这次写进去的。
fn describe(doc: &mut Document, control: NodeId, previous: &[String], ids: &[String]) -> Vec<String> {
	let before = attr(doc, control, "aria-describedby").unwrap_or_default();
	let mut all: Vec<&str> = before
		.split_whitespace()
		.filter(|id| !previous.iter().any(|p| p == id))
		.collect();
	let mut added = Vec::new();
	for id in ids {
		if !all.contains(&id.as_str()) {
			all.push(id);
			added.push(id.clone());
		}
	}
	let value = all.join(" ");
	if value != before {
		if value.is_empty() {
			doc.remove_attr(control, "aria-describedby");
		} else {
			doc.set_attr(control, "aria-describedby", value);
		}
	}
	added
}

/// 框架只用 `<label>` 给文本框命名;按钮类控件(Checkbox 等)在这里补 `aria-labelledby`。
fn name_control(doc: &mut Document, field: NodeId, control: NodeId) {
	if doc.node(control).tag().is_some_and(Tag::is_text_field)
		|| doc.attr(control, "aria-label").is_some()
		|| doc.attr(control, "aria-labelledby").is_some()
	{
		return;
	}
	let Some(id) = attr(doc, control, "id") else { return };
	// 先看包住字段的卡片标签,再看字段里指向它的标签。
	let label = doc
		.parent(field)
		.into_iter()
		.chain(own(doc, field, "[data-part='field-label']"))
		.find(|&n| attr(doc, n, "for").is_some_and(|target| target == id));
	if let Some(label) = label {
		let id = ensure_id(doc, label);
		doc.set_attr(control, "aria-labelledby", id);
	}
}

fn ensure_id(doc: &mut Document, node: NodeId) -> String {
	attr(doc, node, "id").unwrap_or_else(|| {
		let id = unique_id(doc);
		doc.set_attr(node, "id", id.clone());
		id
	})
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let node = doc.create(tag);
	doc.add_class(node, "zx-field");
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

fn text_part(
	doc: &mut Document,
	parent: NodeId,
	tag: Tag,
	name: &'static str,
	text: &str,
) -> NodeId {
	let node = part(doc, parent, tag, name);
	if !text.is_empty() {
		doc.set_text(node, text);
	}
	node
}

/// 一组字段。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Default)]
pub struct FieldSet;

impl FieldSet {
	pub const fn new() -> Self {
		Self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = part(doc, parent, Tag::Div, "field-set");
		doc.set_attr(node, "role", "group");
		node
	}
}

/// 组标题;装在 [`FieldSet`] 下时就是它的名称。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldLegend {
	text:    String,
	variant: FieldLegendVariant,
}

impl FieldLegend {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	pub fn variant(mut self, variant: FieldLegendVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = text_part(doc, parent, Tag::Div, "field-legend", &self.text);
		let variant = match self.variant {
			FieldLegendVariant::Legend => "legend",
			FieldLegendVariant::Label => "label",
		};
		doc.set_attr(node, "data-variant", variant);
		if attr(doc, parent, "data-part").is_some_and(|p| p == "field-set") {
			let id = ensure_id(doc, node);
			doc.set_attr(parent, "aria-labelledby", id);
		}
		node
	}
}

macro_rules! container {
	($(#[$doc:meta])* $name:ident, $part:literal) => {
		$(#[$doc])*
		#[must_use = "调用 `mount` 才会显示"]
		#[derive(Clone, Copy, Default)]
		pub struct $name;

		impl $name {
			pub const fn new() -> Self {
				Self
			}

			pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
				part(doc, parent, Tag::Div, $part)
			}
		}
	};
}

container!(
	/// 纵向排列多个 [`Field`],也是 `responsive` 看的容器。
	FieldGroup,
	"field-group"
);
container!(
	/// 横向布局时放标签与说明的一列。
	FieldContent,
	"field-content"
);

/// 控件标签。文字留空、里面装一个 [`Field`] 时是选择卡片。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldLabel {
	text:     String,
	html_for: Option<String>,
}

impl FieldLabel {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	/// 控件的 id:点标签聚焦文本框,或点击其他控件。
	pub fn html_for(mut self, id: impl Into<String>) -> Self {
		self.html_for = Some(id.into());
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = text_part(doc, parent, Tag::Label, "field-label", &self.text);
		if let Some(target) = self.html_for {
			doc.set_attr(node, "for", target);
			doc.on(node, EventKind::Click, move |doc, ev| forward(doc, node, ev));
		}
		node
	}
}

/// 框架只把指针按下交给文本框;其他控件的点击在这里转发。
fn forward(doc: &mut Document, label: NodeId, ev: &Event) {
	if doc
		.closest(ev.target, INTERACTIVE)
		.is_some_and(|hit| doc.inclusive_ancestors(hit).any(|n| n == label))
	{
		return;
	}
	let Some(control) = attr(doc, label, "for").and_then(|id| doc.get_element_by_id(&id)) else {
		return;
	};
	if doc.attr(control, "disabled").is_some() {
		return;
	}
	if doc.node(control).tag().is_some_and(Tag::is_text_field) {
		doc.focus(control);
	} else {
		doc.click(control);
	}
}

/// 长得像标签但不指向控件的标题,选择卡片里用。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldTitle {
	text: String,
}

impl FieldTitle {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		text_part(doc, parent, Tag::Div, "field-title", &self.text)
	}
}

/// 说明文字。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldDescription {
	text: String,
	id:   Option<String>,
}

impl FieldDescription {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), id: None }
	}

	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = text_part(doc, parent, Tag::P, "field-description", &self.text);
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		doc.set_attr(node, "id", id);
		node
	}
}

/// 分隔线,可带居中文字。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldSeparator {
	content: String,
}

impl FieldSeparator {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn content(mut self, content: impl Into<String>) -> Self {
		self.content = content.into();
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = part(doc, parent, Tag::Div, "field-separator");
		let line = doc.create(Tag::Span);
		doc.set_attr(line, "data-part", "field-separator-line");
		doc.set_attr(line, "aria-hidden", "true");
		doc.append(node, line);
		if !self.content.is_empty() {
			let content = doc.create(Tag::Span);
			doc.set_attr(content, "data-part", "field-separator-content");
			doc.set_text(content, &self.content);
			doc.append(node, content);
		}
		node
	}
}

/// 错误信息。没有内容时不占位,可以一直放在树里,用 [`set_errors`] 改。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct FieldError {
	message: String,
	errors:  Vec<String>,
	id:      Option<String>,
}

impl FieldError {
	/// 一条错误;空串表示没有。
	pub fn new(message: impl Into<String>) -> Self {
		Self { message: message.into(), ..Self::default() }
	}

	/// `message` 为空时用的一组错误:丢掉空项,相同文字只留一条。
	pub fn errors(mut self, errors: impl IntoIterator<Item = impl Into<String>>) -> Self {
		self.errors = errors.into_iter().map(Into::into).collect();
		self
	}

	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = part(doc, parent, Tag::Div, "field-error");
		doc.set_attr(node, "role", "alert");
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		doc.set_attr(node, "id", id);
		if self.message.is_empty() {
			set_errors(doc, node, self.errors);
		} else {
			set_errors(doc, node, [self.message]);
		}
		node
	}
}

/// 换 [`FieldError`] 的内容,当帧生效;空项丢掉、重复的只留一条,一条不剩时整个隐藏。
pub fn set_errors(doc: &mut Document, error: NodeId, errors: impl IntoIterator<Item = impl AsRef<str>>) {
	let mut messages: Vec<String> = Vec::new();
	for message in errors {
		let message = message.as_ref();
		if !message.is_empty() && !messages.iter().any(|m| m == message) {
			messages.push(message.to_owned());
		}
	}
	for child in doc.children(error).to_vec() {
		doc.remove(child);
	}
	if messages.is_empty() {
		doc.set_attr(error, "hidden", true);
	} else {
		doc.remove_attr(error, "hidden");
		let icon = doc.create(Tag::Span);
		doc.set_attr(icon, "data-part", "field-error-icon");
		doc.set_attr(icon, "aria-hidden", "true");
		doc.append(error, icon);
		Glyph::CircleAlert.mount(doc, icon);
		let text = doc.create(Tag::Div);
		doc.set_attr(text, "data-part", "field-error-text");
		doc.append(error, text);
		if let [only] = messages.as_slice() {
			doc.set_text(text, only);
		} else {
			let list = doc.create(Tag::Ul);
			doc.set_attr(list, "data-part", "field-error-list");
			doc.append(text, list);
			for message in &messages {
				let item = doc.create(Tag::Li);
				doc.set_text(item, message);
				doc.append(list, item);
			}
		}
	}
	// 同一帧里就把 id 加上或撤掉。
	if let Some(field) = doc.closest(error, FIELD) {
		sync(doc, field);
	}
}
