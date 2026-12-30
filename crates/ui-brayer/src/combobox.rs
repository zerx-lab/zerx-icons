//! `Combobox`:输入即过滤的下拉选择,单选或多选(chip)。行为见 `components/combobox/craft.md`。
//! 弹层与行来自 [`crate::menu`],焦点始终留在输入框。
//!
//! ```ignore
//! let root = Combobox::new(["Next.js", "Nuxt"]).mount(doc, parent);
//! ComboboxInput::new().aria_label("Framework").width("240px").mount(doc, root);
//! ComboboxContent::new().empty("No framework found").mount(doc, root);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	base::Input as BaseInput,
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{
		Document, EventKind, Key, NodeId, PointerButton, PointerType, ScrollBlock, Sheet, Tag,
		css::Property, top_layer::Anchor,
	},
};

use crate::{
	BadgeColor, Glyph,
	input::unique_id,
	menu::{self, Edge, Initial, MenuAlign, MenuEmpty, MenuItem, MenuSide, Placing, Rows, Traits},
	primitives::{Layout, LayoutItem, Tier, height, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("combobox.css");

pub(crate) const PLACEHOLDER: &str = "Search…";
/// 新建行的值:私有区字符开头,不与使用者的值冲突。
const CREATE: &str = "\u{E000}create";

type Slot = Rc<dyn Fn(&mut Document, NodeId)>;
type Filter = Rc<dyn Fn(&ComboboxItemData, &str) -> bool>;
type OnValue = Rc<dyn Fn(&mut Document, &[String])>;
type OnOpen = Rc<dyn Fn(&mut Document, bool)>;
type OnCreate = Rc<dyn Fn(&mut Document, &str) -> Option<ComboboxItemData>>;
type CreateLabel = Rc<dyn Fn(&str) -> String>;
type RenderItem = Rc<dyn Fn(&ComboboxItemData) -> ComboboxItem>;

/// 一个选项。字符串可直接转换,同时作为值和标签。
#[derive(Clone)]
pub struct ComboboxItemData {
	pub(crate) value:    String,
	pub(crate) label:    String,
	pub(crate) icon:     Option<AnyIcon>,
	pub(crate) color:    Option<BadgeColor>,
	pub(crate) disabled: bool,
}

impl ComboboxItemData {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self {
			value:    value.into(),
			label:    label.into(),
			icon:     None,
			color:    None,
			disabled: false,
		}
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 多选 chip 的底色,取 `Badge` 的颜色。
	pub fn color(mut self, color: BadgeColor) -> Self {
		self.color = Some(color);
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn value(&self) -> &str {
		&self.value
	}

	pub fn label(&self) -> &str {
		&self.label
	}
}

impl From<&str> for ComboboxItemData {
	fn from(value: &str) -> Self {
		Self::new(value, value)
	}
}

impl From<String> for ComboboxItemData {
	fn from(value: String) -> Self {
		Self::new(value.clone(), value)
	}
}

/// 列表里的一行,由 [`ComboboxContent::render_item`] 返回。
#[derive(Clone)]
pub struct ComboboxItem {
	pub(crate) value:    String,
	pub(crate) icon:     Option<AnyIcon>,
	pub(crate) disabled: bool,
	pub(crate) content:  Option<Slot>,
}

impl ComboboxItem {
	pub fn new(value: impl Into<String>) -> Self {
		Self { value: value.into(), icon: None, disabled: false, content: None }
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 代替标签文字的内容。
	pub fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	/// 数据自带图标与禁用状态的默认行。
	pub(crate) fn of(data: &ComboboxItemData) -> Self {
		Self {
			value:    data.value.clone(),
			icon:     data.icon,
			disabled: data.disabled,
			content:  None,
		}
	}
}

/// 字段外观。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxVariant {
	#[default]
	Bordered,
	Borderless,
}

impl ComboboxVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Bordered => "bordered",
			Self::Borderless => "borderless",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"bordered" => Some(Self::Bordered),
			"borderless" => Some(Self::Borderless),
			_ => None,
		}
	}
}

#[derive(Clone, Copy)]
struct Field {
	field:   NodeId,
	control: NodeId,
	input:   NodeId,
	chips:   Option<NodeId>,
	clear:   Option<NodeId>,
	toggle:  NodeId,
}

struct Chip {
	value: String,
	key:   u64,
	node:  NodeId,
}

#[derive(Default)]
struct Chips {
	layout: Option<Layout>,
	list:   Vec<Chip>,
	next:   u64,
}

#[derive(Clone, Default)]
struct Content {
	empty:        Option<String>,
	all_selected: Option<String>,
	render:       Option<RenderItem>,
}

struct Inner {
	root:            NodeId,
	multiple:        bool,
	hide_selected:   bool,
	required:        bool,
	name:            Option<String>,
	items:           RefCell<Vec<ComboboxItemData>>,
	selected:        RefCell<Vec<String>>,
	controlled:      bool,
	open:            Cell<bool>,
	open_controlled: bool,
	disabled:        Cell<bool>,
	/// 使用者正在改框内文字;否则框里是选中项的标签。
	editing:         Cell<bool>,
	query:           RefCell<String>,
	filter:          Option<Filter>,
	on_create:       Option<OnCreate>,
	create_label:    Option<CreateLabel>,
	on_value_change: Option<OnValue>,
	on_open_change:  Option<OnOpen>,
	field:           Cell<Option<Field>>,
	chips:           RefCell<Chips>,
	content:         RefCell<Content>,
}

struct Handle(Rc<Inner>);

fn inner(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 根,持有选项、选中值与开合状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Combobox {
	items:           Vec<ComboboxItemData>,
	multiple:        bool,
	value:           Option<Vec<String>>,
	default_value:   Vec<String>,
	on_value_change: Option<OnValue>,
	open:            Option<bool>,
	default_open:    bool,
	on_open_change:  Option<OnOpen>,
	filter:          Option<Filter>,
	on_create:       Option<OnCreate>,
	create_label:    Option<CreateLabel>,
	hide_selected:   bool,
	disabled:        bool,
	name:            Option<String>,
	required:        bool,
	size:            Option<Size>,
}

impl Combobox {
	pub fn new<T: Into<ComboboxItemData>>(items: impl IntoIterator<Item = T>) -> Self {
		Self { items: items.into_iter().map(Into::into).collect(), ..Self::default() }
	}

	/// 可选多个,字段里显示 chip(配 [`ComboboxChips`])。
	pub fn multiple(mut self, multiple: bool) -> Self {
		self.multiple = multiple;
		self
	}

	/// 受控的选中值;单选时最多一个。之后用 [`set_value`] 改。
	pub fn value<V: Into<String>>(mut self, value: impl IntoIterator<Item = V>) -> Self {
		self.value = Some(value.into_iter().map(Into::into).collect());
		self
	}

	pub fn default_value<V: Into<String>>(mut self, value: impl IntoIterator<Item = V>) -> Self {
		self.default_value = value.into_iter().map(Into::into).collect();
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &[String]) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 受控的打开状态;之后用 [`set_open`] 改。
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

	/// 替换默认的不区分大小写包含匹配;参数是选项与去掉首尾空白的查询。
	pub fn filter(mut self, f: impl Fn(&ComboboxItemData, &str) -> bool + 'static) -> Self {
		self.filter = Some(Rc::new(f));
		self
	}

	/// 没有标签与查询完全相同时给出新建行。返回的项加进选项(已有同值的不重复加)并选中。
	pub fn on_create(
		mut self,
		f: impl Fn(&mut Document, &str) -> Option<ComboboxItemData> + 'static,
	) -> Self {
		self.on_create = Some(Rc::new(f));
		self
	}

	/// 新建行的文字,默认 `Create “查询”`。
	pub fn create_label(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
		self.create_label = Some(Rc::new(f));
		self
	}

	/// 仅多选:已选项从列表移除。
	pub fn hide_selected(mut self, hide: bool) -> Self {
		self.hide_selected = hide;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 写到输入框的 `name`;框架没有表单提交,取值用 [`value`]。
	pub fn name(mut self, name: impl Into<String>) -> Self {
		self.name = Some(name.into());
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

	/// 返回根元素;字段与 [`ComboboxContent`] 装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let open = Rc::new(RefCell::new(None::<std::rc::Weak<Inner>>));
		let link = open.clone();
		let request: menu::OnOpenChange = Rc::new(move |doc, open| {
			let inner = link.borrow().as_ref().and_then(std::rc::Weak::upgrade);
			if let Some(inner) = inner {
				inner.set_intent(doc, open);
			}
		});
		let root =
			menu::mount_root(doc, parent, self.size, self.disabled, Some(false), false, Some(request));
		theme::use_sheet(doc, &SHEET);
		menu::set_traits(doc, root, Traits {
			listbox: true,
			edge: Edge::Clear,
			initial: Initial::First,
			fit_anchor: true,
			shield_hole: true,
			..Traits::default()
		});
		let inner = Rc::new(Inner {
			root,
			multiple: self.multiple,
			hide_selected: self.hide_selected,
			required: self.required,
			name: self.name,
			items: RefCell::new(self.items),
			controlled: self.value.is_some(),
			selected: RefCell::new(self.value.unwrap_or(self.default_value)),
			open: Cell::new(self.open.unwrap_or(self.default_open)),
			open_controlled: self.open.is_some(),
			disabled: Cell::new(self.disabled),
			editing: Cell::new(false),
			query: RefCell::default(),
			filter: self.filter,
			on_create: self.on_create,
			create_label: self.create_label,
			on_value_change: self.on_value_change,
			on_open_change: self.on_open_change,
			field: Cell::new(None),
			chips: RefCell::default(),
			content: RefCell::default(),
		});
		*open.borrow_mut() = Some(Rc::downgrade(&inner));
		doc.set_state(root, Handle(inner));
		root
	}
}

impl Inner {
	/// 单选时框里应显示的标签。
	fn label_text(&self) -> String {
		if self.multiple {
			return String::new();
		}
		let selected = self.selected.borrow();
		let Some(value) = selected.first() else {
			return String::new();
		};
		let items = self.items.borrow();
		items
			.iter()
			.find(|item| &item.value == value)
			.map_or_else(|| value.clone(), |item| item.label.clone())
	}

	/// 使用者要打开或关闭:受控时只通知。
	fn set_intent(self: &Rc<Self>, doc: &mut Document, open: bool) {
		if (open && self.disabled.get()) || self.open.get() == open {
			return;
		}
		if !self.open_controlled {
			self.open.set(open);
			self.apply(doc);
		}
		if let Some(on_change) = &self.on_open_change {
			on_change(doc, open);
		}
	}

	/// 让弹层对齐到打开状态。
	fn apply(self: &Rc<Self>, doc: &mut Document) {
		let open = self.open.get() && !self.disabled.get();
		let was = menu::is_open(doc, self.root);
		if open != was {
			menu::set_open(doc, self.root, open);
		}
		self.sync_open(doc);
		if was && !open {
			// 不选任何项就关闭:框里文字恢复,查询清空。
			self.reset(doc);
		}
	}

	fn sync_open(&self, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		let open = menu::is_open(doc, self.root);
		set_flag(doc, field.field, "data-popup-open", open);
		doc.set_attr(field.input, "aria-expanded", if open { "true" } else { "false" });
		let panel = menu::parts(doc, self.root).map(|parts| parts.panel);
		match panel.and_then(|panel| attr(doc, panel, "id")) {
			Some(id) if open => doc.set_attr(field.input, "aria-controls", id),
			_ => doc.remove_attr(field.input, "aria-controls"),
		}
	}

	fn reset(self: &Rc<Self>, doc: &mut Document) {
		self.editing.set(false);
		self.query.borrow_mut().clear();
		self.sync_field(doc);
	}

	/// 框内文字、chip 与按钮跟上状态。
	fn sync_field(self: &Rc<Self>, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		if let Some(container) = field.chips {
			self.sync_chips(doc, field, container);
		}
		if !self.editing.get() {
			let text = self.label_text();
			if doc.input_value(field.input) != text {
				doc.set_input_value(field.input, &text);
			}
		}
		let has = !self.selected.borrow().is_empty();
		set_flag(doc, field.field, "data-has-chips", field.chips.is_some() && has);
		let length = doc.input_value(field.input).chars().count();
		if field.chips.is_some() {
			// 多选时输入框按已输入的字数占宽,放不下才换行。
			doc.style(field.input).text(Property::Width, &format!("{}ch", length + 1));
		}
		if let Some(clear) = field.clear {
			set_flag(doc, clear, "data-empty", !has && length == 0);
		}
		let placeholder = attr(doc, field.input, "data-placeholder").unwrap_or_default();
		let shown = if field.chips.is_some() && has { "" } else { &placeholder };
		if attr(doc, field.input, "placeholder").unwrap_or_default() != shown {
			doc.set_attr(field.input, "placeholder", shown.to_owned());
		}
	}

	fn sync_chips(self: &Rc<Self>, doc: &mut Document, field: Field, container: NodeId) {
		let selected = self.selected.borrow().clone();
		let changed = !self
			.chips
			.borrow()
			.list
			.iter()
			.map(|chip| &chip.value)
			.eq(selected.iter());
		if !changed {
			return;
		}
		let from = height::hold(doc, field.control);
		let old = std::mem::take(&mut self.chips.borrow_mut().list);
		let mut old: Vec<Option<Chip>> = old.into_iter().map(Some).collect();
		let mut list = Vec::with_capacity(selected.len());
		for value in selected {
			let kept = old
				.iter_mut()
				.find(|chip| chip.as_ref().is_some_and(|c| c.value == value))
				.and_then(Option::take);
			let chip = kept.unwrap_or_else(|| {
				let node = self.build_chip(doc, container, &value);
				doc.insert_before(container, node, Some(field.input));
				let mut chips = self.chips.borrow_mut();
				chips.next += 1;
				Chip { value, key: chips.next, node }
			});
			list.push(chip);
		}
		let items: Vec<LayoutItem> =
			list.iter().map(|chip| LayoutItem::new(chip.key, chip.node)).collect();
		let layout = self.chips.borrow().layout.clone();
		match layout {
			Some(layout) => layout.set(doc, &items),
			None => {
				let layout = Layout::attach(doc, container, &items);
				self.chips.borrow_mut().layout = Some(layout);
			},
		}
		self.chips.borrow_mut().list = list;
		height::release(doc, field.control, from, Tier::Fast);
	}

	fn build_chip(self: &Rc<Self>, doc: &mut Document, container: NodeId, value: &str) -> NodeId {
		let (label, color) = {
			let items = self.items.borrow();
			items.iter().find(|item| item.value == value).map_or_else(
				|| (value.to_owned(), None),
				|item| (item.label.clone(), item.color),
			)
		};
		let chip = doc.create(Tag::Span);
		doc.set_attr(chip, "data-part", "chip");
		doc.set_attr(chip, "data-value", value.to_owned());
		if let Some(color) = color {
			doc.set_attr(chip, "data-color", color.as_str());
		}
		doc.set_attr(chip, "role", "group");
		doc.set_attr(chip, "tabindex", "-1");
		doc.set_attr(chip, "aria-label", label.clone());
		let text = child(doc, chip, Tag::Span, "chip-label");
		doc.set_text(text, &label);
		let remove = button(doc, chip, "chip-remove", &format!("Remove {label}"), Glyph::Close);
		doc.set_attr(remove, "tabindex", "-1");
		set_flag(doc, remove, "disabled", self.disabled.get());
		let (this, value_of) = (Rc::downgrade(self), value.to_owned());
		doc.on(remove, EventKind::Click, move |doc, _| {
			if let Some(this) = this.upgrade() {
				this.remove(doc, &value_of);
				this.focus_input(doc);
			}
		});
		let (this, value_of) = (Rc::downgrade(self), value.to_owned());
		doc.on(chip, EventKind::KeyDown, move |doc, ev| {
			let (Some(this), Some(key)) = (this.upgrade(), ev.key) else {
				return;
			};
			if ev.mods.primary || ev.mods.secondary || ev.mods.alt {
				return;
			}
			if this.chip_key(doc, container, &value_of, key) {
				ev.prevent();
				ev.stop();
			}
		});
		chip
	}

	/// chip 上的按键;返回是否拦下默认行为。
	fn chip_key(self: &Rc<Self>, doc: &mut Document, container: NodeId, value: &str, key: Key) -> bool {
		let Some(field) = self.field.get() else {
			return false;
		};
		let (at, nodes): (Option<usize>, Vec<NodeId>) = {
			let chips = self.chips.borrow();
			(
				chips.list.iter().position(|chip| chip.value == value),
				chips.list.iter().map(|chip| chip.node).collect(),
			)
		};
		let Some(at) = at else {
			return false;
		};
		let (back, forward) = if menu::is_rtl(doc, container) {
			(Key::Right, Key::Left)
		} else {
			(Key::Left, Key::Right)
		};
		if key == back {
			if let Some(&node) = at.checked_sub(1).and_then(|i| nodes.get(i)) {
				doc.focus(node);
			}
			true
		} else if key == forward {
			doc.focus(nodes.get(at + 1).copied().unwrap_or(field.input));
			true
		} else if matches!(key, Key::Backspace | Key::Delete) {
			self.remove(doc, value);
			// 焦点给同位置的下一个,没有则前一个,再没有给输入框。
			let next = {
				let chips = self.chips.borrow();
				chips
					.list
					.get(at)
					.or_else(|| at.checked_sub(1).and_then(|i| chips.list.get(i)))
					.map(|chip| chip.node)
			};
			doc.focus(next.unwrap_or(field.input));
			true
		} else if matches!(key, Key::Down | Key::Up) {
			self.focus_input(doc);
			self.open_at(doc, key == Key::Up);
			true
		} else if matches!(key, Key::Enter | Key::Space) {
			self.focus_input(doc);
			true
		} else {
			// 字符落进输入框。
			if matches!(key, Key::Char(_)) {
				self.focus_input(doc);
			}
			false
		}
	}

	fn focus_input(&self, doc: &mut Document) {
		if let Some(field) = self.field.get() {
			doc.focus(field.input);
		}
	}

	/// 使用者改了选择:非受控时自己记下,变了才通知。
	fn commit(self: &Rc<Self>, doc: &mut Document, next: Vec<String>) {
		if *self.selected.borrow() == next {
			return;
		}
		if !self.controlled {
			self.selected.borrow_mut().clone_from(&next);
			self.sync_field(doc);
			menu::refresh(doc, self.root);
		}
		if let Some(on_change) = &self.on_value_change {
			on_change(doc, &next);
		}
	}

	fn remove(self: &Rc<Self>, doc: &mut Document, value: &str) {
		let next: Vec<String> = self
			.selected
			.borrow()
			.iter()
			.filter(|v| *v != value)
			.cloned()
			.collect();
		self.commit(doc, next);
	}

	/// 清掉选择和文字。
	fn clear(self: &Rc<Self>, doc: &mut Document) {
		self.commit(doc, Vec::new());
		self.reset(doc);
		menu::refresh(doc, self.root);
	}

	/// 点选一行之后:单选换值并关闭;多选切换勾选,只有过滤状态下选才关闭。
	fn pick(self: &Rc<Self>, doc: &mut Document, value: &str) {
		if !self.multiple {
			self.commit(doc, vec![value.to_owned()]);
			self.set_intent(doc, false);
			self.reset(doc);
			return;
		}
		let filtered = !self.query.borrow().trim().is_empty();
		let mut next = self.selected.borrow().clone();
		match next.iter().position(|v| v == value) {
			Some(i) => {
				next.remove(i);
			},
			None => next.push(value.to_owned()),
		}
		self.commit(doc, next);
		if filtered {
			self.set_intent(doc, false);
			self.reset(doc);
		}
	}

	fn create(self: &Rc<Self>, doc: &mut Document) {
		let Some(on_create) = self.on_create.clone() else {
			return;
		};
		let query = self.query.borrow().trim().to_owned();
		if let Some(item) = on_create(doc, &query) {
			let value = item.value.clone();
			{
				let mut items = self.items.borrow_mut();
				if !items.iter().any(|other| other.value == value) {
					items.push(item);
				}
			}
			let mut next = self.selected.borrow().clone();
			if !next.contains(&value) {
				if self.multiple {
					next.push(value);
				} else {
					next = vec![value];
				}
				self.commit(doc, next);
			}
		}
		self.set_intent(doc, false);
		self.reset(doc);
	}

	/// 弹层里的行。
	fn rows(self: &Rc<Self>, rows: &mut Rows) {
		let content = self.content.borrow().clone();
		let needle = self.query.borrow().trim().to_owned();
		let lower = needle.to_lowercase();
		let selected = self.selected.borrow().clone();
		let hiding = self.multiple && self.hide_selected;
		let items = self.items.borrow();
		let mut shown = 0;
		for item in items.iter() {
			let matches = needle.is_empty()
				|| match &self.filter {
					Some(filter) => filter(item, &needle),
					None => item.label.to_lowercase().contains(&lower),
				};
			if !matches || (hiding && selected.contains(&item.value)) {
				continue;
			}
			shown += 1;
			let spec = content
				.render
				.as_ref()
				.map_or_else(|| ComboboxItem::of(item), |render| render(item));
			rows.add(self.row(item, spec, &selected));
		}
		let creatable = self.on_create.is_some()
			&& !needle.is_empty()
			&& !items.iter().any(|item| item.label.to_lowercase() == lower);
		if creatable {
			let label = self
				.create_label
				.as_ref()
				.map_or_else(|| format!("Create “{needle}”"), |f| f(&needle));
			let this = Rc::downgrade(self);
			rows.add(
				MenuItem::new(label)
					.value(CREATE)
					.icon(Glyph::Plus)
					.close_on_click(false)
					.on_select(move |doc| {
						if let Some(this) = this.upgrade() {
							this.create(doc);
						}
					}),
			);
		} else if shown == 0 {
			let all = hiding && needle.is_empty() && !items.is_empty();
			let text = content.all_selected.filter(|_| all).or(content.empty);
			if let Some(text) = text {
				rows.add(MenuEmpty::new(text));
			}
		}
	}

	fn row(
		self: &Rc<Self>,
		data: &ComboboxItemData,
		spec: ComboboxItem,
		selected: &[String],
	) -> MenuItem {
		let (this, value) = (Rc::downgrade(self), spec.value.clone());
		let mut row = MenuItem::new(data.label.clone())
			.checked(selected.contains(&spec.value))
			.value(spec.value)
			.disabled(spec.disabled)
			.close_on_click(false)
			.on_select(move |doc| {
				if let Some(this) = this.upgrade() {
					this.pick(doc, &value);
				}
			});
		if let Some(icon) = spec.icon {
			row = row.icon(icon);
		}
		if let Some(content) = spec.content {
			row = row.content(move |doc, slot| content(doc, slot));
		}
		row
	}

	/// 打开;`last` 时高亮末行。
	fn open_at(self: &Rc<Self>, doc: &mut Document, last: bool) {
		self.set_intent(doc, true);
		if last && menu::is_open(doc, self.root) {
			highlight_end(doc, self.root, true);
		}
	}

	/// 输入框里的文字变了。
	fn typed(self: &Rc<Self>, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		self.editing.set(true);
		if menu::composing(doc, field.input) {
			self.sync_field(doc);
			return;
		}
		let text = doc.input_value(field.input).to_owned();
		let emptied = !self.multiple && text.is_empty() && !self.selected.borrow().is_empty();
		*self.query.borrow_mut() = text;
		self.set_intent(doc, true);
		menu::refresh(doc, self.root);
		highlight_end(doc, self.root, false);
		if emptied {
			self.commit(doc, Vec::new());
		}
		self.sync_field(doc);
	}

	fn input_key(self: &Rc<Self>, doc: &mut Document, key: Key, field: Field) -> Handled {
		let open = menu::is_open(doc, self.root);
		match key {
			Key::Down | Key::Up if !open => {
				self.open_at(doc, key == Key::Up);
				Handled::Claim
			},
			Key::Escape if !open => {
				if self.selected.borrow().is_empty() && doc.input_value(field.input).is_empty() {
					return Handled::Pass;
				}
				self.clear(doc);
				Handled::Claim
			},
			Key::Tab => {
				self.set_intent(doc, false);
				Handled::Pass
			},
			Key::Backspace if self.multiple && doc.input_value(field.input).is_empty() => {
				let last = self.selected.borrow().last().cloned();
				if let Some(value) = last {
					self.remove(doc, &value);
				}
				Handled::Claim
			},
			Key::Left | Key::Right if self.multiple => {
				let toward = if menu::is_rtl(doc, field.field) { Key::Right } else { Key::Left };
				let node = doc.node(field.input).input();
				let at_start = node.caret() == 0 && node.anchor() == 0;
				let last = self.chips.borrow().list.last().map(|chip| chip.node);
				match last {
					Some(chip) if key == toward && at_start => {
						doc.focus(chip);
						Handled::Claim
					},
					_ => Handled::Pass,
				}
			},
			_ => Handled::Pass,
		}
	}

	/// 字段上的按下(触屏是点击):聚焦输入框并开合。
	fn press(self: &Rc<Self>, doc: &mut Document, target: NodeId, field: Field) {
		doc.focus(field.input);
		let on_toggle = doc.inclusive_ancestors(target).any(|n| n == field.toggle);
		if on_toggle && menu::is_open(doc, self.root) {
			self.set_intent(doc, false);
		} else {
			self.set_intent(doc, true);
		}
	}
}

/// 按键处理结果。
enum Handled {
	/// 拦下默认行为,不再往菜单传。
	Claim,
	Pass,
}

/// 高亮并滚到首行或末行;上一处高亮先熄灭,不从旧行滑过来。
pub(crate) fn highlight_end(doc: &mut Document, root: NodeId, last: bool) {
	let rows = menu::enabled_rows(doc, root);
	let row = if last { rows.last() } else { rows.first() }.copied();
	menu::set_active(doc, root, None);
	if let Some(row) = row {
		menu::set_active(doc, root, Some(row));
		if let Some(parts) = menu::parts(doc, root) {
			doc.scroll_into_view_within(row, parts.list, ScrollBlock::Nearest);
		}
	}
}

/// 弹层的定位参数。
#[derive(Clone, Copy, Default)]
pub(crate) struct Position {
	pub side:              Option<MenuSide>,
	pub align:             Option<MenuAlign>,
	pub side_offset:       Option<f32>,
	pub collision_padding: f32,
}

impl Position {
	pub(crate) fn placing(self) -> Placing {
		let default = Placing::default();
		Placing {
			side: self.side.unwrap_or(default.side),
			align: self.align.unwrap_or(default.align),
			side_offset: self.side_offset.unwrap_or(default.side_offset),
			collision_padding: self.collision_padding,
			..default
		}
	}
}

/// 单选字段([`ComboboxInput`])与多选字段([`ComboboxChips`])的配置。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ComboboxField<const CHIPS: bool> {
	id:          Option<String>,
	label:       Option<String>,
	placeholder: Option<String>,
	icon:        Option<AnyIcon>,
	variant:     ComboboxVariant,
	error:       Option<String>,
	clearable:   bool,
	size:        Option<Size>,
	width:       Option<String>,
	disabled:    bool,
}

/// 单选字段。
pub type ComboboxInput = ComboboxField<false>;
/// 多选字段:输入框前排 chip。
pub type ComboboxChips = ComboboxField<true>;

impl<const CHIPS: bool> ComboboxField<CHIPS> {
	pub fn new() -> Self {
		Self::default()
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

	/// 默认 `Search…`;有 chip 时不显示。
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = Some(placeholder.into());
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn variant(mut self, variant: ComboboxVariant) -> Self {
		self.variant = variant;
		self
	}

	/// 字段下方的错误,同时给描边着色。
	pub fn error(mut self, message: impl Into<String>) -> Self {
		self.error = Some(message.into());
		self
	}

	/// 显示清除选择与文字的按钮。
	pub fn clearable(mut self, clearable: bool) -> Self {
		self.clearable = clearable;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 字段宽度,CSS 长度。
	pub fn width(mut self, width: impl Into<String>) -> Self {
		self.width = Some(width.into());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// `root` 是 [`Combobox::mount`] 的返回值;返回输入框。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("a ComboboxField mounts inside a Combobox");
		if self.disabled {
			inner.disabled.set(true);
			menu::set_disabled(doc, root, true);
		}
		let off = inner.disabled.get();

		let field = doc.create(Tag::Div);
		doc.add_class(field, "zx-combobox");
		doc.set_attr(field, "data-part", "field");
		doc.set_attr(field, "data-variant", self.variant.as_str());
		set_flag(doc, field, "data-multiple", CHIPS);
		set_flag(doc, field, "data-has-icon", self.icon.is_some());
		set_flag(doc, field, "data-disabled", off);
		theme::scope_size(doc, field, self.size);
		if let Some(width) = &self.width {
			doc.set_style(field, &format!("width: {width}"));
		}
		// 排在遮挡层与面板之前。
		let first = doc.children(root).first().copied();
		doc.insert_before(root, field, first);

		let control = child(doc, field, Tag::Div, "control");
		if let Some(icon) = self.icon {
			let slot = child(doc, control, Tag::Span, "icon");
			doc.set_attr(slot, "aria-hidden", "true");
			IconHandle::mount(icon, doc, slot);
		}
		let chips = CHIPS.then(|| child(doc, control, Tag::Div, "chips"));
		let placeholder = self.placeholder.unwrap_or_else(|| PLACEHOLDER.to_owned());
		let mut props = BaseInput::default()
			.placeholder(placeholder.clone())
			.disabled(off);
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let input = doc.mount_component::<BaseInput>(chips.unwrap_or(control), props);
		doc.set_attr(input, "role", "combobox");
		doc.set_attr(input, "data-placeholder", placeholder);
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		doc.set_attr(input, "id", id);
		doc.set_attr(input, "autocomplete", "off");
		doc.set_attr(input, "spellcheck", "false");
		doc.set_attr(input, "aria-autocomplete", "list");
		doc.set_attr(input, "aria-expanded", "false");
		if let Some(name) = &inner.name {
			doc.set_attr(input, "name", name.clone());
		}
		if inner.required {
			doc.set_attr(input, "aria-required", "true");
		}

		let clear = self.clearable.then(|| {
			let clear = button(doc, control, "clear", "Clear", Glyph::Close);
			set_flag(doc, clear, "disabled", off);
			let this = Rc::downgrade(&inner);
			doc.on(clear, EventKind::Click, move |doc, _| {
				if let Some(this) = this.upgrade() {
					this.clear(doc);
					this.focus_input(doc);
				}
			});
			clear
		});
		let toggle = button(doc, control, "toggle", "Open", Glyph::ChevronDown);
		doc.set_attr(toggle, "tabindex", "-1");
		set_flag(doc, toggle, "disabled", off);

		let nodes = Field { field, control, input, chips, clear, toggle };
		inner.field.set(Some(nodes));
		menu::set_focus_mode(doc, root, menu::FocusMode::Virtual(input));
		menu::set_anchor(doc, root, Some(Anchor::Node(control)));
		listen_field(doc, &inner, nodes);
		inner.sync_field(doc);
		if let Some(error) = self.error {
			set_error(doc, root, Some(&error));
		}
		input
	}
}

fn listen_field(doc: &mut Document, inner: &Rc<Inner>, field: Field) {
	let this = Rc::downgrade(inner);
	// 触屏轻点走 `Click`,鼠标和笔按下就生效。
	let pressed = Rc::new(Cell::new(false));
	let mark = pressed.clone();
	doc.on(field.control, EventKind::PointerDown, move |doc, ev| {
		mark.set(false);
		let Some(this) = this.upgrade() else {
			return;
		};
		if ev.pointer.kind == PointerType::Touch
			|| ev.button != PointerButton::Primary
			|| this.disabled.get()
		{
			return;
		}
		let part = part_of(doc, ev.target, field.control);
		match part {
			Some((_, "clear" | "chip-remove")) => ev.prevent(),
			Some((chip, "chip")) => {
				ev.prevent();
				doc.focus(chip);
			},
			_ => {
				mark.set(true);
				if ev.target != field.input {
					ev.prevent();
				}
				this.press(doc, ev.target, field);
			},
		}
	});
	let this = Rc::downgrade(inner);
	doc.on(field.control, EventKind::Click, move |doc, ev| {
		if pressed.replace(false) {
			return;
		}
		let Some(this) = this.upgrade() else {
			return;
		};
		if this.disabled.get()
			|| part_of(doc, ev.target, field.control)
				.is_some_and(|(_, part)| matches!(part, "clear" | "chip-remove" | "chip"))
		{
			return;
		}
		this.press(doc, ev.target, field);
	});
	let this = Rc::downgrade(inner);
	doc.on(field.input, EventKind::Input, move |doc, _| {
		if let Some(this) = this.upgrade() {
			this.typed(doc);
		}
	});
	// 在菜单根的按键监听之前处理。
	let this = Rc::downgrade(inner);
	doc.on(field.input, EventKind::KeyDown, move |doc, ev| {
		let (Some(this), Some(key)) = (this.upgrade(), ev.key) else {
			return;
		};
		// 组字中的按键全部留给输入法。
		if menu::composing(doc, field.input) {
			ev.stop();
			return;
		}
		if ev.mods.primary || ev.mods.secondary || ev.mods.alt || this.disabled.get() {
			return;
		}
		if matches!(this.input_key(doc, key, field), Handled::Claim) {
			ev.prevent();
			ev.stop();
		}
	});
	// 字段换行长高后,遮挡层的挖空跟着走。
	let this = Rc::downgrade(inner);
	resize::watch(doc, field.control, move |doc| {
		if this.upgrade().is_some() {
			menu::set_anchor(doc, field_root(doc, field), Some(Anchor::Node(field.control)));
		}
	});
}

fn field_root(doc: &Document, field: Field) -> NodeId {
	doc.parent(field.field).unwrap_or(field.field)
}

/// `target` 到 `stop` 之间最近的带名部件。
fn part_of(doc: &Document, target: NodeId, stop: NodeId) -> Option<(NodeId, &'static str)> {
	doc.inclusive_ancestors(target)
		.take_while(|&n| n != stop)
		.find_map(|n| {
			let part = attr(doc, n, "data-part")?;
			["clear", "chip-remove", "chip"]
				.into_iter()
				.find(|&name| name == part)
				.map(|name| (n, name))
		})
}

/// 弹层与其中的行、空状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ComboboxContent {
	content:  Content,
	position: Position,
}

impl ComboboxContent {
	pub fn new() -> Self {
		Self::default()
	}

	/// 无匹配时的文字。
	pub fn empty(mut self, text: impl Into<String>) -> Self {
		self.content.empty = Some(text.into());
		self
	}

	/// `hide_selected` 把列表移空时改显示它。
	pub fn all_selected(mut self, text: impl Into<String>) -> Self {
		self.content.all_selected = Some(text.into());
		self
	}

	/// 自定义行;默认显示选项的图标与标签。
	pub fn render_item(
		mut self,
		render: impl Fn(&ComboboxItemData) -> ComboboxItem + 'static,
	) -> Self {
		self.content.render = Some(Rc::new(render));
		self
	}

	/// 优先出现在字段的哪一侧,默认下方,放不下时翻转。
	pub fn side(mut self, side: MenuSide) -> Self {
		self.position.side = Some(side);
		self
	}

	pub fn align(mut self, align: MenuAlign) -> Self {
		self.position.align = Some(align);
		self
	}

	/// 与字段的间距,默认 6。
	pub fn side_offset(mut self, offset: f32) -> Self {
		self.position.side_offset = Some(offset);
		self
	}

	/// 与窗口边保持的最小距离,默认 0。
	pub fn collision_padding(mut self, padding: f32) -> Self {
		self.position.collision_padding = padding;
		self
	}

	/// `root` 是 [`Combobox::mount`] 的返回值;返回面板元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("ComboboxContent mounts inside a Combobox");
		*inner.content.borrow_mut() = self.content;
		let this = Rc::downgrade(&inner);
		let panel = menu::mount_content(
			doc,
			root,
			Rc::new(move |rows| {
				if let Some(this) = this.upgrade() {
					this.rows(rows);
				}
			}),
			inner.multiple,
			self.position.placing(),
		);
		doc.add_class(panel, "zx-combobox-popup");
		if let Some(id) = inner.field.get().and_then(|f| attr(doc, f.input, "id")) {
			doc.set_attr(panel, "aria-labelledby", id);
		}
		if inner.open.get() {
			let this = Rc::downgrade(&inner);
			doc.after_layout(panel, move |doc| {
				if let Some(this) = this.upgrade() {
					this.apply(doc);
				}
			});
		}
		panel
	}
}

/// 当前选中值;单选时最多一个。
pub fn value(doc: &Document, root: NodeId) -> Vec<String> {
	inner(doc, root).map_or_else(Vec::new, |inner| inner.selected.borrow().clone())
}

/// 从外部改选中值(受控时由使用者调用);不触发 `on_value_change`。
pub fn set_value<V: Into<String>>(
	doc: &mut Document,
	root: NodeId,
	value: impl IntoIterator<Item = V>,
) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	*inner.selected.borrow_mut() = value.into_iter().map(Into::into).collect();
	inner.sync_field(doc);
	menu::refresh(doc, root);
}

/// 换一批选项。
pub fn set_items<T: Into<ComboboxItemData>>(
	doc: &mut Document,
	root: NodeId,
	items: impl IntoIterator<Item = T>,
) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	*inner.items.borrow_mut() = items.into_iter().map(Into::into).collect();
	inner.sync_field(doc);
	menu::refresh(doc, root);
}

/// 受控时打开或关闭;不触发 `on_open_change`。
pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	inner.open.set(open);
	inner.apply(doc);
}

/// 禁用或启用整个控件。
pub fn set_disabled(doc: &mut Document, root: NodeId, disabled: bool) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	inner.disabled.set(disabled);
	menu::set_disabled(doc, root, disabled);
	if let Some(field) = inner.field.get() {
		set_flag(doc, field.field, "data-disabled", disabled);
		for node in [Some(field.input), field.clear, Some(field.toggle)].into_iter().flatten() {
			set_flag(doc, node, "disabled", disabled);
		}
		let removes: Vec<NodeId> = inner
			.chips
			.borrow()
			.list
			.iter()
			.filter_map(|chip| doc.children(chip.node).get(1).copied())
			.collect();
		for node in removes {
			set_flag(doc, node, "disabled", disabled);
		}
	}
	if disabled {
		inner.apply(doc);
	}
}

/// 显示或撤掉字段下方的错误。
pub fn set_error(doc: &mut Document, root: NodeId, message: Option<&str>) {
	let Some(field) = inner(doc, root).and_then(|inner| inner.field.get()) else {
		return;
	};
	let shown = doc
		.children(field.field)
		.iter()
		.copied()
		.find(|&n| n != field.control);
	let id = format!("{}-error", attr(doc, field.input, "id").unwrap_or_default());
	set_flag(doc, field.field, "data-invalid", message.is_some());
	match message {
		Some(message) => {
			let node = shown.unwrap_or_else(|| {
				let node = child(doc, field.field, Tag::Span, "error");
				doc.set_attr(node, "id", id.clone());
				node
			});
			doc.set_text(node, message);
			doc.set_attr(field.input, "aria-invalid", "true");
			doc.set_attr(field.input, "aria-describedby", id);
		},
		None => {
			if let Some(node) = shown {
				doc.remove(node);
			}
			doc.remove_attr(field.input, "aria-invalid");
			doc.remove_attr(field.input, "aria-describedby");
		},
	}
}

pub(crate) fn attr(doc: &Document, node: NodeId, name: &str) -> Option<String> {
	doc.attr(node, name).and_then(|v| v.text().map(|t| t.into_owned()))
}

pub(crate) fn set_flag(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

/// 装一个带 `data-part` 的子元素。
pub(crate) fn child(doc: &mut Document, parent: NodeId, tag: Tag, part: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part.to_owned());
	doc.append(parent, node);
	node
}

/// 字段里的图标按钮。
pub(crate) fn button(
	doc: &mut Document,
	parent: NodeId,
	part: &str,
	label: &str,
	glyph: Glyph,
) -> NodeId {
	let node = child(doc, parent, Tag::Button, part);
	doc.set_attr(node, "type", "button");
	doc.set_attr(node, "aria-label", label.to_owned());
	glyph.mount(doc, node);
	node
}
