//! DataTable 的状态对象、功能列、保存的视图与撤销历史。纯数据逻辑在 [`model`](super::model)。
//!
//! 状态对象是个共享句柄:部件订阅它,任何改动后按最新派生结果重画。受控的值(给了 `value` 一类
//! 选项)被用户改动时只回调,由持有者用对应的 `sync_*` 写回。

use std::{
	any::Any,
	cell::{Cell, RefCell},
	collections::{BTreeMap, BTreeSet, HashMap},
	marker::PhantomData,
	rc::Rc,
};

use brayer::{
	icons::IconSet,
	ui::{Document, NodeId},
};

use super::model::*;
use crate::{badge::BadgeColor, table::TableAlign};

/* ── 列 ── */

/// 一列的定义。
#[derive(Clone)]
pub struct DataTableColumn<R> {
	pub(super) inner: Column,
	row:              PhantomData<fn(&R)>,
}

fn typed<R: 'static>(row: &dyn Any) -> &R {
	row.downcast_ref().expect("列定义与数据是同一个行类型")
}

impl<R: 'static> DataTableColumn<R> {
	pub fn new(id: impl Into<String>) -> Self {
		Self::wrap(Column::new(id))
	}

	fn wrap(inner: Column) -> Self {
		Self { inner, row: PhantomData }
	}

	pub fn header(mut self, header: impl Into<String>) -> Self {
		self.inner.header = Some(header.into());
		self
	}

	/// 菜单和拖动副本里用的名称,与表头文字不同时填写。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.inner.label = Some(label.into());
		self
	}

	/// 表头文字前的 14px 图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.inner.icon = Some(icon.any());
		self
	}

	pub fn kind(mut self, kind: ColumnType) -> Self {
		self.inner.kind = Some(kind);
		self
	}

	/// 用于显示、排序、搜索和筛选的值。
	pub fn value<V: Into<Value>>(mut self, value: impl Fn(&R) -> V + 'static) -> Self {
		self.inner.value = Some(Rc::new(move |row| value(typed(row)).into()));
		self
	}

	/// 自定义单元格内容。
	pub fn cell(mut self, cell: impl Fn(&mut Document, NodeId, &R) + 'static) -> Self {
		self.inner.cell = Some(Rc::new(move |doc, parent, row| cell(doc, parent, typed(row))));
		self
	}

	pub fn options<O: Into<DataTableOption>>(mut self, options: impl IntoIterator<Item = O>) -> Self {
		self.inner.options = Some(options.into_iter().map(Into::into).collect());
		self
	}

	/// tags 编辑器允许新建输入的标签。
	pub fn creatable(mut self, creatable: bool) -> Self {
		self.inner.creatable = creatable;
		self
	}

	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.inner.placeholder = Some(placeholder.into());
		self
	}

	/// link 列的地址模板,`{value}` 替换为单元格的值。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.inner.href = Some(href.into());
		self
	}

	pub fn editable(mut self, editable: bool) -> Self {
		self.inner.editable = editable;
		self
	}

	pub fn sortable(mut self, sortable: bool) -> Self {
		self.inner.sortable = sortable;
		self
	}

	pub fn filterable(mut self, filterable: bool) -> Self {
		self.inner.filterable = filterable;
		self
	}

	pub fn filter(mut self, filter: FilterKind) -> Self {
		self.inner.filter = Some(filter);
		self
	}

	pub fn hideable(mut self, hideable: bool) -> Self {
		self.inner.hideable = hideable;
		self
	}

	pub fn resizable(mut self, resizable: bool) -> Self {
		self.inner.resizable = resizable;
		self
	}

	pub fn pinnable(mut self, pinnable: bool) -> Self {
		self.inner.pinnable = pinnable;
		self
	}

	pub fn width(mut self, width: f32) -> Self {
		self.inner.width = Some(width);
		self
	}

	pub fn min_width(mut self, width: f32) -> Self {
		self.inner.min_width = Some(width);
		self
	}

	pub fn grow(mut self, grow: bool) -> Self {
		self.inner.grow = grow;
		self
	}

	pub fn align(mut self, align: TableAlign) -> Self {
		self.inner.align = align;
		self
	}

	pub fn lines(mut self, lines: Lines) -> Self {
		self.inner.lines = Some(lines);
		self
	}
}

/// 28px 的复选框首列。
pub fn select_column<R: 'static>() -> DataTableColumn<R> {
	DataTableColumn::wrap(Column::helper(Helper::Select))
}

/// 20px 的拖动手柄列,放在 [`select_column`] 之前。
pub fn row_handle_column<R: 'static>() -> DataTableColumn<R> {
	DataTableColumn::wrap(Column::helper(Helper::Handle))
}

/// 行操作列:⋯ 按钮、右键和 Shift + F10。
pub fn row_actions_column<R: 'static>(
	items: impl Fn(&R) -> Vec<RowAction> + 'static,
) -> DataTableColumn<R> {
	let mut column = Column::helper(Helper::Actions);
	column.label = Some("Row actions".to_owned());
	column.actions = Some(Rc::new(move |row| items(typed(row))));
	DataTableColumn::wrap(column)
}

/// 「⋯」按钮的可访问名称。
impl<R: 'static> DataTableColumn<R> {
	pub fn actions_label(self, label: impl Into<String>) -> Self {
		self.label(label)
	}
}

/* ── 选项 ── */

type Callback<T> = Rc<dyn Fn(&mut Document, &T)>;

#[derive(Clone)]
struct Prop<T> {
	value:      T,
	controlled: bool,
	on_change:  Option<Callback<T>>,
}

impl<T: Clone + PartialEq> Prop<T> {
	fn new(value: T) -> Self {
		Self { value, controlled: false, on_change: None }
	}

	/// 受控的值。
	fn control(&mut self, value: T) {
		self.value = value;
		self.controlled = true;
	}
}

macro_rules! props {
	($($name:ident: $ty:ty => $control:ident, $default:ident, $changed:ident;)*) => {
		impl<R: 'static> DataTableOptions<R> {
			$(
				/// 受控的值。
				pub fn $control(mut self, value: $ty) -> Self {
					self.state.$name.control(value);
					self
				}

				/// 初始值。
				pub fn $default(mut self, value: $ty) -> Self {
					self.state.$name.value = value;
					self
				}

				/// 用户改动时调用。
				pub fn $changed(mut self, f: impl Fn(&mut Document, &$ty) + 'static) -> Self {
					self.state.$name.on_change = Some(Rc::new(f));
					self
				}
			)*
		}
	};
}

/// [`DataTableState::new`] 的选项。
pub struct DataTableOptions<R> {
	state: State,
	row:   PhantomData<fn(&R)>,
}

props! {
	page_size: usize => page_size, default_page_size, on_page_size_change;
	page_index: usize => page_index, default_page_index, on_page_index_change;
	sorting: Vec<DataTableSort> => sorting, default_sorting, on_sorting_change;
	filters: Vec<DataTableFilter> => column_filters, default_column_filters, on_column_filters_change;
	search: DataTableSearchValue => search, default_search, on_search_change;
	visibility: BTreeMap<String, bool> => column_visibility, default_column_visibility, on_column_visibility_change;
	order: Vec<String> => column_order, default_column_order, on_column_order_change;
	sizing: BTreeMap<String, f32> => column_sizing, default_column_sizing, on_column_sizing_change;
	lines: BTreeMap<String, Lines> => column_lines, default_column_lines, on_column_lines_change;
	selection: Vec<String> => row_selection, default_row_selection, on_row_selection_change;
	expanded: Expanded => expanded, default_expanded, on_expanded_change;
	filters_hidden: bool => filters_hidden, default_filters_hidden, on_filters_hidden_change;
}

impl<R: Clone + PartialEq + 'static> DataTableOptions<R> {
	pub fn new(
		data: impl IntoIterator<Item = R>,
		columns: impl IntoIterator<Item = DataTableColumn<R>>,
	) -> Self {
		Self {
			state: State {
				defined:        columns.into_iter().map(|column| column.inner).collect(),
				data:           erase(data),
				row_eq:         Rc::new(|a, b| typed::<R>(a) == typed::<R>(b)),
				row_id:         None,
				sub_rows:       None,
				page_size:      Prop::new(10),
				page_index:     Prop::new(0),
				sorting:        Prop::new(Vec::new()),
				filters:        Prop::new(Vec::new()),
				search:         Prop::new(DataTableSearchValue::default()),
				visibility:     Prop::new(BTreeMap::new()),
				order:          Prop::new(Vec::new()),
				sizing:         Prop::new(BTreeMap::new()),
				lines:          Prop::new(BTreeMap::new()),
				pinned:         None,
				pinned_control: false,
				on_pinning:     None,
				pinning:        true,
				selection:      Prop::new(Vec::new()),
				expanded:       Prop::new(Expanded::default()),
				filters_hidden: Prop::new(false),
				view:           View::default(),
				nodes:          Vec::new(),
				by_id:          HashMap::new(),
				seen:           None,
				chip_rows:      0,
				requested:      None,
				element:        None,
			},
			row:   PhantomData,
		}
	}

	/// 记录的稳定 id,默认用序号。
	pub fn get_row_id(mut self, id: impl Fn(&R, usize) -> String + 'static) -> Self {
		self.state.row_id = Some(Rc::new(move |row, index| id(typed(row), index)));
		self
	}

	/// 给行提供子行。
	pub fn get_sub_rows(mut self, sub_rows: impl Fn(&R) -> Vec<R> + 'static) -> Self {
		self.state.sub_rows = Some(Rc::new(move |row| erase(sub_rows(typed(row)))));
		self
	}

	/// `false` 关闭固定列。
	pub fn pinning(mut self, pinning: bool) -> Self {
		self.state.pinning = pinning;
		self
	}

	/// 受控的固定列。
	pub fn column_pinning(mut self, pinning: DataTablePinning) -> Self {
		self.state.pinned = Some(pinning);
		self.state.pinned_control = true;
		self
	}

	pub fn default_column_pinning(mut self, pinning: DataTablePinning) -> Self {
		self.state.pinned = Some(pinning);
		self
	}

	pub fn on_column_pinning_change(
		mut self,
		f: impl Fn(&mut Document, &DataTablePinning) + 'static,
	) -> Self {
		self.state.on_pinning = Some(Rc::new(f));
		self
	}
}

fn erase<R: 'static>(data: impl IntoIterator<Item = R>) -> Vec<RowData> {
	data.into_iter().map(|row| Rc::new(row) as RowData).collect()
}

/* ── 状态 ── */

/// 由状态算出的结果。
#[derive(Clone, Default)]
pub(super) struct View {
	/// 全部列,按当前顺序。
	pub columns:    Vec<Column>,
	pub visible:    Vec<Column>,
	/// 搜索、筛选、排序之后的顶层节点(跨页)。
	pub filtered:   Vec<Node>,
	pub page_nodes: Vec<Node>,
	/// 本页实际显示的行(含展开的子行)。
	pub rows:       Vec<Node>,
	pub total:      usize,
	pub page_count: usize,
	pub page_index: usize,
	pub pinning:    DataTablePinning,
	pub selection:  BTreeSet<String>,
}

struct State {
	defined:        Vec<Column>,
	data:           Vec<RowData>,
	row_eq:         Rc<dyn Fn(&dyn Any, &dyn Any) -> bool>,
	row_id:         Option<RowIdFn>,
	sub_rows:       Option<SubRowsFn>,
	page_size:      Prop<usize>,
	page_index:     Prop<usize>,
	sorting:        Prop<Vec<DataTableSort>>,
	filters:        Prop<Vec<DataTableFilter>>,
	search:         Prop<DataTableSearchValue>,
	visibility:     Prop<BTreeMap<String, bool>>,
	order:          Prop<Vec<String>>,
	sizing:         Prop<BTreeMap<String, f32>>,
	lines:          Prop<BTreeMap<String, Lines>>,
	pinned:         Option<DataTablePinning>,
	pinned_control: bool,
	on_pinning:     Option<Callback<DataTablePinning>>,
	pinning:        bool,
	selection:      Prop<Vec<String>>,
	expanded:       Prop<Expanded>,
	filters_hidden: Prop<bool>,
	view:           View,
	nodes:          Vec<Node>,
	by_id:          HashMap<String, Node>,
	/// 上次回到第 1 页时的查询。
	seen:           Option<(DataTableSearchValue, Vec<DataTableFilter>, Vec<DataTableSort>)>,
	chip_rows:      usize,
	requested:      Option<String>,
	element:        Option<NodeId>,
}

impl State {
	fn index(&mut self) {
		self.nodes = build_nodes(&self.data, self.row_id.as_ref(), self.sub_rows.as_ref());
		self.by_id = index_nodes(&self.nodes);
	}

	fn derive(&mut self) {
		let query = (self.search.value.clone(), self.filters.value.clone(), self.sorting.value.clone());
		let changed = self.seen.as_ref().is_some_and(|seen| *seen != query);
		self.seen = Some(query);
		let columns = order_columns(&self.defined, &self.order.value);
		let visible: Vec<Column> = columns
			.iter()
			.filter(|column| {
				column.helper.is_some() || self.visibility.value.get(&column.id) != Some(&false)
			})
			.cloned()
			.collect();
		let (search, filters, defined) =
			(&self.search.value, &self.filters.value, &self.defined);
		let narrowed = !search.query.trim().is_empty() || !filters.is_empty();
		let matches =
			|row: &dyn Any| matches_search(row, defined, search) && matches_filters(row, defined, filters);
		let filtered = shape_nodes(
			&self.nodes,
			narrowed.then_some(&matches as &dyn Fn(&dyn Any) -> bool),
			&self.sorting.value,
			&self.defined,
		);
		let total = filtered.len();
		let size = self.page_size.value.max(1);
		let pages = page_count(total, size);
		let page_index = if changed { 0 } else { self.page_index.value.min(pages - 1) };
		let page_nodes: Vec<Node> =
			filtered.iter().skip(page_index * size).take(size).cloned().collect();
		let rows = flatten_nodes(&page_nodes, &self.expanded.value);
		let pinning = if self.pinning {
			self.pinned.clone().unwrap_or_else(|| default_pinning(&visible))
		} else {
			DataTablePinning::default()
		};
		let selection = self.selection.value.iter().cloned().collect();
		self.view = View {
			columns,
			visible,
			filtered,
			page_nodes,
			rows,
			total,
			page_count: pages,
			page_index,
			pinning,
			selection,
		};
	}

	/// 子行全选上时父行也算选中,否则父行取消。
	fn settle_selection(&self, mut next: Vec<String>) -> Vec<String> {
		let mut set: BTreeSet<String> = next.iter().cloned().collect();
		let mut parents: Vec<&Node> =
			self.by_id.values().filter(|node| !node.children.is_empty()).collect();
		parents.sort_by(|a, b| b.depth.cmp(&a.depth).then_with(|| a.id.cmp(&b.id)));
		for node in parents {
			if node.children.iter().all(|child| set.contains(&child.id)) {
				if set.insert(node.id.clone()) {
					next.push(node.id.clone());
				}
			} else if set.remove(&node.id) {
				next.retain(|id| *id != node.id);
			}
		}
		next
	}

	fn with_subtree<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> Vec<String> {
		let mut all = Vec::new();
		for id in ids {
			match self.by_id.get(id) {
				Some(node) => subtree_ids(node, &mut all),
				None => all.push(id.clone()),
			}
		}
		all
	}
}

type Listener = Rc<dyn Fn(&mut Document)>;

struct Inner {
	state:     RefCell<State>,
	listeners: RefCell<Vec<(NodeId, Listener)>>,
	/// 正在通知订阅者;期间又有改动时置 `again`,结束后再通知一轮。
	emitting:  Cell<bool>,
	again:     Cell<bool>,
}

/// 擦除行类型后的状态句柄,部件用它。
#[derive(Clone)]
pub struct Core(Rc<Inner>);

impl Core {
	/// `node` 还在文档里时,每次改动后调用 `f`。
	pub(super) fn subscribe(&self, node: NodeId, f: impl Fn(&mut Document) + 'static) {
		self.0.listeners.borrow_mut().push((node, Rc::new(f)));
	}

	fn emit(&self, doc: &mut Document) {
		let clamp = {
			let mut state = self.0.state.borrow_mut();
			state.derive();
			let index = state.view.page_index;
			(index != state.page_index.value && !state.view.filtered.is_empty()).then(|| {
				if !state.page_index.controlled {
					state.page_index.value = index;
				}
				(state.page_index.on_change.clone(), index)
			})
		};
		if let Some((Some(callback), index)) = clamp {
			callback(doc, &index);
		}
		if self.0.emitting.replace(true) {
			self.0.again.set(true);
			return;
		}
		// 订阅者里又改状态时(编辑器失焦写回等)再跑一轮,而不是递归。
		for _ in 0..4 {
			self.0.again.set(false);
			self.0.listeners.borrow_mut().retain(|(node, _)| doc.contains(*node));
			let listeners: Vec<Listener> =
				self.0.listeners.borrow().iter().map(|(_, f)| f.clone()).collect();
			for listener in listeners {
				listener(doc);
			}
			if !self.0.again.get() {
				break;
			}
		}
		self.0.emitting.set(false);
	}

	pub(super) fn view<T>(&self, f: impl FnOnce(&View) -> T) -> T {
		f(&self.0.state.borrow().view)
	}

	pub(super) fn snapshot(&self) -> View {
		self.0.state.borrow().view.clone()
	}

	pub(super) fn node(&self, id: &str) -> Option<Node> {
		self.0.state.borrow().by_id.get(id).cloned()
	}

	/// 全部行(不经筛选),筛选选项从这里取。
	pub(super) fn data(&self) -> Vec<RowData> {
		self.0.state.borrow().data.clone()
	}

	pub(super) fn defined(&self, id: &str) -> Option<Column> {
		self.0.state.borrow().defined.iter().find(|c| c.id == id).cloned()
	}

	pub(super) fn all_nodes(&self) -> Vec<Node> {
		self.0.state.borrow().by_id.values().cloned().collect()
	}

	pub(super) fn rows_equal(&self, a: &dyn Any, b: &dyn Any) -> bool {
		let eq = self.0.state.borrow().row_eq.clone();
		eq(a, b)
	}

	pub(super) fn has_sub_rows(&self) -> bool {
		self.0.state.borrow().sub_rows.is_some()
	}

	pub(super) fn total_unfiltered(&self) -> usize {
		self.0.state.borrow().nodes.len()
	}

	pub(super) fn data_len(&self) -> usize {
		self.0.state.borrow().data.len()
	}

	pub(super) fn page_size(&self) -> usize {
		self.0.state.borrow().page_size.value
	}

	pub(super) fn sorting(&self) -> Vec<DataTableSort> {
		self.0.state.borrow().sorting.value.clone()
	}

	pub(super) fn filters(&self) -> Vec<DataTableFilter> {
		self.0.state.borrow().filters.value.clone()
	}

	pub(super) fn search(&self) -> DataTableSearchValue {
		self.0.state.borrow().search.value.clone()
	}

	pub(super) fn visibility(&self) -> BTreeMap<String, bool> {
		self.0.state.borrow().visibility.value.clone()
	}

	pub(super) fn sizing(&self) -> BTreeMap<String, f32> {
		self.0.state.borrow().sizing.value.clone()
	}

	pub(super) fn lines(&self) -> BTreeMap<String, Lines> {
		self.0.state.borrow().lines.value.clone()
	}

	pub(super) fn lines_of(&self, column: &Column) -> Option<Lines> {
		self.0.state.borrow().lines.value.get(&column.id).copied().or(column.lines)
	}

	pub(super) fn expanded(&self) -> Expanded {
		self.0.state.borrow().expanded.value.clone()
	}

	pub(super) fn filters_hidden(&self) -> bool {
		self.0.state.borrow().filters_hidden.value
	}

	pub(super) fn pinning_enabled(&self) -> bool {
		self.0.state.borrow().pinning
	}

	/// 选中的节点;父行整棵选中时只算父行。按选择顺序。
	pub(super) fn selected_top(&self) -> Vec<Node> {
		let state = self.0.state.borrow();
		state
			.selection
			.value
			.iter()
			.filter_map(|id| state.by_id.get(id))
			.filter(|node| {
				node.parent.as_ref().is_none_or(|parent| !state.view.selection.contains(parent))
			})
			.cloned()
			.collect()
	}

	pub(super) fn chip_rows(&self) -> usize {
		self.0.state.borrow().chip_rows
	}

	pub(super) fn register_chip_row(&self, doc: &mut Document) {
		self.0.state.borrow_mut().chip_rows += 1;
		self.emit(doc);
	}

	pub(super) fn requested_filter(&self) -> Option<String> {
		self.0.state.borrow().requested.clone()
	}

	pub(super) fn request_filter(&self, doc: &mut Document, id: Option<&str>) {
		self.0.state.borrow_mut().requested = id.map(str::to_owned);
		if id.is_some() {
			self.emit(doc);
		}
	}

	/// 表格根节点。
	pub(super) fn element(&self) -> Option<NodeId> {
		self.0.state.borrow().element
	}

	pub(super) fn set_element(&self, node: NodeId) {
		self.0.state.borrow_mut().element = Some(node);
	}

	fn change<T: Clone + PartialEq>(
		&self,
		doc: &mut Document,
		pick: impl Fn(&mut State) -> &mut Prop<T>,
		next: T,
	) {
		let callback = {
			let mut state = self.0.state.borrow_mut();
			let prop = pick(&mut state);
			if prop.value == next {
				return;
			}
			if !prop.controlled {
				prop.value = next.clone();
			}
			prop.on_change.clone()
		};
		self.emit(doc);
		if let Some(callback) = callback {
			callback(doc, &next);
		}
	}

	fn sync<T: Clone + PartialEq>(
		&self,
		doc: &mut Document,
		pick: impl Fn(&mut State) -> &mut Prop<T>,
		next: T,
	) {
		{
			let mut state = self.0.state.borrow_mut();
			let prop = pick(&mut state);
			if prop.value == next {
				return;
			}
			prop.value = next;
		}
		self.emit(doc);
	}

	pub(super) fn set_data(&self, doc: &mut Document, data: Vec<RowData>) {
		{
			let mut state = self.0.state.borrow_mut();
			state.data = data;
			state.index();
		}
		self.emit(doc);
	}

	pub fn set_page_index(&self, doc: &mut Document, index: usize) {
		self.change(doc, |s| &mut s.page_index, index);
	}

	pub fn set_page_size(&self, doc: &mut Document, size: usize) {
		let index = {
			let state = self.0.state.borrow();
			page_after_resize(state.view.page_index, state.page_size.value, size)
		};
		self.change(doc, |s| &mut s.page_size, size);
		self.change(doc, |s| &mut s.page_index, index);
	}

	pub fn set_sorting(&self, doc: &mut Document, sorting: Vec<DataTableSort>) {
		self.change(doc, |s| &mut s.sorting, sorting);
	}

	pub fn set_column_filters(&self, doc: &mut Document, filters: Vec<DataTableFilter>) {
		let empty = filters.is_empty();
		self.change(doc, |s| &mut s.filters, filters);
		if empty {
			self.set_filters_hidden(doc, false);
		}
	}

	/// `None` 去掉这一列的筛选。
	pub fn set_filter(&self, doc: &mut Document, id: &str, value: Option<DataTableFilterValue>) {
		let mut next = self.filters();
		match (next.iter().position(|f| f.id == id), value) {
			(Some(at), Some(value)) => next[at].value = value,
			(None, Some(value)) => next.push(DataTableFilter::new(id, value)),
			(Some(at), None) => {
				next.remove(at);
			},
			(None, None) => return,
		}
		self.set_column_filters(doc, next);
	}

	/// 给一列加一个空筛选并打开它的编辑器。
	pub fn add_filter(&self, doc: &mut Document, id: &str) {
		let Some(column) = self.defined(id) else { return };
		let kind = filter_kind(&column, &self.data());
		self.set_filters_hidden(doc, false);
		self.0.state.borrow_mut().requested = Some(id.to_owned());
		self.set_filter(doc, id, Some(empty_filter(kind)));
	}

	pub fn set_search(&self, doc: &mut Document, search: DataTableSearchValue) {
		self.change(doc, |s| &mut s.search, search);
	}

	pub fn set_column_visibility(&self, doc: &mut Document, visibility: BTreeMap<String, bool>) {
		self.change(doc, |s| &mut s.visibility, visibility);
	}

	pub fn set_column_order(&self, doc: &mut Document, order: Vec<String>) {
		self.change(doc, |s| &mut s.order, order);
	}

	/// 把数据列移到 `before` 之前(`None` 为最后),固定数量不变。
	pub fn move_column(&self, doc: &mut Document, id: &str, before: Option<&str>) {
		let (ids, pinning, visibility, defined) = {
			let state = self.0.state.borrow();
			(
				state
					.view
					.columns
					.iter()
					.filter(|c| c.is_data())
					.map(|c| c.id.clone())
					.collect::<Vec<_>>(),
				state.view.pinning.clone(),
				state.visibility.value.clone(),
				state.defined.clone(),
			)
		};
		let next = move_id(&ids, id, before);
		let repinned = self.pinning_enabled().then(|| {
			let visible: Vec<Column> = order_columns(&defined, &next)
				.into_iter()
				.filter(|c| c.helper.is_some() || visibility.get(&c.id) != Some(&false))
				.collect();
			repin_after_move(&pinning, &visible)
		});
		self.set_column_order(doc, next);
		if let Some(pinning) = repinned {
			self.set_column_pinning(doc, pinning);
		}
	}

	pub fn set_column_sizing(&self, doc: &mut Document, sizing: BTreeMap<String, f32>) {
		self.change(doc, |s| &mut s.sizing, sizing);
	}

	pub fn set_column_lines(&self, doc: &mut Document, lines: BTreeMap<String, Lines>) {
		self.change(doc, |s| &mut s.lines, lines);
	}

	pub fn set_column_pinning(&self, doc: &mut Document, pinning: DataTablePinning) {
		let callback = {
			let mut state = self.0.state.borrow_mut();
			if state.view.pinning == pinning {
				return;
			}
			if !state.pinned_control {
				state.pinned = Some(pinning.clone());
			}
			state.on_pinning.clone()
		};
		self.emit(doc);
		if let Some(callback) = callback {
			callback(doc, &pinning);
		}
	}

	pub fn set_row_selection(&self, doc: &mut Document, ids: Vec<String>) {
		self.change(doc, |s| &mut s.selection, ids);
	}

	/// 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改,不看当前选择。
	pub fn select(
		&self,
		doc: &mut Document,
		ids: &[String],
		value: bool,
		base: Option<&[String]>,
	) {
		let next = {
			let state = self.0.state.borrow();
			let mut next = base.map_or_else(|| state.selection.value.clone(), <[String]>::to_vec);
			let changed = state.with_subtree(ids);
			if value {
				let present: BTreeSet<&String> = next.iter().collect();
				let added: Vec<String> =
					changed.into_iter().filter(|id| !present.contains(id)).collect();
				next.extend(added);
			} else {
				let gone: BTreeSet<String> = changed.into_iter().collect();
				next.retain(|id| !gone.contains(id));
			}
			state.settle_selection(next)
		};
		self.set_row_selection(doc, next);
	}

	/// 整体换成 `target`(子行跟着父行增删)。
	pub fn replace_selection(&self, doc: &mut Document, target: &BTreeSet<String>) {
		if target.is_empty() {
			self.set_row_selection(doc, Vec::new());
			return;
		}
		let next = {
			let state = self.0.state.borrow();
			let current = &state.view.selection;
			let removed: Vec<String> = current.difference(target).cloned().collect();
			let added: Vec<String> = target.difference(current).cloned().collect();
			let gone: BTreeSet<String> = state.with_subtree(&removed).into_iter().collect();
			let mut next: Vec<String> =
				state.selection.value.iter().filter(|id| !gone.contains(*id)).cloned().collect();
			for id in state.with_subtree(&added) {
				if !next.contains(&id) {
					next.push(id);
				}
			}
			state.settle_selection(next)
		};
		self.set_row_selection(doc, next);
	}

	/// 选中搜索和筛选后剩下的全部行(所有页)。
	pub fn select_all(&self, doc: &mut Document) {
		let ids = self.filtered_ids();
		self.select(doc, &ids, true, None);
	}

	/// 搜索和筛选后剩下的全部行 id(含子行)。
	pub(super) fn filtered_ids(&self) -> Vec<String> {
		let mut all = Vec::new();
		self.view(|view| {
			for node in &view.filtered {
				subtree_ids(node, &mut all);
			}
		});
		all
	}

	pub fn clear_selection(&self, doc: &mut Document) {
		self.set_row_selection(doc, Vec::new());
	}

	pub fn set_expanded(&self, doc: &mut Document, id: &str, open: bool) {
		let current = self.expanded();
		let mut list = match current {
			Expanded::All => self
				.all_nodes()
				.into_iter()
				.filter(|node| !node.children.is_empty())
				.map(|node| node.id)
				.collect(),
			Expanded::Ids(ids) => ids,
		};
		list.retain(|each| each != id);
		if open {
			list.push(id.to_owned());
		}
		self.change(doc, |s| &mut s.expanded, Expanded::Ids(list));
	}

	pub fn set_filters_hidden(&self, doc: &mut Document, hidden: bool) {
		self.change(doc, |s| &mut s.filters_hidden, hidden);
	}
}

/// 表格的状态对象:排序、筛选、可见性、顺序、列宽、固定、选择、展开、分页都在这里。
#[derive(Clone)]
pub struct DataTableState<R> {
	core: Core,
	row:  PhantomData<fn(&R)>,
}

impl<R> std::ops::Deref for DataTableState<R> {
	type Target = Core;

	fn deref(&self) -> &Core {
		&self.core
	}
}

impl<R: Clone + PartialEq + 'static> DataTableState<R> {
	pub fn new(options: DataTableOptions<R>) -> Self {
		let mut state = options.state;
		state.index();
		state.derive();
		// 第一次派生不算查询变化,初始页码照原样生效。
		let core = Core(Rc::new(Inner {
			state:     RefCell::new(state),
			listeners: RefCell::default(),
			emitting:  Cell::new(false),
			again:     Cell::new(false),
		}));
		Self { core, row: PhantomData }
	}

	pub fn core(&self) -> Core {
		self.core.clone()
	}

	/// 换一批数据,保持当前页。
	pub fn set_data(&self, doc: &mut Document, data: impl IntoIterator<Item = R>) {
		self.core.set_data(doc, erase(data));
	}

	pub fn data(&self) -> Vec<R> {
		self.core.data().iter().map(|row| typed::<R>(&**row).clone()).collect()
	}

	/// 本页实际显示的行(含展开的子行)。
	pub fn rows(&self) -> Vec<R> {
		self.core.view(|view| view.rows.iter().map(|n| typed::<R>(&*n.row).clone()).collect())
	}

	/// 本页实际显示的行 id。
	pub fn row_ids(&self) -> Vec<String> {
		self.core.view(|view| view.rows.iter().map(|n| n.id.clone()).collect())
	}

	pub fn row(&self, id: &str) -> Option<R> {
		self.core.node(id).map(|node| typed::<R>(&*node.row).clone())
	}

	/// 选中的行;父行整棵选中时只算父行。
	pub fn selected_rows(&self) -> Vec<R> {
		self.core.selected_top().iter().map(|n| typed::<R>(&*n.row).clone()).collect()
	}

	pub fn row_selection(&self) -> Vec<String> {
		self.core.0.state.borrow().selection.value.clone()
	}

	pub fn sorting(&self) -> Vec<DataTableSort> {
		self.core.sorting()
	}

	pub fn column_filters(&self) -> Vec<DataTableFilter> {
		self.core.filters()
	}

	pub fn search(&self) -> DataTableSearchValue {
		self.core.search()
	}

	pub fn column_visibility(&self) -> BTreeMap<String, bool> {
		self.core.visibility()
	}

	pub fn column_sizing(&self) -> BTreeMap<String, f32> {
		self.core.sizing()
	}

	pub fn column_pinning(&self) -> DataTablePinning {
		self.core.view(|view| view.pinning.clone())
	}

	/// 全部列的 id,按当前顺序。
	pub fn column_ids(&self) -> Vec<String> {
		self.core.view(|view| view.visible.iter().map(|c| c.id.clone()).collect())
	}

	pub fn page_index(&self) -> usize {
		self.core.view(|view| view.page_index)
	}

	pub fn page_count(&self) -> usize {
		self.core.view(|view| view.page_count)
	}

	/// 搜索和筛选后剩下的顶层行数。
	pub fn total(&self) -> usize {
		self.core.view(|view| view.total)
	}

	pub fn sync_page_index(&self, doc: &mut Document, value: usize) {
		self.core.sync(doc, |s| &mut s.page_index, value);
	}

	pub fn sync_page_size(&self, doc: &mut Document, value: usize) {
		self.core.sync(doc, |s| &mut s.page_size, value);
	}

	pub fn sync_sorting(&self, doc: &mut Document, value: Vec<DataTableSort>) {
		self.core.sync(doc, |s| &mut s.sorting, value);
	}

	pub fn sync_column_filters(&self, doc: &mut Document, value: Vec<DataTableFilter>) {
		self.core.sync(doc, |s| &mut s.filters, value);
	}

	pub fn sync_search(&self, doc: &mut Document, value: DataTableSearchValue) {
		self.core.sync(doc, |s| &mut s.search, value);
	}

	pub fn sync_column_visibility(&self, doc: &mut Document, value: BTreeMap<String, bool>) {
		self.core.sync(doc, |s| &mut s.visibility, value);
	}

	pub fn sync_column_order(&self, doc: &mut Document, value: Vec<String>) {
		self.core.sync(doc, |s| &mut s.order, value);
	}

	pub fn sync_column_sizing(&self, doc: &mut Document, value: BTreeMap<String, f32>) {
		self.core.sync(doc, |s| &mut s.sizing, value);
	}

	pub fn sync_column_lines(&self, doc: &mut Document, value: BTreeMap<String, Lines>) {
		self.core.sync(doc, |s| &mut s.lines, value);
	}

	pub fn sync_row_selection(&self, doc: &mut Document, value: Vec<String>) {
		self.core.sync(doc, |s| &mut s.selection, value);
	}

	pub fn sync_expanded(&self, doc: &mut Document, value: Expanded) {
		self.core.sync(doc, |s| &mut s.expanded, value);
	}

	pub fn sync_filters_hidden(&self, doc: &mut Document, value: bool) {
		self.core.sync(doc, |s| &mut s.filters_hidden, value);
	}

	pub fn sync_column_pinning(&self, doc: &mut Document, value: DataTablePinning) {
		self.core.0.state.borrow_mut().pinned = Some(value);
		self.core.emit(doc);
	}
}

/// 有功能列时标题、chip 行和视图标签缩进到第一个数据列的起点。
pub(super) fn gutter(core: &Core) -> f32 {
	core.view(|view| {
		view.visible
			.iter()
			.map(|column| match column.helper {
				Some(Helper::Select) => 28.0,
				Some(Helper::Handle) => 20.0,
				_ => 0.0,
			})
			.sum()
	})
}

/* ── 保存的视图 ── */

#[derive(Clone)]
struct Views {
	views:           Vec<DataTableView>,
	controlled:      bool,
	value:           Option<String>,
	value_control:   bool,
	on_views_change: Option<Callback<Vec<DataTableView>>>,
	on_value_change: Option<Callback<Option<String>>>,
}

/// [`DataTableViewsState::new`] 的选项。
#[derive(Clone)]
pub struct DataTableViewsOptions(Views);

impl Default for DataTableViewsOptions {
	fn default() -> Self {
		Self(Views {
			views:           Vec::new(),
			controlled:      false,
			value:           None,
			value_control:   false,
			on_views_change: None,
			on_value_change: None,
		})
	}
}

impl DataTableViewsOptions {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的视图列表。
	pub fn views(mut self, views: Vec<DataTableView>) -> Self {
		self.0.views = views;
		self.0.controlled = true;
		self
	}

	pub fn default_views(mut self, views: Vec<DataTableView>) -> Self {
		self.0.views = views;
		self
	}

	pub fn on_views_change(mut self, f: impl Fn(&mut Document, &Vec<DataTableView>) + 'static) -> Self {
		self.0.on_views_change = Some(Rc::new(f));
		self
	}

	/// 受控的打开视图;`None` 是表最初的样子。
	pub fn value(mut self, value: Option<String>) -> Self {
		self.0.value = value;
		self.0.value_control = true;
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.0.value = Some(value.into());
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &Option<String>) + 'static) -> Self {
		self.0.on_value_change = Some(Rc::new(f));
		self
	}
}

struct ViewsInner {
	table:     Core,
	views:     RefCell<Views>,
	initial:   DataTableViewState,
	listeners: RefCell<Vec<(NodeId, Listener)>>,
	applied:   Cell<bool>,
	serial:    Cell<u32>,
}

/// 保存的视图:给当前筛选、排序和可见列起名,在标签里切换。
#[derive(Clone)]
pub struct DataTableViewsState(Rc<ViewsInner>);

fn state_of(table: &Core) -> DataTableViewState {
	DataTableViewState {
		column_filters:    table.filters(),
		search:            table.search(),
		sorting:           table.sorting(),
		column_visibility: table.visibility(),
	}
}

impl DataTableViewsState {
	pub fn new<R>(table: &DataTableState<R>, options: DataTableViewsOptions) -> Self {
		Self(Rc::new(ViewsInner {
			table:     table.core.clone(),
			views:     RefCell::new(options.0),
			initial:   state_of(&table.core),
			listeners: RefCell::default(),
			applied:   Cell::new(false),
			serial:    Cell::new(0),
		}))
	}

	pub(super) fn table(&self) -> Core {
		self.0.table.clone()
	}

	pub(super) fn subscribe(&self, node: NodeId, f: impl Fn(&mut Document) + 'static) {
		self.0.listeners.borrow_mut().push((node, Rc::new(f)));
	}

	/// 现在调用一次 `f`,之后表格状态或视图每次改动再调用,直到 `owner` 移出文档。
	/// 「保存视图」一类按钮用它跟着 [`Self::dirty`] 显隐。
	pub fn watch(&self, doc: &mut Document, owner: NodeId, f: impl Fn(&mut Document, &Self) + 'static) {
		f(doc, self);
		let f = Rc::new(f);
		let (views, on_table) = (self.clone(), f.clone());
		self.0.table.subscribe(owner, move |doc| on_table(doc, &views));
		let views = self.clone();
		self.subscribe(owner, move |doc| f(doc, &views));
	}

	fn emit(&self, doc: &mut Document) {
		self.0.listeners.borrow_mut().retain(|(node, _)| doc.contains(*node));
		let listeners: Vec<Listener> =
			self.0.listeners.borrow().iter().map(|(_, f)| f.clone()).collect();
		for listener in listeners {
			listener(doc);
		}
	}

	pub fn views(&self) -> Vec<DataTableView> {
		self.0.views.borrow().views.clone()
	}

	/// 打开的视图 id;指向不存在的视图时为 `None`。
	pub fn value(&self) -> Option<String> {
		let views = self.0.views.borrow();
		views.value.clone().filter(|id| views.views.iter().any(|v| v.id == *id))
	}

	/// 当前状态与打开的视图不同。
	pub fn dirty(&self) -> bool {
		let value = self.value();
		let views = self.0.views.borrow();
		let saved = value
			.and_then(|id| views.views.iter().find(|v| v.id == id).map(|v| &v.state))
			.unwrap_or(&self.0.initial);
		!state_of(&self.0.table).same(saved)
	}

	/// 一开始就打开某个视图时写入一次它的状态。
	pub(super) fn apply_initial(&self, doc: &mut Document) {
		if self.0.applied.replace(true) {
			return;
		}
		if let Some(id) = self.value() {
			let state =
				self.0.views.borrow().views.iter().find(|v| v.id == id).map(|v| v.state.clone());
			if let Some(state) = state {
				self.apply(doc, &state);
			}
		}
	}

	fn apply(&self, doc: &mut Document, state: &DataTableViewState) {
		let table = &self.0.table;
		table.set_column_filters(doc, state.column_filters.clone());
		table.set_search(doc, state.search.clone());
		table.set_sorting(doc, state.sorting.clone());
		table.set_column_visibility(doc, state.column_visibility.clone());
		table.request_filter(doc, None);
		table.set_page_index(doc, 0);
	}

	fn change_views(&self, doc: &mut Document, next: Vec<DataTableView>) {
		let callback = {
			let mut views = self.0.views.borrow_mut();
			if !views.controlled {
				views.views = next.clone();
			}
			views.on_views_change.clone()
		};
		self.emit(doc);
		if let Some(callback) = callback {
			callback(doc, &next);
		}
	}

	fn change_value(&self, doc: &mut Document, next: Option<String>) {
		let callback = {
			let mut views = self.0.views.borrow_mut();
			if views.value == next {
				return;
			}
			if !views.value_control {
				views.value = next.clone();
			}
			views.on_value_change.clone()
		};
		self.emit(doc);
		if let Some(callback) = callback {
			callback(doc, &next);
		}
	}

	/// 受控的视图列表写回。
	pub fn sync_views(&self, doc: &mut Document, views: Vec<DataTableView>) {
		self.0.views.borrow_mut().views = views;
		self.emit(doc);
	}

	pub fn sync_value(&self, doc: &mut Document, value: Option<String>) {
		self.0.views.borrow_mut().value = value;
		self.emit(doc);
	}

	pub fn open(&self, doc: &mut Document, id: Option<&str>) {
		let state = id
			.and_then(|id| {
				self.0.views.borrow().views.iter().find(|v| v.id == id).map(|v| v.state.clone())
			})
			.unwrap_or_else(|| self.0.initial.clone());
		self.change_value(doc, id.map(str::to_owned));
		self.apply(doc, &state);
		self.emit(doc);
	}

	/// 存下当前状态,返回新视图。
	pub fn save(&self, doc: &mut Document) -> DataTableView {
		let views = self.views();
		self.0.serial.set(self.0.serial.get() + 1);
		let view = DataTableView {
			id:    format!("view-{}-{}", doc.now as u64, self.0.serial.get()),
			name:  next_view_name(&views),
			state: state_of(&self.0.table),
		};
		let mut next = views;
		next.push(view.clone());
		self.change_views(doc, next);
		self.change_value(doc, Some(view.id.clone()));
		view
	}

	pub fn rename(&self, doc: &mut Document, id: &str, name: &str) {
		let mut views = self.views();
		if let Some(view) = views.iter_mut().find(|v| v.id == id) {
			view.name = name.to_owned();
		}
		self.change_views(doc, views);
	}

	/// 删除并回到全部,返回撤销函数。
	pub fn remove(&self, doc: &mut Document, id: &str) -> impl Fn(&mut Document) + use<> {
		let views = self.views();
		let at = views.iter().position(|v| v.id == id);
		let removed = at.map(|at| views[at].clone());
		let rest: Vec<DataTableView> = views.into_iter().filter(|v| v.id != id).collect();
		self.change_views(doc, rest.clone());
		if self.value().is_none() && self.0.views.borrow().value.as_deref() == Some(id) {
			self.change_value(doc, None);
			self.apply(doc, &self.0.initial.clone());
		}
		let this = self.clone();
		move |doc: &mut Document| {
			let (Some(at), Some(removed)) = (at, &removed) else { return };
			let mut next = rest.clone();
			next.insert(at.min(next.len()), removed.clone());
			this.change_views(doc, next);
			this.change_value(doc, Some(removed.id.clone()));
			this.apply(doc, &removed.state);
		}
	}

	pub(super) fn move_view(&self, doc: &mut Document, id: &str, before: Option<&str>) {
		let views = self.views();
		let ids: Vec<String> = views.iter().map(|v| v.id.clone()).collect();
		let next = move_id(&ids, id, before)
			.iter()
			.filter_map(|each| views.iter().find(|v| v.id == *each).cloned())
			.collect();
		self.change_views(doc, next);
	}
}

/* ── 撤销 ── */

type RowsListener<R> = Rc<dyn Fn(&mut Document, &[R])>;

struct UndoInner<R> {
	state:     RefCell<UndoState<R>>,
	get_id:    Box<dyn Fn(&R) -> String>,
	limit:     usize,
	listeners: RefCell<Vec<RowsListener<R>>>,
}

/// 带撤销历史的行数据。
pub struct UndoableRows<R>(Rc<UndoInner<R>>);

impl<R> Clone for UndoableRows<R> {
	fn clone(&self) -> Self {
		Self(self.0.clone())
	}
}

fn plural(count: usize) -> &'static str {
	if count == 1 { "row" } else { "rows" }
}

impl<R: Clone + PartialEq + 'static> UndoableRows<R> {
	pub fn new(initial: impl IntoIterator<Item = R>, get_id: impl Fn(&R) -> String + 'static) -> Self {
		Self::with_limit(initial, get_id, 100)
	}

	/// `limit` 是保留的步数。
	pub fn with_limit(
		initial: impl IntoIterator<Item = R>,
		get_id: impl Fn(&R) -> String + 'static,
		limit: usize,
	) -> Self {
		Self(Rc::new(UndoInner {
			state: RefCell::new(UndoState::new(initial.into_iter().collect())),
			get_id: Box::new(get_id),
			limit,
			listeners: RefCell::default(),
		}))
	}

	/// 之后每次改动都写进 `table`。
	pub fn bind(&self, table: &DataTableState<R>) {
		let table = table.clone();
		self.on_change(move |doc, rows| table.set_data(doc, rows.to_vec()));
	}

	pub fn on_change(&self, f: impl Fn(&mut Document, &[R]) + 'static) {
		self.0.listeners.borrow_mut().push(Rc::new(f));
	}

	pub fn rows(&self) -> Vec<R> {
		self.0.state.borrow().rows.clone()
	}

	fn emit(&self, doc: &mut Document) {
		let rows = self.rows();
		let listeners: Vec<RowsListener<R>> = self.0.listeners.borrow().clone();
		for listener in listeners {
			listener(doc, &rows);
		}
	}

	fn record(
		&self,
		doc: &mut Document,
		label: String,
		after: Vec<R>,
		merge_key: Option<String>,
	) {
		let time = doc.now;
		self.0.state.borrow_mut().record(label, merge_key, after, time, self.0.limit);
		self.emit(doc);
	}

	/// 改一行;`field` 是改动的字段名,1 秒内对同一字段的连续输入算一步。
	pub fn edit(&self, doc: &mut Document, id: &str, field: &str, change: impl FnOnce(&mut R)) {
		let mut after = self.rows();
		if let Some(row) = after.iter_mut().find(|row| (self.0.get_id)(row) == id) {
			change(row);
		}
		let key = format!("edit:{id}:{field}");
		self.record(doc, "Edited a row".to_owned(), after, Some(key));
	}

	/// 删除若干行,记为一步。
	pub fn remove(&self, doc: &mut Document, ids: &[String], label: Option<&str>) {
		let mut after = self.rows();
		let before = after.len();
		after.retain(|row| !ids.contains(&(self.0.get_id)(row)));
		let removed = before - after.len();
		let label = label.map_or_else(
			|| format!("Deleted {removed} {}", plural(removed)),
			str::to_owned,
		);
		self.record(doc, label, after, None);
	}

	/// 插入若干行,记为一步。
	pub fn insert(&self, doc: &mut Document, rows: Vec<R>, index: usize, label: Option<&str>) {
		let mut after = self.rows();
		let count = rows.len();
		let index = index.min(after.len());
		after.splice(index..index, rows);
		let label = label
			.map_or_else(|| format!("Added {count} {}", plural(count)), str::to_owned);
		self.record(doc, label, after, None);
	}

	/// 任意改动记为一步。
	pub fn apply(
		&self,
		doc: &mut Document,
		label: &str,
		change: impl FnOnce(Vec<R>) -> Vec<R>,
		merge_key: Option<&str>,
	) {
		let after = change(self.rows());
		self.record(doc, label.to_owned(), after, merge_key.map(str::to_owned));
	}

	/// 换一批数据并清空历史。
	pub fn reset(&self, doc: &mut Document, rows: Vec<R>) {
		*self.0.state.borrow_mut() = UndoState::new(rows);
		self.emit(doc);
	}

	pub fn undo(&self, doc: &mut Document) {
		let changed = self.0.state.borrow_mut().undo();
		if changed {
			self.emit(doc);
		}
	}

	pub fn redo(&self, doc: &mut Document) {
		let changed = self.0.state.borrow_mut().redo();
		if changed {
			self.emit(doc);
		}
	}

	/// 回到之前读到的 `step_count` 时的状态。
	pub fn undo_to(&self, doc: &mut Document, count: usize) {
		let changed = self.0.state.borrow_mut().undo_to(count);
		if changed {
			self.emit(doc);
		}
	}

	pub fn step_count(&self) -> usize {
		self.0.state.borrow().step_count()
	}

	pub fn can_undo(&self) -> bool {
		!self.0.state.borrow().past.is_empty()
	}

	pub fn can_redo(&self) -> bool {
		!self.0.state.borrow().future.is_empty()
	}

	pub fn last_step(&self) -> Option<String> {
		self.0.state.borrow().past.last().map(|step| step.label.clone())
	}
}

/// 颜色圆点取 badge 的颜色;没有颜色用次要文字色。
pub(super) fn dot_color(color: Option<BadgeColor>) -> String {
	match color {
		None | Some(BadgeColor::Gray) => "var(--zx-muted-foreground)".to_owned(),
		Some(BadgeColor::Accent) => "var(--zx-accent)".to_owned(),
		Some(color) => format!("var(--zx-badge-{}-dot)", color.as_str()),
	}
}
