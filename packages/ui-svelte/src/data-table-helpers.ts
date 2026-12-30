/** DataTable 几个部件共用的小函数。 */
import { dateKey } from "@zerx-ui/core/data-table";
import { dateFormatter, toUTCDate } from "@zerx-ui/core/date";
import { flushSync } from "svelte";
import type { DataTableColumn, DataTableState } from "./data-table-state.svelte";

export function formatDateValue(value: unknown): string {
  const key = dateKey(value);
  return key ? dateFormatter("en-US", { month: "short", day: "numeric", year: "numeric" }).format(toUTCDate(key)) : "";
}

export function linkHref(column: { href?: string }, value: string): string {
  if (column.href) return column.href.replace("{value}", encodeURIComponent(value));
  return /^[a-z][a-z0-9+.-]*:/i.test(value) ? value : `https://${value}`;
}

/** 圆点取 badge 的圆点色,没写颜色时用 gray。 */
export function badgeDot(color = "gray"): string {
  return `var(--zx-badge-${color}-dot, ${color})`;
}

/** 换序会挪动带焦点的节点;Svelte 不像 React 那样自动把焦点还回去。 */
export function keepFocus(move: () => void): void {
  const focused = document.activeElement;
  move();
  flushSync();
  if (focused instanceof HTMLElement && focused.isConnected && focused !== document.activeElement) {
    focused.focus({ preventScroll: true });
  }
}

/** 还能加筛选的列。 */
export function addableColumns<Row>(table: DataTableState<Row>): DataTableColumn<Row>[] {
  return table.columns.filter(
    (column) => !column.helper && column.filterable !== false && !table.columnFilters.some((each) => each.id === column.id),
  );
}

export function capital(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}

/** 固定列单元格的定位;偏移量由行为写在根节点的 `--zx-pin-<序号>` 上。 */
export interface DataTablePin {
  side: "left" | "right";
  start: string | undefined;
  end: string | undefined;
}
