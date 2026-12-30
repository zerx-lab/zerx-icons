//! 复选框,行为见 `components/checkbox/craft.md`。
//!
//! 语义、键盘与焦点来自 `brayer::base` 的 `Checkbox`。`indeterminate` 由使用者控制,所以基础组件
//! 一直按受控方式使用,选中值由本组件保存。装载后用 [`set_checked`] 等改状态。

use std::rc::Rc;

use brayer::{
	base::{Checkbox as BaseCheckbox, CheckboxChange, Checked},
	sheet,
	ui::{Document, EventKind, Key, NodeId, Sheet, SvgElement, Tag},
};

use crate::theme::{self, Size};

pub(crate) const SHEET: Sheet = sheet!("checkbox.css");

type Change = Rc<dyn Fn(&mut Document, bool)>;

/// 复选框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Checkbox {
	checked:         Option<bool>,
	default_checked: bool,
	indeterminate:   bool,
	disabled:        bool,
	invalid:         bool,
	size:            Option<Size>,
	id:              Option<String>,
	label:           Option<String>,
	on_change:       Option<Change>,
}

impl Checkbox {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的选中状态,与 [`Checkbox::on_change`] 配合。
	pub fn checked(mut self, checked: bool) -> Self {
		self.checked = Some(checked);
		self
	}

	/// 非受控时的初始状态。
	pub fn default_checked(mut self, checked: bool) -> Self {
		self.default_checked = checked;
		self
	}

	/// 用横线代替对勾;点击时回调 `true`,本身不清除。
	pub fn indeterminate(mut self, indeterminate: bool) -> Self {
		self.indeterminate = indeterminate;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn invalid(mut self, invalid: bool) -> Self {
		self.invalid = invalid;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 元素 `id`,供 label 关联。
	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	/// 没有可见 label 时的可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 点击或 Space 切换时调用,参数是要切换到的值。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回 `role="checkbox"` 的元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.mount_component::<BaseCheckbox>(parent, BaseCheckbox::default());
		doc.add_class(root, "zx-checkbox");
		if let Some(size) = self.size {
			theme::scope_size(doc, root, Some(size));
		}
		if let Some(id) = &self.id {
			doc.set_attr(root, "id", id.clone());
		}
		let indicator = doc.children(root)[0];
		mount_mark(doc, indicator);

		doc.set_state(root, State {
			checked:       self.checked.unwrap_or(self.default_checked),
			controlled:    self.checked.is_some(),
			indeterminate: self.indeterminate,
			disabled:      self.disabled,
			label:         self.label,
			on_change:     self.on_change,
		});
		apply(doc, root);
		set_invalid(doc, root, self.invalid);

		doc.on_action::<CheckboxChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			let Some(state) = doc.state_mut::<State>(root) else {
				return false;
			};
			if !state.controlled {
				state.checked = change.checked;
			}
			let on_change = state.on_change.clone();
			apply(doc, root);
			if let Some(handler) = on_change {
				handler(doc, change.checked);
			}
			false
		});
		// Enter 不切换,留给表单提交;只有 choice card 整张读作一个可选项。
		doc.on(root, EventKind::KeyDown, move |doc, ev| {
			if ev.key == Some(Key::Enter) && ev.target == root && (ev.repeat || !in_choice_card(doc, root))
			{
				ev.prevent();
			}
		});
		root
	}
}

struct State {
	checked:       bool,
	controlled:    bool,
	indeterminate: bool,
	disabled:      bool,
	label:         Option<String>,
	on_change:     Option<Change>,
}

/// 当前的选中值(不含半选)。
pub fn is_checked(doc: &Document, checkbox: NodeId) -> bool {
	doc.state::<State>(checkbox).is_some_and(|state| state.checked)
}

/// 改选中状态;受控时父级用它把新值写回来。
pub fn set_checked(doc: &mut Document, checkbox: NodeId, checked: bool) {
	if let Some(state) = doc.state_mut::<State>(checkbox) {
		state.checked = checked;
		apply(doc, checkbox);
	}
}

pub fn set_indeterminate(doc: &mut Document, checkbox: NodeId, indeterminate: bool) {
	if let Some(state) = doc.state_mut::<State>(checkbox) {
		state.indeterminate = indeterminate;
		apply(doc, checkbox);
	}
}

pub fn set_disabled(doc: &mut Document, checkbox: NodeId, disabled: bool) {
	if let Some(state) = doc.state_mut::<State>(checkbox) {
		state.disabled = disabled;
		apply(doc, checkbox);
	}
}

pub fn set_invalid(doc: &mut Document, checkbox: NodeId, invalid: bool) {
	if invalid {
		doc.set_attr(checkbox, "data-invalid", true);
		doc.set_attr(checkbox, "aria-invalid", "true");
	} else {
		doc.remove_attr(checkbox, "data-invalid");
		doc.remove_attr(checkbox, "aria-invalid");
	}
}

fn apply(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let shown = if state.indeterminate { Checked::Mixed } else { state.checked.into() };
	let mut props = BaseCheckbox::default().checked(shown).disabled(state.disabled);
	if let Some(label) = &state.label {
		props = props.label(label.clone());
	}
	doc.patch_component::<BaseCheckbox>(root, props);
}

/// 勾与横线,叠在方框正中;显隐由方框的 `data-state` 决定。
pub(crate) fn mount_mark(doc: &mut Document, parent: NodeId) -> NodeId {
	let svg = doc.create(Tag::Svg);
	doc.set_attr(svg, "viewBox", "0 0 24 24");
	doc.set_attr(svg, "aria-hidden", "true");
	for (part, d) in [("check", "M6 12L10 16L18 8"), ("dash", "M7 12H17")] {
		let path = doc.create(Tag::SvgElement(SvgElement::Path));
		doc.set_attr(path, "data-part", part);
		doc.set_attr(path, "d", d);
		doc.set_attr(path, "pathLength", "1");
		doc.append(svg, path);
	}
	doc.append(parent, svg);
	svg
}

fn in_choice_card(doc: &Document, node: NodeId) -> bool {
	let part = |node: NodeId, name: &str| {
		doc.attr(node, "data-part")
			.and_then(|v| v.text())
			.is_some_and(|v| v == name)
	};
	doc.inclusive_ancestors(node)
		.find(|&n| part(n, "field-label"))
		.is_some_and(|label| doc.children(label).iter().any(|&child| part(child, "field")))
}
