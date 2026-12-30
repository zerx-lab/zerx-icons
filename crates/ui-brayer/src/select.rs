//! Select:从固定选项里取一个值,行为见 `components/select/craft.md`。弹层与行来自 [`crate::menu`]。
//!
//! 选项用渲染闭包给出:弹层没打开过,trigger 也要靠它显示当前项的标签、打字换值。
//!
//! ```ignore
//! let root = Select::new().default_value("en").mount(doc, parent);
//! SelectTrigger::new().aria_label("Language").mount(doc, root);
//! SelectContent::new(|list| {
//!     list.item(SelectItem::new("en", "English"));
//!     list.item(SelectItem::new("fr", "Français"));
//! })
//! .mount(doc, root);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, EventKind, Key, NodeId, Sheet, Tag},
};

use crate::{
	glyphs::Glyph,
	input::unique_id,
	menu::{
		self, Edge, Initial, MenuItem, MenuLabel, MenuSeparator, OnOpenChange, Placing, Rows,
		Traits, TriggerOptions, Typeahead,
	},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("select.css");

/// 选中后弹层再停多久才关:让勾画完、背景滑到新行(S3)。
const ACK_MS: f64 = 300.0;
/// 拖选:未选行要纵向移动过这么远,或打开超过后一个时长;已选行只认时长(S7)。
const DRAG_GUARD: (f32, f64) = (8.0, 400.0);
const PLACEHOLDER: &str = "Select…";

type OnValue = Rc<dyn Fn(&mut Document, &str)>;
type Render = Rc<dyn Fn(&mut SelectList)>;

/// 一个选项。`label` 同时是可访问名称与打字匹配的文字。
#[derive(Clone)]
pub struct SelectItem {
	value:    String,
	label:    String,
	icon:     Option<AnyIcon>,
	disabled: bool,
}

impl SelectItem {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), icon: None, disabled: false }
	}

	/// 行首图标;选中后 trigger 也用它。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}
}

enum Part {
	Item(SelectItem),
	Group(String, Vec<SelectItem>),
	Separator,
}

/// 渲染闭包列出的内容。
#[derive(Default)]
pub struct SelectList(Vec<Part>);

impl SelectList {
	pub fn item(&mut self, item: SelectItem) -> &mut Self {
		self.0.push(Part::Item(item));
		self
	}

	/// 一组带标题的选项。
	pub fn group(&mut self, label: impl Into<String>, items: Vec<SelectItem>) -> &mut Self {
		self.0.push(Part::Group(label.into(), items));
		self
	}

	pub fn separator(&mut self) -> &mut Self {
		self.0.push(Part::Separator);
		self
	}

	fn items(&self) -> impl Iterator<Item = &SelectItem> {
		self.0.iter().flat_map(|part| match part {
			Part::Item(item) => std::slice::from_ref(item),
			Part::Group(_, items) => items,
			Part::Separator => &[],
		})
	}
}

struct TriggerParts {
	button:      NodeId,
	icon:        NodeId,
	value:       NodeId,
	placeholder: String,
	fallback:    Option<AnyIcon>,
	shown:       Option<AnyIcon>,
}

struct Inner {
	root:            NodeId,
	value:           RefCell<String>,
	controlled:      bool,
	on_value_change: Option<OnValue>,
	render:          RefCell<Option<Render>>,
	trigger:         RefCell<Option<TriggerParts>>,
	typeahead:       RefCell<Typeahead>,
	disabled:        Cell<bool>,
	required:        bool,
}

impl Inner {
	fn list(&self) -> SelectList {
		let mut list = SelectList::default();
		let render = self.render.borrow().clone();
		if let Some(render) = render {
			render(&mut list);
		}
		list
	}

	/// 使用者选了一个值:非受控时自己记下,变了才通知。
	fn pick(&self, doc: &mut Document, value: &str) {
		if *self.value.borrow() == value {
			return;
		}
		if !self.controlled {
			value.clone_into(&mut self.value.borrow_mut());
			self.sync_trigger(doc);
		}
		if let Some(on_change) = &self.on_value_change {
			on_change(doc, value);
		}
	}

	fn sync_trigger(&self, doc: &mut Document) {
		let list = self.list();
		let mut parts = self.trigger.borrow_mut();
		let Some(parts) = parts.as_mut() else {
			return;
		};
		let value = self.value.borrow();
		let picked = list.items().find(|item| item.value == *value);
		match picked {
			Some(item) => {
				doc.set_text(parts.value, &item.label);
				doc.remove_attr(parts.button, "data-placeholder");
			},
			None => {
				doc.set_text(parts.value, &parts.placeholder);
				doc.set_attr(parts.button, "data-placeholder", true);
			},
		}
		let icon = picked.and_then(|item| item.icon).or(parts.fallback);
		if icon != parts.shown {
			for child in doc.children(parts.icon).to_vec() {
				doc.remove(child);
			}
			if let Some(icon) = icon {
				IconHandle::mount(icon, doc, parts.icon);
			}
			parts.shown = icon;
		}
		if icon.is_some() {
			doc.remove_attr(parts.icon, "hidden");
		} else {
			doc.set_attr(parts.icon, "hidden", true);
		}
	}

	fn rows(self: &Rc<Self>, rows: &mut Rows) {
		for part in self.list().0 {
			match part {
				Part::Item(item) => {
					rows.add(self.row(item));
				},
				Part::Group(label, items) => rows.group(|rows| {
					rows.add(MenuLabel::new(label));
					for item in items {
						rows.add(self.row(item));
					}
				}),
				Part::Separator => {
					rows.add(MenuSeparator);
				},
			}
		}
	}

	fn row(self: &Rc<Self>, item: SelectItem) -> MenuItem {
		let checked = *self.value.borrow() == item.value;
		let (inner, value) = (self.clone(), item.value.clone());
		let mut row = MenuItem::new(item.label)
			.value(item.value)
			.checked(checked)
			.disabled(item.disabled)
			.on_select(move |doc| inner.pick(doc, &value));
		if let Some(icon) = item.icon {
			row = row.icon(icon);
		}
		row
	}

	/// 关着时在 trigger 上打字:按标签前缀匹配并直接改值(S8)。
	fn type_value(&self, doc: &mut Document, c: char) {
		let list = self.list();
		let enabled: Vec<&SelectItem> = list.items().filter(|item| !item.disabled).collect();
		let labels: Vec<String> = enabled.iter().map(|item| item.label.to_lowercase()).collect();
		let current = enabled.iter().position(|item| item.value == *self.value.borrow());
		let found = self
			.typeahead
			.borrow_mut()
			.search(doc.now, c, &labels, current);
		if let Some(i) = found {
			let value = enabled[i].value.clone();
			self.pick(doc, &value);
		}
	}
}

/// 节点状态。
struct Handle(Rc<Inner>);

fn inner(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// Select 的根,持有值与开合状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Select {
	value:           Option<String>,
	default_value:   String,
	on_value_change: Option<OnValue>,
	open:            Option<bool>,
	default_open:    bool,
	on_open_change:  Option<OnOpenChange>,
	disabled:        bool,
	required:        bool,
	size:            Option<Size>,
}

impl Select {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的值,空串表示没选;之后用 [`set_value`] 改。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 受控的打开状态;之后用 [`crate::menu::set_open`] 改。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = open;
		self
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 只写到 `aria-required`。
	pub fn required(mut self, required: bool) -> Self {
		self.required = required;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素;[`SelectTrigger`] 与 [`SelectContent`] 装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = menu::mount_root(
			doc,
			parent,
			self.size,
			self.disabled,
			self.open,
			self.default_open,
			self.on_open_change,
		);
		menu::set_traits(doc, root, Traits {
			listbox: true,
			edge: Edge::Stop,
			initial: Initial::Checked,
			close_delay: ACK_MS,
			drag_guard: Some(DRAG_GUARD),
			fit_anchor: true,
			popup_ring: true,
			..Traits::default()
		});
		let inner = Rc::new(Inner {
			root,
			controlled: self.value.is_some(),
			value: RefCell::new(self.value.unwrap_or(self.default_value)),
			on_value_change: self.on_value_change,
			render: RefCell::default(),
			trigger: RefCell::default(),
			typeahead: RefCell::default(),
			disabled: Cell::new(self.disabled),
			required: self.required,
		});
		doc.set_state(root, Handle(inner));
		root
	}
}

/// trigger 的外观。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectVariant {
	#[default]
	Bordered,
	Borderless,
}

/// 字段外观的 trigger:图标、当前项或占位文字、下箭头,下方可带一行错误。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct SelectTrigger {
	id:          Option<String>,
	label:       Option<String>,
	placeholder: Option<String>,
	icon:        Option<AnyIcon>,
	variant:     SelectVariant,
	error:       Option<String>,
	width:       Option<String>,
	disabled:    bool,
}

impl SelectTrigger {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn placeholder(mut self, text: impl Into<String>) -> Self {
		self.placeholder = Some(text.into());
		self
	}

	/// 没选中带图标的项时显示的图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn variant(mut self, variant: SelectVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn error(mut self, message: impl Into<String>) -> Self {
		self.error = Some(message.into());
		self
	}

	/// 字段宽度,CSS 长度,如 `"220px"`、`"100%"`。
	pub fn width(mut self, width: impl Into<String>) -> Self {
		self.width = Some(width.into());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// `root` 是 [`Select::mount`] 的返回值;返回按钮元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("SelectTrigger mounts inside a Select");
		let field = element(doc, root, Tag::Div, "zx-select");
		doc.set_attr(field, "data-part", "field");
		if let Some(width) = &self.width {
			doc.set_style(field, &format!("width: {width}"));
		}

		let button = element(doc, field, Tag::Button, "");
		doc.set_attr(button, "type", "button");
		doc.set_attr(button, "role", "combobox");
		doc.set_attr(button, "data-part", "trigger");
		doc.set_attr(button, "data-variant", match self.variant {
			SelectVariant::Bordered => "bordered",
			SelectVariant::Borderless => "borderless",
		});
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		doc.set_attr(button, "id", id);
		if let Some(label) = self.label {
			doc.set_attr(button, "aria-label", label);
		}
		if inner.required {
			doc.set_attr(button, "aria-required", "true");
		}

		let part = |doc: &mut Document, name: &'static str| {
			let node = element(doc, button, Tag::Span, "");
			doc.set_attr(node, "data-part", name);
			node
		};
		let icon = part(doc, "icon");
		doc.set_attr(icon, "aria-hidden", "true");
		let value = part(doc, "value");
		let chevron = part(doc, "chevron");
		doc.set_attr(chevron, "aria-hidden", "true");
		Glyph::ChevronDown.mount(doc, chevron);

		*inner.trigger.borrow_mut() = Some(TriggerParts {
			button,
			icon,
			value,
			placeholder: self.placeholder.unwrap_or_else(|| PLACEHOLDER.to_owned()),
			fallback: self.icon,
			shown: None,
		});
		inner.sync_trigger(doc);

		// 要先于菜单的监听:打字换值和进行中的打字匹配里的空格不该打开弹层。
		let weak = Rc::downgrade(&inner);
		doc.on(button, EventKind::KeyDown, move |doc, ev| {
			let Some(inner) = weak.upgrade() else {
				return;
			};
			if ev.mods.primary
				|| ev.mods.secondary
				|| ev.mods.alt
				|| inner.disabled.get()
				|| menu::is_open(doc, inner.root)
			{
				return;
			}
			let c = match ev.key {
				Some(Key::Char(c)) => c,
				Some(Key::Space) if inner.typeahead.borrow().pending(doc.now) => ' ',
				_ => return,
			};
			ev.prevent();
			ev.stop();
			inner.type_value(doc, c);
		});
		menu::attach_trigger(doc, button, TriggerOptions {
			disabled: self.disabled,
			open_on_hover: false,
			delay: 0.0,
			close_delay: 0.0,
		});
		if self.disabled || inner.disabled.get() {
			doc.set_attr(button, "disabled", true);
		}
		if let Some(error) = self.error {
			set_error(doc, root, Some(&error));
		}
		button
	}
}

/// 弹层与其中的选项。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct SelectContent {
	render: Render,
}

impl SelectContent {
	pub fn new(render: impl Fn(&mut SelectList) + 'static) -> Self {
		Self { render: Rc::new(render) }
	}

	/// `root` 是 [`Select::mount`] 的返回值;返回面板元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("SelectContent mounts inside a Select");
		*inner.render.borrow_mut() = Some(self.render);
		inner.sync_trigger(doc);
		let weak = Rc::downgrade(&inner);
		let panel = menu::mount_content(
			doc,
			root,
			Rc::new(move |rows| {
				if let Some(inner) = weak.upgrade() {
					inner.rows(rows);
				}
			}),
			false,
			Placing::default(),
		);
		doc.add_class(panel, "zx-select-popup");
		panel
	}
}

/// 当前值,空串表示没选。
pub fn value(doc: &Document, root: NodeId) -> String {
	inner(doc, root).map_or_else(String::new, |inner| inner.value.borrow().clone())
}

/// 从外部改值(受控时由使用者调用);不触发 `on_value_change`。
pub fn set_value(doc: &mut Document, root: NodeId, value: &str) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	value.clone_into(&mut inner.value.borrow_mut());
	refresh(doc, root);
}

/// 选项读到的数据在外部变化后,重新列一遍。
pub fn refresh(doc: &mut Document, root: NodeId) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	inner.sync_trigger(doc);
	menu::refresh(doc, root);
}

/// 禁用或启用整个 Select:打不开,也不能聚焦。
pub fn set_disabled(doc: &mut Document, root: NodeId, disabled: bool) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	inner.disabled.set(disabled);
	menu::set_disabled(doc, root, disabled);
	if let Some(button) = inner.trigger.borrow().as_ref().map(|t| t.button) {
		if disabled {
			doc.set_attr(button, "disabled", true);
		} else {
			doc.remove_attr(button, "disabled");
		}
	}
}

/// 显示或撤掉 trigger 下方的错误。
pub fn set_error(doc: &mut Document, root: NodeId, message: Option<&str>) {
	let Some(button) = inner(doc, root)
		.and_then(|inner| inner.trigger.borrow().as_ref().map(|t| t.button))
	else {
		return;
	};
	let Some(field) = doc.parent(button) else {
		return;
	};
	let shown = doc.children(field).iter().copied().find(|&n| n != button);
	let error_id = doc
		.attr(button, "id")
		.and_then(|v| v.text().map(|id| format!("{id}-error")));
	let Some(error_id) = error_id else {
		return;
	};
	let mut described: Vec<String> = doc
		.attr(button, "aria-describedby")
		.and_then(|v| v.text().map(|t| t.into_owned()))
		.unwrap_or_default()
		.split_whitespace()
		.filter(|id| *id != error_id)
		.map(str::to_owned)
		.collect();
	match message {
		Some(message) => {
			let node = shown.unwrap_or_else(|| {
				let node = element(doc, field, Tag::Span, "");
				doc.set_attr(node, "data-part", "error");
				doc.set_attr(node, "id", error_id.clone());
				node
			});
			doc.set_text(node, message);
			doc.set_attr(button, "data-invalid", true);
			doc.set_attr(button, "aria-invalid", "true");
			described.push(error_id);
		},
		None => {
			if let Some(node) = shown {
				doc.remove(node);
			}
			doc.remove_attr(button, "data-invalid");
			doc.remove_attr(button, "aria-invalid");
		},
	}
	if described.is_empty() {
		doc.remove_attr(button, "aria-describedby");
	} else {
		doc.set_attr(button, "aria-describedby", described.join(" "));
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	if !class.is_empty() {
		doc.add_class(node, class);
	}
	doc.append(parent, node);
	node
}
