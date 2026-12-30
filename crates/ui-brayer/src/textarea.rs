//! Textarea,行为见 `components/textarea/craft.md`。
//!
//! 文本编辑来自框架的原生多行框,语义来自 `brayer::base` 的 `Input`;高度随内容在 3 到 10 行之间,
//! 全部由 CSS 的 `field-sizing: content` 完成。改值与校验状态用 [`crate::input::set_value`]、
//! [`crate::input::set_invalid`]。

use std::rc::Rc;

use brayer::{
	base::Input as BaseInput,
	sheet,
	ui::{Document, NodeId, Sheet},
};

use crate::{
	input,
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("textarea.css");

type OnValue = Rc<dyn Fn(&mut Document, &str)>;

/// 多行输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Textarea {
	size:            Option<Size>,
	id:              Option<String>,
	value:           Option<String>,
	default_value:   String,
	placeholder:     String,
	label:           Option<String>,
	invalid:         bool,
	disabled:        bool,
	read_only:       bool,
	on_value_change: Option<OnValue>,
}

impl Textarea {
	pub fn new() -> Self {
		Self::default()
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

	/// 受控的值:每次编辑后回到它,由回调里的 [`crate::input::set_value`] 接受改动。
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

	/// 用户改了文字时调用。
	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(handler));
		self
	}

	/// 返回 `<textarea>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let initial = self.value.as_deref().unwrap_or(&self.default_value);
		let mut props = BaseInput::default()
			.multiline(true)
			.default_value(initial)
			.placeholder(self.placeholder)
			.disabled(self.disabled)
			.invalid(self.invalid);
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let node = doc.mount_component::<BaseInput>(parent, props);
		doc.add_class(node, "zx-textarea");
		doc.set_attr(node, "data-part", "textarea");
		theme::scope_size(doc, node, self.size);
		if let Some(id) = self.id {
			doc.set_attr(node, "id", id);
		}
		if self.read_only {
			doc.set_attr(node, "readonly", true);
		}
		input::bind(doc, node, self.value, self.on_value_change);
		node
	}
}
