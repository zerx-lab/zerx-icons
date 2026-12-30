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
import { batch, createEffect, createMemo, createSignal, onMount, untrack, type JSX } from "solid-js";
import { createControllable } from "./adapter.ts";

/** `header`、`icon` 在几处渲染时要写成 getter(`get icon() { return <Icon /> }`),同一个节点只能放在一处。 */
export type DataTableColumn<Row> = CoreColumn<Row, JSX.Element>;
export type DataTableRowAction = CoreRowAction<JSX.Element>;

export interface CreateDataTableOptions<Row> {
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

/** 属性都是响应式的:在 JSX 或 memo 里读。 */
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

/** `options` 里会变的值写成 getter。 */
export function createDataTable<Row>(options: CreateDataTableOptions<Row>): DataTableState<Row> {
  const [pageSize, setSize] = createControllable(
    () => options.pageSize,
    options.defaultPageSize ?? 10,
    (next) => options.onPageSizeChange?.(next),
  );
  const [pageIndex, setPage] = createControllable(
    () => options.pageIndex,
    options.defaultPageIndex ?? 0,
    (next) => options.onPageIndexChange?.(next),
  );
  const [sorting, setSorting] = createControllable(
    () => options.sorting,
    options.defaultSorting ?? [],
    (next) => options.onSortingChange?.(next),
  );
  const [columnFilters, setFilters] = createControllable(
    () => options.columnFilters,
    options.defaultColumnFilters ?? [],
    (next) => options.onColumnFiltersChange?.(next),
  );
  const [search, setSearch] = createControllable<DataTableSearchValue>(
    () => options.search,
    options.defaultSearch ?? "",
    (next) => options.onSearchChange?.(next),
  );
  const [columnVisibility, setColumnVisibility] = createControllable<Record<string, boolean>>(
    () => options.columnVisibility,
    options.defaultColumnVisibility ?? {},
    (next) => options.onColumnVisibilityChange?.(next),
  );
  const [columnOrder, setColumnOrder] = createControllable(
    () => options.columnOrder,
    options.defaultColumnOrder ?? [],
    (next) => options.onColumnOrderChange?.(next),
  );
  const [columnSizing, setColumnSizing] = createControllable<Record<string, number>>(
    () => options.columnSizing,
    options.defaultColumnSizing ?? {},
    (next) => options.onColumnSizingChange?.(next),
  );
  const [columnLines, setColumnLines] = createControllable<Record<string, DataTableLines>>(
    () => options.columnLines,
    options.defaultColumnLines ?? {},
    (next) => options.onColumnLinesChange?.(next),
  );
  const [pinned, setPinned] = createControllable<DataTablePinning | null>(
    () => options.columnPinning,
    options.defaultColumnPinning ?? null,
    (next) => {
      if (next) options.onColumnPinningChange?.(next);
    },
  );
  const [selectionList, setSelectionList] = createControllable(
    () => options.rowSelection,
    options.defaultRowSelection ?? [],
    (next) => options.onRowSelectionChange?.(next),
  );
  const [expanded, setExpandedList] = createControllable<string[] | true>(
    () => options.expanded,
    options.defaultExpanded ?? [],
    (next) => options.onExpandedChange?.(next),
  );
  const [filtersHidden, setFiltersHidden] = createControllable(
    () => options.filtersHidden,
    options.defaultFiltersHidden ?? false,
    (next) => options.onFiltersHiddenChange?.(next),
  );

  const columns = createMemo(() => orderColumns(options.columns, columnOrder()));
  const visibleColumns = createMemo(() =>
    columns().filter((column) => column.helper !== undefined || columnVisibility()[column.id] !== false),
  );

  const nodes = createMemo(() => buildNodes(options.data, options.getRowId, options.getSubRows));
  const nodesById = createMemo(() => {
    const map = new Map<string, DataTableNode<Row>>();
    const walk = (list: DataTableNode<Row>[]) => {
      for (const node of list) {
        map.set(node.id, node);
        walk(node.children);
      }
    };
    walk(nodes());
    return map;
  });

  const filtered = createMemo(() => {
    const defined = options.columns;
    const query = search();
    const filters = columnFilters();
    const narrowed = searchQuery(query).trim() !== "" || filters.length > 0;
    const matches = narrowed
      ? (row: Row) => matchesSearch(row, defined, query) && matchesFilters(row, defined, filters)
      : undefined;
    return shapeNodes(nodes(), matches, sorting(), defined);
  });

  // 搜索、筛选、排序一变就回第 1 页(外部改受控值也算)。
  const query = createMemo(() => JSON.stringify([search(), columnFilters(), sorting()]));
  const [seen, setSeen] = createSignal(untrack(query));
  const manual = () => options.manualPagination === true;
  const total = createMemo(() => (manual() ? (options.rowCount ?? filtered().length) : filtered().length));
  const count = createMemo(() => pageCount(total(), pageSize()));
  const index = createMemo(() =>
    manual() ? pageIndex() : query() !== seen() ? 0 : Math.min(pageIndex(), count() - 1),
  );
  createEffect(() => {
    const next = index();
    const current = query();
    // 删空末页时退到最后一个有行的页;数据还没到时不动。
    const move = next !== pageIndex() && filtered().length > 0;
    batch(() => {
      if (!manual()) setSeen(current);
      if (move) setPage(next);
    });
  });

  const pageNodes = createMemo(() =>
    manual() ? filtered() : filtered().slice(index() * pageSize(), (index() + 1) * pageSize()),
  );
  const rows = createMemo(() => flattenNodes(pageNodes(), expanded()));

  const pinning = createMemo(() =>
    options.pinning === false ? EMPTY_PINNING : (pinned() ?? defaultPinning(visibleColumns())),
  );

  const selection = createMemo(() => new Set(selectionList()));
  const selectedTop = createMemo(() => {
    const result: DataTableNode<Row>[] = [];
    for (const id of selection()) {
      const node = nodesById().get(id);
      if (node && !(node.parentId !== undefined && selection().has(node.parentId))) result.push(node);
    }
    return result;
  });

  /** 子行全选上时父行也算选中,否则父行取消。 */
  function settleSelection(next: Set<string>): string[] {
    const parents = [...untrack(nodesById).values()]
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
      const node = untrack(nodesById).get(id);
      return node ? subtreeIds(node) : [id];
    });

  function select(ids: readonly string[], value: boolean, base?: ReadonlySet<string>): void {
    const next = new Set(base ?? untrack(selection));
    for (const id of withSubtree(ids)) {
      if (value) next.add(id);
      else next.delete(id);
    }
    setSelectionList(settleSelection(next));
  }

  function replaceSelection(target: ReadonlySet<string>): void {
    const before = untrack(selection);
    const next = new Set(before);
    for (const id of withSubtree([...before].filter((id) => !target.has(id)))) next.delete(id);
    for (const id of withSubtree([...target].filter((id) => !before.has(id)))) next.add(id);
    setSelectionList(target.size === 0 ? [] : settleSelection(next));
  }

  const [chipRows, setChipRows] = createSignal(0);
  const [requestedFilter, requestFilter] = createSignal<string | null>(null);
  const wiring: DataTableWiring = {
    element: null,
    get chipRows() {
      return chipRows();
    },
    setChipRows: (change) => setChipRows((previous) => previous + change),
    get requestedFilter() {
      return requestedFilter();
    },
    requestFilter,
  };

  function setFilter(id: string, value: DataTableFilterValue | null): void {
    const filters = untrack(columnFilters);
    const exists = filters.some((filter) => filter.id === id);
    const next =
      value === null
        ? filters.filter((filter) => filter.id !== id)
        : exists
          ? filters.map((filter) => (filter.id === id ? { id, value } : filter))
          : [...filters, { id, value }];
    batch(() => {
      setFilters(next);
      if (next.length === 0) setFiltersHidden(false);
    });
  }

  const linesOf = (column: DataTableColumn<Row>) => columnLines()[column.id] ?? column.lines;

  return {
    get data() {
      return options.data;
    },
    get getSubRows() {
      return options.getSubRows;
    },
    get columns() {
      return columns();
    },
    get visibleColumns() {
      return visibleColumns();
    },
    get filtered() {
      return filtered();
    },
    get pageNodes() {
      return pageNodes();
    },
    get rows() {
      return rows();
    },
    get nodesById() {
      return nodesById();
    },
    get total() {
      return total();
    },
    get totalUnfiltered() {
      return nodes().length;
    },
    get pageCount() {
      return count();
    },
    get pageIndex() {
      return index();
    },
    get pageSize() {
      return pageSize();
    },
    setPageIndex: setPage,
    setPageSize: (size) => {
      const next = pageAfterResize(untrack(index), untrack(pageSize), size);
      batch(() => {
        setSize(size);
        setPage(next);
      });
    },
    get sorting() {
      return sorting();
    },
    setSorting,
    get columnFilters() {
      return columnFilters();
    },
    setColumnFilters: (filters) =>
      batch(() => {
        setFilters(filters);
        if (filters.length === 0) setFiltersHidden(false);
      }),
    setFilter,
    addFilter: (id) => {
      const column = untrack(() => options.columns.find((each) => each.id === id));
      if (!column) return;
      const data = untrack(() => options.data);
      batch(() => {
        setFilter(id, emptyFilter(filterKind(column, data)));
        setFiltersHidden(false);
        requestFilter(id);
      });
    },
    get search() {
      return search();
    },
    setSearch,
    get columnVisibility() {
      return columnVisibility();
    },
    setColumnVisibility,
    setColumnOrder,
    get pinningEnabled() {
      return options.pinning !== false;
    },
    moveColumn: (id, beforeId) => {
      const ids = untrack(columns)
        .filter((column) => !column.helper)
        .map((column) => column.id);
      const next = moveId(ids, id, beforeId);
      const current = untrack(pinning);
      batch(() => {
        setColumnOrder(next);
        if (options.pinning !== false) {
          const visible = orderColumns(options.columns, next).filter(
            (column) => column.helper !== undefined || columnVisibility()[column.id] !== false,
          );
          setPinned(repinAfterMove(current, visible));
        }
      });
    },
    get columnSizing() {
      return columnSizing();
    },
    setColumnSizing,
    get columnLines() {
      return columnLines();
    },
    setColumnLines,
    linesOf,
    get pinning() {
      return pinning();
    },
    setColumnPinning: setPinned,
    get selection() {
      return selection();
    },
    get selectedTop() {
      return selectedTop();
    },
    select,
    replaceSelection,
    selectAll: () =>
      select(
        untrack(filtered).flatMap((node) => subtreeIds(node)),
        true,
      ),
    clearSelection: () => setSelectionList([]),
    get expanded() {
      return expanded();
    },
    setExpanded: (id, open) => {
      const current = untrack(expanded);
      const list =
        current === true
          ? [...untrack(nodesById).values()].filter((node) => node.children.length).map((node) => node.id)
          : current;
      setExpandedList(open ? [...list.filter((each) => each !== id), id] : list.filter((each) => each !== id));
    },
    get filtersHidden() {
      return filtersHidden();
    },
    setFiltersHidden,
    wiring,
  };
}

/* ── 保存的视图 ── */

export interface CreateDataTableViewsOptions<Row> {
  table: DataTableState<Row>;
  views?: DataTableView[];
  defaultViews?: DataTableView[];
  onViewsChange?: (views: DataTableView[]) => void;
  value?: string | null;
  defaultValue?: string | null;
  onValueChange?: (id: string | null) => void;
}

/** 属性都是响应式的。 */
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

export function createDataTableViews<Row>(options: CreateDataTableViewsOptions<Row>): DataTableViewsState {
  const [views, setViews] = createControllable(
    () => options.views,
    options.defaultViews ?? [],
    (next) => options.onViewsChange?.(next),
  );
  const [value, setValue] = createControllable<string | null>(
    () => options.value,
    options.defaultValue ?? null,
    (next) => options.onValueChange?.(next),
  );
  // 「全部」就是表最初的样子。
  const initial = untrack(() => stateOf(options.table));

  function apply(state: DataTableViewState): void {
    const table = options.table;
    batch(() => {
      table.setColumnFilters(state.columnFilters);
      table.setSearch(state.search);
      table.setSorting(state.sorting);
      table.setColumnVisibility(state.columnVisibility);
      table.wiring.requestFilter(null);
      table.setPageIndex(0);
    });
  }

  // 一开始就打开某个视图时写入一次它的状态。
  onMount(() => {
    const view = views().find((each) => each.id === value());
    if (view) apply(view.state);
  });

  const current = createMemo(() => views().find((view) => view.id === value()));
  const dirty = createMemo(() => !sameViewState(stateOf(options.table), current()?.state ?? initial));

  return {
    get views() {
      return views();
    },
    get gutter() {
      return dataTableGutter(options.table);
    },
    get value() {
      return current()?.id ?? null;
    },
    get dirty() {
      return dirty();
    },
    open: (id) =>
      batch(() => {
        setValue(id);
        apply(untrack(views).find((view) => view.id === id)?.state ?? initial);
      }),
    save: () => {
      const list = untrack(views);
      const view = {
        id: `view-${Date.now().toString(36)}`,
        name: nextViewName(list),
        state: untrack(() => stateOf(options.table)),
      };
      batch(() => {
        setViews([...list, view]);
        setValue(view.id);
      });
      return view;
    },
    rename: (id, name) => setViews(untrack(views).map((view) => (view.id === id ? { ...view, name } : view))),
    remove: (id) => {
      const list = untrack(views);
      const index = list.findIndex((view) => view.id === id);
      const removed = list[index];
      const rest = list.filter((view) => view.id !== id);
      batch(() => {
        setViews(rest);
        if (untrack(value) === id) {
          setValue(null);
          apply(initial);
        }
      });
      return () => {
        if (!removed) return;
        batch(() => {
          setViews([...rest.slice(0, index), removed, ...rest.slice(index)]);
          setValue(removed.id);
          apply(removed.state);
        });
      };
    },
    move: (id, beforeId) => {
      const list = untrack(views);
      const ids = moveId(
        list.map((view) => view.id),
        id,
        beforeId,
      );
      setViews(ids.flatMap((each) => list.filter((view) => view.id === each)));
    },
  };
}

/* ── 撤销 ── */

export interface CreateUndoableRowsOptions<Row> {
  getId: (row: Row) => string;
  limit?: number;
}

/** `rows`、`canUndo`、`canRedo`、`lastStep` 是响应式的。 */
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

export function createUndoableRows<Row>(
  initial: Row[] | (() => Row[]),
  { getId, limit = 100 }: CreateUndoableRowsOptions<Row>,
): UndoableRows<Row> {
  const [state, setState] = createSignal<UndoState<Row>>(
    createUndoState(typeof initial === "function" ? untrack(initial) : initial),
  );
  type Kind = "edit" | "remove" | "insert" | "apply";
  function record(kind: Kind, label: string, after: Row[], mergeKey?: string): void {
    setState(recordStep(untrack(state), { kind, label, after, mergeKey, time: Date.now() }, limit));
  }
  const rows = () => untrack(state).rows;
  const plural = (count: number) => (count === 1 ? "row" : "rows");

  return {
    get rows() {
      return state().rows;
    },
    edit: (id, change, label = "Edited a row") => {
      const after = rows().map((row) => (getId(row) === id ? { ...row, ...change } : row));
      record("edit", label, after, `edit:${id}:${Object.keys(change).sort().join(",")}`);
    },
    remove: (ids, label) => {
      const gone = new Set(ids);
      const before = rows();
      const after = before.filter((row) => !gone.has(getId(row)));
      const removed = before.length - after.length;
      record("remove", label ?? `Deleted ${removed} ${plural(removed)}`, after);
    },
    insert: (added, index = 0, label) => {
      const current = rows();
      record(
        "insert",
        label ?? `Added ${added.length} ${plural(added.length)}`,
        [...current.slice(0, index), ...added, ...current.slice(index)],
      );
    },
    apply: (label, change, mergeKey) => record("apply", label, change(rows()), mergeKey),
    reset: (next) => setState(createUndoState(next)),
    undo: () => setState(undoState(untrack(state))),
    redo: () => setState(redoState(untrack(state))),
    undoTo: (count) => setState(undoToStep(untrack(state), count)),
    stepCount: () => undoStepCount(untrack(state)),
    get canUndo() {
      return state().past.length > 0;
    },
    get canRedo() {
      return state().future.length > 0;
    },
    get lastStep() {
      return state().past.at(-1)?.label;
    },
  };
}
