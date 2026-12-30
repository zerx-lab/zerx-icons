/** DataTable 的组合式函数:表状态、功能列、保存的视图与撤销历史。纯数据逻辑都在 core。 */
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
import { computed, shallowRef, toValue, watch, type Component, type MaybeRefOrGetter, type VNode } from "vue";
import { useControllable } from "./adapter.ts";

/** `icon` 是组件或 VNode。自定义单元格用 `DataTable` 的 `cell-<id>` 插槽,所以没有 `cell`。 */
export type DataTableColumn<Row> = Omit<CoreColumn<Row, Component | VNode>, "cell">;
export type DataTableRowAction = CoreRowAction<Component | VNode>;

export interface UseDataTableOptions<Row> {
  data: Row[];
  columns: DataTableColumn<Row>[];
  getRowId?: ((row: Row, index: number) => string) | undefined;
  getSubRows?: ((row: Row) => Row[] | undefined) | undefined;
  pageSize?: number | undefined;
  defaultPageSize?: number | undefined;
  onPageSizeChange?: ((pageSize: number) => void) | undefined;
  pageIndex?: number | undefined;
  defaultPageIndex?: number | undefined;
  onPageIndexChange?: ((pageIndex: number) => void) | undefined;
  /** 分页在外部做:`data` 就是当前页,不切片,也不因查询变化或空页而改页码。 */
  manualPagination?: boolean | undefined;
  /** 外部分页时的总行数,决定页数。 */
  rowCount?: number | undefined;
  sorting?: DataTableSort[] | undefined;
  defaultSorting?: DataTableSort[] | undefined;
  onSortingChange?: ((sorting: DataTableSort[]) => void) | undefined;
  columnFilters?: DataTableFilter[] | undefined;
  defaultColumnFilters?: DataTableFilter[] | undefined;
  onColumnFiltersChange?: ((filters: DataTableFilter[]) => void) | undefined;
  search?: DataTableSearchValue | undefined;
  defaultSearch?: DataTableSearchValue | undefined;
  onSearchChange?: ((search: DataTableSearchValue) => void) | undefined;
  columnVisibility?: Record<string, boolean> | undefined;
  defaultColumnVisibility?: Record<string, boolean> | undefined;
  onColumnVisibilityChange?: ((visibility: Record<string, boolean>) => void) | undefined;
  columnOrder?: string[] | undefined;
  defaultColumnOrder?: string[] | undefined;
  onColumnOrderChange?: ((order: string[]) => void) | undefined;
  columnSizing?: Record<string, number> | undefined;
  defaultColumnSizing?: Record<string, number> | undefined;
  onColumnSizingChange?: ((sizing: Record<string, number>) => void) | undefined;
  columnLines?: Record<string, DataTableLines> | undefined;
  defaultColumnLines?: Record<string, DataTableLines> | undefined;
  onColumnLinesChange?: ((lines: Record<string, DataTableLines>) => void) | undefined;
  pinning?: boolean | undefined;
  columnPinning?: DataTablePinning | undefined;
  defaultColumnPinning?: DataTablePinning | undefined;
  onColumnPinningChange?: ((pinning: DataTablePinning) => void) | undefined;
  rowSelection?: string[] | undefined;
  defaultRowSelection?: string[] | undefined;
  onRowSelectionChange?: ((ids: string[]) => void) | undefined;
  expanded?: string[] | true | undefined;
  defaultExpanded?: string[] | true | undefined;
  onExpandedChange?: ((expanded: string[] | true) => void) | undefined;
  filtersHidden?: boolean | undefined;
  defaultFiltersHidden?: boolean | undefined;
  onFiltersHiddenChange?: ((hidden: boolean) => void) | undefined;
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
  /** 固定列功能是否开着(`pinning: false` 时关)。 */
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
  wiring: DataTableWiring;
}

/* ── 功能列 ── */

export function selectColumn<Row>(): DataTableColumn<Row> {
  return helperColumn("select", "__select");
}

export function rowHandleColumn<Row>(): DataTableColumn<Row> {
  return helperColumn("handle", "__handle");
}

export function rowActionsColumn<Row>(
  items: (row: Row) => DataTableRowAction[],
  { label = "Row actions" }: { label?: string } = {},
): DataTableColumn<Row> {
  return { ...helperColumn("actions", "__actions"), label, actions: items };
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

/**
 * 表状态。`options` 可以是对象(需要响应的项写成 getter)、`ref` 或返回对象的函数;
 * 返回值的属性都是响应式的。在 `setup` 里调用。
 */
export function useDataTable<Row>(options: MaybeRefOrGetter<UseDataTableOptions<Row>>): DataTableState<Row> {
  const source = computed(() => toValue(options));
  const initial = source.value;
  const pageSize = useControllable<number>(
    () => source.value.pageSize,
    initial.defaultPageSize ?? 10,
    (next) => source.value.onPageSizeChange?.(next),
  );
  const page = useControllable<number>(
    () => source.value.pageIndex,
    initial.defaultPageIndex ?? 0,
    (next) => source.value.onPageIndexChange?.(next),
  );
  const sorting = useControllable<DataTableSort[]>(
    () => source.value.sorting,
    initial.defaultSorting ?? [],
    (next) => source.value.onSortingChange?.(next),
  );
  const columnFilters = useControllable<DataTableFilter[]>(
    () => source.value.columnFilters,
    initial.defaultColumnFilters ?? [],
    (next) => source.value.onColumnFiltersChange?.(next),
  );
  const search = useControllable<DataTableSearchValue>(
    () => source.value.search,
    initial.defaultSearch ?? "",
    (next) => source.value.onSearchChange?.(next),
  );
  const columnVisibility = useControllable<Record<string, boolean>>(
    () => source.value.columnVisibility,
    initial.defaultColumnVisibility ?? {},
    (next) => source.value.onColumnVisibilityChange?.(next),
  );
  const columnOrder = useControllable<string[]>(
    () => source.value.columnOrder,
    initial.defaultColumnOrder ?? [],
    (next) => source.value.onColumnOrderChange?.(next),
  );
  const columnSizing = useControllable<Record<string, number>>(
    () => source.value.columnSizing,
    initial.defaultColumnSizing ?? {},
    (next) => source.value.onColumnSizingChange?.(next),
  );
  const columnLines = useControllable<Record<string, DataTableLines>>(
    () => source.value.columnLines,
    initial.defaultColumnLines ?? {},
    (next) => source.value.onColumnLinesChange?.(next),
  );
  const pinned = useControllable<DataTablePinning | null>(
    () => source.value.columnPinning,
    initial.defaultColumnPinning ?? null,
    (next) => next && source.value.onColumnPinningChange?.(next),
  );
  const selectionList = useControllable<string[]>(
    () => source.value.rowSelection,
    initial.defaultRowSelection ?? [],
    (next) => source.value.onRowSelectionChange?.(next),
  );
  const expanded = useControllable<string[] | true>(
    () => source.value.expanded,
    initial.defaultExpanded ?? [],
    (next) => source.value.onExpandedChange?.(next),
  );
  const filtersHidden = useControllable<boolean>(
    () => source.value.filtersHidden,
    initial.defaultFiltersHidden ?? false,
    (next) => source.value.onFiltersHiddenChange?.(next),
  );

  const data = computed(() => source.value.data);
  const defined = computed(() => source.value.columns);
  const getRowId = computed(() => source.value.getRowId);
  const getSubRows = computed(() => source.value.getSubRows);
  const pinningEnabled = computed(() => source.value.pinning !== false);
  const manual = computed(() => source.value.manualPagination === true);

  const columns = computed(() => orderColumns(defined.value, columnOrder.value));
  const shownColumn = (column: DataTableColumn<Row>) =>
    column.helper !== undefined || columnVisibility.value[column.id] !== false;
  const visibleColumns = computed(() => columns.value.filter(shownColumn));

  const nodes = computed(() => buildNodes(data.value, getRowId.value, getSubRows.value));
  const nodesById = computed(() => {
    const map = new Map<string, DataTableNode<Row>>();
    const walk = (list: DataTableNode<Row>[]) => {
      for (const node of list) {
        map.set(node.id, node);
        walk(node.children);
      }
    };
    walk(nodes.value);
    return map;
  });

  const filtered = computed(() => {
    const query = search.value;
    const filters = columnFilters.value;
    const list = defined.value;
    const narrowed = searchQuery(query).trim() !== "" || filters.length > 0;
    const matches = narrowed
      ? (row: Row) => matchesSearch(row, list, query) && matchesFilters(row, list, filters)
      : undefined;
    return shapeNodes(nodes.value, matches, sorting.value, list);
  });

  // 搜索、筛选、排序一变就回第 1 页(外部改受控值也算)。
  const query = computed(() => JSON.stringify([search.value, columnFilters.value, sorting.value]));
  const seen = shallowRef(query.value);
  const changed = computed(() => !manual.value && query.value !== seen.value);
  const total = computed(() => (manual.value ? (source.value.rowCount ?? filtered.value.length) : filtered.value.length));
  const count = computed(() => pageCount(total.value, pageSize.value));
  const index = computed(() =>
    manual.value ? page.value : changed.value ? 0 : Math.min(page.value, count.value - 1),
  );
  watch(
    [query, index, page, () => filtered.value.length],
    () => {
      // 删空末页时退到最后一个有行的页;数据还没到时不动。
      if (index.value !== page.value && filtered.value.length > 0) page.value = index.value;
      seen.value = query.value;
    },
    { immediate: true },
  );

  const pageNodes = computed(() =>
    manual.value ? filtered.value : filtered.value.slice(index.value * pageSize.value, (index.value + 1) * pageSize.value),
  );
  const rows = computed(() => flattenNodes(pageNodes.value, expanded.value));

  const pinning = computed(() =>
    pinningEnabled.value ? (pinned.value ?? defaultPinning(visibleColumns.value)) : EMPTY_PINNING,
  );

  const selection = computed(() => new Set(selectionList.value));
  const selectedTop = computed(() => {
    const result: DataTableNode<Row>[] = [];
    for (const id of selection.value) {
      const node = nodesById.value.get(id);
      if (node && !(node.parentId !== undefined && selection.value.has(node.parentId))) result.push(node);
    }
    return result;
  });

  /** 子行全选上时父行也算选中,否则父行取消。 */
  function settleSelection(next: Set<string>): string[] {
    const parents = [...nodesById.value.values()]
      .filter((node) => node.children.length)
      .sort((a, b) => b.depth - a.depth);
    for (const node of parents) {
      if (node.children.every((child) => next.has(child.id))) next.add(node.id);
      else next.delete(node.id);
    }
    return [...next];
  }

  const withSubtree = (ids: Iterable<string>) =>
    [...ids].flatMap((id) => {
      const node = nodesById.value.get(id);
      return node ? subtreeIds(node) : [id];
    });

  function select(ids: readonly string[], value: boolean, base: ReadonlySet<string> = selection.value): void {
    const next = new Set(base);
    for (const id of withSubtree(ids)) {
      if (value) next.add(id);
      else next.delete(id);
    }
    selectionList.value = settleSelection(next);
  }

  function replaceSelection(target: ReadonlySet<string>): void {
    const current = selection.value;
    const next = new Set(current);
    for (const id of withSubtree([...current].filter((id) => !target.has(id)))) next.delete(id);
    for (const id of withSubtree([...target].filter((id) => !current.has(id)))) next.add(id);
    selectionList.value = target.size === 0 ? [] : settleSelection(next);
  }

  const chipRows = shallowRef(0);
  const requestedFilter = shallowRef<string | null>(null);
  const wiring: DataTableWiring = {
    element: null,
    get chipRows() {
      return chipRows.value;
    },
    setChipRows: (change) => (chipRows.value += change),
    get requestedFilter() {
      return requestedFilter.value;
    },
    requestFilter: (id) => (requestedFilter.value = id),
  };

  function setColumnFilters(filters: DataTableFilter[]): void {
    columnFilters.value = filters;
    if (filters.length === 0) filtersHidden.value = false;
  }

  function setFilter(id: string, value: DataTableFilterValue | null): void {
    const current = columnFilters.value;
    setColumnFilters(
      value === null
        ? current.filter((filter) => filter.id !== id)
        : current.some((filter) => filter.id === id)
          ? current.map((filter) => (filter.id === id ? { id, value } : filter))
          : [...current, { id, value }],
    );
  }

  return {
    get data() {
      return data.value;
    },
    get getSubRows() {
      return getSubRows.value;
    },
    get columns() {
      return columns.value;
    },
    get visibleColumns() {
      return visibleColumns.value;
    },
    get filtered() {
      return filtered.value;
    },
    get pageNodes() {
      return pageNodes.value;
    },
    get rows() {
      return rows.value;
    },
    get nodesById() {
      return nodesById.value;
    },
    get total() {
      return total.value;
    },
    get totalUnfiltered() {
      return nodes.value.length;
    },
    get pageCount() {
      return count.value;
    },
    get pageIndex() {
      return index.value;
    },
    get pageSize() {
      return pageSize.value;
    },
    setPageIndex: (next) => (page.value = next),
    setPageSize: (size) => {
      const from = index.value;
      const previous = pageSize.value;
      pageSize.value = size;
      page.value = pageAfterResize(from, previous, size);
    },
    get sorting() {
      return sorting.value;
    },
    setSorting: (next) => (sorting.value = next),
    get columnFilters() {
      return columnFilters.value;
    },
    setColumnFilters,
    setFilter,
    addFilter: (id) => {
      const column = defined.value.find((each) => each.id === id);
      if (!column) return;
      setFilter(id, emptyFilter(filterKind(column, data.value)));
      filtersHidden.value = false;
      requestedFilter.value = id;
    },
    get search() {
      return search.value;
    },
    setSearch: (next) => (search.value = next),
    get columnVisibility() {
      return columnVisibility.value;
    },
    setColumnVisibility: (next) => (columnVisibility.value = next),
    setColumnOrder: (next) => (columnOrder.value = next),
    get pinningEnabled() {
      return pinningEnabled.value;
    },
    moveColumn: (id, beforeId) => {
      const current = pinning.value;
      const ids = columns.value.filter((column) => !column.helper).map((column) => column.id);
      const next = moveId(ids, id, beforeId);
      columnOrder.value = next;
      if (pinningEnabled.value) {
        pinned.value = repinAfterMove(current, orderColumns(defined.value, next).filter(shownColumn));
      }
    },
    get columnSizing() {
      return columnSizing.value;
    },
    setColumnSizing: (next) => (columnSizing.value = next),
    get columnLines() {
      return columnLines.value;
    },
    setColumnLines: (next) => (columnLines.value = next),
    linesOf: (column) => columnLines.value[column.id] ?? column.lines,
    get pinning() {
      return pinning.value;
    },
    setColumnPinning: (next) => (pinned.value = next),
    get selection() {
      return selection.value;
    },
    get selectedTop() {
      return selectedTop.value;
    },
    select,
    replaceSelection,
    selectAll: () =>
      select(
        filtered.value.flatMap((node) => subtreeIds(node)),
        true,
      ),
    clearSelection: () => (selectionList.value = []),
    get expanded() {
      return expanded.value;
    },
    setExpanded: (id, open) => {
      const current = expanded.value;
      const list =
        current === true
          ? [...nodesById.value.values()].filter((node) => node.children.length).map((node) => node.id)
          : current;
      expanded.value = open ? [...list.filter((each) => each !== id), id] : list.filter((each) => each !== id);
    },
    get filtersHidden() {
      return filtersHidden.value;
    },
    setFiltersHidden: (next) => (filtersHidden.value = next),
    wiring,
  };
}

/* ── 保存的视图 ── */

export interface UseDataTableViewsOptions<Row> {
  table: DataTableState<Row>;
  views?: DataTableView[] | undefined;
  defaultViews?: DataTableView[] | undefined;
  onViewsChange?: ((views: DataTableView[]) => void) | undefined;
  value?: string | null | undefined;
  defaultValue?: string | null | undefined;
  onValueChange?: ((id: string | null) => void) | undefined;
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

/** 保存的视图。在 `setup` 里、`useDataTable` 之后调用。 */
export function useDataTableViews<Row>(
  options: MaybeRefOrGetter<UseDataTableViewsOptions<Row>>,
): DataTableViewsState {
  const source = computed(() => toValue(options));
  const table = source.value.table;
  const views = useControllable<DataTableView[]>(
    () => source.value.views,
    source.value.defaultViews ?? [],
    (next) => source.value.onViewsChange?.(next),
  );
  const value = useControllable<string | null>(
    () => source.value.value,
    source.value.defaultValue ?? null,
    (next) => source.value.onValueChange?.(next),
  );
  // 「全部」就是表最初的样子。
  const initial = stateOf(table);

  function apply(state: DataTableViewState): void {
    table.setColumnFilters(state.columnFilters);
    table.setSearch(state.search);
    table.setSorting(state.sorting);
    table.setColumnVisibility(state.columnVisibility);
    table.wiring.requestFilter(null);
    table.setPageIndex(0);
  }

  const current = computed(() => views.value.find((view) => view.id === value.value));
  const dirty = computed(() => !sameViewState(stateOf(table), current.value?.state ?? initial));
  // 一开始就打开某个视图时写入一次它的状态。
  if (current.value) apply(current.value.state);

  return {
    get views() {
      return views.value;
    },
    get gutter() {
      return dataTableGutter(table);
    },
    get value() {
      return current.value ? current.value.id : null;
    },
    get dirty() {
      return dirty.value;
    },
    open: (id) => {
      value.value = id;
      apply(views.value.find((view) => view.id === id)?.state ?? initial);
    },
    save: () => {
      const view = { id: `view-${Date.now().toString(36)}`, name: nextViewName(views.value), state: stateOf(table) };
      views.value = [...views.value, view];
      value.value = view.id;
      return view;
    },
    rename: (id, name) => (views.value = views.value.map((view) => (view.id === id ? { ...view, name } : view))),
    remove: (id) => {
      const list = views.value;
      const index = list.findIndex((view) => view.id === id);
      const removed = list[index];
      const rest = list.filter((view) => view.id !== id);
      views.value = rest;
      if (value.value === id) {
        value.value = null;
        apply(initial);
      }
      return () => {
        if (!removed) return;
        views.value = [...rest.slice(0, index), removed, ...rest.slice(index)];
        value.value = removed.id;
        apply(removed.state);
      };
    },
    move: (id, beforeId) => {
      const list = views.value;
      const ids = moveId(
        list.map((view) => view.id),
        id,
        beforeId,
      );
      views.value = ids.flatMap((each) => list.filter((view) => view.id === each));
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

export function useUndoableRows<Row>(
  initial: Row[] | (() => Row[]),
  { getId, limit = 100 }: UseUndoableRowsOptions<Row>,
): UndoableRows<Row> {
  const state = shallowRef<UndoState<Row>>(createUndoState(typeof initial === "function" ? initial() : initial));
  type Kind = "edit" | "remove" | "insert" | "apply";
  function record(kind: Kind, label: string, after: Row[], mergeKey?: string): void {
    state.value = recordStep(state.value, { kind, label, after, mergeKey, time: Date.now() }, limit);
  }
  const plural = (count: number) => (count === 1 ? "row" : "rows");

  return {
    get rows() {
      return state.value.rows;
    },
    edit: (id, change, label = "Edited a row") => {
      const after = state.value.rows.map((row) => (getId(row) === id ? { ...row, ...change } : row));
      record("edit", label, after, `edit:${id}:${Object.keys(change).sort().join(",")}`);
    },
    remove: (ids, label) => {
      const gone = new Set(ids);
      const after = state.value.rows.filter((row) => !gone.has(getId(row)));
      const removed = state.value.rows.length - after.length;
      record("remove", label ?? `Deleted ${removed} ${plural(removed)}`, after);
    },
    insert: (rows, index = 0, label) => {
      const current = state.value.rows;
      record(
        "insert",
        label ?? `Added ${rows.length} ${plural(rows.length)}`,
        [...current.slice(0, index), ...rows, ...current.slice(index)],
      );
    },
    apply: (label, change, mergeKey) => record("apply", label, change(state.value.rows), mergeKey),
    reset: (rows) => (state.value = createUndoState(rows)),
    undo: () => (state.value = undoState(state.value)),
    redo: () => (state.value = redoState(state.value)),
    undoTo: (count) => (state.value = undoToStep(state.value, count)),
    stepCount: () => undoStepCount(state.value),
    get canUndo() {
      return state.value.past.length > 0;
    },
    get canRedo() {
      return state.value.future.length > 0;
    },
    get lastStep() {
      return state.value.past.at(-1)?.label;
    },
  };
}
