/**
 * DataTable 的纯数据部分:取值、排序、搜索、筛选、子行、分页、列顺序与固定、列宽、撤销、视图。
 * 不碰 DOM;由 `data-table.ts` 原样导出。
 */
import { isDate } from "./date";

export type DataTableColumnType = "text" | "number" | "date" | "boolean" | "tags" | "select" | "link";
export type DataTableFilterKind = "text" | "number" | "date" | "options";
export type DataTableLines = 1 | 2 | "wrap";
export type DataTableAlign = "start" | "center" | "end";
export type DataTableBadgeColor = "accent" | "gray" | "red" | "orange" | "amber" | "yellow" | (string & {});

export interface DataTableOption {
  value: string;
  label: string;
  color?: DataTableBadgeColor | undefined;
}

export type DataTableOptionInput = string | number | { value: string; label?: string; color?: DataTableBadgeColor };

export interface DataTableRowAction<Node = unknown> {
  label: string;
  icon?: Node;
  destructive?: boolean;
  disabled?: boolean;
  onSelect: () => void;
}

export type DataTableHelper = "handle" | "select" | "actions";

export interface DataTableColumn<Row, Node = unknown> {
  id: string;
  header?: string;
  label?: string;
  icon?: Node;
  type?: DataTableColumnType;
  value?: (row: Row) => unknown;
  cell?: (row: Row, value: unknown) => Node;
  options?: readonly DataTableOptionInput[];
  creatable?: boolean;
  placeholder?: string;
  href?: string;
  editable?: boolean;
  sortable?: boolean;
  filterable?: boolean;
  filter?: DataTableFilterKind;
  hideable?: boolean;
  resizable?: boolean;
  pinnable?: boolean;
  width?: number;
  minWidth?: number;
  grow?: boolean;
  align?: DataTableAlign;
  lines?: DataTableLines;
  /** 功能列,由 `selectColumn()` 等生成。 */
  helper?: DataTableHelper;
  actions?: (row: Row) => DataTableRowAction<Node>[];
}

export type TextFilterOp =
  | "is"
  | "is not"
  | "contains"
  | "does not contain"
  | "starts with"
  | "ends with"
  | "is empty"
  | "is not empty";
export type OptionsFilterOp = "is" | "is not";
export type DateFilterOp = "between" | "before" | "after";

export type DataTableFilterValue =
  | { kind: "text"; query: string; op?: TextFilterOp }
  | { kind: "options"; values: string[]; op?: OptionsFilterOp }
  | { kind: "number"; min?: number | undefined; max?: number | undefined }
  | { kind: "date"; op?: DateFilterOp; from?: string | undefined; to?: string | undefined };

export interface DataTableFilter {
  id: string;
  value: DataTableFilterValue;
}

export interface DataTableSort {
  id: string;
  desc: boolean;
}

export type DataTableSearchValue = string | { column: string; query: string };

export const textFilterOps: readonly TextFilterOp[] = [
  "is",
  "is not",
  "contains",
  "does not contain",
  "starts with",
  "ends with",
  "is empty",
  "is not empty",
];
export const dateFilterOps: readonly DateFilterOp[] = ["between", "before", "after"];

/* ── 列与取值 ── */

export function helperColumn(helper: DataTableHelper, id: string): { id: string; helper: DataTableHelper; sortable: false; filterable: false; hideable: false; resizable: false } {
  return { id, helper, sortable: false, filterable: false, hideable: false, resizable: false };
}

export function columnValue<Row>(column: DataTableColumn<Row, unknown>, row: Row): unknown {
  return column.value ? column.value(row) : (row as Record<string, unknown>)[column.id];
}

/** `label` → `header` → 把 id 按驼峰和 `_`/`-` 拆词后首字母大写。 */
export function columnLabel(column: DataTableColumn<never, unknown> | { id: string; label?: string; header?: string }): string {
  if (column.label) return column.label;
  if (column.header) return column.header;
  const words = column.id
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .split(/[\s_-]+/)
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export function columnOptions(column: { options?: readonly DataTableOptionInput[] }): DataTableOption[] {
  return (column.options ?? []).map((option) =>
    typeof option === "object"
      ? { value: option.value, label: option.label ?? option.value, color: option.color }
      : { value: String(option), label: String(option) },
  );
}

export function isEmptyValue(value: unknown): boolean {
  return value === null || value === undefined || value === "" || (Array.isArray(value) && value.length === 0);
}

/** 给人看和给搜索匹配的文本。 */
export function valueText(value: unknown): string {
  if (value === null || value === undefined) return "";
  if (Array.isArray(value)) return value.map(valueText).join(" ");
  if (value instanceof Date) return dateKey(value) ?? "";
  if (typeof value === "boolean") return value ? "Yes" : "No";
  return String(value);
}

const pad = (value: number) => String(value).padStart(2, "0");

/** 日期值的本地日历日 `YYYY-MM-DD`;认不出返回 `null`。 */
export function dateKey(value: unknown): string | null {
  if (value instanceof Date) {
    return Number.isNaN(value.getTime())
      ? null
      : `${value.getFullYear()}-${pad(value.getMonth() + 1)}-${pad(value.getDate())}`;
  }
  if (typeof value !== "string") return null;
  const head = value.slice(0, 10);
  return isDate(head) ? head : null;
}

/** 编辑日期后回写:保持原值的形态(ISO 串保留时间部分,`Date` 保留时刻)。 */
export function writeDate(previous: unknown, next: string | null): unknown {
  if (next === null) return null;
  if (previous instanceof Date) {
    const date = new Date(previous.getTime());
    const [year = 0, month = 1, day = 1] = next.split("-").map(Number);
    date.setFullYear(year, month - 1, day);
    return date;
  }
  return typeof previous === "string" && previous.length > 10 ? next + previous.slice(10) : next;
}

/* ── 排序 ── */

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

function compare(a: unknown, b: unknown): number {
  if (typeof a === "number" && typeof b === "number") return a - b;
  if (a instanceof Date && b instanceof Date) return a.getTime() - b.getTime();
  if (typeof a === "boolean" && typeof b === "boolean") return Number(a) - Number(b);
  return collator.compare(valueText(a), valueText(b));
}

/** 空值无论升降都排最后;相等保持原顺序。 */
export function sortItems<Item, Row>(
  items: readonly Item[],
  rowOf: (item: Item) => Row,
  sorting: readonly DataTableSort[],
  columns: readonly DataTableColumn<Row, unknown>[],
): Item[] {
  const rules = sorting.flatMap((sort) => {
    const column = columns.find((each) => each.id === sort.id);
    return column ? [{ column, sign: sort.desc ? -1 : 1 }] : [];
  });
  if (rules.length === 0) return items as Item[];
  return items.slice().sort((left, right) => {
    for (const { column, sign } of rules) {
      const a = columnValue(column, rowOf(left));
      const b = columnValue(column, rowOf(right));
      const emptyA = isEmptyValue(a);
      const emptyB = isEmptyValue(b);
      if (emptyA || emptyB) {
        if (emptyA && emptyB) continue;
        return emptyA ? 1 : -1;
      }
      const order = compare(a, b);
      if (order !== 0) return order * sign;
    }
    return 0;
  });
}

/** Shift + 点击表头:该列按 升序 → 降序 → 移除 循环,其他列保留。 */
export function cycleSort(sorting: readonly DataTableSort[], id: string): DataTableSort[] {
  const current = sorting.find((sort) => sort.id === id);
  if (!current) return [...sorting, { id, desc: false }];
  if (!current.desc) return sorting.map((sort) => (sort.id === id ? { id, desc: true } : sort));
  return sorting.filter((sort) => sort.id !== id);
}

/* ── 搜索与筛选 ── */

const fold = (value: string) => value.trim().toLowerCase();

export function searchQuery(search: DataTableSearchValue): string {
  return typeof search === "string" ? search : search.query;
}

export function matchesSearch<Row>(
  row: Row,
  columns: readonly DataTableColumn<Row, unknown>[],
  search: DataTableSearchValue,
): boolean {
  const query = fold(searchQuery(search));
  if (!query) return true;
  const only = typeof search === "string" ? undefined : search.column;
  return columns.some(
    (column) =>
      !column.helper && (only === undefined || column.id === only) && valueText(columnValue(column, row)).toLowerCase().includes(query),
  );
}

export function matchesFilter(value: unknown, filter: DataTableFilterValue): boolean {
  if (filter.kind === "text") {
    const op = filter.op ?? "contains";
    const text = fold(valueText(value));
    if (op === "is empty") return text === "";
    if (op === "is not empty") return text !== "";
    const query = fold(filter.query);
    if (!query) return true;
    if (op === "is") return text === query;
    if (op === "is not") return text !== query;
    if (op === "does not contain") return !text.includes(query);
    if (op === "starts with") return text.startsWith(query);
    if (op === "ends with") return text.endsWith(query);
    return text.includes(query);
  }
  if (filter.kind === "options") {
    if (filter.values.length === 0) return true;
    const cells = Array.isArray(value) ? value : [value];
    const hit = cells.some((cell) => !isEmptyValue(cell) && filter.values.includes(valueText(cell)));
    return filter.op === "is not" ? !hit : hit;
  }
  if (filter.kind === "number") {
    const { min, max } = filter;
    if (min === undefined && max === undefined) return true;
    const number = isEmptyValue(value) ? NaN : Number(value);
    return !Number.isNaN(number) && (min === undefined || number >= min) && (max === undefined || number <= max);
  }
  const op = filter.op ?? "between";
  const { from, to } = filter;
  const bound = op === "between" ? (from ?? to) : from;
  if (!bound) return true;
  const day = dateKey(value);
  if (!day) return false;
  if (op === "before") return day < bound;
  if (op === "after") return day > bound;
  return (!from || day >= from) && (!to || day <= to);
}

export function matchesFilters<Row>(
  row: Row,
  columns: readonly DataTableColumn<Row, unknown>[],
  filters: readonly DataTableFilter[],
): boolean {
  return filters.every((filter) => {
    const column = columns.find((each) => each.id === filter.id);
    return !column || matchesFilter(columnValue(column, row), filter.value);
  });
}

/** 列的 `filter` → `type`/`options` → 前 500 行的值。 */
export function filterKind<Row>(column: DataTableColumn<Row, unknown>, rows: readonly Row[]): DataTableFilterKind {
  if (column.filter) return column.filter;
  if (column.type === "number" || column.type === "date") return column.type;
  if (column.type === "boolean" || column.type === "select" || column.type === "tags" || column.options) return "options";
  if (column.type) return "text";
  const values = rows
    .slice(0, 500)
    .map((row) => columnValue(column, row))
    .filter((value) => !isEmptyValue(value));
  if (values.length === 0) return "text";
  if (values.every((value) => typeof value === "number")) return "number";
  if (values.every((value) => typeof value === "boolean")) return "options";
  if (values.every((value) => dateKey(value) !== null)) return "date";
  if (values.every((value) => typeof value === "string")) {
    const unique = new Set(values).size;
    if (unique <= 12 && unique < values.length) return "options";
  }
  return "text";
}

/** options 筛选的候选项:列声明的,否则按字母排序的实际值。 */
export function filterOptions<Row>(column: DataTableColumn<Row, unknown>, rows: readonly Row[]): DataTableOption[] {
  if (column.options) return columnOptions(column);
  const seen = new Set<string>();
  for (const row of rows) {
    const value = columnValue(column, row);
    for (const each of Array.isArray(value) ? value : [value]) {
      if (!isEmptyValue(each)) seen.add(valueText(each));
    }
  }
  if (column.type === "boolean") return [...seen].sort().reverse().map((value) => ({ value, label: value }));
  return [...seen].sort(collator.compare).map((value) => ({ value, label: value }));
}

export function emptyFilter(kind: DataTableFilterKind): DataTableFilterValue {
  if (kind === "options") return { kind, values: [] };
  if (kind === "number") return { kind };
  if (kind === "date") return { kind };
  return { kind: "text", query: "" };
}

/* ── 行树与分页 ── */

export interface DataTableNode<Row> {
  id: string;
  row: Row;
  depth: number;
  parentId: string | undefined;
  children: DataTableNode<Row>[];
  /** 在同级里的位置(从 1 起)和同级个数。 */
  position: number;
  siblings: number;
}

export function buildNodes<Row>(
  data: readonly Row[],
  getRowId: ((row: Row, index: number) => string) | undefined,
  getSubRows: ((row: Row) => Row[] | undefined) | undefined,
): DataTableNode<Row>[] {
  const walk = (rows: readonly Row[], depth: number, parentId: string | undefined): DataTableNode<Row>[] =>
    rows.map((row, index) => {
      const id = getRowId ? getRowId(row, index) : parentId === undefined ? String(index) : `${parentId}.${index}`;
      return {
        id,
        row,
        depth,
        parentId,
        position: index + 1,
        siblings: rows.length,
        children: walk(getSubRows?.(row) ?? [], depth + 1, id),
      };
    });
  return walk(data, 0, undefined);
}

/** 过滤并排序整棵树。父行匹配时保留全部子行;只有子行匹配时保留父行和匹配的子行。 */
export function shapeNodes<Row>(
  nodes: DataTableNode<Row>[],
  matches: ((row: Row) => boolean) | undefined,
  sorting: readonly DataTableSort[],
  columns: readonly DataTableColumn<Row, unknown>[],
): DataTableNode<Row>[] {
  let kept = nodes;
  if (matches) {
    kept = nodes.flatMap((node) => {
      if (matches(node.row)) return [node];
      const children = shapeNodes(node.children, matches, [], columns);
      return children.length ? [{ ...node, children }] : [];
    });
  }
  const sorted = sortItems(kept, (node) => node.row, sorting, columns);
  if (sorting.length === 0) return sorted;
  return sorted.map((node) =>
    node.children.length ? { ...node, children: shapeNodes(node.children, undefined, sorting, columns) } : node,
  );
}

export function flattenNodes<Row>(
  nodes: readonly DataTableNode<Row>[],
  expanded: readonly string[] | true,
  into: DataTableNode<Row>[] = [],
): DataTableNode<Row>[] {
  for (const node of nodes) {
    into.push(node);
    if (node.children.length && (expanded === true || expanded.includes(node.id))) {
      flattenNodes(node.children, expanded, into);
    }
  }
  return into;
}

/** 节点连同所有后代的 id。 */
export function subtreeIds<Row>(node: DataTableNode<Row>, into: string[] = []): string[] {
  into.push(node.id);
  for (const child of node.children) subtreeIds(child, into);
  return into;
}

export function pageCount(total: number, pageSize: number): number {
  return Math.max(1, Math.ceil(total / Math.max(1, pageSize)));
}

/** 改每页行数时,原来最上面那一行仍在所到的页里。 */
export function pageAfterResize(pageIndex: number, pageSize: number, next: number): number {
  return Math.floor((pageIndex * pageSize) / next);
}

export function rowCountText(selected: number, onPage: number, total: number, pages: number): string {
  if (selected > 0) return `${selected} of ${total} rows selected`;
  if (pages > 1) return `${onPage} / ${total} rows`;
  return `${total} ${total === 1 ? "row" : "rows"}`;
}

/** 选项并入当前值并排序。 */
export function pageSizeChoices(sizes: readonly number[], current: number): number[] {
  if (sizes.length === 0) return [];
  return [...new Set([...sizes, current])].sort((a, b) => a - b);
}

/* ── 移动行与列 ── */

export function moveRows<Row>(data: readonly Row[], move: { rows: readonly Row[]; target: Row; place: "before" | "after" }): Row[] {
  const moving = new Set(move.rows);
  const rest = data.filter((row) => !moving.has(row));
  const at = rest.indexOf(move.target);
  if (at < 0) return data.slice();
  rest.splice(at + (move.place === "after" ? 1 : 0), 0, ...data.filter((row) => moving.has(row)));
  return rest;
}

/**
 * 键盘移动:选中行一起越过第一个之前(或最后一个之后)的那一行,中间空隙合拢。
 * `ids` 是当前顺序;到头返回 `null`。
 */
export function keyboardMove(
  ids: readonly string[],
  moving: readonly string[],
  delta: 1 | -1,
): { target: string; place: "before" | "after" } | null {
  const set = new Set(moving);
  const indexes = ids.map((id, index) => (set.has(id) ? index : -1)).filter((index) => index >= 0);
  const first = indexes[0];
  const last = indexes[indexes.length - 1];
  if (first === undefined || last === undefined) return null;
  const target = delta < 0 ? ids[first - 1] : ids[last + 1];
  return target === undefined ? null : { target, place: delta < 0 ? "before" : "after" };
}

/** 功能列固定在两端:手柄、选择在最前,操作在最后;数据列按 `order`,没列出的按定义顺序补在后面。 */
export function orderColumns<Column extends { id: string; helper?: DataTableHelper }>(
  columns: readonly Column[],
  order: readonly string[],
): Column[] {
  const rank = new Map(order.map((id, index) => [id, index]));
  const data = columns
    .filter((column) => !column.helper)
    .map((column, index) => ({ column, key: rank.get(column.id) ?? order.length + index }))
    .sort((a, b) => a.key - b.key)
    .map((each) => each.column);
  const leading = (["handle", "select"] as const).flatMap((helper) => columns.filter((column) => column.helper === helper));
  return [...leading, ...data, ...columns.filter((column) => column.helper === "actions")];
}

export interface DataTablePinning {
  left: string[];
  right: string[];
}

export function defaultPinning(columns: readonly { id: string; helper?: DataTableHelper }[]): DataTablePinning {
  const left = columns.filter((column) => column.helper === "handle" || column.helper === "select").map((column) => column.id);
  const first = columns.find((column) => !column.helper);
  if (first) left.push(first.id);
  return { left, right: columns.filter((column) => column.helper === "actions").map((column) => column.id) };
}

/** 移动后左固定的数据列数量不变:取新顺序里最前面的同样多个。 */
export function repinAfterMove(
  pinning: DataTablePinning,
  columns: readonly { id: string; helper?: DataTableHelper }[],
): DataTablePinning {
  const helpers = new Set(columns.filter((column) => column.helper).map((column) => column.id));
  const count = pinning.left.filter((id) => !helpers.has(id)).length;
  const data = columns.filter((column) => !column.helper && !pinning.right.includes(column.id));
  return {
    left: [...pinning.left.filter((id) => helpers.has(id)), ...data.slice(0, count).map((column) => column.id)],
    right: pinning.right,
  };
}

/** 把 `id` 移到 `beforeId` 之前;`null` 表示移到最后。 */
export function moveId(ids: readonly string[], id: string, beforeId: string | null): string[] {
  if (id === beforeId) return ids.slice();
  const rest = ids.filter((each) => each !== id);
  const at = beforeId === null ? rest.length : rest.indexOf(beforeId);
  rest.splice(at < 0 ? rest.length : at, 0, id);
  return rest;
}

/* ── 列宽 ── */

export interface ColumnMeasure {
  /** 表头内容宽加内边距。 */
  head: number;
  /** max-content 宽(含表头)。 */
  content: number;
  /** 表头和 `minWidth` 之外的下限,超过 `CONTENT_CAP` 的部分不算。 */
  floor?: number | undefined;
  width?: number | undefined;
  minWidth?: number | undefined;
  resizable: boolean;
  pinned: boolean;
}

export const CONTENT_CAP = 240;

/** 第 1 步求每列的自然宽与下限,第 2 步按比例压缩到容器里。顺序不能换。 */
export function fitColumnWidths(measures: readonly ColumnMeasure[], available: number): number[] {
  const columns = measures.map((measure) => {
    const floor = Math.ceil(Math.max(measure.head, measure.minWidth ?? 0, Math.min(measure.floor ?? 0, CONTENT_CAP)));
    if (measure.width !== undefined) return { width: measure.width, floor, fixed: true };
    if (!measure.resizable) return { width: Math.ceil(measure.content), floor, fixed: true };
    const width = Math.ceil(Math.max(Math.min(measure.content, CONTENT_CAP), floor));
    return { width, floor, fixed: measure.pinned };
  });
  const total = columns.reduce((sum, column) => sum + column.width, 0);
  const give = columns.reduce((sum, column) => sum + (column.fixed ? 0 : column.width - column.floor), 0);
  const deficit = total - available;
  const share = deficit > 0 && give > 0 ? Math.min(1, deficit / give) : 0;
  return columns.map((column) =>
    Math.round(column.fixed ? column.width : column.width - (column.width - column.floor) * share),
  );
}

/** 不设宽度、吃掉剩余空间的那一列。 */
export function slackColumn<Column extends { helper?: DataTableHelper; grow?: boolean; resizable?: boolean }>(
  columns: readonly Column[],
  resizeColumns: boolean,
): number {
  const data = columns.map((column, index) => ({ column, index })).filter(({ column }) => !column.helper);
  if (resizeColumns) return data.filter(({ column }) => column.resizable !== false).at(-1)?.index ?? -1;
  return (data.find(({ column }) => column.grow) ?? data.at(-1))?.index ?? -1;
}

/* ── 视图 ── */

export interface DataTableViewState {
  columnFilters: DataTableFilter[];
  search: DataTableSearchValue;
  sorting: DataTableSort[];
  columnVisibility: Record<string, boolean>;
}

export interface DataTableView {
  id: string;
  name: string;
  state: DataTableViewState;
}

/** 列可见性只比较隐藏了哪些列。 */
export function sameViewState(a: DataTableViewState, b: DataTableViewState): boolean {
  const hidden = (state: DataTableViewState) =>
    Object.keys(state.columnVisibility)
      .filter((id) => state.columnVisibility[id] === false)
      .sort();
  return (
    JSON.stringify([a.columnFilters, a.search, a.sorting, hidden(a)]) ===
    JSON.stringify([b.columnFilters, b.search, b.sorting, hidden(b)])
  );
}

export function nextViewName(views: readonly DataTableView[]): string {
  const names = new Set(views.map((view) => view.name));
  let index = views.length + 1;
  while (names.has(`View ${index}`)) index++;
  return `View ${index}`;
}

/* ── 撤销 ── */

export interface UndoStep<Row> {
  label: string;
  kind: "edit" | "remove" | "insert" | "apply";
  before: Row[];
  after: Row[];
  mergeKey: string | undefined;
  time: number;
}

export interface UndoState<Row> {
  rows: Row[];
  past: UndoStep<Row>[];
  future: UndoStep<Row>[];
  /** 被上限裁掉的步数。 */
  dropped: number;
}

export function createUndoState<Row>(rows: Row[]): UndoState<Row> {
  return { rows, past: [], future: [], dropped: 0 };
}

export function undoStepCount(state: UndoState<unknown>): number {
  return state.dropped + state.past.length;
}

/** 记一步。同一个 `mergeKey` 在 1 秒内并进上一步;新改动清空重做。 */
export function recordStep<Row>(
  state: UndoState<Row>,
  step: { label: string; kind: UndoStep<Row>["kind"]; mergeKey?: string | undefined; after: Row[]; time: number },
  limit = 100,
): UndoState<Row> {
  const last = state.past.at(-1);
  const merge = step.mergeKey !== undefined && last?.mergeKey === step.mergeKey && step.time - last.time <= 1000;
  const entry: UndoStep<Row> = {
    label: step.label,
    kind: step.kind,
    before: merge ? last.before : state.rows,
    after: step.after,
    mergeKey: step.mergeKey,
    time: step.time,
  };
  const past = merge ? [...state.past.slice(0, -1), entry] : [...state.past, entry];
  const excess = Math.max(0, past.length - limit);
  return { rows: step.after, past: past.slice(excess), future: [], dropped: state.dropped + excess };
}

export function undoState<Row>(state: UndoState<Row>): UndoState<Row> {
  const step = state.past.at(-1);
  if (!step) return state;
  return { ...state, rows: step.before, past: state.past.slice(0, -1), future: [...state.future, step] };
}

export function redoState<Row>(state: UndoState<Row>): UndoState<Row> {
  const step = state.future.at(-1);
  if (!step) return state;
  return { ...state, rows: step.after, past: [...state.past, step], future: state.future.slice(0, -1) };
}

export function undoToStep<Row>(state: UndoState<Row>, count: number): UndoState<Row> {
  let next = state;
  while (undoStepCount(next) > count && next.past.length) next = undoState(next);
  return next;
}
