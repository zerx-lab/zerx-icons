import type { DataTableView } from "@zerx-ui/core/data-table";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { CommandMenuItemData } from "./command-menu";
import type { DataTableState, DataTableViewsState } from "./data-table-state.svelte";

export type {
  DataTableFilter,
  DataTableFilterValue,
  DataTableSearchValue,
  DataTableSort,
  DataTableView,
  DataTableViewState,
} from "@zerx-ui/core/data-table";
export { moveRows } from "@zerx-ui/core/data-table";
export * from "./data-table-state.svelte";
export { default as DataTable } from "./DataTable.svelte";
export { default as DataTableFilterChips } from "./DataTableFilterChips.svelte";
export { default as DataTableFilters } from "./DataTableFilters.svelte";
export { default as DataTablePagination } from "./DataTablePagination.svelte";
export { default as DataTableSearch } from "./DataTableSearch.svelte";
export { default as DataTableSelectionBar } from "./DataTableSelectionBar.svelte";
export { default as DataTableTitle } from "./DataTableTitle.svelte";
export { default as DataTableViewOptions } from "./DataTableViewOptions.svelte";
export { default as DataTableViews } from "./DataTableViews.svelte";

export interface DataTableRowMove<Row> {
  rows: Row[];
  rowIds: string[];
  target: Row;
  targetId: string;
  place: "before" | "after";
}

export type DataTableProps<Row> = Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
  table: DataTableState<Row>;
  size?: "default" | "compact";
  empty?: { title?: string; description?: string; action?: { label: string; onSelect: () => void } };
  onRowClick?: (row: Row) => void;
  rowHover?: boolean;
  resizeColumns?: boolean;
  reorderColumns?: boolean;
  cellAlign?: "auto" | "center" | "top";
  fill?: boolean;
  loading?: boolean;
  loadingRows?: number;
  onCellEdit?: (edit: { rowId: string; row: Row; columnId: string; value: unknown }) => void;
  onRowReorder?: (move: DataTableRowMove<Row>) => void;
  onUndo?: () => void;
  onRedo?: () => void;
  ref?: HTMLDivElement | null;
};

export interface DataTableTitleProps<Row> {
  table: DataTableState<Row>;
  as?: "h1" | "h2" | "h3";
  size?: "default" | "compact";
  children?: Snippet;
}

export interface DataTableSearchProps<Row> {
  table: DataTableState<Row>;
  column?: string;
  placeholder?: string;
  collapsible?: boolean;
  width?: number;
  size?: "default" | "compact";
}

export interface DataTablePartProps<Row> {
  table: DataTableState<Row>;
  size?: "default" | "compact";
}

export interface DataTableFilterChipsProps<Row> extends DataTablePartProps<Row> {
  actions?: Snippet;
}

export interface DataTableViewOptionsProps<Row> extends DataTablePartProps<Row> {
  label?: string;
}

export interface DataTablePaginationProps<Row> extends DataTablePartProps<Row> {
  pageSizes?: number[];
}

export interface DataTableSelectionBarProps<Row> extends DataTablePartProps<Row> {
  actions?: CommandMenuItemData[] | ((rows: Row[]) => CommandMenuItemData[]);
  shortcut?: string | null;
  placeholder?: string;
}

export interface DataTableViewsProps {
  views: DataTableViewsState;
  firstLabel?: string;
  onDelete?: (view: DataTableView, restore: () => void) => void;
  size?: "default" | "compact";
}
