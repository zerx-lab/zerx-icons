//! InputGroup,行为见 `components/input-group/craft.md`。
//!
//! 一组带标签的文本字段。指针在字段任一处即点亮,由 CSS 完成;按在框内任意处聚焦输入框靠框架的
//! `data-field`。
//!
//! ```ignore
//! let group = InputGroup::new().mount(doc, parent);
//! let search = InputField::new("Search").icon(Glyph::Search).mount(doc, group);
//! ```

use std::rc::Rc;

use brayer::{
	base::Input as BaseInput,
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, NodeId, Sheet, Tag},
};

use crate::{
	glyphs::Glyph,
	input::{self, InputType, unique_id},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("input_group.css");

/// 挂在组的根上。
struct Group;

/// 字段组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Default)]
pub struct InputGroup {
	size: Option<Size>,
}

impl InputGroup {
	pub fn new() -> Self {
		Self::default()
	}

	/// 组内所有字段一起换档;不设时跟随外层。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回组元素,[`InputField`] 装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = part(doc, parent, Tag::Div, "input-group");
		doc.add_class(node, "zx-input-group");
		theme::scope_size(doc, node, self.size);
		doc.set_state(node, Group);
		node
	}
}

type OnValue = Rc<dyn Fn(&mut Document, &str)>;

/// 组里的一个字段。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct InputField {
	label:           String,
	label_hidden:    bool,
	kind:            InputType,
	id:              Option<String>,
	value:           Option<String>,
	default_value:   String,
	placeholder:     String,
	icon:            Option<AnyIcon>,
	error:           String,
	disabled:        bool,
	read_only:       bool,
	on_value_change: Option<OnValue>,
}

impl InputField {
	pub fn new(label: impl Into<String>) -> Self {
		Self { label: label.into(), ..Self::default() }
	}

	/// 标签只做视觉隐藏,名称与关联保留。
	pub fn label_hidden(mut self, hidden: bool) -> Self {
		self.label_hidden = hidden;
		self
	}

	/// `number` 与 `file` 在组里只是文本框。
	pub fn input_type(mut self, kind: InputType) -> Self {
		self.kind = kind;
		self
	}

	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	/// 受控的值,由回调里的 [`crate::input::set_value`] 接受改动。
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

	/// 框内行首的图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 框下方的错误;空串表示没有。之后用 [`set_error`] 改。
	pub fn error(mut self, error: impl Into<String>) -> Self {
		self.error = error.into();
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

	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(handler));
		self
	}

	/// 返回 `<input>`。
	///
	/// # Panics
	/// `parent` 不在 [`InputGroup`] 里时。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		assert!(
			doc.inclusive_ancestors(parent)
				.any(|n| doc.state::<Group>(n).is_some()),
			"InputField 要放在 InputGroup 里"
		);
		let field = part(doc, parent, Tag::Div, "input-field");
		if self.disabled {
			doc.set_attr(field, "data-disabled", true);
		}
		let id = self.id.unwrap_or_else(|| unique_id(doc));

		let label = part(doc, field, Tag::Label, "input-field-label");
		doc.set_attr(label, "for", id.clone());
		if self.label_hidden {
			doc.set_attr(label, "data-hidden", true);
		}
		// 垫一份粗体文字占宽,可见文字保持常规字重。
		let sizer = part(doc, label, Tag::Span, "input-field-label-sizer");
		doc.set_attr(sizer, "aria-hidden", "true");
		doc.set_text(sizer, &self.label);
		let text = part(doc, label, Tag::Span, "input-field-label-text");
		doc.set_text(text, &self.label);

		let control = part(doc, field, Tag::Div, "input-field-control");
		// 框架把框内空白处的按下交给里面的输入框。
		doc.set_attr(control, "data-field", true);
		if let Some(icon) = self.icon {
			let slot = part(doc, control, Tag::Span, "input-field-icon");
			doc.set_attr(slot, "aria-hidden", "true");
			IconHandle::mount(icon, doc, slot);
		}
		let initial = self.value.as_deref().unwrap_or(&self.default_value);
		let node = doc.mount_component::<BaseInput>(
			control,
			BaseInput::default()
				.default_value(initial)
				.placeholder(self.placeholder)
				.disabled(self.disabled),
		);
		doc.set_attr(node, "data-part", "input-field-input");
		doc.set_attr(node, "type", self.kind.as_str());
		doc.set_attr(node, "id", id);
		if self.read_only {
			doc.set_attr(node, "readonly", true);
		}
		input::bind(doc, node, self.value, self.on_value_change);
		set_error(doc, node, &self.error);
		node
	}
}

/// 挂在输入框上:当前的错误节点。
struct ErrorNode(NodeId);

/// 显示或撤掉一个字段的错误,当帧生效;`node` 是 [`InputField::mount`] 返回的输入框。
pub fn set_error(doc: &mut Document, node: NodeId, error: &str) {
	let Some(field) = doc.parent(node).and_then(|control| doc.parent(control)) else {
		return;
	};
	let shown = doc
		.state::<ErrorNode>(node)
		.map(|state| state.0)
		.filter(|&n| doc.contains(n));
	let mut described: Vec<String> = doc
		.attr(node, "aria-describedby")
		.and_then(|v| v.text())
		.map(|v| v.split_whitespace().map(str::to_owned).collect())
		.unwrap_or_default();
	if let Some(old) = shown {
		if let Some(id) = doc.attr(old, "id").and_then(|v| v.text()) {
			described.retain(|d| *d != *id);
		}
		doc.remove(old);
	}
	if error.is_empty() {
		doc.remove_attr(field, "data-invalid");
		doc.remove_attr(node, "aria-invalid");
	} else {
		doc.set_attr(field, "data-invalid", true);
		doc.set_attr(node, "aria-invalid", "true");
		let line = part(doc, field, Tag::Div, "input-field-error");
		let id = unique_id(doc);
		doc.set_attr(line, "id", id.clone());
		Glyph::CircleAlert.mount(doc, line);
		let text = doc.create(Tag::Span);
		doc.set_text(text, error);
		doc.append(line, text);
		doc.set_state(node, ErrorNode(line));
		described.push(id);
	}
	if described.is_empty() {
		doc.remove_attr(node, "aria-describedby");
	} else {
		doc.set_attr(node, "aria-describedby", described.join(" "));
	}
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}
