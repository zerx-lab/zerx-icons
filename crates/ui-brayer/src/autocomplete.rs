//! `Autocomplete`:值就是输入的文字,建议只负责填进去。行为见 `components/autocomplete/craft.md`。
//! 弹层与行来自 [`crate::menu`],焦点始终留在输入框。
//!
//! ```ignore
//! let root = Autocomplete::new(["Amsterdam", "Berlin"]).mount(doc, parent);
//! AutocompleteInput::new().aria_label("City").mount(doc, root);
//! AutocompleteContent::new().empty("No city found").mount(doc, root);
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
		Document, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
		top_layer::Anchor,
	},
};

use crate::{
	Glyph,
	combobox::{ComboboxItem, ComboboxItemData, PLACEHOLDER, Position, attr, button, child, set_flag},
	input::unique_id,
	kbd::Kbd,
	menu::{
		self, Edge, Initial, MenuAlign, MenuEmpty, MenuItem, MenuSide, Rows, Traits,
	},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("autocomplete.css");

/// 加载超过这么久才显示转圈,快的响应不闪。交互时限,不是动效时长。
const SPINNER_DELAY_MS: f64 = 150.0;

/// 一条建议。字符串同时作为值和标签。
pub type AutocompleteItemData = ComboboxItemData;
/// 列表里的一行,由 [`AutocompleteContent::render_item`] 返回。
pub type AutocompleteItem = ComboboxItem;

type Filter = Rc<dyn Fn(&AutocompleteItemData, &str) -> bool>;
type OnValue = Rc<dyn Fn(&mut Document, &str)>;
type OnOpen = Rc<dyn Fn(&mut Document, bool)>;
type RenderItem = Rc<dyn Fn(&AutocompleteItemData, &str) -> AutocompleteItem>;
type MoreLabel = Rc<dyn Fn(usize) -> String>;

#[derive(Clone, Default)]
enum Filtering {
	#[default]
	Default,
	Custom(Filter),
	None,
}

#[derive(Clone, Default)]
struct Content {
	empty:   Option<String>,
	status:  bool,
	loading: Option<String>,
	more:    Option<MoreLabel>,
	text:    Option<String>,
	render:  Option<RenderItem>,
}

#[derive(Clone, Copy)]
struct Field {
	field:   NodeId,
	control: NodeId,
	input:   NodeId,
	area:    NodeId,
	clear:   Option<NodeId>,
}

#[derive(Clone, Copy)]
struct Ghost {
	node:  NodeId,
	typed: NodeId,
	rest:  NodeId,
}

/// 上一次过滤的结果:行在 `items` 里的下标与被 `limit` 截掉的行数。
#[derive(Default)]
struct View {
	rows:   Vec<usize>,
	hidden: usize,
}

struct Inner {
	root:            NodeId,
	items:           RefCell<Vec<AutocompleteItemData>>,
	value:           RefCell<String>,
	controlled:      bool,
	open:            Cell<bool>,
	open_controlled: bool,
	disabled:        Cell<bool>,
	loading:         Cell<bool>,
	inline_complete: Cell<bool>,
	filter:          Filtering,
	limit:           Option<usize>,
	on_value_change: Option<OnValue>,
	on_open_change:  Option<OnOpen>,
	field:           Cell<Option<Field>>,
	ghost:           Cell<Option<Ghost>>,
	content:         RefCell<Content>,
	status:          Cell<Option<NodeId>>,
	view:            RefCell<View>,
	/// 弹层实际渲染着。
	shown:           Cell<bool>,
	/// 上一次不在加载时是不是空结果。
	was_empty:       Cell<bool>,
	/// `on_value_change` 执行中:暂不重算。
	batching:        Cell<bool>,
	/// 方向键高亮的行的值;打字或指针移动后作废。
	keyboard:        RefCell<Option<String>>,
	spin_generation: Cell<u64>,
}

struct Handle(Rc<Inner>);

fn inner(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 根,持有建议、框里的文字与开合状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Autocomplete {
	items:           Vec<AutocompleteItemData>,
	value:           Option<String>,
	default_value:   String,
	on_value_change: Option<OnValue>,
	filter:          Filtering,
	limit:           Option<usize>,
	inline_complete: Option<bool>,
	loading:         bool,
	disabled:        bool,
	open:            Option<bool>,
	default_open:    bool,
	on_open_change:  Option<OnOpen>,
	size:            Option<Size>,
}

impl Autocomplete {
	pub fn new<T: Into<AutocompleteItemData>>(items: impl IntoIterator<Item = T>) -> Self {
		Self { items: items.into_iter().map(Into::into).collect(), ..Self::default() }
	}

	/// 受控的框内文字;之后用 [`set_value`] 改。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	/// 每次输入和采纳建议时调用。
	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 替换内置的匹配与排序;参数是建议与去掉首尾空白的查询。
	pub fn filter(mut self, f: impl Fn(&AutocompleteItemData, &str) -> bool + 'static) -> Self {
		self.filter = Filtering::Custom(Rc::new(f));
		self
	}

	/// 原样显示 `items`(异步搜索自己过滤)。
	pub fn unfiltered(mut self) -> Self {
		self.filter = Filtering::None;
		self
	}

	/// 排序后最多显示的行数。
	pub fn limit(mut self, limit: usize) -> Self {
		self.limit = Some(limit);
		self
	}

	/// 在光标后画出最佳匹配的剩余部分,默认开。
	pub fn inline_complete(mut self, inline_complete: bool) -> Self {
		self.inline_complete = Some(inline_complete);
		self
	}

	pub fn loading(mut self, loading: bool) -> Self {
		self.loading = loading;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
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

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素;[`AutocompleteInput`] 与 [`AutocompleteContent`] 装到它下面。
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
		menu::set_traits(doc, root, traits(false));
		menu::set_shielded(doc, root, false);
		let inner = Rc::new(Inner {
			root,
			items: RefCell::new(self.items),
			controlled: self.value.is_some(),
			value: RefCell::new(self.value.unwrap_or(self.default_value)),
			open: Cell::new(self.open.unwrap_or(self.default_open)),
			open_controlled: self.open.is_some(),
			disabled: Cell::new(self.disabled),
			loading: Cell::new(self.loading),
			inline_complete: Cell::new(self.inline_complete.unwrap_or(true)),
			filter: self.filter,
			limit: self.limit,
			on_value_change: self.on_value_change,
			on_open_change: self.on_open_change,
			field: Cell::new(None),
			ghost: Cell::new(None),
			content: RefCell::default(),
			status: Cell::new(None),
			view: RefCell::default(),
			shown: Cell::new(false),
			was_empty: Cell::new(false),
			batching: Cell::new(false),
			keyboard: RefCell::default(),
			spin_generation: Cell::new(0),
		});
		*open.borrow_mut() = Some(Rc::downgrade(&inner));
		doc.set_state(root, Handle(inner));
		root
	}
}

fn traits(pinned: bool) -> Traits {
	Traits {
		listbox: true,
		edge: Edge::Clear,
		initial: Initial::None,
		fit_anchor: true,
		shield_hole: true,
		pinned,
		..Traits::default()
	}
}

/// 标签里命中查询的第一段(不区分大小写),按字节。
fn match_range(text: &str, query: &str) -> Option<std::ops::Range<usize>> {
	let needle = query.trim().to_lowercase();
	if needle.is_empty() {
		return None;
	}
	text.char_indices().find_map(|(start, _)| {
		let mut lower = needle.chars();
		let mut wanted = lower.next();
		for (at, c) in text[start..].char_indices() {
			for folded in c.to_lowercase() {
				if wanted != Some(folded) {
					return None;
				}
				wanted = lower.next();
			}
			if wanted.is_none() {
				return Some(start..start + at + c.len_utf8());
			}
		}
		None
	})
}

/// 把 `text` 装进 `parent`,命中 `query` 的第一段加粗(`AutocompleteMatch`)。
pub fn autocomplete_match(doc: &mut Document, parent: NodeId, text: &str, query: &str) {
	let append = |doc: &mut Document, parent: NodeId, text: &str| {
		if !text.is_empty() {
			let node = doc.create_text(text);
			doc.append(parent, node);
		}
	};
	let Some(range) = match_range(text, query) else {
		append(doc, parent, text);
		return;
	};
	append(doc, parent, &text[..range.start]);
	let matched = child(doc, parent, Tag::Span, "match");
	doc.set_text(matched, &text[range.clone()]);
	append(doc, parent, &text[range.end..]);
}

impl Inner {
	/// 过滤、排序、截断,结果记进 `view`。
	fn filter_rows(&self) {
		let value = self.value.borrow();
		let query = value.trim();
		let needle = query.to_lowercase();
		let items = self.items.borrow();
		let mut rows: Vec<usize> = match &self.filter {
			Filtering::None => (0..items.len()).collect(),
			_ if needle.is_empty() => (0..items.len()).collect(),
			Filtering::Custom(filter) => {
				(0..items.len()).filter(|&i| filter(&items[i], query)).collect()
			},
			Filtering::Default => {
				// 以查询开头的排最前,组内保持原顺序:首行总是行内补全正在补的那一项。
				let mut starts = Vec::new();
				let mut contains = Vec::new();
				for (i, item) in items.iter().enumerate() {
					match item.label.to_lowercase().find(&needle) {
						Some(0) => starts.push(i),
						Some(_) => contains.push(i),
						None => {},
					}
				}
				starts.append(&mut contains);
				starts
			},
		};
		let hidden = self.limit.map_or(0, |limit| rows.len().saturating_sub(limit));
		if hidden > 0 {
			rows.truncate(rows.len() - hidden);
		}
		*self.view.borrow_mut() = View { rows, hidden };
	}

	/// 使用者要打开或关闭:受控时只通知。
	fn set_intent(self: &Rc<Self>, doc: &mut Document, open: bool) {
		if (open && self.disabled.get()) || self.open.get() == open {
			return;
		}
		if !self.open_controlled {
			self.open.set(open);
			self.update(doc);
		}
		if let Some(on_change) = &self.on_open_change {
			on_change(doc, open);
		}
	}

	/// 任何状态变化之后:重算行与弹层开合,让字段跟上。
	fn update(self: &Rc<Self>, doc: &mut Document) {
		if self.batching.get() {
			return;
		}
		self.filter_rows();
		let empty_query = self.value.borrow().trim().is_empty();
		let count = self.view.borrow().rows.len();
		let loading = self.loading.get();
		let was_shown = self.shown.get();
		let none = count == 0 && !empty_query;
		let empty = none && (!loading || self.was_empty.get());
		// 还没有任何行且在加载中:不打开一个空框;已经显示出来的保持不动。
		let shown = self.open.get()
			&& !self.disabled.get()
			&& (count > 0 || empty || (loading && was_shown));
		if !loading {
			self.was_empty.set(none);
		}
		self.shown.set(shown);
		let Some(parts) = menu::parts(doc, self.root) else {
			self.sync_field(doc);
			return;
		};
		// 关闭中不重建行,淡出的还是原来的内容。
		if shown {
			menu::refresh(doc, self.root);
			self.sync_status(doc, parts.list);
		} else {
			self.keyboard.borrow_mut().take();
		}
		if menu::is_open(doc, self.root) != shown {
			menu::set_open(doc, self.root, shown);
		}
		self.sync_field(doc);
	}

	fn sync_field(self: &Rc<Self>, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		let shown = self.shown.get();
		let value = self.value.borrow().clone();
		if !menu::composing(doc, field.input) && doc.input_value(field.input) != value {
			doc.set_input_value(field.input, &value);
		}
		set_flag(doc, field.field, "data-popup-open", shown);
		set_flag(doc, field.field, "data-disabled", self.disabled.get());
		set_flag(doc, field.field, "data-loading", self.loading.get());
		doc.set_attr(field.input, "aria-expanded", if shown { "true" } else { "false" });
		let panel = menu::parts(doc, self.root).map(|parts| parts.panel);
		match panel.and_then(|panel| attr(doc, panel, "id")) {
			Some(id) if shown => doc.set_attr(field.input, "aria-controls", id),
			_ => doc.remove_attr(field.input, "aria-controls"),
		}
		set_flag(doc, field.input, "aria-busy", self.loading.get());
		set_flag(doc, field.input, "disabled", self.disabled.get());
		if let Some(clear) = field.clear {
			set_flag(doc, clear, "data-empty", doc.input_value(field.input).is_empty());
			set_flag(doc, clear, "disabled", self.disabled.get());
		}
		self.sync_spinner(doc, field);
		self.sync_active(doc);
	}

	fn sync_spinner(self: &Rc<Self>, doc: &mut Document, field: Field) {
		let loading = self.loading.get();
		let armed = self.spin_generation.get() % 2 == 1;
		if loading == armed {
			return;
		}
		let generation = self.spin_generation.get() + 1;
		self.spin_generation.set(generation);
		if !loading {
			doc.remove_attr(field.control, "data-spinner");
			return;
		}
		let this = Rc::downgrade(self);
		doc.after_for(field.control, SPINNER_DELAY_MS, move |doc| {
			if this
				.upgrade()
				.is_some_and(|this| this.spin_generation.get() == generation)
			{
				doc.set_attr(field.control, "data-spinner", true);
			}
		});
	}

	/// ↓ 提示与行内补全跟着高亮走。
	fn sync_active(&self, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		let active = self.shown.get() && menu::active_row(doc, self.root).is_some();
		set_flag(doc, field.control, "data-active-row", active);
		self.sync_ghost(doc, field);
	}

	/// 行内补全能补成的整个标签:键盘高亮行,否则首行;不以所输文字开头就没有。
	fn completion(&self, doc: &Document) -> Option<String> {
		let field = self.field.get()?;
		if !self.inline_complete.get() || !self.shown.get() || menu::composing(doc, field.input) {
			return None;
		}
		let text = self.value.borrow();
		if text.is_empty() {
			return None;
		}
		let items = self.items.borrow();
		let view = self.view.borrow();
		let keyboard = self.keyboard.borrow();
		let target = match keyboard.as_deref() {
			Some(value) => view.rows.iter().map(|&i| &items[i]).find(|item| item.value == value),
			None => view.rows.first().map(|&i| &items[i]),
		}?;
		(!target.disabled
			&& target.label.chars().count() > text.chars().count()
			&& target.label.to_lowercase().starts_with(&text.to_lowercase()))
		.then(|| target.label.clone())
	}

	fn sync_ghost(&self, doc: &mut Document, field: Field) {
		let Some(completion) = self.completion(doc) else {
			if let Some(ghost) = self.ghost.take() {
				doc.remove(ghost.node);
			}
			return;
		};
		let ghost = self.ghost.get().unwrap_or_else(|| {
			let node = child(doc, field.area, Tag::Span, "ghost");
			doc.set_attr(node, "aria-hidden", "true");
			let typed = child(doc, node, Tag::Span, "ghost-typed");
			let rest = child(doc, node, Tag::Span, "ghost-rest");
			Kbd::new("Tab").mount(doc, node);
			let ghost = Ghost { node, typed, rest };
			self.ghost.set(Some(ghost));
			ghost
		});
		let text = self.value.borrow();
		let skip = text.chars().count();
		let rest: String = completion.chars().skip(skip).collect();
		doc.set_text(ghost.typed, &text);
		doc.set_text(ghost.rest, &rest);
		// 文字超出框宽(输入框已横向滚动)时整个隐藏补全。
		let width = doc.rect(ghost.typed).raw().w;
		let overflow = width > doc.rect(field.input).raw().w && width > 0.0;
		set_flag(doc, ghost.node, "data-overflow", overflow);
	}

	/// 使用者改了文字:非受控时自己记下。回调里受控方用 [`set_value`] 写回,否则框里复原。
	fn commit(self: &Rc<Self>, doc: &mut Document, next: String) {
		if *self.value.borrow() != next {
			if !self.controlled {
				self.value.borrow_mut().clone_from(&next);
			}
			if let Some(on_change) = &self.on_value_change {
				// 回调里的多次改动(写回文字、开加载、换行)攒到调用方的 `update` 一起算,
				// 否则中间状态会被当成「无结果」。
				self.batching.set(true);
				on_change(doc, &next);
				self.batching.set(false);
			}
		}
	}

	fn pick(self: &Rc<Self>, doc: &mut Document, value: &str) {
		let label = self
			.items
			.borrow()
			.iter()
			.find(|item| item.value == value)
			.map_or_else(|| value.to_owned(), |item| item.label.clone());
		self.keyboard.borrow_mut().take();
		self.commit(doc, label);
		self.set_intent(doc, false);
		self.update(doc);
	}

	fn typed(self: &Rc<Self>, doc: &mut Document) {
		let Some(field) = self.field.get() else {
			return;
		};
		if menu::composing(doc, field.input) {
			self.sync_ghost(doc, field);
			return;
		}
		let text = doc.input_value(field.input).to_owned();
		self.commit(doc, text);
		self.keyboard.borrow_mut().take();
		menu::set_active(doc, self.root, None);
		self.set_intent(doc, true);
		self.update(doc);
		menu::set_active(doc, self.root, None);
		self.sync_active(doc);
	}

	/// 方向键:记下高亮行,补全跟着它。
	fn remember(&self, doc: &mut Document) {
		let value = menu::active_row(doc, self.root).and_then(|row| {
			let index = menu::enabled_rows(doc, self.root)
				.iter()
				.position(|&node| node == row)?;
			let items = self.items.borrow();
			self
				.view
				.borrow()
				.rows
				.iter()
				.map(|&i| &items[i])
				.filter(|item| !item.disabled)
				.nth(index)
				.map(|item| item.value.clone())
		});
		*self.keyboard.borrow_mut() = value;
		self.sync_active(doc);
	}

	/// 返回是否拦下默认行为。
	fn key(self: &Rc<Self>, doc: &mut Document, key: Key, shift: bool, field: Field) -> bool {
		let shown = self.shown.get();
		if !shift
			&& matches!(key, Key::Tab | Key::Left | Key::Right)
			&& let Some(completion) = self.completion(doc)
		{
			let forward = if menu::is_rtl(doc, field.field) { Key::Left } else { Key::Right };
			let length = doc.input_value(field.input).len();
			let node = doc.node(field.input).input();
			if key == Key::Tab || (key == forward && node.caret() == length && node.anchor() == length)
			{
				self.keyboard.borrow_mut().take();
				self.commit(doc, completion);
				self.set_intent(doc, false);
				self.update(doc);
				return true;
			}
		}
		match key {
			Key::Down | Key::Up => {
				let forward = key == Key::Down;
				if shown {
					menu::step_active(doc, self.root, forward);
				} else {
					self.set_intent(doc, true);
					if !self.shown.get() {
						return true;
					}
					crate::combobox::highlight_end(doc, self.root, !forward);
				}
				self.remember(doc);
				true
			},
			Key::Enter => {
				if !shown {
					return false;
				}
				// 没有高亮:保留所输文字,关闭。
				if menu::activate_active(doc, self.root) {
					true
				} else {
					self.set_intent(doc, false);
					false
				}
			},
			Key::Escape => {
				// 弹层在时由菜单关它。
				if shown || (!self.open.get() && self.value.borrow().is_empty()) {
					return false;
				}
				if self.open.get() {
					self.set_intent(doc, false);
				} else {
					self.clear(doc);
				}
				true
			},
			Key::Tab => {
				self.set_intent(doc, false);
				false
			},
			_ => false,
		}
	}

	fn clear(self: &Rc<Self>, doc: &mut Document) {
		self.keyboard.borrow_mut().take();
		self.commit(doc, String::new());
		self.update(doc);
	}

	/// 弹层里的行。
	fn rows(self: &Rc<Self>, rows: &mut Rows) {
		let content = self.content.borrow().clone();
		let items = self.items.borrow();
		let view = self.view.borrow();
		let query = Rc::<str>::from(self.value.borrow().as_str());
		for &index in &view.rows {
			let data = &items[index];
			let spec = content
				.render
				.as_ref()
				.map_or_else(|| AutocompleteItem::of(data), |render| render(data, &query));
			rows.add(self.row(data, spec, query.clone()));
		}
		if view.rows.is_empty()
			&& !query.trim().is_empty()
			&& (!self.loading.get() || self.was_empty.get())
			&& let Some(text) = content.empty
		{
			rows.add(MenuEmpty::new(text));
		}
	}

	fn row(
		self: &Rc<Self>,
		data: &AutocompleteItemData,
		spec: AutocompleteItem,
		query: Rc<str>,
	) -> MenuItem {
		let (this, value) = (Rc::downgrade(self), spec.value.clone());
		let label = data.label.clone();
		let custom = spec.content.clone();
		let mut row = MenuItem::new(data.label.clone())
			.value(spec.value)
			.disabled(spec.disabled)
			.close_on_click(false)
			.on_select(move |doc| {
				if let Some(this) = this.upgrade() {
					this.pick(doc, &value);
				}
			})
			.content(move |doc, slot| {
				let text = child(doc, slot, Tag::Span, "text");
				match &custom {
					Some(content) => content(doc, text),
					None => autocomplete_match(doc, text, &label, &query),
				}
			})
			.trailing(|doc, slot| {
				let enter = child(doc, slot, Tag::Span, "enter");
				doc.set_attr(enter, "aria-hidden", "true");
				Glyph::CornerDownLeft.mount(doc, enter);
			});
		if let Some(icon) = spec.icon {
			row = row.icon(icon);
		}
		row
	}

	/// 列表末尾的状态行:加载中、被 `limit` 截掉的条数或自定义文字。
	fn sync_status(&self, doc: &mut Document, list: NodeId) {
		let content = self.content.borrow();
		if !content.status {
			return;
		}
		let node = self.status.get().unwrap_or_else(|| {
			let node = child(doc, list, Tag::Div, "status");
			doc.set_attr(node, "role", "status");
			doc.set_attr(node, "aria-live", "polite");
			self.status.set(Some(node));
			node
		});
		for old in doc.children(node).to_vec() {
			doc.remove(old);
		}
		let hidden = self.view.borrow().hidden;
		let text = if let Some(text) = &content.text {
			Some(text.clone())
		} else if self.loading.get()
			&& let Some(label) = &content.loading
		{
			let spinner = child(doc, node, Tag::Span, "spinner");
			doc.set_attr(spinner, "aria-hidden", "true");
			Glyph::Spinner.mount(doc, spinner);
			Some(label.clone())
		} else {
			(hidden > 0).then(|| {
				content
					.more
					.as_ref()
					.map_or_else(|| format!("{hidden} more"), |more| more(hidden))
			})
		};
		if let Some(text) = text {
			let label = doc.create(Tag::Span);
			doc.set_text(label, &text);
			doc.append(node, label);
		}
	}
}

/// 字段:可带前置图标、清除按钮与错误着色的输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct AutocompleteInput {
	id:          Option<String>,
	label:       Option<String>,
	placeholder: Option<String>,
	name:        Option<String>,
	icon:        Option<AnyIcon>,
	error:       bool,
	clearable:   bool,
	width:       Option<String>,
	disabled:    bool,
}

impl AutocompleteInput {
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

	/// 默认 `Search…`。
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = Some(placeholder.into());
		self
	}

	/// 写到输入框的 `name`;框架没有表单提交,取值用 [`value`]。
	pub fn name(mut self, name: impl Into<String>) -> Self {
		self.name = Some(name.into());
		self
	}

	/// 开头的图标,加载时换成转圈。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn error(mut self, error: bool) -> Self {
		self.error = error;
		self
	}

	/// 显示清空按钮。
	pub fn clearable(mut self, clearable: bool) -> Self {
		self.clearable = clearable;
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

	/// `root` 是 [`Autocomplete::mount`] 的返回值;返回输入框。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("AutocompleteInput mounts inside an Autocomplete");
		if self.disabled {
			inner.disabled.set(true);
			menu::set_disabled(doc, root, true);
		}
		let field = doc.create(Tag::Div);
		doc.add_class(field, "zx-autocomplete");
		doc.set_attr(field, "data-part", "field");
		set_flag(doc, field, "data-invalid", self.error);
		if let Some(width) = &self.width {
			doc.set_style(field, &format!("width: {width}"));
		}
		let first = doc.children(root).first().copied();
		doc.insert_before(root, field, first);

		let control = child(doc, field, Tag::Div, "control");
		let has_icon = self.icon.is_some();
		let spinner = |doc: &mut Document, parent: NodeId| {
			let node = child(doc, parent, Tag::Span, "spinner");
			doc.set_attr(node, "aria-hidden", "true");
			Glyph::Spinner.mount(doc, node);
		};
		if let Some(icon) = self.icon {
			let leading = child(doc, control, Tag::Span, "leading");
			let slot = child(doc, leading, Tag::Span, "icon");
			doc.set_attr(slot, "aria-hidden", "true");
			IconHandle::mount(icon, doc, slot);
			spinner(doc, leading);
		}
		let area = child(doc, control, Tag::Span, "area");
		let mut props = BaseInput::default()
			.placeholder(self.placeholder.unwrap_or_else(|| PLACEHOLDER.to_owned()));
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let input = doc.mount_component::<BaseInput>(area, props);
		doc.set_attr(input, "role", "combobox");
		let id = self.id.unwrap_or_else(|| unique_id(doc));
		doc.set_attr(input, "id", id);
		doc.set_attr(input, "autocomplete", "off");
		doc.set_attr(input, "spellcheck", "false");
		doc.set_attr(input, "aria-autocomplete", "list");
		if self.error {
			doc.set_attr(input, "aria-invalid", "true");
		}
		if let Some(name) = self.name {
			doc.set_attr(input, "name", name);
		}
		let hint = child(doc, control, Tag::Span, "hint");
		doc.set_attr(hint, "aria-hidden", "true");
		Glyph::ArrowDown.mount(doc, hint);
		if !has_icon {
			spinner(doc, control);
		}
		let clear = self
			.clearable
			.then(|| button(doc, control, "clear", "Clear", Glyph::Close));

		let nodes = Field { field, control, input, area, clear };
		inner.field.set(Some(nodes));
		menu::set_focus_mode(doc, root, menu::FocusMode::Virtual(input));
		menu::set_anchor(doc, root, Some(Anchor::Node(control)));
		listen_field(doc, &inner, nodes);
		inner.update(doc);
		input
	}
}

fn listen_field(doc: &mut Document, inner: &Rc<Inner>, field: Field) {
	let in_clear = move |doc: &Document, target: NodeId| {
		field
			.clear
			.is_some_and(|clear| doc.inclusive_ancestors(target).any(|n| n == clear))
	};
	let this = Rc::downgrade(inner);
	doc.on(field.control, EventKind::PointerDown, move |doc, ev| {
		let Some(this) = this.upgrade() else {
			return;
		};
		if ev.pointer.kind == PointerType::Touch
			|| ev.button != PointerButton::Primary
			|| this.disabled.get()
		{
			return;
		}
		// 清除按钮按下不抢焦点。
		if in_clear(doc, ev.target) {
			ev.prevent();
			return;
		}
		if ev.target != field.input {
			ev.prevent();
		}
		doc.focus(field.input);
		this.set_intent(doc, true);
	});
	let this = Rc::downgrade(inner);
	doc.on(field.control, EventKind::Click, move |doc, ev| {
		let Some(this) = this.upgrade() else {
			return;
		};
		if this.disabled.get() {
			return;
		}
		let clear = in_clear(doc, ev.target);
		doc.focus(field.input);
		if clear {
			this.clear(doc);
		} else {
			this.set_intent(doc, true);
		}
	});
	let this = Rc::downgrade(inner);
	doc.on(field.input, EventKind::Input, move |doc, _| {
		if let Some(this) = this.upgrade() {
			this.typed(doc);
		}
	});
	// 遮挡层只在输入框持有焦点时铺。
	let this = Rc::downgrade(inner);
	doc.on(field.input, EventKind::FocusIn, move |doc, _| {
		if let Some(this) = this.upgrade() {
			menu::set_shielded(doc, this.root, true);
		}
	});
	let this = Rc::downgrade(inner);
	doc.on(field.input, EventKind::FocusOut, move |doc, _| {
		if let Some(this) = this.upgrade() {
			menu::set_shielded(doc, this.root, false);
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
		if this.key(doc, key, ev.mods.shift, field) {
			ev.prevent();
			ev.stop();
		}
	});
}

/// 弹层与其中的行、空状态与状态行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct AutocompleteContent {
	content:  Content,
	position: Position,
	pinned:   bool,
}

impl AutocompleteContent {
	pub fn new() -> Self {
		Self::default()
	}

	/// 查询非空、无匹配且不在加载时的文字(`AutocompleteEmpty`)。
	pub fn empty(mut self, text: impl Into<String>) -> Self {
		self.content.empty = Some(text.into());
		self
	}

	/// 列表末尾的状态行(`AutocompleteStatus`):`limit` 截掉了行时显示 `N more`。
	pub fn status(mut self) -> Self {
		self.content.status = true;
		self
	}

	/// 状态行:加载中显示这行字,前面带小转圈。
	pub fn loading_label(mut self, label: impl Into<String>) -> Self {
		self.content.loading = Some(label.into());
		self.status()
	}

	/// 状态行:`limit` 截掉行时的文字,默认 `N more`。
	pub fn more_label(mut self, label: impl Fn(usize) -> String + 'static) -> Self {
		self.content.more = Some(Rc::new(label));
		self.status()
	}

	/// 状态行整体换成这行字。
	pub fn status_text(mut self, text: impl Into<String>) -> Self {
		self.content.text = Some(text.into());
		self.status()
	}

	/// 自定义行;参数是建议与当前文字。默认显示图标与加粗了匹配处的标签。
	pub fn render_item(
		mut self,
		render: impl Fn(&AutocompleteItemData, &str) -> AutocompleteItem + 'static,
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

	/// 默认放不下时翻转、平移;`false` 固定在指定侧。
	pub fn avoid_collisions(mut self, avoid: bool) -> Self {
		self.pinned = !avoid;
		self
	}

	/// `root` 是 [`Autocomplete::mount`] 的返回值;返回面板元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let inner = inner(doc, root).expect("AutocompleteContent mounts inside an Autocomplete");
		*inner.content.borrow_mut() = self.content;
		menu::set_traits(doc, root, traits(self.pinned));
		let this = Rc::downgrade(&inner);
		let panel = menu::mount_content(
			doc,
			root,
			Rc::new(move |rows| {
				if let Some(this) = this.upgrade() {
					this.rows(rows);
				}
			}),
			false,
			self.position.placing(),
		);
		doc.add_class(panel, "zx-autocomplete-popup");
		if let Some(field) = inner.field.get() {
			if let Some(id) = attr(doc, field.input, "id") {
				doc.set_attr(panel, "aria-labelledby", id);
			}
		}
		// 指针移动改了高亮:补全回到首行,↓ 提示跟上。
		if let Some(parts) = menu::parts(doc, root) {
			for kind in [EventKind::PointerMove, EventKind::PointerLeave] {
				let this = Rc::downgrade(&inner);
				doc.on(parts.list, kind, move |doc, _| {
					if let Some(this) = this.upgrade() {
						this.keyboard.borrow_mut().take();
						this.sync_active(doc);
					}
				});
			}
		}
		if inner.open.get() {
			let this = Rc::downgrade(&inner);
			doc.after_layout(panel, move |doc| {
				if let Some(this) = this.upgrade() {
					this.update(doc);
				}
			});
		}
		panel
	}
}

/// 框里当前的文字。
pub fn value(doc: &Document, root: NodeId) -> String {
	inner(doc, root).map_or_else(String::new, |inner| inner.value.borrow().clone())
}

/// 从外部改文字(受控时由使用者调用);不触发 `on_value_change`。
pub fn set_value(doc: &mut Document, root: NodeId, value: &str) {
	if let Some(inner) = inner(doc, root) {
		value.clone_into(&mut inner.value.borrow_mut());
		inner.update(doc);
	}
}

/// 换一批建议。
pub fn set_items<T: Into<AutocompleteItemData>>(
	doc: &mut Document,
	root: NodeId,
	items: impl IntoIterator<Item = T>,
) {
	if let Some(inner) = inner(doc, root) {
		*inner.items.borrow_mut() = items.into_iter().map(Into::into).collect();
		inner.update(doc);
	}
}

/// 结果尚未到达时显示转圈。
pub fn set_loading(doc: &mut Document, root: NodeId, loading: bool) {
	if let Some(inner) = inner(doc, root)
		&& inner.loading.replace(loading) != loading
	{
		inner.update(doc);
	}
}

/// 行内补全的开关。
pub fn set_inline_complete(doc: &mut Document, root: NodeId, inline_complete: bool) {
	if let Some(inner) = inner(doc, root) {
		inner.inline_complete.set(inline_complete);
		inner.sync_active(doc);
	}
}

/// 受控时打开或关闭;不触发 `on_open_change`。
pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
	if let Some(inner) = inner(doc, root) {
		inner.open.set(open);
		inner.update(doc);
	}
}

/// 禁用或启用整个控件。
pub fn set_disabled(doc: &mut Document, root: NodeId, disabled: bool) {
	if let Some(inner) = inner(doc, root) {
		inner.disabled.set(disabled);
		menu::set_disabled(doc, root, disabled);
		inner.update(doc);
	}
}

/// 错误着色的开关。
pub fn set_error(doc: &mut Document, root: NodeId, error: bool) {
	let Some(field) = inner(doc, root).and_then(|inner| inner.field.get()) else {
		return;
	};
	set_flag(doc, field.field, "data-invalid", error);
	if error {
		doc.set_attr(field.input, "aria-invalid", "true");
	} else {
		doc.remove_attr(field.input, "aria-invalid");
	}
}
