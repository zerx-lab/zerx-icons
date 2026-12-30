import type { Attrs } from "@zerx-ui/core/attrs";
import type { ExtractPublicPropTypes, PropType } from "vue";
import type { CommandMenuItemData } from "./command-menu.props.ts";
import type { DataTableColumn, DataTableState, DataTableViewsState } from "./data-table-state.ts";

export interface DataTableRowMove<Row> {
  rows: Row[];
  rowIds: string[];
  target: Row;
  targetId: string;
  place: "before" | "after";
}

export interface DataTableEmptyState {
  title?: string;
  description?: string;
  action?: { label: string; onSelect: () => void };
}

// 运行时声明的 props 带不了泛型,而行类型出现在回调参数里,写 `unknown` 会让具体行类型的表传不进来。
const table = { type: Object as PropType<DataTableState<any>>, required: true as const };
const size = String as PropType<"default" | "compact">;

/** 单元格内容用插槽定制:`cell-<列 id>`,参数是 `{ row, value }`。 */
export const dataTableProps = {
  table,
  size,
  empty: Object as PropType<DataTableEmptyState>,
  /** 不传时看行能不能操作。 */
  rowHover: { type: Boolean, default: undefined },
  resizeColumns: Boolean,
  reorderColumns: Boolean,
  cellAlign: { type: String as PropType<"auto" | "center" | "top">, default: "auto" },
  fill: Boolean,
  loading: Boolean,
  loadingRows: Number,
  /** `<table>` 的名称。 */
  ariaLabel: String,
};

export const dataTableTitleProps = {
  table,
  as: { type: String as PropType<"h1" | "h2" | "h3">, default: "h1" },
  size,
};

export const dataTableSearchProps = {
  table,
  /** 只搜这一列;不传搜所有列。 */
  column: String,
  placeholder: { type: String, default: "Search…" },
  collapsible: { type: Boolean, default: true },
  width: { type: Number, default: 224 },
  size,
};

/** 只需要表状态和尺寸的部件。 */
export const dataTablePartProps = { table, size };

export const dataTableViewOptionsProps = {
  table,
  label: { type: String, default: "Columns" },
  size,
};

export const dataTablePaginationProps = {
  table,
  pageSizes: { type: Array as PropType<number[]>, default: () => [10, 20, 50] },
  size,
};

export const dataTableSelectionBarProps = {
  table,
  actions: [Array, Function] as PropType<CommandMenuItemData[] | ((rows: never[]) => CommandMenuItemData[])>,
  shortcut: { type: String as PropType<string | null>, default: "mod+k" },
  placeholder: String,
  size,
};

export const dataTableViewsProps = {
  views: { type: Object as PropType<DataTableViewsState>, required: true as const },
  firstLabel: { type: String, default: "All" },
  size,
};

export type DataTableProps = ExtractPublicPropTypes<typeof dataTableProps>;
export type DataTableTitleProps = ExtractPublicPropTypes<typeof dataTableTitleProps>;
export type DataTableSearchProps = ExtractPublicPropTypes<typeof dataTableSearchProps>;
export type DataTablePartProps = ExtractPublicPropTypes<typeof dataTablePartProps>;
export type DataTableViewOptionsProps = ExtractPublicPropTypes<typeof dataTableViewOptionsProps>;
export type DataTablePaginationProps = ExtractPublicPropTypes<typeof dataTablePaginationProps>;
export type DataTableSelectionBarProps = ExtractPublicPropTypes<typeof dataTableSelectionBarProps>;
export type DataTableViewsProps = ExtractPublicPropTypes<typeof dataTableViewsProps>;

/** 行组件经它读最新状态、调用表格:回调不当属性传,行只在画面数据变化时更新。 */
export interface DataTableRowLive {
  table: DataTableState<unknown>;
  edit: (rowId: string, row: unknown, columnId: string, value: unknown) => void;
  hold: (cell: HTMLElement) => void;
  release: (cell: HTMLElement) => void;
  /** 立刻放开冻结的行序。 */
  unfreeze: () => void;
  setMenuRow: (id: string | null) => void;
}

/** 固定列的单元格属性。 */
export type DataTablePin = Attrs | undefined;

/** 还能加筛选的列。 */
export const addableColumns = <Row>(table: DataTableState<Row>): DataTableColumn<Row>[] =>
  table.columns.filter(
    (column) => !column.helper && column.filterable !== false && !table.columnFilters.some((each) => each.id === column.id),
  );

/** 圆点取 badge 的圆点色,没写颜色时用 gray。 */
export const badgeDot = (color = "gray"): string => `var(--zx-badge-${color}-dot, ${color})`;
