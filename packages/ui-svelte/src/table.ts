import type { TableAlign, TableSize } from "@zerx-ui/core/table";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLTdAttributes, HTMLThAttributes } from "svelte/elements";

export { default as Table } from "./Table.svelte";
export { default as TableBody } from "./TableBody.svelte";
export { default as TableCell } from "./TableCell.svelte";
export { default as TableEmpty } from "./TableEmpty.svelte";
export { default as TableHead } from "./TableHead.svelte";
export { default as TableHeader } from "./TableHeader.svelte";
export { default as TableRow } from "./TableRow.svelte";
export type { TableAlign, TableSize };

export type TableProps = HTMLAttributes<HTMLDivElement> & {
  size?: TableSize;
  selectedIndices?: number[];
  snapKey?: string | number;
  ref?: HTMLDivElement | null;
};

export type TableHeaderProps = HTMLAttributes<HTMLTableSectionElement> & { ref?: HTMLTableSectionElement | null };
export type TableBodyProps = TableHeaderProps;

export type TableRowProps = HTMLAttributes<HTMLTableRowElement> & {
  /** 表体行的序号;给了才参与高亮和选中。 */
  index?: number;
  /** 表头行:首行被选中时仍保留底线(吸顶表头)。 */
  keepRule?: boolean;
  ref?: HTMLTableRowElement | null;
};

export type TableHeadProps = Omit<HTMLThAttributes, "align" | "width"> & {
  /** 给了就参与表头格高亮。 */
  hoverIndex?: number;
  align?: TableAlign;
  width?: number;
  ref?: HTMLTableCellElement | null;
};

export type TableCellProps = Omit<HTMLTdAttributes, "align"> & {
  align?: TableAlign;
  ref?: HTMLTableCellElement | null;
};

export type TableEmptyProps = Omit<HTMLAttributes<HTMLTableRowElement>, "title"> & {
  columns: number;
  title?: string;
  description?: string;
  action?: Snippet;
  /** 占几行的高度。 */
  rows?: number;
  ref?: HTMLTableRowElement | null;
};
