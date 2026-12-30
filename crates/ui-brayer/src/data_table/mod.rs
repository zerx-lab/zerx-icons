//! DataTable,行为见 `components/data-table/craft.md`。
//!
//! 数据和列定义交给一个状态对象,部件只读写它,按需摆放:
//!
//! ```ignore
//! let table = DataTableState::new(DataTableOptions::new(people, [
//!     select_column(),
//!     DataTableColumn::new("name").header("Name").value(|p: &Person| p.name.clone()),
//! ]));
//! DataTableSearch::new(&table).mount(doc, parent);
//! DataTable::new(&table).mount(doc, parent);
//! DataTablePagination::new(&table).mount(doc, parent);
//! ```

use brayer::{sheet, ui::Sheet};

mod cells;
mod grid;
mod head;
mod layout;
mod model;
mod parts;
mod reorder;
mod selection;
mod state;
mod views;

pub use grid::{
	CellAlign, DataTable, DataTableCellEdit, DataTableEmpty, DataTableRowMove, set_loading,
};
pub use model::{
	ColumnType, DataTableFilter, DataTableFilterValue, DataTableOption, DataTablePinning,
	DataTableSearchValue, DataTableSort, DataTableView, DataTableViewState, DateFilterOp, Expanded,
	FilterKind, Lines, OptionsFilterOp, Place, RowAction, TextFilterOp, Value, move_rows,
	write_date,
};
pub use parts::{
	DataTableFilterChips, DataTableFilters, DataTablePagination, DataTableSearch,
	DataTableTitle, DataTableViewOptions, data_table_actions, data_table_toolbar,
};
pub use selection::DataTableSelectionBar;
pub use state::{
	Core, DataTableColumn, DataTableOptions, DataTableState, DataTableViewsOptions,
	DataTableViewsState, UndoableRows, row_actions_column, row_handle_column, select_column,
};
pub use views::DataTableViews;

const SHEET: Sheet = sheet!("data_table.css");
