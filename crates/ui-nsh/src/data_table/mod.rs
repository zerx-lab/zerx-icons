//! DataTable:排序、筛选、分页、行选择的数据表。手感记录见 `components/data-table/craft.md`。
//!
//! React 的 `useDataTable(...)` 在这里是 [`DataTableProvider`]:它持有整张表的状态,
//! 放在里面的 [`DataTable`] 和各部件从 context 读写,每个部件都是可选的。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::prelude::*;

pub mod model;
mod cells;
mod editors;
mod grid;
mod layout;
mod chips;
mod parts;
mod reorder;
mod selection;
mod state;
mod toolbar;
mod views;

#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod parts_tests;
#[cfg(test)]
mod tests;

pub use grid::*;
pub use chips::*;
pub use parts::*;
pub use selection::*;
pub use state::{DataTableAction, DataTableCellValue, DataTableColumn, DataTableOption, Lines};
pub use toolbar::*;
pub use views::*;

use model::{Filter, Pinning, SortRule, View};
use state::{Controlled, Settings, TableState};

/// 搜索词;`column` 为空时搜所有列。TSX 里是字符串或 `{ column, query }`。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchValue {
    pub column: SharedString,
    pub query: SharedString,
}

/// `{ column, query }` 这一种写法。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableColumnSearch {
    pub column: SharedString,
    pub query: SharedString,
}

impl From<&str> for SearchValue {
    fn from(query: &str) -> Self {
        SearchValue {
            column: SharedString::default(),
            query: query.to_string().into(),
        }
    }
}

impl JsValue for SearchValue {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | {}", DataTableColumnSearch::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(query) = value.as_string() {
            return Ok(SearchValue::from(query.as_str()));
        }
        let DataTableColumnSearch { column, query } = DataTableColumnSearch::from_js(value)?;
        Ok(SearchValue { column, query })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if self.column.is_empty() {
            self.query.to_js(host)
        } else {
            DataTableColumnSearch {
                column: self.column.clone(),
                query: self.query.clone(),
            }
            .to_js(host)
        }
    }
}

/// 展开的行:id 列表,或 `true`(全部)。
#[derive(Debug, Clone, PartialEq)]
pub enum ExpandedValue {
    All,
    Ids(Vec<SharedString>),
}

impl Default for ExpandedValue {
    fn default() -> Self {
        ExpandedValue::Ids(Vec::new())
    }
}

impl JsValue for ExpandedValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string[] | true".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_bool() {
            Some(true) => Ok(ExpandedValue::All),
            Some(false) => Ok(ExpandedValue::default()),
            None => Vec::<SharedString>::from_js(value).map(ExpandedValue::Ids),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            ExpandedValue::All => true.to_js(host),
            ExpandedValue::Ids(ids) => ids.to_js(host),
        }
    }
}

/// The props of [`DataTableProvider`], the options of React's `useDataTable`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProviderProps {
    /// The rows: plain objects. Pass a new array when records change.
    #[prop(default)]
    pub data: Prop<Vec<JsonValue>>,
    /// Column definitions as data.
    #[prop(default)]
    pub columns: Prop<Vec<DataTableColumn>>,
    /// The field holding a record's stable id; rows without it are keyed by position.
    #[prop(default = "id".into())]
    pub row_id: Prop<SharedString>,
    /// The field holding a row's children. Empty: no sub-rows.
    #[prop(default)]
    pub sub_rows: Prop<SharedString>,
    /// Rows per page. Controlled.
    pub page_size: Prop<Option<u32>>,
    /// Rows per page when uncontrolled.
    #[prop(default = 10)]
    pub default_page_size: Prop<u32>,
    /// Zero-based page. Controlled.
    pub page_index: Prop<Option<u32>>,
    /// First page shown when uncontrolled.
    #[prop(default)]
    pub default_page_index: Prop<u32>,
    /// Sort rules, most significant first. Controlled.
    pub sorting: Prop<Option<Vec<SortRule>>>,
    /// Sort rules when uncontrolled.
    #[prop(default)]
    pub default_sorting: Prop<Vec<SortRule>>,
    /// Column filters. Controlled.
    pub column_filters: Prop<Option<Vec<Filter>>>,
    /// Column filters when uncontrolled.
    #[prop(default)]
    pub default_column_filters: Prop<Vec<Filter>>,
    /// Search text, over every column or one. Controlled.
    pub search: Prop<Option<SearchValue>>,
    /// Search text when uncontrolled.
    #[prop(default)]
    pub default_search: Prop<SearchValue>,
    /// `{ [columnId]: false }` hides a column.
    pub column_visibility: Prop<Option<BTreeMap<String, bool>>>,
    /// Hidden columns when uncontrolled.
    #[prop(default)]
    pub default_column_visibility: Prop<BTreeMap<String, bool>>,
    /// Column ids in display order. Controlled.
    pub column_order: Prop<Option<Vec<SharedString>>>,
    /// Column order when uncontrolled.
    #[prop(default)]
    pub default_column_order: Prop<Vec<SharedString>>,
    /// Widths of resized columns. Controlled.
    pub column_sizing: Prop<Option<BTreeMap<String, f64>>>,
    /// Column widths when uncontrolled.
    #[prop(default)]
    pub default_column_sizing: Prop<BTreeMap<String, f64>>,
    /// Line clamp per column. Controlled.
    pub column_lines: Prop<Option<BTreeMap<String, Lines>>>,
    /// Line clamp per column when uncontrolled.
    #[prop(default)]
    pub default_column_lines: Prop<BTreeMap<String, Lines>>,
    /// `false` turns frozen columns off.
    #[prop(default = true)]
    pub pinning: Prop<bool>,
    /// Frozen columns. Controlled.
    pub column_pinning: Prop<Option<Pinning>>,
    /// Frozen columns when uncontrolled; omitted: select, handle and actions.
    pub default_column_pinning: Prop<Option<Pinning>>,
    /// Ids of selected rows. Controlled.
    pub row_selection: Prop<Option<Vec<SharedString>>>,
    /// Selected rows when uncontrolled.
    #[prop(default)]
    pub default_row_selection: Prop<Vec<SharedString>>,
    /// Ids of open rows, or `true` for all. Controlled.
    pub expanded: Prop<Option<ExpandedValue>>,
    /// Open rows when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<ExpandedValue>,
    /// Whether the filter chips are hidden. Controlled.
    pub filters_hidden: Prop<Option<bool>>,
    /// Whether the filter chips start hidden.
    #[prop(default)]
    pub default_filters_hidden: Prop<bool>,
    /// Saved views.
    pub views: Prop<Option<Vec<View>>>,
    /// Saved views when uncontrolled.
    #[prop(default)]
    pub default_views: Prop<Vec<View>>,
    /// Id of the open view; empty is the table as it starts.
    pub view: Prop<Option<SharedString>>,
    /// Open view when uncontrolled.
    #[prop(default)]
    pub default_view: Prop<SharedString>,
    /// `data` is already the page to show.
    #[prop(default)]
    pub manual_pagination: Prop<bool>,
    /// Total rows, with `manual_pagination`.
    pub row_count: Prop<Option<u32>>,
    /// The `DataTable` and its parts.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`DataTableProvider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableProviderEvent {
    /// Rows changed by an edit, a move, a removal, undo or redo.
    #[args(rows)]
    DataChange(Vec<JsonValue>),
    /// The sort rules changed.
    #[args(sorting)]
    SortingChange(Vec<SortRule>),
    /// The column filters changed.
    #[args(filters)]
    ColumnFiltersChange(Vec<Filter>),
    /// The search text changed.
    #[args(search)]
    SearchChange(SearchValue),
    /// Columns were shown or hidden.
    #[args(visibility)]
    ColumnVisibilityChange(BTreeMap<String, bool>),
    /// Columns were moved.
    #[args(order)]
    ColumnOrderChange(Vec<SharedString>),
    /// A column was resized.
    #[args(sizing)]
    ColumnSizingChange(BTreeMap<String, f64>),
    /// The line clamp of a column changed.
    #[args(lines)]
    ColumnLinesChange(BTreeMap<String, Lines>),
    /// The frozen columns changed.
    #[args(pinning)]
    ColumnPinningChange(Pinning),
    /// The selected rows changed.
    #[args(ids)]
    RowSelectionChange(Vec<SharedString>),
    /// Rows were opened or closed.
    #[args(expanded)]
    ExpandedChange(ExpandedValue),
    /// The page changed.
    #[args(page)]
    PageIndexChange(u32),
    /// The page size changed.
    #[args(size)]
    PageSizeChange(u32),
    /// Saved views were added, changed or removed.
    #[args(views)]
    ViewsChange(Vec<View>),
    /// Another view was opened.
    #[args(id)]
    ViewChange(SharedString),
    /// The filter chips were hidden or shown.
    #[args(hidden)]
    FiltersHiddenChange(bool),
}

/// The state of one table. Put a `DataTable` and its parts inside.
#[component]
pub fn DataTableProvider(
    props: DataTableProviderProps,
    cx: Scope<DataTableProviderEvent>,
) -> impl IntoElement {
    let emit: state::Emit = Rc::new(move |event| cx.emit(event));
    let settings = Settings {
        data: props.data,
        columns: props.columns,
        row_id: props.row_id,
        sub_rows: props.sub_rows,
        page_size: Controlled::new(props.page_size, props.default_page_size.get_untracked()),
        page_index: Controlled::new(props.page_index, props.default_page_index.get_untracked()),
        sorting: Controlled::new(props.sorting, props.default_sorting.get_untracked()),
        filters: Controlled::new(
            props.column_filters,
            props.default_column_filters.get_untracked(),
        ),
        search: Controlled::new(props.search, props.default_search.get_untracked()),
        visibility: Controlled::new(
            props.column_visibility,
            props.default_column_visibility.get_untracked(),
        ),
        order: Controlled::new(props.column_order, props.default_column_order.get_untracked()),
        sizing: Controlled::new(
            props.column_sizing,
            props.default_column_sizing.get_untracked(),
        ),
        lines: Controlled::new(props.column_lines, props.default_column_lines.get_untracked()),
        selection: Controlled::new(
            props.row_selection,
            props.default_row_selection.get_untracked(),
        ),
        pinning_enabled: props.pinning,
        pinning: props.column_pinning,
        default_pinning: props.default_column_pinning.get_untracked(),
        expanded: Controlled::new(props.expanded, props.default_expanded.get_untracked()),
        filters_hidden: Controlled::new(
            props.filters_hidden,
            props.default_filters_hidden.get_untracked(),
        ),
        manual_pagination: props.manual_pagination,
        row_count: props.row_count,
        views: Controlled::new(props.views, props.default_views.get_untracked()),
        view: Controlled::new(props.view, props.default_view.get_untracked()),
    };
    let state = TableState::new(settings, emit);
    let root = state.root_ref;
    provide_context(state);
    // 部件纵向堆叠,间距 8px
    view()
        .element_ref(&root)
        .relative()
        .w_full()
        .min_w(px(0.0))
        .gap(px(8.0))
        .child(props.children)
}

/// 部件从 context 取表状态。
pub(crate) fn table_state() -> TableState {
    use_context::<TableState>().expect("DataTable 的部件要放在 DataTableProvider 里")
}
