//! 表状态:相当于 React 的 `useDataTable`。由 [`DataTableProvider`](super::DataTableProvider)
//! 持有,各部件从 context 读写。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, Renderer, TsTypes};
use nsh_core::prelude::*;

use super::model::{View, *};
use super::{DataTableProviderEvent, ExpandedValue, SearchValue};
use crate::badge::BadgeColor;
use crate::glyphs::Glyph;

/* ── TSX 传进来的数据 ── */

/// 一个选项(select、tags、number 列和 options 筛选)。TSX 里也可以只写字符串或数字。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataTableOption {
    pub value: SharedString,
    pub label: Option<SharedString>,
    /// Badge 颜色。
    pub color: Option<BadgeColor>,
}

/// `{ value, label?, color? }` 这一种写法。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableOptionObject {
    pub value: SharedString,
    #[prop(skip_none)]
    pub label: Option<SharedString>,
    #[prop(skip_none)]
    pub color: Option<BadgeColor>,
}

impl From<&str> for DataTableOption {
    fn from(value: &str) -> Self {
        DataTableOption {
            value: value.to_string().into(),
            label: None,
            color: None,
        }
    }
}

impl JsValue for DataTableOption {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | number | {}", DataTableOptionObject::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(text) = value.as_string() {
            return Ok(text.as_str().into());
        }
        if let Some(number) = value.as_number() {
            return Ok(number_text(number).as_str().into());
        }
        let DataTableOptionObject { value, label, color } = DataTableOptionObject::from_js(value)?;
        Ok(DataTableOption { value, label, color })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        DataTableOptionObject {
            value: self.value.clone(),
            label: self.label.clone(),
            color: self.color,
        }
        .to_js(host)
    }
}

/// 行菜单和选择栏里的一项。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableAction {
    pub value: SharedString,
    pub label: SharedString,
    #[prop(skip_none)]
    pub icon: Option<Glyph>,
    #[prop(default)]
    pub destructive: bool,
    #[prop(default)]
    pub disabled: bool,
}

/// `renderCell` 收到的东西。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableCellValue {
    pub value: JsonValue,
    pub row: JsonValue,
    pub row_id: SharedString,
    pub column_id: SharedString,
}

/// `lines`:`1`、`2` 或 `"wrap"`。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lines(pub ColumnLines);

impl JsValue for Lines {
    fn ts_type(_types: &mut TsTypes) -> String {
        "1 | 2 | \"wrap\"".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(text) = value.as_string() {
            return match &*text {
                "wrap" => Ok(Lines(ColumnLines::Wrap)),
                _ => Err(value.expected("1, 2 or \"wrap\"")),
            };
        }
        match f64::from_js(value)? {
            1.0 => Ok(Lines(ColumnLines::One)),
            2.0 => Ok(Lines(ColumnLines::Two)),
            _ => Ok(Lines(ColumnLines::Auto)),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self.0 {
            ColumnLines::Wrap => SharedString::from("wrap").to_js(host),
            ColumnLines::Two => 2.0_f64.to_js(host),
            _ => 1.0_f64.to_js(host),
        }
    }
}

/// 一列。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableColumn {
    pub id: SharedString,
    #[prop(default)]
    pub header: SharedString,
    #[prop(default)]
    pub label: SharedString,
    #[prop(skip_none)]
    pub icon: Option<Glyph>,
    #[prop(default)]
    pub r#type: ColumnType,
    #[prop(default)]
    pub options: Vec<DataTableOption>,
    #[prop(default)]
    pub creatable: bool,
    #[prop(default)]
    pub placeholder: SharedString,
    #[prop(default)]
    pub editable: bool,
    #[prop(skip_none)]
    pub sortable: Option<bool>,
    #[prop(skip_none)]
    pub filterable: Option<bool>,
    #[prop(default)]
    pub filter: FilterKind,
    #[prop(skip_none)]
    pub hideable: Option<bool>,
    #[prop(skip_none)]
    pub resizable: Option<bool>,
    #[prop(skip_none)]
    pub pinnable: Option<bool>,
    #[prop(skip_none)]
    pub width: Option<f32>,
    #[prop(skip_none)]
    pub min_width: Option<f32>,
    #[prop(default)]
    pub grow: bool,
    #[prop(default)]
    pub align: ColumnAlign,
    #[prop(skip_none)]
    pub lines: Option<Lines>,
    #[prop(default)]
    pub helper: ColumnHelper,
    /// 操作列的菜单项。
    #[prop(default)]
    pub actions: Vec<DataTableAction>,
    /// `link` 列的地址模板,`{value}` 换成单元格的值。
    #[prop(skip_none)]
    pub href: Option<SharedString>,
    /// 自己画单元格内容。
    #[prop(skip_none)]
    pub cell: Option<Renderer<DataTableCellValue>>,
}

impl DataTableColumn {
    pub fn helper_column(helper: ColumnHelper) -> Self {
        DataTableColumn {
            id: Column::helper(helper).id,
            helper,
            ..DataTableColumn::default()
        }
    }

    pub fn option(&self, value: &str) -> Option<&DataTableOption> {
        self.options.iter().find(|option| &*option.value == value)
    }

    /// 筛选候选项;颜色画的时候从 [`Self::option`] 查。
    pub fn option_list(&self) -> Vec<ColumnOption> {
        self.options
            .iter()
            .map(|option| ColumnOption {
                value: option.value.clone(),
                label: option.label.clone().unwrap_or_else(|| option.value.clone()),
                color: None,
            })
            .collect()
    }

    pub fn model(&self) -> Column {
        let data = self.helper == ColumnHelper::None;
        let flag = |value: Option<bool>| data && value.unwrap_or(true);
        Column {
            id: if data {
                self.id.clone()
            } else {
                Column::helper(self.helper).id
            },
            header: self.header.clone(),
            label: self.label.clone(),
            kind: self.r#type,
            filter: self.filter,
            helper: self.helper,
            options: self.option_list(),
            sortable: flag(self.sortable),
            filterable: flag(self.filterable),
            hideable: flag(self.hideable),
            resizable: flag(self.resizable),
            pinnable: flag(self.pinnable),
            grow: self.grow,
            width: self.width,
            min_width: self.min_width,
            lines: self.lines.map(|l| l.0).unwrap_or_default(),
        }
    }
}

/* ── 状态 ── */

pub(crate) type Emit = Rc<dyn Fn(DataTableProviderEvent)>;

/// 受控或非受控的一份状态。
pub(crate) struct Controlled<T: Clone + PartialEq + 'static> {
    prop: Prop<Option<T>>,
    own: Signal<T>,
}

impl<T: Clone + PartialEq + 'static> Clone for Controlled<T> {
    fn clone(&self) -> Self {
        Self {
            prop: self.prop.clone(),
            own: self.own,
        }
    }
}

impl<T: Clone + PartialEq + 'static> Controlled<T> {
    pub fn new(prop: Prop<Option<T>>, initial: T) -> Self {
        let own = signal(prop.get_untracked().unwrap_or(initial));
        Self { prop, own }
    }

    pub fn get(&self) -> T {
        self.prop.get().unwrap_or_else(|| self.own.get())
    }

    pub fn peek(&self) -> T {
        self.prop
            .get_untracked()
            .unwrap_or_else(|| self.own.get_untracked())
    }

    /// 改值;变了才返回 `true`(调用方发事件)。
    pub fn set(&self, next: T) -> bool {
        if self.peek() == next {
            return false;
        }
        if self.prop.get_untracked().is_none() {
            self.own.set(next);
        }
        true
    }
}

pub(crate) struct Settings {
    pub data: Prop<Vec<JsonValue>>,
    pub columns: Prop<Vec<DataTableColumn>>,
    pub row_id: Prop<SharedString>,
    pub sub_rows: Prop<SharedString>,
    pub page_size: Controlled<u32>,
    pub page_index: Controlled<u32>,
    pub sorting: Controlled<Vec<SortRule>>,
    pub filters: Controlled<Vec<Filter>>,
    pub search: Controlled<SearchValue>,
    pub visibility: Controlled<BTreeMap<String, bool>>,
    pub order: Controlled<Vec<SharedString>>,
    pub sizing: Controlled<BTreeMap<String, f64>>,
    pub lines: Controlled<BTreeMap<String, Lines>>,
    pub selection: Controlled<Vec<SharedString>>,
    pub pinning_enabled: Prop<bool>,
    pub pinning: Prop<Option<Pinning>>,
    pub default_pinning: Option<Pinning>,
    pub expanded: Controlled<ExpandedValue>,
    pub filters_hidden: Controlled<bool>,
    pub manual_pagination: Prop<bool>,
    pub row_count: Prop<Option<u32>>,
    pub views: Controlled<Vec<View>>,
    pub view: Controlled<SharedString>,
}

/// 整张表的状态。克隆很便宜,内部都是 signal。
#[derive(Clone)]
pub(crate) struct TableState {
    pub emit: Emit,
    pub data: Signal<Rows>,
    pub id_key: Prop<SharedString>,
    pub sub_key: Prop<SharedString>,
    pub columns: Memo<Rc<Vec<DataTableColumn>>>,
    /// 全部列,按当前顺序。
    pub ordered: Memo<Rc<Vec<Column>>>,
    pub visible: Memo<Rc<Vec<Column>>>,
    pub nodes: Memo<Rc<Vec<Node>>>,
    pub filtered: Memo<Rc<Vec<Node>>>,
    pub page_nodes: Memo<Rc<Vec<Node>>>,
    pub rows: Memo<Rc<Vec<Node>>>,
    pub page_index: Memo<usize>,
    pub page_count: Memo<usize>,
    pub page_size: Controlled<u32>,
    page: Controlled<u32>,
    pub sorting: Controlled<Vec<SortRule>>,
    pub filters: Controlled<Vec<Filter>>,
    pub search: Controlled<SearchValue>,
    visibility: Controlled<BTreeMap<String, bool>>,
    pub order: Controlled<Vec<SharedString>>,
    pub selection_list: Controlled<Vec<SharedString>>,
    pub selection: Memo<Rc<HashSet<SharedString>>>,
    pub pinning_enabled: Prop<bool>,
    pub pinning: Memo<Pinning>,
    pinning_own: Signal<Option<Pinning>>,
    pub expanded: Memo<Rc<Expanded>>,
    expanded_value: Controlled<ExpandedValue>,
    pub filters_hidden: Controlled<bool>,
    row_count: Prop<Option<u32>>,
    pub sizing: Controlled<BTreeMap<String, f64>>,
    pub lines: Controlled<BTreeMap<String, Lines>>,
    pub views: Controlled<Vec<View>>,
    pub view: Controlled<SharedString>,
    /// 页面上有几个 chip 行。
    pub chip_rows: Signal<u32>,
    /// 要自动打开编辑器的筛选列;只打开一次。
    pub requested_filter: Signal<Option<SharedString>>,
    pub history: Stored<History>,
    /// 打开的编辑器个数;大于 0 时行序冻结。
    pub editing: Signal<u32>,
    held_order: Stored<Vec<SharedString>>,
    /// 提供者的根与表格本体,浮在表上的部件按它们定位。
    pub root_ref: ElementRef,
    pub table_ref: ElementRef,
    /// 表格每次重新布局加一。
    pub table_layout: Signal<u32>,
    /// 表体登记的「把焦点给行」:`true` 是第一行,`false` 是当前的停靠行。
    pub row_focus: Stored<Option<Rc<dyn Fn(bool)>>>,
    /// 页面上有没有选择栏(决定 ⌘K)。
    initial_view: Stored<ViewState>,
}

fn to_rows(data: Vec<JsonValue>) -> Rows {
    Rc::new(data.into_iter().map(Rc::new).collect())
}

fn now_ms() -> f64 {
    thread_local!(static START: std::cell::OnceCell<nsh_core::time::Instant> = const { std::cell::OnceCell::new() });
    let now = nsh_core::time::now();
    START.with(|start| now.duration_since(*start.get_or_init(|| now)).as_secs_f64() * 1000.0)
}

/// 递归改写一棵行树里 id 匹配的行;`change` 返回 `None` 的行原样保留。
fn rewrite(
    rows: &[Rc<JsonValue>],
    id_key: &str,
    sub_key: &str,
    change: &dyn Fn(&SharedString, &JsonValue) -> Option<JsonValue>,
) -> (Vec<Rc<JsonValue>>, bool) {
    let mut touched = false;
    let mut next = Vec::with_capacity(rows.len());
    for row in rows {
        let id: SharedString = value_text(value_of(row, id_key)).into();
        if let Some(changed) = change(&id, row) {
            touched = true;
            next.push(Rc::new(changed));
            continue;
        }
        let children = row.get(sub_key).and_then(JsonValue::as_array);
        match children {
            Some(children) if !sub_key.is_empty() => {
                let shared: Vec<Rc<JsonValue>> = children.iter().cloned().map(Rc::new).collect();
                let (children, changed) = rewrite(&shared, id_key, sub_key, change);
                if changed {
                    touched = true;
                    let mut copy = (**row).clone();
                    if let Some(object) = copy.as_object_mut() {
                        object.insert(
                            sub_key.to_string(),
                            JsonValue::Array(children.iter().map(|c| (**c).clone()).collect()),
                        );
                    }
                    next.push(Rc::new(copy));
                } else {
                    next.push(row.clone());
                }
            }
            _ => next.push(row.clone()),
        }
    }
    (next, touched)
}

impl TableState {
    pub fn new(settings: Settings, emit: Emit) -> Self {
        let data = signal(to_rows(settings.data.get_untracked()));
        // 使用方换了数据:记一步,能撤销
        let source = settings.data.clone();
        let history = stored(History::default());
        let first = stored(true);
        effect(move || {
            let next = source.get();
            if first.with(|first| std::mem::replace(first, false)) {
                return;
            }
            untracked(|| {
                let next = to_rows(next);
                let before = data.get_untracked();
                if before != next {
                    history.with(|h| h.record(before, next.clone(), None, now_ms()));
                    data.set(next);
                }
            });
        });
        let prop = settings.columns.clone();
        let columns = computed(move || Rc::new(prop.get()));
        let order = settings.order.clone();
        let ordered = computed(move || {
            let models: Vec<Column> = columns.get().iter().map(DataTableColumn::model).collect();
            Rc::new(
                order_columns(&models, &order.get())
                    .into_iter()
                    .map(|i| models[i].clone())
                    .collect::<Vec<_>>(),
            )
        });
        let visibility = settings.visibility.clone();
        let visible = computed(move || {
            let visibility = visibility.get();
            Rc::new(
                ordered
                    .get()
                    .iter()
                    .filter(|c| c.is_helper() || visibility.get(&*c.id) != Some(&false))
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        });
        let id_key = settings.row_id.clone();
        let sub = settings.sub_rows.clone();
        let nodes = {
            let id_key = id_key.clone();
            computed(move || Rc::new(build_nodes(&data.get(), &id_key.get(), &sub.get())))
        };
        let editing = signal(0_u32);
        // 编辑期间沿用的顶层行序
        let held_order: Stored<Vec<SharedString>> = stored(Vec::new());
        let filtered = {
            let (search, filters, sorting) = (
                settings.search.clone(),
                settings.filters.clone(),
                settings.sorting.clone(),
            );
            // 编辑期间行序和所在页不动,值照常更新
            computed(move || {
                let nodes = nodes.get();
                let columns = ordered.get();
                let (search, filters, sorting) = (search.get(), filters.get(), sorting.get());
                if editing.get() > 0 {
                    let order = held_order.with(|held| held.clone());
                    if !order.is_empty() {
                        let mut by_id: HashMap<&SharedString, &Node> =
                            nodes.iter().map(|n| (&n.id, n)).collect();
                        return Rc::new(
                            order.iter().filter_map(|id| by_id.remove(id).cloned()).collect(),
                        );
                    }
                }
                let query = &search.query;
                let only = (!search.column.is_empty()).then_some(&*search.column);
                let narrowed = !query.trim().is_empty() || !filters.is_empty();
                let matches = |row: &JsonValue| {
                    matches_search(row, &columns, query, only)
                        && matches_filters(row, &columns, &filters)
                };
                let shaped: Vec<Node> = shape_nodes(
                    &nodes,
                    narrowed.then_some(&matches as &dyn Fn(&JsonValue) -> bool),
                    &sorting,
                    &columns,
                );
                held_order.with(|held| *held = shaped.iter().map(|n| n.id.clone()).collect());
                Rc::new(shaped)
            })
        };
        let manual = settings.manual_pagination.clone();
        let row_count = settings.row_count.clone();
        let size = settings.page_size.clone();
        let page_count_memo = {
            let (size, manual, row_count) = (size.clone(), manual.clone(), row_count.clone());
            computed(move || {
                let total = match row_count.get() {
                    Some(count) if manual.get() => count as usize,
                    _ => filtered.get().len(),
                };
                page_count(total, size.get() as usize)
            })
        };
        let page = settings.page_index.clone();
        let page_index = {
            let (page, manual) = (page.clone(), manual.clone());
            computed(move || {
                let wanted = page.get() as usize;
                if manual.get() {
                    wanted
                } else {
                    wanted.min(page_count_memo.get() - 1)
                }
            })
        };
        // 搜索、筛选、排序一变就回第 1 页(外部改受控值也算)
        {
            let (search, filters, sorting) = (
                settings.search.clone(),
                settings.filters.clone(),
                settings.sorting.clone(),
            );
            let page = page.clone();
            let manual = manual.clone();
            let seen = stored(None::<(SearchValue, Vec<Filter>, Vec<SortRule>)>);
            let emit = emit.clone();
            effect(move || {
                let query = (search.get(), filters.get(), sorting.get());
                let changed = seen.with(|seen| {
                    let changed = seen.as_ref().is_some_and(|seen| *seen != query);
                    *seen = Some(query);
                    changed
                });
                if changed && !manual.get_untracked() && page.set(0) {
                    emit(DataTableProviderEvent::PageIndexChange(0));
                }
            });
        }
        // 删空末页时退到最后一个有行的页
        {
            let page = page.clone();
            effect(move || {
                let index = page_index.get();
                if !filtered.get().is_empty() {
                    untracked(|| {
                        page.set(index as u32);
                    });
                }
            });
        }
        let page_nodes = {
            let (size, manual) = (size.clone(), manual.clone());
            computed(move || {
                let filtered = filtered.get();
                if manual.get() {
                    return filtered;
                }
                let size = size.get().max(1) as usize;
                let start = (page_index.get() * size).min(filtered.len());
                let end = (start + size).min(filtered.len());
                Rc::new(filtered[start..end].to_vec())
            })
        };
        let expanded_value = settings.expanded.clone();
        let expanded = computed(move || {
            Rc::new(match expanded_value.get() {
                ExpandedValue::All => Expanded {
                    all: true,
                    ids: HashSet::new(),
                },
                ExpandedValue::Ids(ids) => Expanded {
                    all: false,
                    ids: ids.into_iter().collect(),
                },
            })
        });
        let rows = computed(move || {
            let mut rows = Vec::new();
            flatten_nodes(&page_nodes.get(), &expanded.get(), &mut rows);
            Rc::new(rows)
        });
        let pinning_own = signal(settings.default_pinning);
        let pinning = {
            let (enabled, controlled) = (settings.pinning_enabled.clone(), settings.pinning.clone());
            computed(move || {
                if !enabled.get() {
                    return Pinning::default();
                }
                controlled
                    .get()
                    .or_else(|| pinning_own.get())
                    .unwrap_or_else(|| default_pinning(visible.get().iter()))
            })
        };
        let selection_list = settings.selection.clone();
        let selection = {
            let list = selection_list.clone();
            computed(move || Rc::new(list.get().into_iter().collect::<HashSet<_>>()))
        };
        let state = Self {
            emit,
            data,
            id_key,
            sub_key: settings.sub_rows,
            columns,
            ordered,
            visible,
            nodes,
            filtered,
            page_nodes,
            rows,
            page_index,
            page_count: page_count_memo,
            page_size: size,
            page,
            sorting: settings.sorting,
            filters: settings.filters,
            search: settings.search,
            visibility: settings.visibility,
            order: settings.order,
            selection_list,
            selection,
            pinning_enabled: settings.pinning_enabled,
            pinning,
            pinning_own,
            expanded,
            expanded_value: settings.expanded,
            filters_hidden: settings.filters_hidden,
            row_count,
            sizing: settings.sizing,
            lines: settings.lines,
            views: settings.views,
            view: settings.view,
            chip_rows: signal(0),
            requested_filter: signal(None),
            history,
            editing,
            held_order,
            root_ref: element_ref(),
            table_ref: element_ref(),
            table_layout: signal(0),
            row_focus: stored(None),
            initial_view: stored(ViewState::default()),
        };
        let initial = untracked(|| state.view_state());
        state.initial_view.with(|view| *view = initial);
        // 一开始就打开某个视图
        let opened = state.view.peek();
        if let Some(view) = state.views.peek().into_iter().find(|v| v.id == opened) {
            state.apply_view(&view.state);
        }
        state
    }

    /// 把键盘焦点交给表体的行。
    pub fn focus_rows(&self, first: bool) {
        if let Some(focus) = self.row_focus.try_with(|focus| focus.clone()).flatten() {
            focus(first);
        }
    }

    pub fn column(&self, id: &str) -> Option<DataTableColumn> {
        self.columns
            .get_untracked()
            .iter()
            .find(|c| &*c.model().id == id)
            .cloned()
    }

    pub fn total(&self) -> usize {
        match self.row_count.get() {
            Some(count) => count as usize,
            None => self.filtered.get().len(),
        }
    }

    pub fn node(&self, id: &SharedString) -> Option<Node> {
        let nodes = self.nodes.get_untracked();
        let mut map = HashMap::new();
        index_nodes(&nodes, &mut map);
        map.get(id).map(|n| (*n).clone())
    }

    /* 分页 */

    pub fn set_page(&self, index: usize) {
        if self.page.set(index as u32) {
            (self.emit)(DataTableProviderEvent::PageIndexChange(index as u32));
        }
    }

    pub fn set_page_size(&self, size: u32) {
        let at = self.page_index.get_untracked();
        let old = self.page_size.peek();
        if self.page_size.set(size) {
            (self.emit)(DataTableProviderEvent::PageSizeChange(size));
            self.set_page(page_after_resize(at, old as usize, size as usize));
        }
    }

    /* 排序、搜索、筛选 */

    pub fn set_sorting(&self, next: Vec<SortRule>) {
        if self.sorting.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::SortingChange(next));
        }
    }

    pub fn set_search(&self, next: SearchValue) {
        if self.search.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::SearchChange(next));
        }
    }

    pub fn set_filters(&self, next: Vec<Filter>) {
        let empty = next.is_empty();
        if self.filters.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ColumnFiltersChange(next));
        }
        if empty {
            self.set_filters_hidden(false);
        }
    }

    pub fn set_filter(&self, id: &SharedString, value: Option<FilterValue>) {
        let mut next = self.filters.peek();
        let at = next.iter().position(|f| f.id == *id);
        match (value, at) {
            (None, Some(at)) => {
                next.remove(at);
            }
            (Some(value), Some(at)) => next[at].value = value,
            (Some(value), None) => next.push(Filter {
                id: id.clone(),
                value,
            }),
            (None, None) => return,
        }
        self.set_filters(next);
    }

    pub fn filter_kind_of(&self, id: &str) -> FilterKind {
        let data = self.data.get_untracked();
        self.ordered
            .get_untracked()
            .iter()
            .find(|c| &*c.id == id)
            .map(|c| filter_kind(c, data.iter().map(|r| &**r)))
            .unwrap_or(FilterKind::Text)
    }

    /// 给一列加一个空筛选并打开它的编辑器。
    pub fn add_filter(&self, id: &SharedString) {
        let kind = self.filter_kind_of(id);
        self.requested_filter.set(Some(id.clone()));
        self.set_filter(id, Some(FilterValue::empty(kind)));
        self.set_filters_hidden(false);
    }

    pub fn set_filters_hidden(&self, hidden: bool) {
        if self.filters_hidden.set(hidden) {
            (self.emit)(DataTableProviderEvent::FiltersHiddenChange(hidden));
        }
    }

    /* 列 */

    pub fn set_hidden(&self, id: &SharedString, hidden: bool) {
        let mut next = self.visibility.peek();
        if hidden {
            next.insert(id.to_string(), false);
        } else {
            next.remove(&**id);
        }
        self.set_visibility(next);
    }

    /// 隐藏的列 id。
    pub fn hidden_list(&self) -> Vec<SharedString> {
        self.visibility
            .get()
            .into_iter()
            .filter(|(_, shown)| !shown)
            .map(|(id, _)| id.into())
            .collect()
    }

    fn set_visibility(&self, next: BTreeMap<String, bool>) {
        if self.visibility.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ColumnVisibilityChange(next));
        }
    }

    pub fn data_ids(&self) -> Vec<SharedString> {
        self.ordered
            .get_untracked()
            .iter()
            .filter(|c| !c.is_helper())
            .map(|c| c.id.clone())
            .collect()
    }

    /// 把数据列移到 `before` 之前(`None` 为最后),固定数量不变。
    pub fn move_column(&self, id: &str, before: Option<&str>) {
        let next = move_id(&self.data_ids(), id, before);
        self.set_order(next);
    }

    pub fn set_order(&self, next: Vec<SharedString>) {
        let pinning = self.pinning.get_untracked();
        if self.order.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ColumnOrderChange(next));
        }
        if self.pinning_enabled.get_untracked() {
            let visible = self.visible.get_untracked();
            self.pinning_own
                .set(Some(repin_after_move(&pinning, visible.iter())));
        }
    }

    pub fn set_pinning(&self, next: Pinning) {
        self.pinning_own.set(Some(next.clone()));
        (self.emit)(DataTableProviderEvent::ColumnPinningChange(next));
    }

    pub fn lines_of(&self, column: &Column) -> ColumnLines {
        self.lines
            .get()
            .get(&*column.id)
            .map(|lines| lines.0)
            .unwrap_or(column.lines)
    }

    pub fn set_lines(&self, id: &str, lines: Option<ColumnLines>) {
        let mut next = self.lines.peek();
        match lines {
            Some(lines) => next.insert(id.to_string(), Lines(lines)),
            None => next.remove(id),
        };
        if self.lines.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ColumnLinesChange(next));
        }
    }

    pub fn set_sizing(&self, id: &str, width: Option<f32>) {
        let mut next = self.sizing.peek();
        match width {
            Some(width) => next.insert(id.to_string(), f64::from(width)),
            None => next.remove(id),
        };
        if self.sizing.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ColumnSizingChange(next));
        }
    }

    /* 选择与展开 */

    fn set_selection(&self, next: HashSet<SharedString>) {
        // 按数据里的顺序给出
        let nodes = self.nodes.get_untracked();
        let mut all = Vec::new();
        for node in nodes.iter() {
            subtree_ids(node, &mut all);
        }
        let list: Vec<SharedString> = all.into_iter().filter(|id| next.contains(id)).collect();
        if self.selection_list.set(list.clone()) {
            (self.emit)(DataTableProviderEvent::RowSelectionChange(list));
        }
    }

    /// 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改。
    pub fn select(&self, ids: &[SharedString], value: bool, base: Option<&HashSet<SharedString>>) {
        let current = self.selection.get_untracked();
        let nodes = self.nodes.get_untracked();
        let next = select_ids(&nodes, base.unwrap_or(&current), ids, value);
        self.set_selection(next);
    }

    pub fn select_all(&self) {
        let mut ids = Vec::new();
        for node in self.filtered.get_untracked().iter() {
            subtree_ids(node, &mut ids);
        }
        self.select(&ids, true, None);
    }

    pub fn clear_selection(&self) {
        self.set_selection(HashSet::new());
    }

    pub fn selected_nodes(&self) -> Vec<Node> {
        selected_top(&self.nodes.get(), &self.selection.get())
    }

    pub fn set_expanded(&self, id: &SharedString, open: bool) {
        let mut ids = match self.expanded_value.peek() {
            ExpandedValue::Ids(ids) => ids,
            ExpandedValue::All => {
                let nodes = self.nodes.get_untracked();
                let mut map = HashMap::new();
                index_nodes(&nodes, &mut map);
                map.values()
                    .filter(|n| !n.children.is_empty())
                    .map(|n| n.id.clone())
                    .collect()
            }
        };
        ids.retain(|each| each != id);
        if open {
            ids.push(id.clone());
        }
        let next = ExpandedValue::Ids(ids);
        if self.expanded_value.set(next.clone()) {
            (self.emit)(DataTableProviderEvent::ExpandedChange(next));
        }
    }

    /* 数据改动 */

    fn commit(&self, next: Vec<Rc<JsonValue>>, merge_key: Option<String>) {
        let before = self.data.get_untracked();
        let after: Rows = Rc::new(next);
        self.history
            .with(|h| h.record(before, after.clone(), merge_key, now_ms()));
        self.publish(after);
    }

    fn publish(&self, rows: Rows) {
        self.data.set(rows.clone());
        (self.emit)(DataTableProviderEvent::DataChange(
            rows.iter().map(|r| (**r).clone()).collect(),
        ));
    }

    /// 改一格(子行也能改);返回改后的行。
    pub fn edit(
        &self,
        row_id: &SharedString,
        column: &SharedString,
        value: JsonValue,
    ) -> Option<JsonValue> {
        let id_key = self.id_key.get_untracked();
        let sub_key = self.sub_key.get_untracked();
        let edited = std::cell::RefCell::new(None);
        let (rows, touched) = rewrite(&self.data.get_untracked(), &id_key, &sub_key, &|id, row| {
            (id == row_id).then(|| {
                let mut copy = row.clone();
                if let Some(object) = copy.as_object_mut() {
                    object.insert(column.to_string(), value.clone());
                }
                *edited.borrow_mut() = Some(copy.clone());
                copy
            })
        });
        if !touched {
            return None;
        }
        self.commit(rows, Some(format!("edit:{row_id}:{column}")));
        edited.into_inner()
    }

    pub fn move_rows(&self, moving: &[SharedString], target: &str, after: bool) {
        let id_key = self.id_key.get_untracked();
        let rows = move_rows(&self.data.get_untracked(), &id_key, moving, target, after);
        self.commit(rows, None);
    }

    /// 一个编辑器开始持有行序。
    pub fn hold_order(&self) {
        self.editing.update(|editing| *editing += 1);
    }

    /// 放开一次:按当前数据重排;还有编辑器开着就从这个顺序起继续冻结。
    pub fn release_order(&self) {
        self.held_order.try_with(Vec::clear);
        if let Some(editing) = self.editing.try_get() {
            self.editing.try_set(editing.saturating_sub(1));
        }
    }

    pub fn undo(&self) {
        if let Some(rows) = self.history.with(History::undo) {
            self.publish(rows);
        }
    }

    pub fn redo(&self) {
        if let Some(rows) = self.history.with(History::redo) {
            self.publish(rows);
        }
    }

    /* 视图 */

    pub fn view_state(&self) -> ViewState {
        ViewState {
            column_filters: self.filters.get(),
            search: self.search.get().query,
            sorting: self.sorting.get(),
            column_visibility: self.visibility.get(),
        }
    }

    fn apply_view(&self, state: &ViewState) {
        self.set_filters(state.column_filters.clone());
        self.set_search(SearchValue {
            column: self.search.peek().column,
            query: state.search.clone(),
        });
        self.set_sorting(state.sorting.clone());
        self.set_visibility(state.column_visibility.clone());
        self.requested_filter.set(None);
        self.set_page(0);
    }

    /// 当前状态与打开的视图不同。
    pub fn view_dirty(&self) -> bool {
        let current = self.view.get();
        let views = self.views.get();
        let now = self.view_state();
        match views.iter().find(|v| v.id == current) {
            Some(view) => !same_view_state(&now, &view.state),
            None => !self.initial_view.with(|initial| same_view_state(&now, initial)),
        }
    }

    /// 空串是「全部」。
    pub fn open_view(&self, id: SharedString) {
        if self.view.set(id.clone()) {
            (self.emit)(DataTableProviderEvent::ViewChange(id.clone()));
        }
        let state = match self.views.peek().into_iter().find(|v| v.id == id) {
            Some(view) => view.state,
            None => self.initial_view.with(|s| s.clone()),
        };
        self.apply_view(&state);
    }

    pub fn set_views(&self, views: Vec<View>) {
        if self.views.set(views.clone()) {
            (self.emit)(DataTableProviderEvent::ViewsChange(views));
        }
    }

    /// 存下当前状态,返回新视图的 id。
    pub fn save_view(&self) -> SharedString {
        let mut views = self.views.peek();
        let view = View {
            id: format!("view-{}-{}", views.len() + 1, now_ms() as u64).into(),
            name: next_view_name(&views),
            state: untracked(|| self.view_state()),
        };
        let id = view.id.clone();
        views.push(view);
        self.set_views(views);
        if self.view.set(id.clone()) {
            (self.emit)(DataTableProviderEvent::ViewChange(id.clone()));
        }
        id
    }

    pub fn rename_view(&self, id: &SharedString, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let mut views = self.views.peek();
        if let Some(view) = views.iter_mut().find(|v| v.id == *id) {
            view.name = name.to_string().into();
            self.set_views(views);
        }
    }

    pub fn remove_view(&self, id: &SharedString) {
        let mut views = self.views.peek();
        views.retain(|v| v.id != *id);
        self.set_views(views);
        if self.view.peek() == *id {
            self.open_view(SharedString::default());
        }
    }

    pub fn move_view(&self, id: &str, before: Option<&str>) {
        let views = self.views.peek();
        let ids: Vec<SharedString> = views.iter().map(|v| v.id.clone()).collect();
        let next = move_id(&ids, id, before)
            .iter()
            .filter_map(|id| views.iter().find(|v| v.id == *id).cloned())
            .collect();
        self.set_views(next);
    }
}
