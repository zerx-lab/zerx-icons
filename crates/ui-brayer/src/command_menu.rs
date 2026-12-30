//! `CommandMenu`:输入行、页签或筛选条、常驻的命令列表与页脚。行为见 `components/command-menu/craft.md`。
//! 行、高亮与滚动条来自 [`crate::menu`],焦点始终留在输入框。面板没有表面,由外层给。
//!
//! ```ignore
//! let menu = CommandMenu::new([CommandMenuItemData::new("new", "New file")]).mount(doc, parent);
//! CommandMenuInput::new().mount(doc, menu);
//! CommandMenuList::new().empty("No matching action").mount(doc, menu);
//! CommandMenuFooter::new().mount(doc, menu);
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
		Document, Event, EventKind, Key, NodeId, ScrollBehavior, Sheet, Tag, css::Property,
	},
};

use crate::{
	Dialog, DialogContent, DialogDescription, DialogSize, DialogTitle, DIALOG_SR_ONLY, Glyph,
	combobox::{attr, child},
	dialog,
	input::unique_id,
	kbd::{KbdGroup, Keys, Shortcut, parse_shortcut},
	menu::{
		self, Edge, FocusMode, Initial, MenuEmpty, MenuItem, MenuLabel, Rows, Traits,
	},
	primitives::{Tier, height},
	tabs::{self, Tabs, TabsItem, TabsList},
	theme::{self, Size},
};

pub use crate::kbd::{KbdGroup as CommandMenuShortcut, ShortcutPlatform as CommandMenuPlatform};

const SHEET: Sheet = sheet!("command_menu.css");

/// 输入框默认的占位文字。
const PLACEHOLDER: &str = "Type a command or search…";
/// 分隔线在这段滚动距离内加深或淡出(px)。
const DIVIDER_RANGE: f32 = 48.0;

type Action = Rc<dyn Fn(&mut Document)>;
type Slot = Rc<dyn Fn(&mut Document, NodeId)>;
type OnSelect = Rc<dyn Fn(&mut Document, &CommandMenuItemData)>;
type OnText = Rc<dyn Fn(&mut Document, &str)>;
type OnOpen = Rc<dyn Fn(&mut Document, bool)>;
type Filter = Rc<dyn Fn(&CommandMenuItemData, &str) -> bool>;
type RenderItem = Rc<dyn Fn(&CommandMenuItemData) -> CommandMenuItem>;

/// 一行命令的数据。
#[derive(Clone, Default)]
pub struct CommandMenuItemData {
	value:       String,
	label:       String,
	action:      Option<String>,
	description: Option<String>,
	icon:        Option<AnyIcon>,
	shortcut:    Option<String>,
	keywords:    Vec<String>,
	group:       Option<String>,
	disabled:    bool,
	destructive: bool,
	on_select:   Option<Action>,
}

impl CommandMenuItemData {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), ..Self::default() }
	}

	/// 页脚显示的动作名,缺省用 `label`。
	pub fn action(mut self, action: impl Into<String>) -> Self {
		self.action = Some(action.into());
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 行尾键帽,只显示不绑定。
	pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
		self.shortcut = Some(shortcut.into());
		self
	}

	/// 只参与过滤的词。
	pub fn keywords<K: Into<String>>(mut self, keywords: impl IntoIterator<Item = K>) -> Self {
		self.keywords = keywords.into_iter().map(Into::into).collect();
		self
	}

	pub fn group(mut self, group: impl Into<String>) -> Self {
		self.group = Some(group.into());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn destructive(mut self, destructive: bool) -> Self {
		self.destructive = destructive;
		self
	}

	pub fn on_select(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.on_select = Some(Rc::new(f));
		self
	}

	pub fn value(&self) -> &str {
		&self.value
	}

	pub fn label(&self) -> &str {
		&self.label
	}

	pub fn description_text(&self) -> Option<&str> {
		self.description.as_deref()
	}
}

/// 列表里的一行,由 [`CommandMenuList::render_item`] 返回。
#[derive(Clone)]
pub struct CommandMenuItem {
	data:    CommandMenuItemData,
	content: Option<Slot>,
}

impl CommandMenuItem {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { data: CommandMenuItemData::new(value, label), content: None }
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.data = self.data.description(description);
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.data = self.data.icon(icon);
		self
	}

	pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
		self.data = self.data.shortcut(shortcut);
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.data = self.data.disabled(disabled);
		self
	}

	pub fn destructive(mut self, destructive: bool) -> Self {
		self.data = self.data.destructive(destructive);
		self
	}

	/// 缺省用数据里这一行的 `on_select`。
	pub fn on_select(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.data = self.data.on_select(f);
		self
	}

	/// 代替标签与说明的内容。
	pub fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	/// 数据原样显示的默认行。
	pub fn of(data: &CommandMenuItemData) -> Self {
		Self { data: data.clone(), content: None }
	}
}

/// 页脚的一条键位提示。
#[derive(Clone)]
pub struct CommandMenuHint {
	label: String,
	keys:  Keys,
}

impl CommandMenuHint {
	pub fn new(label: impl Into<String>, keys: impl Into<Keys>) -> Self {
		Self { label: label.into(), keys: keys.into() }
	}
}

/// 一个页签。
#[derive(Clone)]
pub struct CommandMenuTab {
	value: String,
	label: String,
	icon:  Option<AnyIcon>,
}

impl CommandMenuTab {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), icon: None }
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}
}

/// 默认过滤:查询按空白切词,每个词都要出现在标签、说明或关键词里。
pub fn command_menu_filter(item: &CommandMenuItemData, query: &str) -> bool {
	let mut haystack = item.label.to_lowercase();
	for extra in item.description.iter().chain(&item.keywords) {
		haystack.push(' ');
		haystack.push_str(&extra.to_lowercase());
	}
	query
		.to_lowercase()
		.split_whitespace()
		.all(|word| haystack.contains(word))
}

/// 一段:标题与行在 `items` 里的下标。
struct Section {
	heading: Option<String>,
	items:   Vec<usize>,
}

#[derive(Clone)]
struct TabsState {
	root:          NodeId,
	values:        Rc<[String]>,
	default_value: Rc<str>,
	controlled:    bool,
	on_change:     Option<OnText>,
}

struct Footer {
	node:   NodeId,
	/// 使用者给的提示或内容:整体替换内置的。
	custom: bool,
	action: Option<NodeId>,
	shown:  Option<String>,
}

#[derive(Clone, Default)]
struct ListConfig {
	render: Option<RenderItem>,
	empty:  Option<String>,
}

struct Inner {
	root:            NodeId,
	id:              String,
	items:           RefCell<Vec<CommandMenuItemData>>,
	query:           RefCell<String>,
	/// 重新打开对话框时回到它。
	default_query:   String,
	controlled:      bool,
	on_select:       Option<OnSelect>,
	filter:          Option<Filter>,
	on_query_change: Option<OnText>,
	suggestions:     Vec<String>,
	suggestions_label: String,
	close_on_select: bool,
	/// 在对话框里时是它挂载命令面板的节点。
	dialog:          Option<NodeId>,
	input:           Cell<Option<NodeId>>,
	/// 菜单引擎的面板。
	panel:           Cell<Option<NodeId>>,
	frame:           Cell<Option<(NodeId, NodeId, NodeId)>>,
	list:            RefCell<ListConfig>,
	tabs:            RefCell<Option<TabsState>>,
	footer:          RefCell<Option<Footer>>,
	/// 当前各行的 `value`,变了才重置高亮;首次渲染前是 `None`。
	signature:       RefCell<Option<String>>,
}

struct Handle(Rc<Inner>);

fn inner(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 根。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenu {
	items:             Vec<CommandMenuItemData>,
	query:             Option<String>,
	default_query:     String,
	on_select:         Option<OnSelect>,
	filter:            Option<Filter>,
	on_query_change:   Option<OnText>,
	suggestions:       Vec<String>,
	suggestions_label: Option<String>,
	close_on_select:   Option<bool>,
	size:              Option<Size>,
}

impl CommandMenu {
	pub fn new(items: impl IntoIterator<Item = CommandMenuItemData>) -> Self {
		Self { items: items.into_iter().collect(), ..Self::default() }
	}

	/// 点击或回车一行时调用,在这一行自己的 `on_select` 之后。
	pub fn on_select(
		mut self,
		f: impl Fn(&mut Document, &CommandMenuItemData) + 'static,
	) -> Self {
		self.on_select = Some(Rc::new(f));
		self
	}

	/// 替换默认的 [`command_menu_filter`]。
	pub fn filter(mut self, f: impl Fn(&CommandMenuItemData, &str) -> bool + 'static) -> Self {
		self.filter = Some(Rc::new(f));
		self
	}

	/// 受控的查询;之后用 [`set_query`] 改。
	pub fn query(mut self, query: impl Into<String>) -> Self {
		self.query = Some(query.into());
		self
	}

	pub fn default_query(mut self, query: impl Into<String>) -> Self {
		self.default_query = query.into();
		self
	}

	pub fn on_query_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_query_change = Some(Rc::new(f));
		self
	}

	/// 查询为空时提到最前的行。
	pub fn suggestions<V: Into<String>>(mut self, values: impl IntoIterator<Item = V>) -> Self {
		self.suggestions = values.into_iter().map(Into::into).collect();
		self
	}

	/// 默认 `Suggestions`。
	pub fn suggestions_label(mut self, label: impl Into<String>) -> Self {
		self.suggestions_label = Some(label.into());
		self
	}

	/// 在对话框里时选中后关闭,默认开。
	pub fn close_on_select(mut self, close: bool) -> Self {
		self.close_on_select = Some(close);
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素;各部件按从上到下的顺序装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let dialog = doc
			.inclusive_ancestors(parent)
			.find(|&n| doc.state::<InDialog>(n).is_some());
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-command-menu");
		doc.set_attr(root, "data-part", "root");
		theme::scope_size(doc, root, self.size);
		doc.append(parent, root);
		let id = unique_id(doc);
		let inner = Rc::new(Inner {
			root,
			id,
			items: RefCell::new(self.items),
			controlled: self.query.is_some(),
			query: RefCell::new(self.query.unwrap_or_else(|| self.default_query.clone())),
			default_query: self.default_query,
			on_select: self.on_select,
			filter: self.filter,
			on_query_change: self.on_query_change,
			suggestions: self.suggestions,
			suggestions_label: self
				.suggestions_label
				.unwrap_or_else(|| "Suggestions".to_owned()),
			close_on_select: self.close_on_select.unwrap_or(true),
			dialog,
			input: Cell::new(None),
			panel: Cell::new(None),
			frame: Cell::new(None),
			list: RefCell::default(),
			tabs: RefCell::default(),
			footer: RefCell::default(),
			signature: RefCell::default(),
		});
		doc.set_state(root, Handle(inner));
		if let Some(dialog) = dialog
			&& let Some(state) = doc.state_mut::<InDialog>(dialog)
		{
			state.menus.push(root);
		}
		root
	}
}

impl Inner {
	/// 过滤并分段:分组按首次出现排序,不重新排行;查询为空时建议项提到最前。
	fn sections(&self) -> Vec<Section> {
		let query = self.query.borrow();
		let query = query.trim();
		let items = self.items.borrow();
		let mut rest: Vec<usize> = (0..items.len())
			.filter(|&i| {
				query.is_empty()
					|| match &self.filter {
						Some(filter) => filter(&items[i], query),
						None => command_menu_filter(&items[i], query),
					}
			})
			.collect();
		let mut sections = Vec::new();
		if query.is_empty() && !self.suggestions.is_empty() {
			let picked: Vec<usize> = self
				.suggestions
				.iter()
				.filter_map(|value| items.iter().position(|item| &item.value == value))
				.collect();
			if !picked.is_empty() {
				rest.retain(|i| !picked.contains(i));
				sections.push(Section {
					heading: Some(self.suggestions_label.clone()),
					items:   picked,
				});
			}
		}
		let first = sections.len();
		for i in rest {
			let heading = &items[i].group;
			match sections[first..].iter_mut().find(|s| &s.heading == heading) {
				Some(section) => section.items.push(i),
				None => sections.push(Section { heading: heading.clone(), items: vec![i] }),
			}
		}
		sections
	}

	/// 弹层里的行。
	fn rows(self: &Rc<Self>, rows: &mut Rows) {
		let config = self.list.borrow().clone();
		let sections = self.sections();
		let items = self.items.borrow();
		if sections.is_empty() {
			if let Some(text) = config.empty {
				rows.add(MenuEmpty::new(text));
			}
			return;
		}
		for section in sections {
			rows.group(|group| {
				if let Some(heading) = section.heading {
					group.add(MenuLabel::new(heading));
				}
				for i in section.items {
					let spec = config
						.render
						.as_ref()
						.map_or_else(|| CommandMenuItem::of(&items[i]), |render| render(&items[i]));
					group.add(self.row(spec));
				}
			});
		}
	}

	fn row(self: &Rc<Self>, spec: CommandMenuItem) -> MenuItem {
		let CommandMenuItem { data, content } = spec;
		let (this, value) = (Rc::downgrade(self), data.value.clone());
		let key = data.value.clone();
		let own = data.on_select.clone();
		let (label, description) = (data.label.clone(), data.description.clone());
		let mut row = MenuItem::new(data.label)
			.value(data.value)
			.disabled(data.disabled)
			.destructive(data.destructive)
			.close_on_click(false)
			.on_select(move |doc| {
				if let Some(this) = this.upgrade() {
					this.pick(doc, &value, own.as_ref());
				}
			})
			.content(move |doc, slot| {
				// 页脚按 `value` 找动作名:自定义行的标签可能和数据里的不同。
				if let Some(row) = doc.parent(slot) {
					doc.set_attr(row, "data-value", key.clone());
				}
				let body = child(doc, slot, Tag::Span, "body");
				if let Some(content) = &content {
					content(doc, body);
					return;
				}
				let node = child(doc, body, Tag::Span, "label");
				doc.set_text(node, &label);
				if let Some(description) = &description {
					let node = child(doc, body, Tag::Span, "description");
					doc.set_text(node, description);
				}
			});
		if let Some(icon) = data.icon {
			row = row.icon(icon);
		}
		if let Some(shortcut) = data.shortcut {
			row = row.shortcut(shortcut);
		}
		row
	}

	/// 先调行的回调,再调根的;在对话框里且 `close_on_select` 时关闭。
	fn pick(&self, doc: &mut Document, value: &str, own: Option<&Action>) {
		let item = self.items.borrow().iter().find(|item| item.value == value).cloned();
		// 自定义行没给回调时用数据里这一行的。
		if let Some(own) = own.or_else(|| item.as_ref()?.on_select.as_ref()) {
			own(doc);
		}
		if let Some(on_select) = &self.on_select
			&& let Some(item) = &item
		{
			on_select(doc, item);
		}
		if self.close_on_select
			&& let Some(dialog) = self.dialog
		{
			request(doc, dialog, false);
		}
	}

	/// 行集合可能变了:重新渲染,高亮、空状态、面板高度和页脚跟上。
	fn update(self: &Rc<Self>, doc: &mut Document) {
		let Some(panel) = self.panel.get() else {
			return;
		};
		let Some(parts) = menu::parts(doc, panel) else {
			return;
		};
		let from = height::hold(doc, self.root);
		let visible = doc.box_size(parts.list).h;
		let had_rows = !menu::enabled_rows(doc, panel).is_empty();
		menu::refresh(doc, panel);
		let signature = {
			let items = self.items.borrow();
			self
				.sections()
				.iter()
				.flat_map(|section| &section.items)
				.map(|&i| items[i].value.as_str())
				.collect::<Vec<_>>()
				.join("\n")
		};
		// 无匹配时列表保持最后一次有结果的高度,面板不跳。
		if !signature.is_empty() {
			doc.style(parts.list).set(Property::MinHeight, 0.0);
		} else if had_rows && visible > 0.0 {
			doc.style(parts.list).set(Property::MinHeight, visible);
		}
		let first = self.signature.borrow().is_none();
		// 行集合没变就不重置,即使 `items` 是新数组。
		let changed = self.signature.borrow().as_ref() != Some(&signature);
		if changed {
			*self.signature.borrow_mut() = Some(signature);
		}
		if changed || menu::active_row(doc, panel).is_none() {
			let row = menu::enabled_rows(doc, panel).first().copied();
			self.light(doc, row);
			doc.scroll_to(parts.list, 0.0, 0.0, ScrollBehavior::Instant);
		} else {
			self.sync_footer(doc);
		}
		// 首次显示直接到位。
		if !first {
			height::release(doc, self.root, from, Tier::Moderate);
		}
		self.sync_dividers(doc);
	}

	/// 点亮一行并让页脚跟上。
	fn light(&self, doc: &mut Document, row: Option<NodeId>) {
		if let Some(panel) = self.panel.get() {
			menu::set_active(doc, panel, row);
			self.sync_footer(doc);
		}
	}

	/// 指针换了高亮行:`aria-activedescendant` 与页脚跟上。
	fn follow(&self, doc: &mut Document) {
		let (Some(panel), Some(input)) = (self.panel.get(), self.input.get()) else {
			return;
		};
		if let Some(id) = menu::active_row(doc, panel).and_then(|row| attr(doc, row, "id"))
			&& attr(doc, input, "aria-activedescendant").as_ref() != Some(&id)
		{
			doc.set_attr(input, "aria-activedescendant", id);
			self.sync_footer(doc);
		}
	}

	/// 重新打开对话框等于重新装一次:非受控的查询与页签复原,高亮和滚动回到开头。
	fn reset(self: &Rc<Self>, doc: &mut Document) {
		if !self.controlled {
			self.query.borrow_mut().clone_from(&self.default_query);
		}
		let tabs = self.tabs.borrow().clone();
		if let Some(tabs) = tabs
			&& !tabs.controlled
		{
			tabs::set_value(doc, tabs.root, &tabs.default_value);
		}
		*self.signature.borrow_mut() = None;
		self.sync_input(doc);
		self.update(doc);
	}

	/// 键盘移动:跳过禁用行、首尾相接,目标行滚到中央,首行直接回顶。
	fn move_to(&self, doc: &mut Document, index: usize) {
		let Some(panel) = self.panel.get() else {
			return;
		};
		let rows = menu::enabled_rows(doc, panel);
		let Some(&row) = rows.get(index) else {
			return;
		};
		self.light(doc, Some(row));
		let Some(parts) = menu::parts(doc, panel) else {
			return;
		};
		let top = if index == 0 {
			0.0
		} else {
			let (row, list) = (doc.rect(row).raw(), doc.rect(parts.list).raw());
			doc.node(parts.list).scroll.y + row.y - list.y - (list.h - row.h) / 2.0
		};
		let behavior = if index == 0 || doc.reduced_motion {
			ScrollBehavior::Instant
		} else {
			ScrollBehavior::Smooth
		};
		doc.scroll_to(parts.list, 0.0, top, behavior);
	}

	fn step(&self, doc: &mut Document, forward: bool) {
		let Some(panel) = self.panel.get() else {
			return;
		};
		let rows = menu::enabled_rows(doc, panel);
		let Some(last) = rows.len().checked_sub(1) else {
			return;
		};
		let at = menu::active_row(doc, panel).and_then(|row| rows.iter().position(|&r| r == row));
		let next = match (at, forward) {
			(None, true) => 0,
			(None, false) => last,
			(Some(i), true) => (i + 1) % rows.len(),
			(Some(i), false) => i.checked_sub(1).unwrap_or(last),
		};
		self.move_to(doc, next);
	}

	/// 输入框里的左右键切页签,首尾相接;没有页签时返回 `false`。
	fn switch_tab(&self, doc: &mut Document, forward: bool) -> bool {
		let Some(state) = self.tabs.borrow().clone() else {
			return false;
		};
		let current = tabs::value_of(doc, state.root);
		let Some(at) = state.values.iter().position(|value| *value == current) else {
			return false;
		};
		let count = state.values.len();
		let next = (at + if forward { 1 } else { count - 1 }) % count;
		let value = &state.values[next];
		if !state.controlled {
			tabs::set_value(doc, state.root, value);
		}
		if let Some(on_change) = &state.on_change {
			on_change(doc, value);
		}
		true
	}

	fn typed(self: &Rc<Self>, doc: &mut Document) {
		let Some(input) = self.input.get() else {
			return;
		};
		if menu::composing(doc, input) {
			return;
		}
		let text = doc.input_value(input).to_owned();
		self.set_text(doc, text);
	}

	/// 使用者改了查询:非受控时自己记下;受控时回调里没写回就复原。
	fn set_text(self: &Rc<Self>, doc: &mut Document, text: String) {
		if *self.query.borrow() == text {
			return;
		}
		if !self.controlled {
			self.query.borrow_mut().clone_from(&text);
		}
		if let Some(on_change) = &self.on_query_change {
			on_change(doc, &text);
		}
		self.sync_input(doc);
		self.update(doc);
	}

	fn sync_input(&self, doc: &mut Document) {
		if let Some(input) = self.input.get() {
			let query = self.query.borrow().clone();
			if doc.input_value(input) != query {
				doc.set_input_value(input, &query);
			}
		}
	}

	/// 返回是否拦下默认行为。
	fn key(self: &Rc<Self>, doc: &mut Document, ev: &Event, key: Key) -> bool {
		let Some(panel) = self.panel.get() else {
			return false;
		};
		let plain = !ev.mods.primary && !ev.mods.secondary && !ev.mods.alt && !ev.mods.shift;
		let empty = self.query.borrow().is_empty();
		match key {
			Key::Down | Key::Up if !ev.mods.primary && !ev.mods.secondary => {
				self.step(doc, key == Key::Down);
				true
			},
			Key::Home | Key::End if empty && plain => {
				let count = menu::enabled_rows(doc, panel).len();
				let index = if key == Key::Home { 0 } else { count.saturating_sub(1) };
				self.move_to(doc, index);
				true
			},
			Key::Left | Key::Right if plain => {
				let forward = (key == Key::Right) != menu::is_rtl(doc, self.root);
				self.switch_tab(doc, forward)
			},
			Key::Enter if plain => {
				menu::activate_active(doc, panel);
				true
			},
			// 对话框里由对话框关闭;内嵌时清空查询,本来就空则不拦。
			Key::Escape if self.dialog.is_none() && !empty => {
				self.set_text(doc, String::new());
				true
			},
			_ => false,
		}
	}

	/// 页脚:内置提示、给定的提示与动作名。
	fn build_footer(&self, doc: &mut Document, node: NodeId, hints: &[CommandMenuHint]) {
		for hint in hints {
			let item = child(doc, node, Tag::Span, "hint");
			let label = doc.create(Tag::Span);
			doc.set_text(label, &hint.label);
			doc.append(item, label);
			KbdGroup::new(hint.keys.clone()).mount(doc, item);
		}
	}

	/// 页脚右端的动作名跟着高亮行走。
	fn sync_footer(&self, doc: &mut Document) {
		let Some(panel) = self.panel.get() else {
			return;
		};
		let value = menu::active_row(doc, panel).and_then(|row| attr(doc, row, "data-value"));
		let mut footer = self.footer.borrow_mut();
		let Some(footer) = footer.as_mut().filter(|footer| !footer.custom) else {
			return;
		};
		let text = value.and_then(|value| {
			self
				.items
				.borrow()
				.iter()
				.find(|item| item.value == value)
				.map(|item| item.action.clone().unwrap_or_else(|| item.label.clone()))
		});
		if footer.shown == text {
			return;
		}
		if let Some(action) = footer.action.take() {
			doc.remove(action);
		}
		if let Some(text) = &text {
			let action = child(doc, footer.node, Tag::Span, "action");
			let name = child(doc, action, Tag::Span, "action-label");
			doc.set_text(name, text);
			KbdGroup::new("enter").mount(doc, action);
			footer.action = Some(action);
		}
		footer.shown = text;
	}

	/// 上下两条分隔线的深浅跟着滚动位置走。
	fn sync_dividers(&self, doc: &mut Document) {
		let (Some((_, top, bottom)), Some(parts)) = (
			self.frame.get(),
			self.panel.get().and_then(|panel| menu::parts(doc, panel)),
		) else {
			return;
		};
		doc.rect(parts.list);
		let offset = doc.node(parts.list).scroll.y;
		let below = (doc.max_scroll(parts.list).y - offset).max(0.0);
		let depth = (offset / DIVIDER_RANGE).clamp(0.0, 1.0);
		doc.style(top).set(Property::Opacity, 0.6 + 0.4 * depth);
		// 只有下面接着页脚时才画下沿线,否则和面板边重叠。
		let footer = self.footer.borrow().is_some();
		let shown = if footer { (below / DIVIDER_RANGE).min(1.0) } else { 0.0 };
		doc.style(bottom).set(Property::Opacity, shown);
	}
}

/// 输入行:图标与没有边框的输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenuInput {
	placeholder: Option<String>,
	label:       Option<String>,
	icon:        Option<AnyIcon>,
	no_icon:     bool,
}

impl CommandMenuInput {
	pub fn new() -> Self {
		Self::default()
	}

	/// 默认 `Type a command or search…`。
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = Some(placeholder.into());
		self
	}

	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 默认放大镜。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 不画图标。
	pub fn no_icon(mut self) -> Self {
		self.no_icon = true;
		self
	}

	/// `root` 是 [`CommandMenu::mount`] 的返回值;返回输入框。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("CommandMenuInput mounts inside a CommandMenu");
		let row = child(doc, root, Tag::Div, "input-row");
		if !self.no_icon {
			let slot = child(doc, row, Tag::Span, "icon");
			doc.set_attr(slot, "aria-hidden", "true");
			match self.icon {
				Some(icon) => {
					IconHandle::mount(icon, doc, slot);
				},
				None => {
					Glyph::Search.mount(doc, slot);
				},
			}
		}
		let placeholder = self.placeholder.unwrap_or_else(|| PLACEHOLDER.to_owned());
		let mut props = BaseInput::default().placeholder(placeholder.clone());
		props = props.label(self.label.unwrap_or(placeholder));
		let input = doc.mount_component::<BaseInput>(row, props);
		doc.set_attr(input, "data-part", "input");
		doc.set_attr(input, "role", "combobox");
		doc.set_attr(input, "autocomplete", "off");
		doc.set_attr(input, "spellcheck", "false");
		doc.set_attr(input, "aria-expanded", "true");
		doc.set_attr(input, "aria-controls", format!("{}-list", inner.id));
		doc.set_attr(input, "aria-autocomplete", "list");
		doc.set_input_value(input, &inner.query.borrow());
		inner.input.set(Some(input));
		// 整条带子都是输入框的热区。
		doc.on(row, EventKind::PointerDown, move |doc, ev| {
			if ev.target != input {
				ev.prevent();
				doc.focus(input);
			}
		});
		let this = Rc::downgrade(&inner);
		doc.on(input, EventKind::Input, move |doc, _| {
			if let Some(this) = this.upgrade() {
				this.typed(doc);
			}
		});
		let this = Rc::downgrade(&inner);
		doc.on(input, EventKind::KeyDown, move |doc, ev| {
			let (Some(this), Some(key)) = (this.upgrade(), ev.key) else {
				return;
			};
			// 组字中的按键全部留给输入法。
			if menu::composing(doc, input) {
				ev.stop();
				return;
			}
			if this.key(doc, ev, key) {
				ev.prevent();
				ev.stop();
			}
		});
		if let Some(panel) = inner.panel.get() {
			menu::set_focus_mode(doc, panel, FocusMode::Virtual(input));
		}
		input
	}
}

/// 页签行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenuTabs {
	tabs:            Vec<CommandMenuTab>,
	value:           Option<String>,
	default_value:   Option<String>,
	on_value_change: Option<OnText>,
}

impl CommandMenuTabs {
	pub fn new(tabs: impl IntoIterator<Item = CommandMenuTab>) -> Self {
		Self { tabs: tabs.into_iter().collect(), ..Self::default() }
	}

	/// 受控的选中页签;之后用 [`set_tab`] 改。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	/// 默认第一个。
	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = Some(value.into());
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 返回页签行;放在行末的 [`CommandMenuFilters`] 装到它下面。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("CommandMenuTabs mounts inside a CommandMenu");
		let row = child(doc, root, Tag::Div, "tabs");
		theme::scope_size(doc, row, Some(Size::Compact));
		let mut tabs = Tabs::new().size(Size::Compact);
		let first = self
			.default_value
			.or_else(|| self.tabs.first().map(|tab| tab.value.clone()))
			.unwrap_or_default();
		let controlled = self.value.is_some();
		tabs = match self.value {
			Some(value) => tabs.value(value),
			None => tabs.default_value(first.clone()),
		};
		if let Some(on_change) = self.on_value_change.clone() {
			tabs = tabs.on_change(move |doc, value| on_change(doc, value));
		}
		let tabs = tabs.mount(doc, row);
		let list = TabsList::new().label("Command categories").mount(doc, tabs);
		let mut values = Vec::with_capacity(self.tabs.len());
		for tab in self.tabs {
			let mut item = TabsItem::new(tab.value.clone(), tab.label);
			if let Some(icon) = tab.icon {
				item = item.icon(icon);
			}
			item.mount(doc, list);
			values.push(tab.value);
		}
		// 点页签不让输入框失焦。
		doc.on(list, EventKind::PointerDown, |_, ev| ev.prevent());
		*inner.tabs.borrow_mut() = Some(TabsState {
			root: tabs,
			values: values.into(),
			default_value: first.into(),
			controlled,
			on_change: self.on_value_change,
		});
		row
	}
}

/// 筛选条:控件装进返回的元素,用紧凑档。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Default)]
pub struct CommandMenuFilters;

impl CommandMenuFilters {
	pub fn new() -> Self {
		Self
	}

	/// `parent` 是命令面板的根,或页签行。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = child(doc, parent, Tag::Div, "filters");
		theme::scope_size(doc, node, Some(Size::Compact));
		node
	}
}

/// 列表、行与空状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenuList {
	config: ListConfig,
}

impl CommandMenuList {
	pub fn new() -> Self {
		Self::default()
	}

	/// 无匹配时的文字(`CommandMenuEmpty`)。
	pub fn empty(mut self, text: impl Into<String>) -> Self {
		self.config.empty = Some(text.into());
		self
	}

	/// 自定义行;默认图标、标签、说明与键帽。
	pub fn render_item(
		mut self,
		render: impl Fn(&CommandMenuItemData) -> CommandMenuItem + 'static,
	) -> Self {
		self.config.render = Some(Rc::new(render));
		self
	}

	/// 返回列表元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("CommandMenuList mounts inside a CommandMenu");
		*inner.list.borrow_mut() = self.config;
		let frame = child(doc, root, Tag::Div, "frame");
		let this = Rc::downgrade(&inner);
		let panel = menu::mount_list(
			doc,
			frame,
			Rc::new(move |rows| {
				if let Some(this) = this.upgrade() {
					this.rows(rows);
				}
			}),
			None,
			Traits {
				listbox: true,
				edge: Edge::Stop,
				initial: Initial::First,
				sticky: true,
				..Traits::default()
			},
		);
		let top = child(doc, frame, Tag::Div, "divider-top");
		let bottom = child(doc, frame, Tag::Div, "divider-bottom");
		inner.panel.set(Some(panel));
		inner.frame.set(Some((frame, top, bottom)));
		if let Some(input) = inner.input.get() {
			menu::set_focus_mode(doc, panel, FocusMode::Virtual(input));
		}
		let Some(parts) = menu::parts(doc, panel) else {
			return panel;
		};
		doc.set_attr(parts.list, "id", format!("{}-list", inner.id));
		doc.set_attr(parts.list, "role", "listbox");
		doc.set_attr(parts.list, "aria-label", "Commands");
		// 这两个监听排在高亮自己的之后,读到的已是新的高亮行。
		let this = Rc::downgrade(&inner);
		doc.on(parts.list, EventKind::PointerMove, move |doc, _| {
			if let Some(this) = this.upgrade() {
				this.follow(doc);
			}
		});
		let this = Rc::downgrade(&inner);
		doc.on(parts.list, EventKind::Scroll, move |doc, _| {
			if let Some(this) = this.upgrade() {
				this.follow(doc);
				this.sync_dividers(doc);
			}
		});
		let this = Rc::downgrade(&inner);
		doc.after_layout(panel, move |doc| {
			if let Some(this) = this.upgrade() {
				this.update(doc);
			}
		});
		inner.update(doc);
		panel
	}
}

/// 页脚:键位提示与当前高亮行的动作名。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenuFooter {
	hints:   Option<Vec<CommandMenuHint>>,
	content: Option<Slot>,
}

impl CommandMenuFooter {
	pub fn new() -> Self {
		Self::default()
	}

	/// 替换内置的提示和动作名。
	pub fn hints(mut self, hints: impl IntoIterator<Item = CommandMenuHint>) -> Self {
		self.hints = Some(hints.into_iter().collect());
		self
	}

	/// 整体替换页脚内容。
	pub fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("CommandMenuFooter mounts inside a CommandMenu");
		let node = child(doc, root, Tag::Div, "footer");
		let custom = self.hints.is_some() || self.content.is_some();
		if let Some(content) = &self.content {
			content(doc, node);
		} else {
			let hints = self.hints.unwrap_or_else(|| {
				let mut hints = vec![CommandMenuHint::new("Select", ["↑", "↓"])];
				if inner.tabs.borrow().is_some() {
					hints.push(CommandMenuHint::new("Tabs", ["←", "→"]));
				}
				if inner.dialog.is_some() {
					hints.push(CommandMenuHint::new("Close", ["Esc"]));
				}
				hints
			});
			inner.build_footer(doc, node, &hints);
		}
		*inner.footer.borrow_mut() = Some(Footer { node, custom, action: None, shown: None });
		inner.sync_footer(doc);
		inner.sync_dividers(doc);
		node
	}
}

/// 换一批行。
pub fn set_items(
	doc: &mut Document,
	root: NodeId,
	items: impl IntoIterator<Item = CommandMenuItemData>,
) {
	if let Some(inner) = inner(doc, root) {
		*inner.items.borrow_mut() = items.into_iter().collect();
		inner.update(doc);
	}
}

/// 当前查询。
pub fn query(doc: &Document, root: NodeId) -> String {
	inner(doc, root).map_or_else(String::new, |inner| inner.query.borrow().clone())
}

/// 从外部改查询;不触发 `on_query_change`。
pub fn set_query(doc: &mut Document, root: NodeId, query: &str) {
	if let Some(inner) = inner(doc, root) {
		query.clone_into(&mut inner.query.borrow_mut());
		inner.sync_input(doc);
		inner.update(doc);
	}
}

/// 受控页签时改选中项。
pub fn set_tab(doc: &mut Document, root: NodeId, value: &str) {
	if let Some(state) = inner(doc, root).and_then(|inner| inner.tabs.borrow().clone()) {
		tabs::set_value(doc, state.root, value);
	}
}

/* ---- 对话框 ---- */

/// 记在对话框内容节点上。
struct InDialog {
	dialog:     NodeId,
	/// 里面的命令面板,重新打开时复原。
	menus:      Vec<NodeId>,
	controlled: bool,
	on_change:  Option<OnOpen>,
	shortcut:   Option<Shortcut>,
	scope:      Option<NodeId>,
}

/// 按挂载顺序。整页只有一个监听,多个对话框绑了同一组合时只有一个响应。
#[derive(Default)]
struct Bindings {
	listening: bool,
	bodies:    Vec<NodeId>,
}

/// 使用者的操作要求打开或关闭:受控时只报告。
fn request(doc: &mut Document, body: NodeId, open: bool) {
	let Some(state) = doc.state::<InDialog>(body) else {
		return;
	};
	if dialog::is_open(doc, state.dialog) == open {
		return;
	}
	let (controlled, on_change) = (state.controlled, state.on_change.clone());
	if !controlled {
		set_open(doc, body, open);
	}
	if let Some(on_change) = on_change {
		on_change(doc, open);
	}
}

fn matches(doc: &Document, body: NodeId, ev: &Event) -> bool {
	let Some(shortcut) = doc.state::<InDialog>(body).and_then(|s| s.shortcut.as_ref()) else {
		return false;
	};
	let modified = shortcut.primary || shortcut.meta || shortcut.ctrl || shortcut.alt;
	// 不带修饰键的键在输入框里是打字。
	shortcut.matches(ev)
		&& (modified || !matches!(doc.node(ev.target).tag(), Some(Tag::Input | Tag::Textarea)))
}

/// 焦点在内嵌预览一类的区域里而自己在区域外时让开。
fn reachable(doc: &Document, body: NodeId) -> bool {
	let focused = doc.focused();
	if let Some(scope) = doc.state::<InDialog>(body).and_then(|s| s.scope) {
		return focused.is_some_and(|node| doc.inclusive_ancestors(node).any(|n| n == scope));
	}
	let region = focused.and_then(|node| {
		doc.inclusive_ancestors(node)
			.find(|&n| doc.attr(n, "data-keyboard-scope").is_some_and(|v| v.text().is_some()))
	});
	region.is_none_or(|region| doc.inclusive_ancestors(body).any(|n| n == region))
}

fn on_shortcut(doc: &mut Document, ev: &mut Event) {
	if ev.is_prevented() || ev.repeat {
		return;
	}
	let mut bodies = std::mem::take(&mut doc.ext::<Bindings>().bodies);
	bodies.retain(|&body| doc.contains(body));
	let open = |doc: &Document, body: NodeId| {
		doc.state::<InDialog>(body)
			.is_some_and(|s| dialog::is_open(doc, s.dialog))
	};
	let target = bodies
		.iter()
		.copied()
		.find(|&body| matches(doc, body, ev) && open(doc, body))
		.or_else(|| {
			bodies
				.iter()
				.rev()
				.copied()
				.find(|&body| matches(doc, body, ev) && reachable(doc, body))
		});
	doc.ext::<Bindings>().bodies = bodies;
	if let Some(body) = target {
		ev.prevent();
		let next = !open(doc, body);
		request(doc, body, next);
	}
}

/// 装在对话框里的命令面板:`lg` 宽、顶边固定、带全页快捷键。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CommandMenuDialog {
	open:           Option<bool>,
	default_open:   bool,
	on_open_change: Option<OnOpen>,
	shortcut:       Option<String>,
	scope:          Option<NodeId>,
	title:          Option<String>,
	description:    Option<String>,
	modal:          Option<bool>,
	contained:      bool,
}

impl CommandMenuDialog {
	pub fn new() -> Self {
		Self::default()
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

	/// 全页切换开合的组合键,默认 `mod+k`;空串不绑定。
	pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
		self.shortcut = Some(shortcut.into());
		self
	}

	/// 只在焦点位于该元素内时响应快捷键。
	pub fn shortcut_scope(mut self, scope: NodeId) -> Self {
		self.scope = Some(scope);
		self
	}

	/// 只给读屏的标题,默认 `Command menu`。
	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = Some(title.into());
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	/// 默认开。
	pub fn modal(mut self, modal: bool) -> Self {
		self.modal = Some(modal);
		self
	}

	/// 盖在挂载处的容器里,而不是整个窗口(Web 版的 `container`)。
	pub fn contained(mut self, contained: bool) -> Self {
		self.contained = contained;
		self
	}

	/// 返回对话框里的内容节点,[`CommandMenu`] 装到它下面;[`set_open`] 也用它。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let controlled = self.open.is_some();
		let on_change = self.on_open_change;
		let report = on_change.clone();
		let mut root = Dialog::new()
			.default_open(self.default_open)
			.modal(self.modal.unwrap_or(true));
		if let Some(open) = self.open {
			root = root.open(open);
		}
		if let Some(report) = report {
			root = root.on_open_change(move |doc, open| report(doc, open));
		}
		let node = root.mount(doc, parent);
		let body = DialogContent::new()
			.size(DialogSize::Lg)
			.show_close_button(false)
			.contained(self.contained)
			.class("zx-command-dialog")
			.mount(doc, node);
		let title = self.title.unwrap_or_else(|| "Command menu".to_owned());
		let title = DialogTitle::new(title).mount(doc, body);
		doc.add_class(title, DIALOG_SR_ONLY);
		let description = self
			.description
			.unwrap_or_else(|| "Search for a command to run.".to_owned());
		let description = DialogDescription::new(description).mount(doc, body);
		doc.add_class(description, DIALOG_SR_ONLY);
		let shortcut = parse_shortcut(self.shortcut.as_deref().unwrap_or("mod+k"));
		doc.set_state(body, InDialog {
			dialog: node,
			menus: Vec::new(),
			controlled,
			on_change,
			shortcut,
			scope: self.scope,
		});
		// 模态对话框把按键限制在内部,打开时的切换在这里收。
		doc.on(body, EventKind::KeyDown, move |doc, ev| {
			if !ev.repeat && matches(doc, body, ev) {
				ev.prevent();
				ev.stop();
				request(doc, body, false);
			}
		});
		doc.ext::<Bindings>().bodies.push(body);
		if !std::mem::replace(&mut doc.ext::<Bindings>().listening, true) {
			let root = doc.root();
			doc.on(root, EventKind::KeyDown, on_shortcut);
		}
		body
	}
}

/// 打开或关闭对话框,不触发 `on_open_change`。`body` 是 [`CommandMenuDialog::mount`] 的返回值。
pub fn set_open(doc: &mut Document, body: NodeId, open: bool) {
	let Some(node) = doc.state::<InDialog>(body).map(|state| state.dialog) else {
		return;
	};
	if dialog::is_open(doc, node) == open {
		return;
	}
	dialog::set_open(doc, node, open);
	if open {
		let menus = doc.state::<InDialog>(body).map_or_else(Vec::new, |state| state.menus.clone());
		for menu in menus {
			if let Some(inner) = inner(doc, menu) {
				inner.reset(doc);
			}
		}
	}
}

/// 对话框是否打开。
pub fn is_open(doc: &Document, body: NodeId) -> bool {
	doc.state::<InDialog>(body)
		.is_some_and(|state| dialog::is_open(doc, state.dialog))
}
