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
import { useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useControllable } from "./adapter.ts";

export type DataTableColumn<Row> = CoreColumn<Row, ReactNode>;
export type DataTableRowAction = CoreRowAction<ReactNode>;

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
  chipRows: number;
  setChipRows: (change: number) => void;
  /** 要自动打开编辑器的筛选列;只打开一次。 */
  requestedFilter: string | null;
  requestFilter: (id: string | null) => void;
}

export interface DataTableState<Row> {
  data: Row[];
  getSubRows: ((row: Row) => Row[] | undefined) | undefined;
  /** 全部列,按当前顺序。 */
  columns: DataTableColumn<Row>[];
  visibleColumns: DataTableColumn<Row>[];
  /** 搜索、筛选、排序之后的顶层节点(跨页)。 */
  filtered: DataTableNode<Row>[];
  pageNodes: DataTableNode<Row>[];
  /** 本页实际显示的行(含展开的子行)。 */
  rows: DataTableNode<Row>[];
  nodesById: Map<string, DataTableNode<Row>>;
  total: number;
  /** 未过滤的顶层行数。 */
  totalUnfiltered: number;
  pageCount: number;
  pageIndex: number;
  pageSize: number;
  setPageIndex: (index: number) => void;
  setPageSize: (size: number) => void;
  sorting: DataTableSort[];
  setSorting: (sorting: DataTableSort[]) => void;
  columnFilters: DataTableFilter[];
  setColumnFilters: (filters: DataTableFilter[]) => void;
  /** `null` 去掉这一列的筛选。 */
  setFilter: (id: string, value: DataTableFilterValue | null) => void;
  /** 给一列加一个空筛选并打开它的编辑器。 */
  addFilter: (id: string) => void;
  search: DataTableSearchValue;
  setSearch: (search: DataTableSearchValue) => void;
  columnVisibility: Record<string, boolean>;
  setColumnVisibility: (visibility: Record<string, boolean>) => void;
  setColumnOrder: (order: string[]) => void;
  /** 把数据列移到 `beforeId` 之前(`null` 为最后),固定数量不变。 */
  moveColumn: (id: string, beforeId: string | null) => void;
  /** 固定列功能是否开着(`pinning={false}` 时关)。 */
  pinningEnabled: boolean;
  columnSizing: Record<string, number>;
  setColumnSizing: (sizing: Record<string, number>) => void;
  columnLines: Record<string, DataTableLines>;
  setColumnLines: (lines: Record<string, DataTableLines>) => void;
  linesOf: (column: DataTableColumn<Row>) => DataTableLines | undefined;
  pinning: DataTablePinning;
  setColumnPinning: (pinning: DataTablePinning) => void;
  selection: ReadonlySet<string>;
  /** 选中的节点;父行整棵选中时只算父行。 */
  selectedTop: DataTableNode<Row>[];
  /** 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改,不看当前选择。 */
  select: (ids: readonly string[], value: boolean, base?: ReadonlySet<string>) => void;
  replaceSelection: (ids: ReadonlySet<string>) => void;
  selectAll: () => void;
  clearSelection: () => void;
  expanded: string[] | true;
  setExpanded: (id: string, open: boolean) => void;
  filtersHidden: boolean;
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

export function useDataTable<Row>(options: UseDataTableOptions<Row>): DataTableState<Row> {
  const { data, columns: defined, getRowId, getSubRows } = options;
  const [pageSize, setSize] = useControllable(options.pageSize, options.defaultPageSize ?? 10, options.onPageSizeChange);
  const [pageIndex, setPage] = useControllable(options.pageIndex, options.defaultPageIndex ?? 0, options.onPageIndexChange);
  const [sorting, setSorting] = useControllable(options.sorting, options.defaultSorting ?? [], options.onSortingChange);
  const [columnFilters, setFilters] = useControllable(
    options.columnFilters,
    options.defaultColumnFilters ?? [],
    options.onColumnFiltersChange,
  );
  const [search, setSearch] = useControllable(options.search, options.defaultSearch ?? "", options.onSearchChange);
  const [columnVisibility, setColumnVisibility] = useControllable(
    options.columnVisibility,
    options.defaultColumnVisibility ?? {},
    options.onColumnVisibilityChange,
  );
  const [columnOrder, setColumnOrder] = useControllable(
    options.columnOrder,
    options.defaultColumnOrder ?? [],
    options.onColumnOrderChange,
  );
  const [columnSizing, setColumnSizing] = useControllable(
    options.columnSizing,
    options.defaultColumnSizing ?? {},
    options.onColumnSizingChange,
  );
  const [columnLines, setColumnLines] = useControllable(
    options.columnLines,
    options.defaultColumnLines ?? {},
    options.onColumnLinesChange,
  );
  const [pinned, setPinned] = useControllable<DataTablePinning | null>(
    options.columnPinning,
    options.defaultColumnPinning ?? null,
    options.onColumnPinningChange as ((pinning: DataTablePinning | null) => void) | undefined,
  );
  const [selectionList, setSelectionList] = useControllable(
    options.rowSelection,
    options.defaultRowSelection ?? [],
    options.onRowSelectionChange,
  );
  const [expanded, setExpandedList] = useControllable<string[] | true>(
    options.expanded,
    options.defaultExpanded ?? [],
    options.onExpandedChange,
  );
  const [filtersHidden, setFiltersHidden] = useControllable(
    options.filtersHidden,
    options.defaultFiltersHidden ?? false,
    options.onFiltersHiddenChange,
  );

  const columns = useMemo(() => orderColumns(defined, columnOrder), [defined, columnOrder]);
  const visibleColumns = useMemo(
    () => columns.filter((column) => column.helper !== undefined || columnVisibility[column.id] !== false),
    [columns, columnVisibility],
  );

  const nodes = useMemo(() => buildNodes(data, getRowId, getSubRows), [data, getRowId, getSubRows]);
  const nodesById = useMemo(() => {
    const map = new Map<string, DataTableNode<Row>>();
    const walk = (list: DataTableNode<Row>[]) => {
      for (const node of list) {
        map.set(node.id, node);
        walk(node.children);
      }
    };
    walk(nodes);
    return map;
  }, [nodes]);

  const filtered = useMemo(() => {
    const narrowed = searchQuery(search).trim() !== "" || columnFilters.length > 0;
    const matches = narrowed
      ? (row: Row) => matchesSearch(row, defined, search) && matchesFilters(row, defined, columnFilters)
      : undefined;
    return shapeNodes(nodes, matches, sorting, defined);
  }, [nodes, defined, search, columnFilters, sorting]);

  // 搜索、筛选、排序一变就回第 1 页(外部改受控值也算)。
  const query = JSON.stringify([search, columnFilters, sorting]);
  const [seen, setSeen] = useState(query);
  const manual = options.manualPagination === true;
  const changed = !manual && query !== seen;
  const total = manual ? (options.rowCount ?? filtered.length) : filtered.length;
  const count = pageCount(total, pageSize);
  const index = manual ? pageIndex : changed ? 0 : Math.min(pageIndex, count - 1);
  useLayoutEffect(() => {
    if (changed) setSeen(query);
    // 删空末页时退到最后一个有行的页;数据还没到时不动。
    if (index !== pageIndex && filtered.length > 0) setPage(index);
  }, [changed, query, index, pageIndex, filtered.length, setPage]);

  const pageNodes = useMemo(
    () => (manual ? filtered : filtered.slice(index * pageSize, (index + 1) * pageSize)),
    [manual, filtered, index, pageSize],
  );
  const rows = useMemo(() => flattenNodes(pageNodes, expanded), [pageNodes, expanded]);

  const pinning = useMemo(
    () => (options.pinning === false ? EMPTY_PINNING : (pinned ?? defaultPinning(visibleColumns))),
    [options.pinning, pinned, visibleColumns],
  );

  const selection = useMemo(() => new Set(selectionList), [selectionList]);
  const selectedTop = useMemo(() => {
    const result: DataTableNode<Row>[] = [];
    for (const id of selection) {
      const node = nodesById.get(id);
      if (node && !(node.parentId !== undefined && selection.has(node.parentId))) result.push(node);
    }
    return result;
  }, [selection, nodesById]);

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
    setSelectionList(settleSelection(next));
  }

  function replaceSelection(target: ReadonlySet<string>): void {
    const next = new Set(selection);
    for (const id of withSubtree([...selection].filter((id) => !target.has(id)))) next.delete(id);
    for (const id of withSubtree([...target].filter((id) => !selection.has(id)))) next.add(id);
    setSelectionList(target.size === 0 ? [] : settleSelection(next));
  }

  const [chipRows, setChipRows] = useState(0);
  const [requestedFilter, requestFilter] = useState<string | null>(null);
  const holder = useRef<HTMLElement | null>(null);
  const wiring = useMemo<DataTableWiring>(
    () => ({
      get element() {
        return holder.current;
      },
      set element(node) {
        holder.current = node;
      },
      chipRows,
      setChipRows: (change: number) => setChipRows((previous) => previous + change),
      requestedFilter,
      requestFilter,
    }),
    [chipRows, requestedFilter],
  );

  function setFilter(id: string, value: DataTableFilterValue | null): void {
    const exists = columnFilters.some((filter) => filter.id === id);
    const next =
      value === null
        ? columnFilters.filter((filter) => filter.id !== id)
        : exists
          ? columnFilters.map((filter) => (filter.id === id ? { id, value } : filter))
          : [...columnFilters, { id, value }];
    setFilters(next);
    if (next.length === 0) setFiltersHidden(false);
  }

  return {
    data,
    getSubRows,
    columns,
    visibleColumns,
    filtered,
    pageNodes,
    rows,
    nodesById,
    total,
    totalUnfiltered: nodes.length,
    pageCount: count,
    pageIndex: index,
    pageSize,
    setPageIndex: setPage,
    setPageSize: (size) => {
      setSize(size);
      setPage(pageAfterResize(index, pageSize, size));
    },
    sorting,
    setSorting,
    columnFilters,
    setColumnFilters: (filters) => {
      setFilters(filters);
      if (filters.length === 0) setFiltersHidden(false);
    },
    setFilter,
    addFilter: (id) => {
      const column = defined.find((each) => each.id === id);
      if (!column) return;
      setFilter(id, emptyFilter(filterKind(column, data)));
      setFiltersHidden(false);
      requestFilter(id);
    },
    search,
    setSearch,
    columnVisibility,
    setColumnVisibility,
    setColumnOrder,
    pinningEnabled: options.pinning !== false,
    moveColumn: (id, beforeId) => {
      const ids = columns.filter((column) => !column.helper).map((column) => column.id);
      const next = moveId(ids, id, beforeId);
      setColumnOrder(next);
      if (options.pinning !== false) {
        const visible = orderColumns(defined, next).filter(
          (column) => column.helper !== undefined || columnVisibility[column.id] !== false,
        );
        setPinned(repinAfterMove(pinning, visible));
      }
    },
    columnSizing,
    setColumnSizing,
    columnLines,
    setColumnLines,
    linesOf: (column) => columnLines[column.id] ?? column.lines,
    pinning,
    setColumnPinning: setPinned,
    selection,
    selectedTop,
    select,
    replaceSelection,
    selectAll: () => select(filtered.flatMap((node) => subtreeIds(node)), true),
    clearSelection: () => setSelectionList([]),
    expanded,
    setExpanded: (id, open) => {
      const list =
        expanded === true ? [...nodesById.values()].filter((node) => node.children.length).map((node) => node.id) : expanded;
      setExpandedList(open ? [...list.filter((each) => each !== id), id] : list.filter((each) => each !== id));
    },
    filtersHidden,
    setFiltersHidden,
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
  views: DataTableView[];
  value: string | null;
  /** 当前状态与打开的视图不同。 */
  dirty: boolean;
  open: (id: string | null) => void;
  /** 存下当前状态,返回新视图。 */
  save: () => DataTableView;
  rename: (id: string, name: string) => void;
  /** 删除并回到全部,返回撤销函数。 */
  remove: (id: string) => () => void;
  move: (id: string, beforeId: string | null) => void;
  /** 标签行的起始缩进。 */
  gutter: number;
}

function stateOf<Row>(table: DataTableState<Row>): DataTableViewState {
  return {
    columnFilters: table.columnFilters,
    search: table.search,
    sorting: table.sorting,
    columnVisibility: table.columnVisibility,
  };
}

export function useDataTableViews<Row>({
  table,
  views: viewsProp,
  defaultViews = [],
  onViewsChange,
  value: valueProp,
  defaultValue = null,
  onValueChange,
}: UseDataTableViewsOptions<Row>): DataTableViewsState {
  const [views, setViews] = useControllable(viewsProp, defaultViews, onViewsChange);
  const [value, setValue] = useControllable<string | null>(valueProp, defaultValue, onValueChange);
  // 「全部」就是表最初的样子。
  const [initial] = useState(() => stateOf(table));

  function apply(state: DataTableViewState): void {
    table.setColumnFilters(state.columnFilters);
    table.setSearch(state.search);
    table.setSorting(state.sorting);
    table.setColumnVisibility(state.columnVisibility);
    table.wiring.requestFilter(null);
    table.setPageIndex(0);
  }

  // 一开始就打开某个视图时写入一次它的状态。
  const mounted = useRef(false);
  useLayoutEffect(() => {
    if (mounted.current) return;
    mounted.current = true;
    const view = views.find((each) => each.id === value);
    if (view) apply(view.state);
  });

  const current = views.find((view) => view.id === value);

  return {
    views,
    gutter: dataTableGutter(table),
    value: current ? current.id : null,
    dirty: !sameViewState(stateOf(table), current?.state ?? initial),
    open: (id) => {
      setValue(id);
      apply(views.find((view) => view.id === id)?.state ?? initial);
    },
    save: () => {
      const view = { id: `view-${Date.now().toString(36)}`, name: nextViewName(views), state: stateOf(table) };
      setViews([...views, view]);
      setValue(view.id);
      return view;
    },
    rename: (id, name) => setViews(views.map((view) => (view.id === id ? { ...view, name } : view))),
    remove: (id) => {
      const index = views.findIndex((view) => view.id === id);
      const removed = views[index];
      const rest = views.filter((view) => view.id !== id);
      setViews(rest);
      if (value === id) {
        setValue(null);
        apply(initial);
      }
      return () => {
        if (!removed) return;
        setViews([...rest.slice(0, index), removed, ...rest.slice(index)]);
        setValue(removed.id);
        apply(removed.state);
      };
    },
    move: (id, beforeId) => {
      const ids = moveId(
        views.map((view) => view.id),
        id,
        beforeId,
      );
      setViews(ids.flatMap((each) => views.filter((view) => view.id === each)));
    },
  };
}

/* ── 撤销 ── */

export interface UseUndoableRowsOptions<Row> {
  getId: (row: Row) => string;
  limit?: number;
}

export interface UndoableRows<Row> {
  rows: Row[];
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
  canUndo: boolean;
  canRedo: boolean;
  lastStep: string | undefined;
}

export function useUndoableRows<Row>(
  initial: Row[] | (() => Row[]),
  { getId, limit = 100 }: UseUndoableRowsOptions<Row>,
): UndoableRows<Row> {
  const [state, setState] = useState(() => createUndoState(typeof initial === "function" ? initial() : initial));
  // 同一个事件里连续改动、改动后立刻读步数都要看到最新值。
  const latest = useRef(state);
  latest.current = state;
  function commit(next: UndoState<Row>): void {
    latest.current = next;
    setState(next);
  }
  type Kind = "edit" | "remove" | "insert" | "apply";
  function record(kind: Kind, label: string, after: Row[], mergeKey?: string): void {
    commit(recordStep(latest.current, { kind, label, after, mergeKey, time: Date.now() }, limit));
  }
  const plural = (count: number) => (count === 1 ? "row" : "rows");

  return {
    rows: state.rows,
    edit: (id, change, label = "Edited a row") => {
      const after = latest.current.rows.map((row) => (getId(row) === id ? { ...row, ...change } : row));
      record("edit", label, after, `edit:${id}:${Object.keys(change).sort().join(",")}`);
    },
    remove: (ids, label) => {
      const gone = new Set(ids);
      const after = latest.current.rows.filter((row) => !gone.has(getId(row)));
      const removed = latest.current.rows.length - after.length;
      record("remove", label ?? `Deleted ${removed} ${plural(removed)}`, after);
    },
    insert: (rows, index = 0, label) => {
      const current = latest.current.rows;
      record(
        "insert",
        label ?? `Added ${rows.length} ${plural(rows.length)}`,
        [...current.slice(0, index), ...rows, ...current.slice(index)],
      );
    },
    apply: (label, change, mergeKey) => record("apply", label, change(latest.current.rows), mergeKey),
    reset: (rows) => commit(createUndoState(rows)),
    undo: () => commit(undoState(latest.current)),
    redo: () => commit(redoState(latest.current)),
    undoTo: (count) => commit(undoToStep(latest.current, count)),
    stepCount: () => undoStepCount(latest.current),
    canUndo: state.past.length > 0,
    canRedo: state.future.length > 0,
    lastStep: state.past.at(-1)?.label,
  };
}
