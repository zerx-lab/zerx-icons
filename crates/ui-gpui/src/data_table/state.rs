//! 表格状态,对应 React 的 `useDataTable`、`useDataTableViews`、`useUndoableRows`。
//!
//! 每个可控属性有四个成员:`x(..)` 受控初值(用户操作只报回调,由拥有方 `control_x` 写回)、
//! `default_x(..)` 非受控初值、`on_x_change(..)` 回调、`set_x(..)` 按一次用户操作写入。

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use gpui_kit::{App, Bounds, Context, Entity, FocusHandle, Pixels};
use web_time::Instant;

use super::column::{DataTableColumn, typed};
use super::model::{
    self, Column, DataTableFilter, DataTableFilterValue, DataTablePinning, DataTableSearchValue,
    DataTableSort, DataTableView, DataTableViewState, Expanded, Helper, Lines, Node, RowData,
    RowIdFn, SubRowsFn, UndoState,
};

type Change<T> = Rc<dyn Fn(&T, &mut App)>;

/// 一个可控属性。
pub(crate) struct Slot<T> {
    value: T,
    controlled: bool,
    on_change: Option<Change<T>>,
}

impl<T: Clone + PartialEq + 'static> Slot<T> {
    fn new(value: T) -> Self {
        Self {
            value,
            controlled: false,
            on_change: None,
        }
    }

    pub fn get(&self) -> &T {
        &self.value
    }

    fn control(&mut self, value: T) {
        self.value = value;
        self.controlled = true;
    }

    /// 用户操作:非受控时写入,并把新值推迟到本次更新之后报给回调。
    fn request(&mut self, next: T, cx: &mut App) {
        if next == self.value {
            return;
        }
        if let Some(on_change) = self.on_change.clone() {
            let next = next.clone();
            cx.defer(move |cx| on_change(&next, cx));
        }
        if !self.controlled {
            self.value = next;
        }
    }
}

macro_rules! slots {
    ($($field:ident: $type:ty => $controlled:ident, $default:ident, $on:ident, $control:ident;)*) => {
        impl DataTableState {
            $(
                /// 受控值。
                pub fn $controlled(mut self, value: $type) -> Self {
                    self.$field.control(value);
                    self.recompute();
                    self
                }

                /// 非受控初值。
                pub fn $default(mut self, value: $type) -> Self {
                    self.$field.value = value;
                    self.recompute();
                    self
                }

                /// 值变化时调用。
                pub fn $on(mut self, handler: impl Fn(&$type, &mut App) + 'static) -> Self {
                    self.$field.on_change = Some(Rc::new(handler));
                    self
                }

                /// 受控方写回新值。
                pub fn $control(&mut self, value: $type, cx: &mut Context<Self>) {
                    self.$field.value = value;
                    self.recompute();
                    cx.notify();
                }
            )*
        }
    };
}

slots! {
    page_size: usize => page_size, default_page_size, on_page_size_change, control_page_size;
    page_index: usize => page_index, default_page_index, on_page_index_change, control_page_index;
    sorting: Vec<DataTableSort> => sorting, default_sorting, on_sorting_change, control_sorting;
    column_filters: Vec<DataTableFilter> => column_filters, default_column_filters, on_column_filters_change, control_column_filters;
    search: DataTableSearchValue => search, default_search, on_search_change, control_search;
    column_visibility: BTreeMap<String, bool> => column_visibility, default_column_visibility, on_column_visibility_change, control_column_visibility;
    column_order: Vec<String> => column_order, default_column_order, on_column_order_change, control_column_order;
    column_sizing: BTreeMap<String, f32> => column_sizing, default_column_sizing, on_column_sizing_change, control_column_sizing;
    column_lines: BTreeMap<String, Lines> => column_lines, default_column_lines, on_column_lines_change, control_column_lines;
    column_pinning: Option<DataTablePinning> => column_pinning, default_column_pinning, on_column_pinning_change, control_column_pinning;
    row_selection: Vec<String> => row_selection, default_row_selection, on_row_selection_change, control_row_selection;
    expanded: Expanded => expanded, default_expanded, on_expanded_change, control_expanded;
    filters_hidden: bool => filters_hidden, default_filters_hidden, on_filters_hidden_change, control_filters_hidden;
}

/// 由上面的值算出来的部分。
#[derive(Default)]
pub(crate) struct Derived {
    /// 功能列归位后的全部列。
    pub columns: Rc<Vec<Column>>,
    pub visible: Rc<Vec<Column>>,
    pub nodes: Rc<Vec<Node>>,
    pub by_id: Rc<HashMap<String, Node>>,
    /// 过滤并排序后的顶层行。
    pub filtered: Rc<Vec<Node>>,
    pub pinning: Rc<DataTablePinning>,
    pub selection: Rc<HashSet<String>>,
    /// 列的 id 与换行档位,变了要重新量列宽。
    pub layout_key: u64,
}

/// `DataTable` 与各部件共享的状态。放进 `Entity` 使用。
pub struct DataTableState {
    data: Vec<RowData>,
    defined: Rc<Vec<Column>>,
    row_id: Option<RowIdFn>,
    sub_rows: Option<SubRowsFn>,
    pinning_enabled: bool,
    page_size: Slot<usize>,
    page_index: Slot<usize>,
    sorting: Slot<Vec<DataTableSort>>,
    column_filters: Slot<Vec<DataTableFilter>>,
    search: Slot<DataTableSearchValue>,
    column_visibility: Slot<BTreeMap<String, bool>>,
    column_order: Slot<Vec<String>>,
    column_sizing: Slot<BTreeMap<String, f32>>,
    column_lines: Slot<BTreeMap<String, Lines>>,
    column_pinning: Slot<Option<DataTablePinning>>,
    row_selection: Slot<Vec<String>>,
    expanded: Slot<Expanded>,
    filters_hidden: Slot<bool>,
    pub(crate) derived: Derived,
    /// 页面上挂着筛选 chip 行:表头菜单才提供「Filter」。
    pub(crate) chips_mounted: bool,
    /// 要打开编辑器的 chip。
    pub(crate) requested_filter: Option<String>,
    /// 表格本体的焦点锚点,选择栏与搜索框把焦点还给它。
    pub(crate) table_focus: Option<FocusHandle>,
    /// 表格上一帧的位置,选择栏贴着它。
    pub(crate) bounds: Rc<Cell<Bounds<Pixels>>>,
    /// 第一行(搜索框 `↓` 进入)与当前行(选择栏的菜单关闭后回去)。
    pub(crate) first_focus: Option<FocusHandle>,
    pub(crate) stop_focus: Option<FocusHandle>,
    /// 数据版本,换序动画与行线按它区分。
    pub(crate) revision: u64,
}

impl DataTableState {
    pub fn new<R: 'static>(data: Vec<R>, columns: Vec<DataTableColumn<R>>) -> Self {
        let mut state = Self {
            data: erase(data),
            defined: Rc::new(columns.into_iter().map(|c| c.column).collect()),
            row_id: None,
            sub_rows: None,
            pinning_enabled: true,
            page_size: Slot::new(10),
            page_index: Slot::new(0),
            sorting: Slot::new(Vec::new()),
            column_filters: Slot::new(Vec::new()),
            search: Slot::new(DataTableSearchValue::default()),
            column_visibility: Slot::new(BTreeMap::new()),
            column_order: Slot::new(Vec::new()),
            column_sizing: Slot::new(BTreeMap::new()),
            column_lines: Slot::new(BTreeMap::new()),
            column_pinning: Slot::new(None),
            row_selection: Slot::new(Vec::new()),
            expanded: Slot::new(Expanded::default()),
            filters_hidden: Slot::new(false),
            derived: Derived::default(),
            chips_mounted: false,
            requested_filter: None,
            table_focus: None,
            bounds: Rc::default(),
            first_focus: None,
            stop_focus: None,
            revision: 0,
        };
        state.rebuild_nodes();
        state
    }

    /// 行的稳定 id;不给时用位置。选择、撤销和编辑跟着记录走需要它。
    pub fn row_id<R: 'static, S: Into<String>>(
        mut self,
        id: impl Fn(&R) -> S + 'static,
    ) -> Self {
        self.row_id = Some(Rc::new(move |row, _| id(typed::<R>(row)).into()));
        self.rebuild_nodes();
        self
    }

    /// 子行:首个数据列出现展开箭头。
    pub fn sub_rows<R: Clone + 'static>(
        mut self,
        rows: impl Fn(&R) -> Vec<R> + 'static,
    ) -> Self {
        self.sub_rows = Some(Rc::new(move |row| erase(rows(typed::<R>(row)))));
        self.rebuild_nodes();
        self
    }

    /// `false` 关掉固定列。
    pub fn pinning(mut self, pinning: bool) -> Self {
        self.pinning_enabled = pinning;
        self.recompute();
        self
    }

    /* ── 读取 ── */

    /// 当前数据。
    pub fn data<R: 'static>(&self) -> impl Iterator<Item = &R> {
        self.data.iter().map(|row| typed::<R>(&**row))
    }

    pub(crate) fn raw_data(&self) -> &[RowData] {
        &self.data
    }

    /// id 对应的行。
    pub fn row<R: 'static>(&self, id: &str) -> Option<&R> {
        self.derived.by_id.get(id).map(|node| typed::<R>(&*node.row))
    }

    pub fn has_sub_rows(&self) -> bool {
        self.sub_rows.is_some()
    }

    pub fn pinning_enabled(&self) -> bool {
        self.pinning_enabled
    }

    pub(crate) fn columns(&self) -> Rc<Vec<Column>> {
        self.derived.columns.clone()
    }

    pub(crate) fn visible_columns(&self) -> Rc<Vec<Column>> {
        self.derived.visible.clone()
    }

    pub(crate) fn column(&self, id: &str) -> Option<&Column> {
        self.defined.iter().find(|column| column.id == id)
    }

    pub fn sort(&self) -> &[DataTableSort] {
        self.sorting.get()
    }

    pub fn filters(&self) -> &[DataTableFilter] {
        self.column_filters.get()
    }

    pub fn search_value(&self) -> &DataTableSearchValue {
        self.search.get()
    }

    pub fn visibility(&self) -> &BTreeMap<String, bool> {
        self.column_visibility.get()
    }

    pub fn sizing(&self) -> &BTreeMap<String, f32> {
        self.column_sizing.get()
    }

    pub fn lines(&self) -> &BTreeMap<String, Lines> {
        self.column_lines.get()
    }

    pub(crate) fn lines_of(&self, column: &Column) -> Option<Lines> {
        self.column_lines.get().get(&column.id).copied().or(column.lines)
    }

    /// 生效的固定列。
    pub fn pinned(&self) -> &DataTablePinning {
        &self.derived.pinning
    }

    pub fn selection(&self) -> &[String] {
        self.row_selection.get()
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.derived.selection.contains(id)
    }

    /// 选中的节点;父行整棵选中时只算父行。
    pub(crate) fn selected_top(&self) -> Vec<Node> {
        let selection = &self.derived.selection;
        self.row_selection
            .get()
            .iter()
            .filter_map(|id| self.derived.by_id.get(id))
            .filter(|node| !node.parent.as_ref().is_some_and(|p| selection.contains(p)))
            .cloned()
            .collect()
    }

    /// 选中的行。
    pub fn selected_rows<R: Clone + 'static>(&self) -> Vec<R> {
        self.selected_top()
            .iter()
            .map(|node| typed::<R>(&*node.row).clone())
            .collect()
    }

    pub fn open_rows(&self) -> &Expanded {
        self.expanded.get()
    }

    pub fn is_filters_hidden(&self) -> bool {
        *self.filters_hidden.get()
    }

    /// 过滤后的顶层行数。
    pub fn total(&self) -> usize {
        self.derived.filtered.len()
    }

    /// 不计搜索和筛选的顶层行数。
    pub fn total_unfiltered(&self) -> usize {
        self.derived.nodes.len()
    }

    pub fn current_page_size(&self) -> usize {
        (*self.page_size.get()).max(1)
    }

    pub fn page_count(&self) -> usize {
        model::page_count(self.total(), self.current_page_size())
    }

    pub fn current_page(&self) -> usize {
        (*self.page_index.get()).min(self.page_count() - 1)
    }

    /// 本页的顶层行。
    pub(crate) fn page_nodes(&self) -> &[Node] {
        let size = self.current_page_size();
        let filtered = &self.derived.filtered;
        let start = (self.current_page() * size).min(filtered.len());
        &filtered[start..(start + size).min(filtered.len())]
    }

    /// 本页连同展开的子行,按显示顺序。
    pub(crate) fn page_rows(&self) -> Vec<Node> {
        model::flatten_nodes(self.page_nodes(), self.expanded.get())
    }

    pub(crate) fn node(&self, id: &str) -> Option<&Node> {
        self.derived.by_id.get(id)
    }

    /// 过滤后全部行(含子行)的 id。
    pub(crate) fn filtered_ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for node in self.derived.filtered.iter() {
            model::subtree_ids(node, &mut ids);
        }
        ids
    }

    /// 有功能列时标题、chip 行和视图标签缩进到第一个数据列的起点。
    pub fn gutter(&self) -> f32 {
        self.derived
            .visible
            .iter()
            .map(|column| match column.helper {
                Some(Helper::Select) => 28.0,
                Some(Helper::Handle) => 20.0,
                _ => 0.0,
            })
            .sum()
    }

    pub(crate) fn view_state(&self) -> DataTableViewState {
        DataTableViewState {
            column_filters: self.column_filters.get().clone(),
            search: self.search.get().clone(),
            sorting: self.sorting.get().clone(),
            column_visibility: self.column_visibility.get().clone(),
        }
    }

    /* ── 写入 ── */

    /// 换数据。页码保持不变。
    pub fn set_data<R: 'static>(&mut self, data: Vec<R>, cx: &mut Context<Self>) {
        self.data = erase(data);
        self.rebuild_nodes();
        self.clamp_page(cx);
        cx.notify();
    }

    pub fn set_columns<R: 'static>(
        &mut self,
        columns: Vec<DataTableColumn<R>>,
        cx: &mut Context<Self>,
    ) {
        self.defined = Rc::new(columns.into_iter().map(|c| c.column).collect());
        self.recompute();
        cx.notify();
    }

    /// 搜索、筛选、排序一变就回第 1 页。
    fn requery(&mut self, cx: &mut Context<Self>) {
        self.page_index.request(0, cx);
        self.recompute();
        cx.notify();
    }

    pub fn set_sorting(&mut self, sorting: Vec<DataTableSort>, cx: &mut Context<Self>) {
        if *self.sorting.get() == sorting {
            return;
        }
        self.sorting.request(sorting, cx);
        self.requery(cx);
    }

    pub fn set_search(&mut self, search: DataTableSearchValue, cx: &mut Context<Self>) {
        if *self.search.get() == search {
            return;
        }
        self.search.request(search, cx);
        self.requery(cx);
    }

    pub fn set_column_filters(&mut self, filters: Vec<DataTableFilter>, cx: &mut Context<Self>) {
        if *self.column_filters.get() == filters {
            return;
        }
        if filters.is_empty() {
            self.filters_hidden.request(false, cx);
        }
        self.column_filters.request(filters, cx);
        self.requery(cx);
    }

    /// `None` 删掉这一列的筛选。
    pub fn set_filter(
        &mut self,
        id: &str,
        value: Option<DataTableFilterValue>,
        cx: &mut Context<Self>,
    ) {
        let mut next = self.column_filters.get().clone();
        let at = next.iter().position(|filter| filter.id == id);
        match (value, at) {
            (None, Some(at)) => {
                next.remove(at);
            }
            (Some(value), Some(at)) => next[at].value = value,
            (Some(value), None) => next.push(DataTableFilter::new(id, value)),
            (None, None) => return,
        }
        self.set_column_filters(next, cx);
    }

    /// 加一个空筛选并打开它的编辑器。
    pub fn add_filter(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(column) = self.column(id) else { return };
        let value = model::empty_filter(model::filter_kind(column, &self.data));
        self.filters_hidden.request(false, cx);
        self.requested_filter = Some(id.to_owned());
        self.set_filter(id, Some(value), cx);
        cx.notify();
    }

    pub fn set_filters_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
        self.filters_hidden.request(hidden, cx);
        cx.notify();
    }

    pub(crate) fn request_filter(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.requested_filter = id;
        cx.notify();
    }

    pub fn set_page_index(&mut self, index: usize, cx: &mut Context<Self>) {
        self.page_index.request(index, cx);
        cx.notify();
    }

    /// 原来最上面那一行仍在所到的页里。
    pub fn set_page_size(&mut self, size: usize, cx: &mut Context<Self>) {
        let index = model::page_after_resize(self.current_page(), self.current_page_size(), size);
        self.page_size.request(size, cx);
        self.page_index.request(index, cx);
        cx.notify();
    }

    pub fn set_column_visibility(
        &mut self,
        visibility: BTreeMap<String, bool>,
        cx: &mut Context<Self>,
    ) {
        self.column_visibility.request(visibility, cx);
        self.recompute();
        cx.notify();
    }

    pub fn set_column_order(&mut self, order: Vec<String>, cx: &mut Context<Self>) {
        self.column_order.request(order, cx);
        self.recompute();
        cx.notify();
    }

    /// 把数据列 `id` 移到 `before` 之前;`None` 移到最后。左固定的数据列数量保持不变。
    pub fn move_column(&mut self, id: &str, before: Option<&str>, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .derived
            .columns
            .iter()
            .filter(|column| column.is_data())
            .map(|column| column.id.clone())
            .collect();
        let next = model::move_id(&ids, id, before);
        if next == ids {
            return;
        }
        let pinning = (*self.derived.pinning).clone();
        self.column_order.request(next, cx);
        self.recompute();
        if self.pinning_enabled {
            let repinned = model::repin_after_move(&pinning, &self.derived.visible);
            self.column_pinning.request(Some(repinned), cx);
            self.recompute();
        }
        cx.notify();
    }

    pub fn set_column_sizing(&mut self, sizing: BTreeMap<String, f32>, cx: &mut Context<Self>) {
        self.column_sizing.request(sizing, cx);
        cx.notify();
    }

    pub fn set_column_lines(&mut self, lines: BTreeMap<String, Lines>, cx: &mut Context<Self>) {
        self.column_lines.request(lines, cx);
        self.recompute();
        cx.notify();
    }

    pub fn set_column_pinning(&mut self, pinning: DataTablePinning, cx: &mut Context<Self>) {
        self.column_pinning.request(Some(pinning), cx);
        self.recompute();
        cx.notify();
    }

    fn set_selection(&mut self, selection: Vec<String>, cx: &mut Context<Self>) {
        self.row_selection.request(selection, cx);
        self.derived.selection = Rc::new(self.row_selection.get().iter().cloned().collect());
        cx.notify();
    }

    fn with_subtree<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> Vec<String> {
        let mut out = Vec::new();
        for id in ids {
            match self.derived.by_id.get(id) {
                Some(node) => model::subtree_ids(node, &mut out),
                None => out.push(id.clone()),
            }
        }
        out
    }

    /// 子行全选上时父行也算选中,否则父行取消。`order` 保留原先的顺序。
    fn settle(&self, order: Vec<String>) -> Vec<String> {
        let mut set: HashSet<String> = order.iter().cloned().collect();
        let mut parents: Vec<&Node> = self
            .derived
            .by_id
            .values()
            .filter(|node| !node.children.is_empty())
            .collect();
        parents.sort_by_key(|node| std::cmp::Reverse(node.depth));
        let mut added = Vec::new();
        for node in parents {
            if node.children.iter().all(|child| set.contains(&child.id)) {
                if set.insert(node.id.clone()) {
                    added.push(node.id.clone());
                }
            } else {
                set.remove(&node.id);
            }
        }
        order
            .into_iter()
            .chain(added)
            .filter(|id| set.contains(id))
            .collect()
    }

    /// 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改,不看当前选择。
    pub fn select(
        &mut self,
        ids: &[String],
        value: bool,
        base: Option<&[String]>,
        cx: &mut Context<Self>,
    ) {
        let mut next: Vec<String> = base.unwrap_or(self.row_selection.get()).to_vec();
        let targets = self.with_subtree(ids);
        if value {
            let mut seen: HashSet<String> = next.iter().cloned().collect();
            next.extend(targets.into_iter().filter(|id| seen.insert(id.clone())));
        } else {
            let gone: HashSet<String> = targets.into_iter().collect();
            next.retain(|id| !gone.contains(id));
        }
        let next = self.settle(next);
        self.set_selection(next, cx);
    }

    /// 换成 `target`;增删的行连同子行一起处理。
    pub(crate) fn replace_selection(&mut self, target: &HashSet<String>, cx: &mut Context<Self>) {
        if target.is_empty() {
            self.set_selection(Vec::new(), cx);
            return;
        }
        let current = self.row_selection.get();
        let removed = self.with_subtree(current.iter().filter(|id| !target.contains(*id)));
        let added = self.with_subtree(target.iter().filter(|id| !self.derived.selection.contains(*id)));
        let gone: HashSet<String> = removed.into_iter().collect();
        let mut next: Vec<String> = current.iter().filter(|id| !gone.contains(*id)).cloned().collect();
        let mut seen: HashSet<String> = next.iter().cloned().collect();
        next.extend(added.into_iter().filter(|id| seen.insert(id.clone())));
        let next = self.settle(next);
        self.set_selection(next, cx);
    }

    /// 选中过滤后的全部行(跨页)。
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        let ids = self.filtered_ids();
        self.select(&ids, true, None, cx);
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.set_selection(Vec::new(), cx);
    }

    pub fn set_expanded(&mut self, id: &str, open: bool, cx: &mut Context<Self>) {
        let mut list = match self.expanded.get() {
            Expanded::All => self
                .derived
                .by_id
                .values()
                .filter(|node| !node.children.is_empty())
                .map(|node| node.id.clone())
                .collect(),
            Expanded::Ids(ids) => ids.clone(),
        };
        list.retain(|each| each != id);
        if open {
            list.push(id.to_owned());
        }
        self.expanded.request(Expanded::Ids(list), cx);
        cx.notify();
    }

    /// 应用一个视图的状态并回到第 1 页。
    pub(crate) fn apply_view(&mut self, state: &DataTableViewState, cx: &mut Context<Self>) {
        self.column_filters.request(state.column_filters.clone(), cx);
        self.search.request(state.search.clone(), cx);
        self.sorting.request(state.sorting.clone(), cx);
        self.column_visibility.request(state.column_visibility.clone(), cx);
        if state.column_filters.is_empty() {
            self.filters_hidden.request(false, cx);
        }
        self.requested_filter = None;
        self.requery(cx);
    }

    /* ── 派生值 ── */

    fn clamp_page(&mut self, cx: &mut Context<Self>) {
        // 删空末页时退到最后一个有行的页;数据还没到时不动。
        if !self.derived.filtered.is_empty() && *self.page_index.get() >= self.page_count() {
            let last = self.page_count() - 1;
            self.page_index.request(last, cx);
        }
    }

    fn rebuild_nodes(&mut self) {
        let nodes = model::build_nodes(&self.data, self.row_id.as_ref(), self.sub_rows.as_ref());
        self.derived.by_id = Rc::new(model::index_nodes(&nodes));
        self.derived.nodes = Rc::new(nodes);
        self.revision += 1;
        self.recompute();
    }

    fn recompute(&mut self) {
        let columns = model::order_columns(&self.defined, self.column_order.get());
        let hidden = self.column_visibility.get();
        let visible: Vec<Column> = columns
            .iter()
            .filter(|column| column.helper.is_some() || hidden.get(&column.id) != Some(&false))
            .cloned()
            .collect();

        let search = self.search.get();
        let filters = self.column_filters.get();
        let narrowed = !search.query.trim().is_empty() || !filters.is_empty();
        let defined = &self.defined;
        let matches = |row: &dyn std::any::Any| {
            model::matches_search(row, defined, search)
                && model::matches_filters(row, defined, filters)
        };
        let filtered = model::shape_nodes(
            &self.derived.nodes,
            narrowed.then_some(&matches as &dyn Fn(&dyn std::any::Any) -> bool),
            self.sorting.get(),
            defined,
        );

        let pinning = if !self.pinning_enabled {
            DataTablePinning::default()
        } else {
            self.column_pinning
                .get()
                .clone()
                .unwrap_or_else(|| model::default_pinning(&visible))
        };

        let layout_key = {
            use std::hash::{DefaultHasher, Hash as _, Hasher as _};
            let mut hasher = DefaultHasher::new();
            for column in &visible {
                column.id.hash(&mut hasher);
                self.lines_of(column).map(Lines::as_str).hash(&mut hasher);
            }
            hasher.finish()
        };

        self.derived.columns = Rc::new(columns);
        self.derived.visible = Rc::new(visible);
        self.derived.filtered = Rc::new(filtered);
        self.derived.pinning = Rc::new(pinning);
        self.derived.selection = Rc::new(self.row_selection.get().iter().cloned().collect());
        self.derived.layout_key = layout_key;
    }
}

fn erase<R: 'static>(rows: Vec<R>) -> Vec<RowData> {
    rows.into_iter()
        .map(|row| Rc::new(row) as RowData)
        .collect()
}

/* ── 保存的视图 ── */

/// 对应 `useDataTableViews`。放进 `Entity` 使用。
pub struct DataTableViewsState {
    pub(crate) table: Entity<DataTableState>,
    views: Slot<Vec<DataTableView>>,
    value: Slot<Option<String>>,
    /// 「全部」就是表最初的样子。
    initial: DataTableViewState,
    /// 刚存下、要进入命名的视图。
    pub(crate) renaming: Option<String>,
    serial: u32,
}

impl DataTableViewsState {
    pub fn new(table: Entity<DataTableState>, cx: &App) -> Self {
        let initial = table.read(cx).view_state();
        Self {
            table,
            views: Slot::new(Vec::new()),
            value: Slot::new(None),
            initial,
            renaming: None,
            serial: 0,
        }
    }

    pub fn views(mut self, views: Vec<DataTableView>) -> Self {
        self.views.control(views);
        self
    }

    pub fn default_views(mut self, views: Vec<DataTableView>) -> Self {
        self.views.value = views;
        self
    }

    pub fn on_views_change(
        mut self,
        handler: impl Fn(&Vec<DataTableView>, &mut App) + 'static,
    ) -> Self {
        self.views.on_change = Some(Rc::new(handler));
        self
    }

    pub fn value(mut self, value: Option<String>, cx: &mut App) -> Self {
        self.value.control(value);
        self.apply_current(cx);
        self
    }

    /// 打开某个视图:一开始就写入一次它的状态。
    pub fn default_value(mut self, value: impl Into<String>, cx: &mut App) -> Self {
        self.value.value = Some(value.into());
        self.apply_current(cx);
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&Option<String>, &mut App) + 'static,
    ) -> Self {
        self.value.on_change = Some(Rc::new(handler));
        self
    }

    fn apply_current(&self, cx: &mut App) {
        if let Some(view) = self.current() {
            let state = view.state.clone();
            self.table.update(cx, |table, cx| table.apply_view(&state, cx));
        }
    }

    pub fn list(&self) -> &[DataTableView] {
        self.views.get()
    }

    pub fn current(&self) -> Option<&DataTableView> {
        let value = self.value.get().as_ref()?;
        self.views.get().iter().find(|view| view.id == *value)
    }

    /// 当前状态与打开的视图不同。
    pub fn dirty(&self, cx: &App) -> bool {
        let state = self.table.read(cx).view_state();
        !state.same(self.current().map_or(&self.initial, |view| &view.state))
    }

    fn apply(&self, state: DataTableViewState, cx: &mut Context<Self>) {
        self.table.update(cx, |table, cx| table.apply_view(&state, cx));
    }

    /// `None` 回到「全部」。
    pub fn open(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.value.request(id.clone(), cx);
        let state = id
            .and_then(|id| self.views.get().iter().find(|view| view.id == id))
            .map_or_else(|| self.initial.clone(), |view| view.state.clone());
        self.apply(state, cx);
        cx.notify();
    }

    /// 存下当前状态并进入命名,返回新视图。
    pub fn save(&mut self, cx: &mut Context<Self>) -> DataTableView {
        self.serial += 1;
        let mut views = self.views.get().clone();
        let view = DataTableView {
            id: format!("view-{}-{}", cx.entity_id(), self.serial),
            name: model::next_view_name(&views),
            state: self.table.read(cx).view_state(),
        };
        views.push(view.clone());
        self.views.request(views, cx);
        self.value.request(Some(view.id.clone()), cx);
        self.renaming = Some(view.id.clone());
        cx.notify();
        view
    }

    pub fn rename(&mut self, id: &str, name: &str, cx: &mut Context<Self>) {
        let mut views = self.views.get().clone();
        if let Some(view) = views.iter_mut().find(|view| view.id == id) {
            view.name = name.to_owned();
        }
        self.views.request(views, cx);
        cx.notify();
    }

    /// 删除并回到全部,返回撤销函数。
    pub fn remove(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Rc<dyn Fn(&mut App)> {
        let mut views = self.views.get().clone();
        let Some(index) = views.iter().position(|view| view.id == id) else {
            return Rc::new(|_| {});
        };
        let removed = views.remove(index);
        self.views.request(views, cx);
        if self.value.get().as_deref() == Some(id) {
            self.value.request(None, cx);
            self.apply(self.initial.clone(), cx);
        }
        cx.notify();
        let this = cx.entity().downgrade();
        Rc::new(move |cx| {
            let removed = removed.clone();
            let _ = this.update(cx, |this, cx| {
                let mut views = this.views.get().clone();
                if views.iter().any(|view| view.id == removed.id) {
                    return;
                }
                views.insert(index.min(views.len()), removed.clone());
                this.views.request(views, cx);
                this.value.request(Some(removed.id.clone()), cx);
                this.apply(removed.state, cx);
                cx.notify();
            });
        })
    }

    pub fn move_view(&mut self, id: &str, before: Option<&str>, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.views.get().iter().map(|view| view.id.clone()).collect();
        let views = model::move_id(&ids, id, before)
            .iter()
            .filter_map(|id| self.views.get().iter().find(|view| view.id == *id).cloned())
            .collect();
        self.views.request(views, cx);
        cx.notify();
    }
}

/* ── 撤销 ── */

/// 对应 `useUndoableRows`:行数组加撤销、重做。改完用 [`UndoableRows::rows`] 写回表格。
pub struct UndoableRows<R> {
    state: UndoState<R>,
    id: Rc<dyn Fn(&R) -> String>,
    limit: usize,
    start: Option<Instant>,
}

impl<R: Clone + 'static> UndoableRows<R> {
    pub fn new<S: Into<String>>(rows: Vec<R>, id: impl Fn(&R) -> S + 'static) -> Self {
        Self {
            state: UndoState::new(rows),
            id: Rc::new(move |row| id(row).into()),
            limit: 100,
            start: None,
        }
    }

    /// 保留多少步。
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn rows(&self) -> Vec<R> {
        self.state.rows.clone()
    }

    fn record(
        &mut self,
        label: String,
        merge: Option<String>,
        after: Vec<R>,
        cx: &App,
    ) {
        let now = cx.background_executor().now();
        let start = *self.start.get_or_insert(now);
        let time = now.duration_since(start).as_secs_f64() * 1000.0;
        self.state.record(label, merge, after, time, self.limit);
    }

    /// 改一行。`fields` 标明改了什么:1 秒内改同一行同样的字段并成一步。
    pub fn edit(&mut self, id: &str, fields: &str, change: impl FnOnce(&mut R), cx: &App) {
        let mut after = self.state.rows.clone();
        let Some(row) = after.iter_mut().find(|row| (self.id)(row) == id) else {
            return;
        };
        change(row);
        let merge = Some(format!("edit:{id}:{fields}"));
        self.record("Edited a row".into(), merge, after, cx);
    }

    pub fn remove(&mut self, ids: &[String], label: Option<String>, cx: &App) {
        let gone: HashSet<&str> = ids.iter().map(String::as_str).collect();
        let after: Vec<R> = self
            .state
            .rows
            .iter()
            .filter(|row| !gone.contains((self.id)(row).as_str()))
            .cloned()
            .collect();
        let count = self.state.rows.len() - after.len();
        let label = label.unwrap_or_else(|| format!("Deleted {count} {}", plural(count)));
        self.record(label, None, after, cx);
    }

    pub fn insert(&mut self, rows: Vec<R>, index: usize, label: Option<String>, cx: &App) {
        let count = rows.len();
        let mut after = self.state.rows.clone();
        let at = index.min(after.len());
        after.splice(at..at, rows);
        let label = label.unwrap_or_else(|| format!("Added {count} {}", plural(count)));
        self.record(label, None, after, cx);
    }

    pub fn apply(
        &mut self,
        label: impl Into<String>,
        change: impl FnOnce(Vec<R>) -> Vec<R>,
        merge: Option<String>,
        cx: &App,
    ) {
        let after = change(self.state.rows.clone());
        self.record(label.into(), merge, after, cx);
    }

    pub fn reset(&mut self, rows: Vec<R>) {
        self.state = UndoState::new(rows);
    }

    pub fn undo(&mut self) -> bool {
        self.state.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.state.redo()
    }

    /// 撤到还剩 `count` 步。
    pub fn undo_to(&mut self, count: usize) -> bool {
        self.state.undo_to(count)
    }

    /// 改动前读它,之后 [`UndoableRows::undo_to`] 回到改动前。
    pub fn step_count(&self) -> usize {
        self.state.step_count()
    }

    pub fn can_undo(&self) -> bool {
        !self.state.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.state.future.is_empty()
    }

    pub fn last_step(&self) -> Option<&str> {
        self.state.past.last().map(|step| step.label.as_str())
    }
}

fn plural(count: usize) -> &'static str {
    if count == 1 { "row" } else { "rows" }
}
