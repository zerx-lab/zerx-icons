/** DataTable 的状态对象、功能列、保存的视图与撤销历史。纯数据逻辑都在 core。 */
import {
  buildNodes,
  createUndoState,
  defaultPinning,
  emptyFilter,
  filterKind,
  flattenNodes,
  helperColumn,
  matchesFilters,
  matchesSearch,
  moveId,
  nextViewName,
  orderColumns,
  pageAfterResize,
  pageCount,
  recordStep,
  redoState,
  repinAfterMove,
  sameViewState,
  searchQuery,
  shapeNodes,
  subtreeIds,
  undoState,
  undoStepCount,
  undoToStep,
  type DataTableColumn as CoreColumn,
  type DataTableFilter,
  type DataTableFilterValue,
  type DataTableLines,
  type DataTableNode,
  type DataTablePinning,
  type DataTableRowAction as CoreRowAction,
  type DataTableSearchValue,
  type DataTableSort,
  type DataTableView,
  type DataTableViewState,
  type UndoState,
} from "@zerx-ui/core/data-table";
import { untrack, type Snippet } from "svelte";

/** `icon` 与 `cell` 是片段;`cell` 收到行与单元格的值。 */
export type DataTableColumn<Row> = Omit<CoreColumn<Row, Snippet>, "cell"> & {
  cell?: Snippet<[Row, unknown]>;
};
export type DataTableRowAction = CoreRowAction<Snippet>;

/** 会变的项写成 getter(`get data() { return rows }`),表状态才跟得上。 */
export interface UseDataTableOptions<Row> {
  data: Row[];
  columns: DataTableColumn<Row>[];
  getRowId?: (row: Row, index: number) => string;
  getSubRows?: (row: Row) => Row[] | undefined;
  pageSize?: number;
  defaultPageSize?: number;
  onPageSizeChange?: (pageSize: number) => void;
  pageIndex?: number;
  defaultPageIndex?: number;
  onPageIndexChange?: (pageIndex: number) => void;
  /** 分页在外部做:`data` 就是当前页,不切片,也不因查询变化或空页而改页码。 */
  manualPagination?: boolean;
  /** 外部分页时的总行数,决定页数。 */
  rowCount?: number;
  sorting?: DataTableSort[];
  defaultSorting?: DataTableSort[];
  onSortingChange?: (sorting: DataTableSort[]) => void;
  columnFilters?: DataTableFilter[];
  defaultColumnFilters?: DataTableFilter[];
  onColumnFiltersChange?: (filters: DataTableFilter[]) => void;
  search?: DataTableSearchValue;
  defaultSearch?: DataTableSearchValue;
  onSearchChange?: (search: DataTableSearchValue) => void;
  columnVisibility?: Record<string, boolean>;
  defaultColumnVisibility?: Record<string, boolean>;
  onColumnVisibilityChange?: (visibility: Record<string, boolean>) => void;
  columnOrder?: string[];
  defaultColumnOrder?: string[];
  onColumnOrderChange?: (order: string[]) => void;
  columnSizing?: Record<string, number>;
  defaultColumnSizing?: Record<string, number>;
  onColumnSizingChange?: (sizing: Record<string, number>) => void;
  columnLines?: Record<string, DataTableLines>;
  defaultColumnLines?: Record<string, DataTableLines>;
  onColumnLinesChange?: (lines: Record<string, DataTableLines>) => void;
  pinning?: boolean;
  columnPinning?: DataTablePinning;
  defaultColumnPinning?: DataTablePinning;
  onColumnPinningChange?: (pinning: DataTablePinning) => void;
  rowSelection?: string[];
  defaultRowSelection?: string[];
  onRowSelectionChange?: (ids: string[]) => void;
  expanded?: string[] | true;
  defaultExpanded?: string[] | true;
  onExpandedChange?: (expanded: string[] | true) => void;
  filtersHidden?: boolean;
  defaultFiltersHidden?: boolean;
  onFiltersHiddenChange?: (hidden: boolean) => void;
}

/** 部件之间的连线,不属于表状态。 */
export interface DataTableWiring {
  /** `DataTable` 的根节点。 */
  element: HTMLElement | null;
  /** 页面上有几个 `DataTableFilterChips`。 */
  readonly chipRows: number;
  setChipRows: (change: number) => void;
  /** 要自动打开编辑器的筛选列;只打开一次。 */
  readonly requestedFilter: string | null;
  requestFilter: (id: string | null) => void;
}

export interface DataTableState<Row> {
  readonly data: Row[];
  readonly getSubRows: ((row: Row) => Row[] | undefined) | undefined;
  /** 全部列,按当前顺序。 */
  readonly columns: DataTableColumn<Row>[];
  readonly visibleColumns: DataTableColumn<Row>[];
  /** 搜索、筛选、排序之后的顶层节点(跨页)。 */
  readonly filtered: DataTableNode<Row>[];
  readonly pageNodes: DataTableNode<Row>[];
  /** 本页实际显示的行(含展开的子行)。 */
  readonly rows: DataTableNode<Row>[];
  readonly nodesById: Map<string, DataTableNode<Row>>;
  readonly total: number;
  /** 未过滤的顶层行数。 */
  readonly totalUnfiltered: number;
  readonly pageCount: number;
  readonly pageIndex: number;
  readonly pageSize: number;
  setPageIndex: (index: number) => void;
  setPageSize: (size: number) => void;
  readonly sorting: DataTableSort[];
  setSorting: (sorting: DataTableSort[]) => void;
  readonly columnFilters: DataTableFilter[];
  setColumnFilters: (filters: DataTableFilter[]) => void;
  /** `null` 去掉这一列的筛选。 */
  setFilter: (id: string, value: DataTableFilterValue | null) => void;
  /** 给一列加一个空筛选并打开它的编辑器。 */
  addFilter: (id: string) => void;
  readonly search: DataTableSearchValue;
  setSearch: (search: DataTableSearchValue) => void;
  readonly columnVisibility: Record<string, boolean>;
  setColumnVisibility: (visibility: Record<string, boolean>) => void;
  setColumnOrder: (order: string[]) => void;
  /** 把数据列移到 `beforeId` 之前(`null` 为最后),固定数量不变。 */
  moveColumn: (id: string, beforeId: string | null) => void;
  /** 固定列功能是否开着(`pinning={false}` 时关)。 */
  readonly pinningEnabled: boolean;
  readonly columnSizing: Record<string, number>;
  setColumnSizing: (sizing: Record<string, number>) => void;
  readonly columnLines: Record<string, DataTableLines>;
  setColumnLines: (lines: Record<string, DataTableLines>) => void;
  linesOf: (column: DataTableColumn<Row>) => DataTableLines | undefined;
  readonly pinning: DataTablePinning;
  setColumnPinning: (pinning: DataTablePinning) => void;
  readonly selection: ReadonlySet<string>;
  /** 选中的节点;父行整棵选中时只算父行。 */
  readonly selectedTop: DataTableNode<Row>[];
  /** 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改,不看当前选择。 */
  select: (ids: readonly string[], value: boolean, base?: ReadonlySet<string>) => void;
  replaceSelection: (ids: ReadonlySet<string>) => void;
  selectAll: () => void;
  clearSelection: () => void;
  readonly expanded: string[] | true;
  setExpanded: (id: string, open: boolean) => void;
  readonly filtersHidden: boolean;
  setFiltersHidden: (hidden: boolean) => void;
  readonly wiring: DataTableWiring;
}

/* ── 功能列 ── */

export function selectColumn<Row>(): DataTableColumn<Row> {
  return helperColumn("select", "__select") as DataTableColumn<Row>;
}

export function rowHandleColumn<Row>(): DataTableColumn<Row> {
  return helperColumn("handle", "__handle") as DataTableColumn<Row>;
}

export function rowActionsColumn<Row>(
  items: (row: Row) => DataTableRowAction[],
  { label = "Row actions" }: { label?: string } = {},
): DataTableColumn<Row> {
  return { ...(helperColumn("actions", "__actions") as DataTableColumn<Row>), label, actions: items };
}

/** 有功能列时标题、chip 行和视图标签缩进到第一个数据列的起点。 */
export function dataTableGutter<Row>(table: DataTableState<Row>): number {
  return table.visibleColumns.reduce(
    (sum, column) => sum + (column.helper === "select" ? 28 : column.helper === "handle" ? 20 : 0),
    0,
  );
}

/* ── 状态 ── */

const EMPTY_PINNING: DataTablePinning = { left: [], right: [] };

/** 受控与非受控:`read` 给的不是 `undefined` 就受控,否则用内部值。 */
function createValue<T>(read: () => T | undefined, initial: () => T, notify: (next: T) => void) {
  let inner = $state.raw(untrack(initial));
  const get = (): T => {
    const value = read();
    return value === undefined ? inner : value;
  };
  return {
    get current() {
      return get();
    },
    set(next: T): void {
      untrack(() => {
        if (Object.is(next, get())) return;
        if (read() === undefined) inner = next;
        notify(next);
      });
    },
  };
}

/** 在组件初始化时调用。 */
export function useDataTable<Row>(options: UseDataTableOptions<Row>): DataTableState<Row> {
  const pageSize = createValue(
    () => options.pageSize,
    () => options.defaultPageSize ?? 10,
    (next) => options.onPageSizeChange?.(next),
  );
  const page = createValue(
    () => options.pageIndex,
    () => options.defaultPageIndex ?? 0,
    (next) => options.onPageIndexChange?.(next),
  );
  const sorting = createValue(
    () => options.sorting,
    () => options.defaultSorting ?? [],
    (next) => options.onSortingChange?.(next),
  );
  const filters = createValue(
    () => options.columnFilters,
    () => options.defaultColumnFilters ?? [],
    (next) => options.onColumnFiltersChange?.(next),
  );
  const search = createValue(
    () => options.search,
    () => options.defaultSearch ?? "",
    (next) => options.onSearchChange?.(next),
  );
  const visibility = createValue(
    () => options.columnVisibility,
    () => options.defaultColumnVisibility ?? {},
    (next) => options.onColumnVisibilityChange?.(next),
  );
  const order = createValue(
    () => options.columnOrder,
    () => options.defaultColumnOrder ?? [],
    (next) => options.onColumnOrderChange?.(next),
  );
  const sizing = createValue(
    () => options.columnSizing,
    () => options.defaultColumnSizing ?? {},
    (next) => options.onColumnSizingChange?.(next),
  );
  const columnLines = createValue(
    () => options.columnLines,
    () => options.defaultColumnLines ?? {},
    (next) => options.onColumnLinesChange?.(next),
  );
  const pinned = createValue<DataTablePinning | null>(
    () => options.columnPinning,
    () => options.defaultColumnPinning ?? null,
    (next) => options.onColumnPinningChange?.(next as DataTablePinning),
  );
  const selectionList = createValue(
    () => options.rowSelection,
    () => options.defaultRowSelection ?? [],
    (next) => options.onRowSelectionChange?.(next),
  );
  const expanded = createValue<string[] | true>(
    () => options.expanded,
    () => options.defaultExpanded ?? [],
    (next) => options.onExpandedChange?.(next),
  );
  const filtersHidden = createValue(
    () => options.filtersHidden,
    () => options.defaultFiltersHidden ?? false,
    (next) => options.onFiltersHiddenChange?.(next),
  );

  const columns = $derived(orderColumns(options.columns, order.current));
  const visibleColumns = $derived(
    columns.filter((column) => column.helper !== undefined || visibility.current[column.id] !== false),
  );
  const nodes = $derived(buildNodes(options.data, options.getRowId, options.getSubRows));
  const nodesById = $derived.by(() => {
    const map = new Map<string, DataTableNode<Row>>();
    const walk = (list: DataTableNode<Row>[]) => {
      for (const node of list) {
        map.set(node.id, node);
        walk(node.children);
      }
    };
    walk(nodes);
    return map;
  });

  const filtered = $derived.by(() => {
    const text = search.current;
    const applied = filters.current;
    const defined = options.columns;
    const narrowed = searchQuery(text).trim() !== "" || applied.length > 0;
    const matches = narrowed
      ? (row: Row) => matchesSearch(row, defined, text) && matchesFilters(row, defined, applied)
      : undefined;
    return shapeNodes(nodes, matches, sorting.current, defined);
  });

  // 搜索、筛选、排序一变就回第 1 页(外部改受控值也算)。
  const query = $derived(JSON.stringify([search.current, filters.current, sorting.current]));
  let seen = $state.raw(untrack(() => query));
  const manual = $derived(options.manualPagination === true);
  const changed = $derived(!manual && query !== seen);
  const total = $derived(manual ? (options.rowCount ?? filtered.length) : filtered.length);
  const count = $derived(pageCount(total, pageSize.current));
  const index = $derived(manual ? page.current : changed ? 0 : Math.min(page.current, count - 1));
  $effect.pre(() => {
    const reset = changed;
    const next = index;
    const current = page.current;
    const latest = query;
    const size = filtered.length;
    untrack(() => {
      if (reset) seen = latest;
      // 删空末页时退到最后一个有行的页;数据还没到时不动。
      if (next !== current && size > 0) page.set(next);
    });
  });

  const pageNodes = $derived(
    manual ? filtered : filtered.slice(index * pageSize.current, (index + 1) * pageSize.current),
  );
  const rows = $derived(flattenNodes(pageNodes, expanded.current));

  const pinning = $derived(
    options.pinning === false ? EMPTY_PINNING : (pinned.current ?? defaultPinning(visibleColumns)),
  );

  const selection = $derived(new Set(selectionList.current));
  const selectedTop = $derived.by(() => {
    const result: DataTableNode<Row>[] = [];
    for (const id of selection) {
      const node = nodesById.get(id);
      if (node && !(node.parentId !== undefined && selection.has(node.parentId))) result.push(node);
    }
    return result;
  });

  /** 子行全选上时父行也算选中,否则父行取消。 */
  function settleSelection(next: Set<string>): string[] {
    const parents = [...nodesById.values()].filter((node) => node.children.length).sort((a, b) => b.depth - a.depth);
    for (const node of parents) {
      if (node.children.every((child) => next.has(child.id))) next.add(node.id);
      else next.delete(node.id);
    }
    return [...next];
  }

  const withSubtree = (ids: Iterable<string>) =>
    [...ids].flatMap((id) => {
      const node = nodesById.get(id);
      return node ? subtreeIds(node) : [id];
    });

  function select(ids: readonly string[], value: boolean, base: ReadonlySet<string> = selection): void {
    const next = new Set(base);
    for (const id of withSubtree(ids)) {
      if (value) next.add(id);
      else next.delete(id);
    }
    selectionList.set(settleSelection(next));
  }

  function replaceSelection(target: ReadonlySet<string>): void {
    const next = new Set(selection);
    for (const id of withSubtree([...selection].filter((id) => !target.has(id)))) next.delete(id);
    for (const id of withSubtree([...target].filter((id) => !selection.has(id)))) next.add(id);
    selectionList.set(target.size === 0 ? [] : settleSelection(next));
  }

  let chipRows = $state(0);
  let requestedFilter = $state.raw<string | null>(null);
  const wiring: DataTableWiring = {
    element: null,
    get chipRows() {
      return chipRows;
    },
    setChipRows: (change) =>
      untrack(() => {
        chipRows += change;
      }),
    get requestedFilter() {
      return requestedFilter;
    },
    requestFilter: (id) => {
      requestedFilter = id;
    },
  };

  function setColumnFilters(next: DataTableFilter[]): void {
    filters.set(next);
    if (next.length === 0) filtersHidden.set(false);
  }

  function setFilter(id: string, value: DataTableFilterValue | null): void {
    const applied = filters.current;
    const exists = applied.some((filter) => filter.id === id);
    setColumnFilters(
      value === null
        ? applied.filter((filter) => filter.id !== id)
        : exists
          ? applied.map((filter) => (filter.id === id ? { id, value } : filter))
          : [...applied, { id, value }],
    );
  }

  return {
    get data() {
      return options.data;
    },
    get getSubRows() {
      return options.getSubRows;
    },
    get columns() {
      return columns;
    },
    get visibleColumns() {
      return visibleColumns;
    },
    get filtered() {
      return filtered;
    },
    get pageNodes() {
      return pageNodes;
    },
    get rows() {
      return rows;
    },
    get nodesById() {
      return nodesById;
    },
    get total() {
      return total;
    },
    get totalUnfiltered() {
      return nodes.length;
    },
    get pageCount() {
      return count;
    },
    get pageIndex() {
      return index;
    },
    get pageSize() {
      return pageSize.current;
    },
    setPageIndex: page.set,
    setPageSize: (size) => {
      const next = pageAfterResize(index, pageSize.current, size);
      pageSize.set(size);
      page.set(next);
    },
    get sorting() {
      return sorting.current;
    },
    setSorting: sorting.set,
    get columnFilters() {
      return filters.current;
    },
    setColumnFilters,
    setFilter,
    addFilter: (id) => {
      const column = options.columns.find((each) => each.id === id);
      if (!column) return;
      setFilter(id, emptyFilter(filterKind(column, options.data)));
      filtersHidden.set(false);
      wiring.requestFilter(id);
    },
    get search() {
      return search.current;
    },
    setSearch: search.set,
    get columnVisibility() {
      return visibility.current;
    },
    setColumnVisibility: visibility.set,
    setColumnOrder: order.set,
    get pinningEnabled() {
      return options.pinning !== false;
    },
    moveColumn: (id, beforeId) => {
      const ids = columns.filter((column) => !column.helper).map((column) => column.id);
      const next = moveId(ids, id, beforeId);
      // 改顺序之前先记下:固定数量按移动后的顺序重新取。
      const before = pinning;
      order.set(next);
      if (options.pinning !== false) {
        const visible = orderColumns(options.columns, next).filter(
          (column) => column.helper !== undefined || visibility.current[column.id] !== false,
        );
        pinned.set(repinAfterMove(before, visible));
      }
    },
    get columnSizing() {
      return sizing.current;
    },
    setColumnSizing: sizing.set,
    get columnLines() {
      return columnLines.current;
    },
    setColumnLines: columnLines.set,
    linesOf: (column) => columnLines.current[column.id] ?? column.lines,
    get pinning() {
      return pinning;
    },
    setColumnPinning: pinned.set,
    get selection() {
      return selection;
    },
    get selectedTop() {
      return selectedTop;
    },
    select,
    replaceSelection,
    selectAll: () =>
      select(
        filtered.flatMap((node) => subtreeIds(node)),
        true,
      ),
    clearSelection: () => selectionList.set([]),
    get expanded() {
      return expanded.current;
    },
    setExpanded: (id, open) => {
      const current = expanded.current;
      const list =
        current === true
          ? [...nodesById.values()].filter((node) => node.children.length).map((node) => node.id)
          : current;
      expanded.set(open ? [...list.filter((each) => each !== id), id] : list.filter((each) => each !== id));
    },
    get filtersHidden() {
      return filtersHidden.current;
    },
    setFiltersHidden: filtersHidden.set,
    wiring,
  };
}

/* ── 保存的视图 ── */

export interface UseDataTableViewsOptions<Row> {
  table: DataTableState<Row>;
  views?: DataTableView[];
  defaultViews?: DataTableView[];
  onViewsChange?: (views: DataTableView[]) => void;
  value?: string | null;
  defaultValue?: string | null;
  onValueChange?: (id: string | null) => void;
}

export interface DataTableViewsState {
  readonly views: DataTableView[];
  readonly value: string | null;
  /** 当前状态与打开的视图不同。 */
  readonly dirty: boolean;
  open: (id: string | null) => void;
  /** 存下当前状态,返回新视图。 */
  save: () => DataTableView;
  rename: (id: string, name: string) => void;
  /** 删除并回到全部,返回撤销函数。 */
  remove: (id: string) => () => void;
  move: (id: string, beforeId: string | null) => void;
  /** 标签行的起始缩进。 */
  readonly gutter: number;
}

function stateOf<Row>(table: DataTableState<Row>): DataTableViewState {
  return {
    columnFilters: table.columnFilters,
    search: table.search,
    sorting: table.sorting,
    columnVisibility: table.columnVisibility,
  };
}

/** 在组件初始化时调用。 */
export function useDataTableViews<Row>(options: UseDataTableViewsOptions<Row>): DataTableViewsState {
  const views = createValue(
    () => options.views,
    () => options.defaultViews ?? [],
    (next) => options.onViewsChange?.(next),
  );
  const value = createValue<string | null>(
    () => options.value,
    () => options.defaultValue ?? null,
    (next) => options.onValueChange?.(next),
  );
  // 「全部」就是表最初的样子。
  const initial = untrack(() => stateOf(options.table));

  function apply(state: DataTableViewState): void {
    const { table } = options;
    table.setColumnFilters(state.columnFilters);
    table.setSearch(state.search);
    table.setSorting(state.sorting);
    table.setColumnVisibility(state.columnVisibility);
    table.wiring.requestFilter(null);
    table.setPageIndex(0);
  }

  // 一开始就打开某个视图时写入一次它的状态。
  untrack(() => {
    const view = views.current.find((each) => each.id === value.current);
    if (view) apply(view.state);
  });

  const current = $derived(views.current.find((view) => view.id === value.current));
  const dirty = $derived(!sameViewState(stateOf(options.table), current?.state ?? initial));

  return {
    get views() {
      return views.current;
    },
    get gutter() {
      return dataTableGutter(options.table);
    },
    get value() {
      return current ? current.id : null;
    },
    get dirty() {
      return dirty;
    },
    open: (id) => {
      value.set(id);
      apply(views.current.find((view) => view.id === id)?.state ?? initial);
    },
    save: () => {
      const list = views.current;
      const view = { id: `view-${Date.now().toString(36)}`, name: nextViewName(list), state: stateOf(options.table) };
      views.set([...list, view]);
      value.set(view.id);
      return view;
    },
    rename: (id, name) => views.set(views.current.map((view) => (view.id === id ? { ...view, name } : view))),
    remove: (id) => {
      const list = views.current;
      const index = list.findIndex((view) => view.id === id);
      const removed = list[index];
      const rest = list.filter((view) => view.id !== id);
      views.set(rest);
      if (value.current === id) {
        value.set(null);
        apply(initial);
      }
      return () => {
        if (!removed) return;
        views.set([...rest.slice(0, index), removed, ...rest.slice(index)]);
        value.set(removed.id);
        apply(removed.state);
      };
    },
    move: (id, beforeId) => {
      const list = views.current;
      const ids = moveId(
        list.map((view) => view.id),
        id,
        beforeId,
      );
      views.set(ids.flatMap((each) => list.filter((view) => view.id === each)));
    },
  };
}

/* ── 撤销 ── */

export interface UseUndoableRowsOptions<Row> {
  getId: (row: Row) => string;
  limit?: number;
}

export interface UndoableRows<Row> {
  readonly rows: Row[];
  edit: (id: string, change: Partial<Row>, label?: string) => void;
  remove: (ids: string[], label?: string) => void;
  insert: (rows: Row[], index?: number, label?: string) => void;
  apply: (label: string, change: (rows: Row[]) => Row[], mergeKey?: string) => void;
  reset: (rows: Row[]) => void;
  undo: () => void;
  redo: () => void;
  undoTo: (count: number) => void;
  /** 改动前读它,之后 `undoTo` 回到改动前。 */
  stepCount: () => number;
  readonly canUndo: boolean;
  readonly canRedo: boolean;
  readonly lastStep: string | undefined;
}

/** 行数据与它的撤销历史。 */
export function useUndoableRows<Row>(
  initial: Row[] | (() => Row[]),
  { getId, limit = 100 }: UseUndoableRowsOptions<Row>,
): UndoableRows<Row> {
  let history = $state.raw(createUndoState(typeof initial === "function" ? initial() : initial));
  const commit = (next: UndoState<Row>) => {
    history = next;
  };
  type Kind = "edit" | "remove" | "insert" | "apply";
  function record(kind: Kind, label: string, after: Row[], mergeKey?: string): void {
    commit(recordStep(history, { kind, label, after, mergeKey, time: Date.now() }, limit));
  }
  const plural = (count: number) => (count === 1 ? "row" : "rows");

  return {
    get rows() {
      return history.rows;
    },
    edit: (id, change, label = "Edited a row") => {
      const after = history.rows.map((row) => (getId(row) === id ? { ...row, ...change } : row));
      record("edit", label, after, `edit:${id}:${Object.keys(change).sort().join(",")}`);
    },
    remove: (ids, label) => {
      const gone = new Set(ids);
      const after = history.rows.filter((row) => !gone.has(getId(row)));
      const removed = history.rows.length - after.length;
      record("remove", label ?? `Deleted ${removed} ${plural(removed)}`, after);
    },
    insert: (rows, index = 0, label) => {
      const current = history.rows;
      record(
        "insert",
        label ?? `Added ${rows.length} ${plural(rows.length)}`,
        [...current.slice(0, index), ...rows, ...current.slice(index)],
      );
    },
    apply: (label, change, mergeKey) => record("apply", label, change(history.rows), mergeKey),
    reset: (rows) => commit(createUndoState(rows)),
    undo: () => commit(undoState(history)),
    redo: () => commit(redoState(history)),
    undoTo: (count) => commit(undoToStep(history, count)),
    stepCount: () => undoStepCount(history),
    get canUndo() {
      return history.past.length > 0;
    },
    get canRedo() {
      return history.future.length > 0;
    },
    get lastStep() {
      return history.past.at(-1)?.label;
    },
  };
}
