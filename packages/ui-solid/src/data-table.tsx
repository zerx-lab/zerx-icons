import { cx } from "@zerx-ui/core/attrs";
import {
  columnLabel,
  columnValue,
  cycleSort,
  dataTableAttrs,
  dataTableBehavior,
  dataTableSkeletonWidth,
  followRow,
  keyboardMove,
  subtreeIds,
  valueText,
  type DataTableLines,
  type DataTableNode,
} from "@zerx-ui/core/data-table";
import {
  arrowDown,
  arrowLeft,
  arrowRight,
  arrowUp,
  chevronRight,
  close,
  dots,
  filter,
  grip,
  sidebar,
} from "@zerx-ui/core/glyphs";
import {
  batch,
  children,
  createComputed,
  createEffect,
  createMemo,
  createSignal,
  For,
  Index,
  mapArray,
  mergeProps,
  on,
  onCleanup,
  Show,
  splitProps,
  untrack,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, domAttrs, keepFocus, mergeRefs, type SlotProps } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Checkbox } from "./checkbox.tsx";
import { ContextMenu, ContextMenuContent, ContextMenuTrigger } from "./context-menu.tsx";
import { CellDisplay, CellEditor } from "./data-table-cells.tsx";
import type { DataTableColumn, DataTableState } from "./data-table-state.ts";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "./dialog.tsx";
import { DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "./dropdown.tsx";
import { Icon } from "./icon.tsx";
import { TableBody, TableCell, TableEmpty, TableFrame, TableHead, TableHeader, TableRow } from "./table.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/data-table.css";

export type {
  DataTableFilter,
  DataTableFilterValue,
  DataTableSearchValue,
  DataTableSort,
  DataTableView,
  DataTableViewState,
} from "@zerx-ui/core/data-table";
export { moveRows } from "@zerx-ui/core/data-table";
export * from "./data-table-state.ts";
export * from "./data-table-parts.tsx";

export interface DataTableRowMove<Row> {
  rows: Row[];
  rowIds: string[];
  target: Row;
  targetId: string;
  place: "before" | "after";
}

export type DataTableProps<Row> = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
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
  "aria-label"?: string;
};

/** 一页超过这么多行时分批挂载。 */
const BATCH = 30;

interface Pin {
  "data-pinned"?: "left" | "right";
  style?: JSX.CSSProperties;
}

/** 表体行共用的读取口:都是取值函数,行只在用到的地方订阅。 */
interface Rows<Row> {
  table: () => DataTableState<Row>;
  columns: Accessor<DataTableColumn<Row>[]>;
  pins: Accessor<Pin[]>;
  lines: Accessor<(DataTableLines | undefined)[]>;
  firstData: Accessor<number>;
  tree: Accessor<boolean>;
  focusable: Accessor<boolean>;
  movableRows: Accessor<boolean>;
  editable: Accessor<boolean>;
  actions: Accessor<DataTableColumn<Row>["actions"]>;
  menuRow: Accessor<string | null>;
  setMenuRow: (id: string | null) => void;
  hold: (cell: HTMLElement) => void;
  release: () => void;
  unfreeze: () => void;
  onCellEdit: DataTableProps<Row>["onCellEdit"];
}

/** 数据一换节点对象全部重建,按行对象和它在树里的位置比:没变的行什么都不重算。 */
function sameNode<Row>(a: DataTableNode<Row>, b: DataTableNode<Row>): boolean {
  return (
    a.row === b.row &&
    a.id === b.id &&
    a.depth === b.depth &&
    a.parentId === b.parentId &&
    a.position === b.position &&
    a.siblings === b.siblings &&
    a.children.length === b.children.length
  );
}

export function DataTable<Row>(props: DataTableProps<Row>): JSX.Element {
  const [local, rest] = splitProps(props, [
    "table",
    "size",
    "empty",
    "onRowClick",
    "rowHover",
    "resizeColumns",
    "reorderColumns",
    "cellAlign",
    "fill",
    "loading",
    "loadingRows",
    "onCellEdit",
    "onRowReorder",
    "onUndo",
    "onRedo",
    "aria-label",
    "class",
    "style",
    "ref",
    "onAnimationEnd",
  ]);
  const table = () => local.table;
  // 表头、单元格和量好的列宽按列 id 保留(与 React 的 key 一致):列定义换成新对象时只更新内容。
  const columnById = createMemo(() => new Map(table().visibleColumns.map((column) => [column.id, column])));
  const columns = createMemo(
    mapArray(
      () => table().visibleColumns.map((column) => column.id),
      (id) => {
        // 列刚被移除、它的节点还没清掉时,继续读最后一次的定义。
        let last: DataTableColumn<Row> | undefined;
        return mergeProps(() => (last = columnById().get(id) ?? last) as DataTableColumn<Row>);
      },
    ),
  );
  const has = (helper: DataTableColumn<Row>["helper"]) => columns().some((column) => column.helper === helper);
  const selectable = createMemo(() => has("select"));
  const movableRows = createMemo(() => has("handle") && local.onRowReorder !== undefined);
  const actions = createMemo(() => columns().find((column) => column.helper === "actions")?.actions);
  const tree = () => table().getSubRows !== undefined;
  const editable = () => local.onCellEdit !== undefined;
  const fill = () => local.fill ?? false;
  const loading = createMemo(() => local.loading ?? false);
  const focusable = createMemo(() => selectable() || local.onRowClick !== undefined || movableRows() || tree());
  const hover = () =>
    local.rowHover ??
    (focusable() || actions() !== undefined || has("handle") || (editable() && columns().some((column) => column.editable)));
  const align = () => {
    const cellAlign = local.cellAlign ?? "auto";
    if (cellAlign !== "auto") return cellAlign;
    return columns().some((column) => table().linesOf(column) === 2 || table().linesOf(column) === "wrap")
      ? "top"
      : "center";
  };
  const firstData = createMemo(() => columns().findIndex((column) => !column.helper));

  /* 编辑期间行序和所在页保持不变,只更新值。 */
  const [held, setHeld] = createSignal<string[] | null>(null);
  const [epoch, setEpoch] = createSignal(0);
  let releasing = 0;
  const rows = createMemo(() => {
    const ids = held();
    if (!ids) return table().rows;
    return ids.flatMap((id) => {
      const node = table().nodesById.get(id);
      return node ? [node] : [];
    });
  });
  let holding: HTMLElement | null = null;
  function hold(cell: HTMLElement): void {
    window.clearTimeout(releasing);
    // 焦点换到另一个单元格:上一次编辑已经结束,行先归位再按现在的顺序冻结。
    const moved = holding !== null && holding !== cell;
    holding = cell;
    batch(() => {
      setHeld((current) => (current && !moved ? current : table().rows.map((node) => node.id)));
      if (moved) setEpoch((value) => value + 1);
    });
  }
  function unfreeze(): void {
    window.clearTimeout(releasing);
    if (holding === null) return;
    holding = null;
    batch(() => {
      setHeld(null);
      setEpoch((value) => value + 1);
    });
  }
  function release(): void {
    window.clearTimeout(releasing);
    // 弹层关闭把焦点还给触发器需要一点时间。
    releasing = window.setTimeout(unfreeze, 60);
  }
  onCleanup(() => window.clearTimeout(releasing));

  /* 大页分批挂载:已在屏上的行总是渲染。 */
  const [limit, setLimit] = createSignal(BATCH);
  const page = createMemo(() => table().pageIndex);
  createComputed(on(page, () => setLimit(BATCH), { defer: true }));
  let mounted = new Set<string>();
  const rowCount = createMemo(() => rows().length);
  createEffect(() => {
    if (limit() >= rowCount()) return;
    const frame = requestAnimationFrame(() => setLimit((value) => value + BATCH));
    onCleanup(() => cancelAnimationFrame(frame));
  });
  const shown = createMemo(() => {
    const max = limit();
    const result = rows().filter((node, index) => index < max || mounted.has(node.id));
    mounted = new Set(result.map((node) => node.id));
    return result;
  });
  let root: HTMLDivElement | undefined;
  /** 占位高度按已挂载行的平均行高算;量到之前用默认行高。 */
  let rowHeight = 0;
  createEffect(() => {
    if (shown().length === rows().length) return;
    const elements = [...(root?.querySelectorAll<HTMLElement>("tbody > tr[data-row-id]") ?? [])];
    if (elements.length) rowHeight = elements.reduce((sum, row) => sum + row.offsetHeight, 0) / elements.length;
  });
  const shownById = createMemo(() => new Map(shown().map((node) => [node.id, node])));
  const shownIds = keepFocus(createMemo(() => shown().map((node) => node.id)));

  const [openColumn, setOpenColumn] = createSignal<string | null>(null);
  const [menuRow, setMenuRow] = createSignal<string | null>(null);
  const [columnDrag, setColumnDrag] = createSignal(false);
  const [dragSelect, setDragSelect] = createSignal(false);
  const [sortPrompt, setSortPrompt] = createSignal<{ move: DataTableRowMove<Row> | null } | null>(null);
  let follow: string | null = null;

  function moveOf(ids: string[], targetId: string, place: "before" | "after"): DataTableRowMove<Row> | null {
    const moved = ids.flatMap((id) => table().nodesById.get(id)?.row ?? []);
    const target = table().nodesById.get(targetId)?.row;
    return target === undefined || moved.length === 0 ? null : { rows: moved, rowIds: ids, target, targetId, place };
  }
  function commitMove(move: DataTableRowMove<Row> | null): void {
    if (!move) return;
    batch(() => {
      local.onRowReorder?.(move);
      setEpoch((value) => value + 1);
    });
  }

  const sizeKey = createMemo(() =>
    columns()
      .map((column) => `${column.id}:${table().linesOf(column) ?? ""}`)
      .join("|"),
  );
  let measured: { columns: string; key: string } | null = null;
  const measureKey = createMemo(() => {
    const size = sizeKey();
    const realKey = `${table().data.length}:${table().pageSize}:${local.size ?? ""}:${size}:${rows().some((node) => node.depth > 0)}:${editable()}`;
    if (!loading()) measured = { columns: size, key: realKey };
    // 加载期间列没变就沿用按真实行量过的宽度。
    return loading() && measured?.columns === size ? measured.key : `${realKey}:${loading()}`;
  });

  const sideOf = (column: DataTableColumn<Row>): Pin["data-pinned"] =>
    table().pinning.left.includes(column.id) ? "left" : table().pinning.right.includes(column.id) ? "right" : undefined;

  const behavior = createBehavior(dataTableBehavior, () => {
    // 行为在每次 `update` 里记下位置(换行顺序的过渡以它为起点):行一变就要调它。
    void shown();
    const texts = firstData();
    return {
      columns: columns().map((column) => ({
        id: column.id,
        helper: column.helper,
        pinned: sideOf(column),
        width: column.width,
        minWidth: column.minWidth,
        grow: column.grow,
        resizable: !column.helper && column.resizable !== false,
      })),
      resizeColumns: local.resizeColumns ?? false,
      reorderColumns: local.reorderColumns ?? false,
      sizing: table().columnSizing,
      onSizingChange: table().setColumnSizing,
      measureKey: measureKey(),
      treeTexts:
        tree() && texts >= 0
          ? () => {
              const column = untrack(columns)[texts] as DataTableColumn<Row>;
              return [...untrack(() => table().nodesById).values()].map((node) =>
                valueText(columnValue(column, node.row)),
              );
            }
          : undefined,
      flipKey: `${sizeKey()}:${String(table().expanded)}:${epoch()}`,
      fill: fill(),
      focusable: focusable(),
      selected: table().selection,
      openable: local.onRowClick !== undefined,
      movableRows: movableRows(),
      rowMenu: actions() !== undefined,
      onSelect: table().select,
      onSelectionReplace: table().replaceSelection,
      onSelectAll: () => selectable() && table().selectAll(),
      onDragSelect: setDragSelect,
      onOpen: (id: string) => {
        const node = table().nodesById.get(id);
        if (node) local.onRowClick?.(node.row);
      },
      onExpand: table().setExpanded,
      onMoveRows: (ids: string[], targetId: string, place: "before" | "after") => {
        const move = moveOf(ids, targetId, place);
        // 排序中不静默清排序,也不让手柄没反应。
        if (table().sorting.length) setSortPrompt({ move });
        else commitMove(move);
      },
      onMoveRowsBy: (id: string, delta: -1 | 1) => {
        if (table().sorting.length) {
          setSortPrompt({ move: null });
          return;
        }
        const ids = table().pageNodes.map((node) => node.id);
        const picked = ids.filter((each) => table().selection.has(each));
        const moving = picked.length ? picked : [id];
        const step = keyboardMove(ids, moving, delta);
        if (!step) return;
        follow = id;
        commitMove(moveOf(moving, step.target, step.place));
      },
      onMoveColumn: table().moveColumn,
      onColumnDrag: setColumnDrag,
      onUndo: local.onUndo,
      onRedo: local.onRedo,
    };
  });

  createEffect(() => {
    table().wiring.element = root ?? null;
  });
  createEffect(
    on(
      () => table().rows,
      () => {
        const id = follow;
        if (!id) return;
        follow = null;
        // 排在行为的 `update` 之后。
        queueMicrotask(() => {
          if (root) followRow(root, id);
        });
      },
      { defer: true },
    ),
  );

  const linesKey = createMemo(() =>
    columns()
      .map((column) => table().linesOf(column) ?? "")
      .join(),
  );
  const lines = createMemo(() => {
    linesKey();
    return columns().map((column) => untrack(() => table().linesOf(column)));
  });

  const [loaded, setLoaded] = createSignal(false);
  createComputed(on(loading, (value) => setLoaded(!value), { defer: true }));

  const allIds = createMemo(() => table().filtered.flatMap((node) => subtreeIds(node)));
  const selectedCount = createMemo(() => allIds().filter((id) => table().selection.has(id)).length);
  const selectedIndices = createMemo(() =>
    shown().flatMap((node, index) => (table().selection.has(node.id) ? [index] : [])),
  );
  const openIndex = () => columns().findIndex((column) => column.id === openColumn());

  const pins = createMemo(() =>
    columns().map((column, index): Pin => {
      const side = sideOf(column);
      return side
        ? {
            "data-pinned": side,
            style: { [side === "left" ? "inset-inline-start" : "inset-inline-end"]: `var(--zx-pin-${index}, 0px)` },
          }
        : {};
    }),
  );
  const selection = () => ({
    all: allIds().length > 0 && selectedCount() === allIds().length,
    some: selectedCount() > 0 && selectedCount() !== allIds().length,
    total: table().total,
  });

  const shared: Rows<Row> = {
    table,
    columns,
    pins,
    lines,
    firstData,
    tree,
    focusable,
    movableRows,
    editable,
    actions,
    menuRow,
    setMenuRow,
    hold,
    release,
    unfreeze,
    get onCellEdit() {
      return local.onCellEdit;
    },
  };
  const attrs = () => domAttrs(dataTableAttrs({ size: local.size, fill: fill(), align: align() }));

  return (
    <div
      {...rest}
      {...attrs()}
      class={cx("zx-data-table", local.class)}
      style={local.style}
      data-row-hover={hover() ? undefined : "off"}
      data-row-click={local.onRowClick ? "" : undefined}
      data-has-handle={has("handle") ? "" : undefined}
      data-loaded={loaded() ? "" : undefined}
      onAnimationEnd={(event) => {
        if (loaded() && event.animationName === "zx-data-table-appear") setLoaded(false);
      }}
      ref={mergeRefs((node: HTMLDivElement) => {
        root = node;
        behavior.ref(node);
      }, local.ref)}
    >
      <div data-part="viewport" data-zx-scroll>
        <TooltipGroup>
          <TableFrame
            size={local.size}
            selectedIndices={selectedIndices()}
            snapKey={String(table().expanded)}
            fastSelection={dragSelect()}
            openHead={openIndex() < 0 ? undefined : openIndex()}
            hideHeadHighlight={columnDrag()}
            marker={
              <>
                <Show when={selectable() && !table().pinning.left.includes("__select")}>
                  <span data-part="marker-box" />
                </Show>
                <Show when={movableRows() && !table().pinning.left.includes("__handle")}>
                  <span data-part="marker-grip">
                    <Icon glyph={grip} />
                  </span>
                </Show>
              </>
            }
            tableProps={{
              role: focusable() ? (tree() ? "treegrid" : "grid") : undefined,
              "aria-label": local["aria-label"],
              "aria-multiselectable": selectable() || undefined,
              "aria-rowcount": focusable() ? table().total + 1 : undefined,
              "aria-busy": loading() || undefined,
            }}
          >
            <colgroup>
              <For each={columns()}>{(column) => <col data-column={column.id} />}</For>
            </colgroup>
            <TableHeader>
              <TableRow keepRule={fill()} aria-rowindex={focusable() ? 1 : undefined}>
                <For each={columns()}>
                  {(column, index) => (
                    <HeadCell
                      table={table()}
                      column={column}
                      index={index()}
                      pin={pins()[index()] as Pin}
                      resizable={(local.resizeColumns ?? false) && !column.helper && column.resizable !== false}
                      movable={
                        (local.reorderColumns ?? false) && !column.helper && !table().pinning.right.includes(column.id)
                      }
                      open={openColumn() === column.id}
                      onOpenChange={(open) => setOpenColumn(open ? column.id : null)}
                      selection={selection()}
                    />
                  )}
                </For>
              </TableRow>
            </TableHeader>
            <TableBody>
              <Show
                when={!loading()}
                fallback={
                  <Index each={Array.from({ length: local.loadingRows ?? table().pageSize })}>
                    {(_, row) => (
                      <tr data-part="row" aria-hidden="true">
                        <For each={columns()}>
                          {(column, index) => (
                            <TableCell
                              data-column={column.id}
                              data-helper={column.helper}
                              {...(pins()[index()] as Pin)}
                            >
                              {column.helper === "select" ? (
                                <span data-part="skeleton" data-box="" />
                              ) : column.helper ? null : (
                                <span
                                  data-part="skeleton"
                                  style={{ "inline-size": `${dataTableSkeletonWidth(row, index())}%` }}
                                />
                              )}
                            </TableCell>
                          )}
                        </For>
                      </tr>
                    )}
                  </Index>
                }
              >
                <Show
                  when={rows().length > 0}
                  fallback={<EmptyBody table={table()} columns={columns().length} empty={local.empty} />}
                >
                  <For each={shownIds()}>
                    {(id, index) => {
                      const node = createMemo<DataTableNode<Row>>(
                        (previous) => shownById().get(id) ?? previous,
                        untrack(shownById).get(id) as DataTableNode<Row>,
                        { equals: sameNode },
                      );
                      return (
                        <BodyRow
                          rows={shared}
                          node={node()}
                          index={index()}
                          inGroup={(shown()[index() + 1]?.depth ?? 0) > 0}
                        />
                      );
                    }}
                  </For>
                  <Show when={shown().length < rows().length}>
                    <tr data-part="spacer" aria-hidden="true">
                      <td
                        colspan={columns().length}
                        style={{
                          height: `${(rows().length - shown().length) * (rowHeight || (local.size === "compact" ? 29 : 37))}px`,
                        }}
                      />
                    </tr>
                  </Show>
                </Show>
              </Show>
            </TableBody>
          </TableFrame>
        </TooltipGroup>
      </div>
      <div data-part="pin-overlay" data-side="start" aria-hidden="true" hidden>
        <div data-part="pin-inner" />
      </div>
      <div data-part="pin-overlay" data-side="end" aria-hidden="true" hidden>
        <div data-part="pin-inner" />
      </div>
      <div data-part="fade" data-side="start" aria-hidden="true" />
      <div data-part="fade" data-side="end" aria-hidden="true" />
      <Show when={fill()}>
        <div data-part="fade" data-side="bottom" aria-hidden="true" />
      </Show>
      <div data-part="drop-line" aria-hidden="true" />
      <div data-part="row-line" aria-hidden="true" />

      <Dialog open={sortPrompt() !== null} onOpenChange={(open) => !open && setSortPrompt(null)}>
        <DialogContent size="sm">
          <DialogHeader>
            <DialogTitle>Remove sorting?</DialogTitle>
            <DialogDescription>Rows can only be moved while the table isn’t sorted.</DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setSortPrompt(null)}>
              Cancel
            </Button>
            <Button
              onClick={() => {
                const prompt = sortPrompt();
                batch(() => {
                  table().setSorting([]);
                  commitMove(prompt?.move ?? null);
                  setSortPrompt(null);
                  setEpoch((value) => value + 1);
                });
              }}
            >
              Remove sorting
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function EmptyBody<Row>(props: {
  table: DataTableState<Row>;
  columns: number;
  empty: DataTableProps<Row>["empty"];
}): JSX.Element {
  const filtered = () => props.table.columnFilters.length;
  const clear = () => filtered() > 0 && !props.empty?.description && !props.empty?.action;
  return (
    <TableEmpty
      columns={props.columns}
      title={props.empty?.title ?? "No results"}
      description={clear() ? "Remove a filter to see more." : props.empty?.description}
      rows={Math.max(1, Math.min(props.table.pageSize, props.table.totalUnfiltered))}
      action={
        clear() ? (
          <Button variant="ghost" size="compact" onClick={() => props.table.setColumnFilters([])}>
            {filtered() === 1 ? "Clear filter" : "Clear filters"}
          </Button>
        ) : props.empty?.action ? (
          <Button variant="tertiary" size="compact" onClick={() => props.empty?.action?.onSelect()}>
            {props.empty.action.label}
          </Button>
        ) : undefined
      }
    />
  );
}

function HeadCell<Row>(props: {
  table: DataTableState<Row>;
  column: DataTableColumn<Row>;
  index: number;
  pin: Pin;
  resizable: boolean;
  movable: boolean;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  selection: { all: boolean; some: boolean; total: number };
}): JSX.Element {
  const column = untrack(() => props.column);
  if (column.helper) {
    return (
      <TableHead data-column={column.id} data-helper={column.helper} {...props.pin}>
        <Show when={column.helper === "select"}>
          <span data-part="line-box">
            <Tooltip content={`${props.selection.all ? "Unselect" : "Select"} all ${props.selection.total}`} hoverable={false}>
              <Checkbox
                checked={props.selection.all}
                indeterminate={props.selection.some}
                onCheckedChange={() => (props.selection.all ? props.table.clearSelection() : props.table.selectAll())}
                ariaLabel="Select all rows"
              />
            </Tooltip>
          </span>
        </Show>
      </TableHead>
    );
  }

  const label = columnLabel(column);
  const sort = createMemo(() => props.table.sorting.find((each) => each.id === column.id));
  const direction = () => (sort() ? (sort()?.desc ? "desc" : "asc") : undefined);
  const sortable = column.sortable !== false;
  const filterable = () => column.filterable !== false && props.table.wiring.chipRows > 0;
  // 左右移动只在看得见、可移动的数据列之间数。
  const data = createMemo(() =>
    props.table.visibleColumns.filter((each) => !each.helper && !props.table.pinning.right.includes(each.id)),
  );
  const position = () => data().findIndex((each) => each.id === column.id);
  const pinnable = () =>
    props.table.pinningEnabled && column.pinnable !== false && !props.table.pinning.right.includes(column.id);
  const hoverable = createMemo(() => props.movable || sortable || filterable() || pinnable());
  const isLastFrozen = () =>
    props.table.pinning.left.filter((id) => data().some((each) => each.id === id)).at(-1) === column.id;

  function multiSort(event: MouseEvent | KeyboardEvent): void {
    if (!event.shiftKey || !sortable) return;
    event.preventDefault();
    event.stopPropagation();
    props.table.setSorting(cycleSort(props.table.sorting, column.id));
  }

  const Content = () => {
    const icon = children(() => column.icon);
    return (
      <>
        <Show when={icon() !== undefined}>
          <span data-part="head-icon" aria-hidden="true">
            {icon()}
          </span>
        </Show>
        <span data-part="head-label">{column.header ?? label}</span>
        <Show when={sortable}>
          <span data-part="sort" data-direction={direction()} aria-hidden="true">
            <Icon glyph={arrowUp} />
          </span>
        </Show>
      </>
    );
  };

  return (
    <TableHead
      data-column={column.id}
      {...props.pin}
      hoverIndex={hoverable() ? props.index : undefined}
      align={column.align}
      data-hoverable={hoverable() ? "" : undefined}
      data-movable={props.movable ? "" : undefined}
      data-reorder-id={props.movable ? column.id : undefined}
      data-sorted={sort() ? "" : undefined}
      data-popup-open={props.open ? "" : undefined}
      aria-sort={sort() ? (sort()?.desc ? "descending" : "ascending") : undefined}
      // 捕获阶段:Shift 点按与 Shift+Enter 是多列排序,不让菜单触发器收到。
      ref={(node: HTMLTableCellElement) => {
        node.addEventListener("pointerdown", (event) => event.shiftKey && sortable && event.stopPropagation(), true);
        node.addEventListener("click", multiSort, true);
        node.addEventListener("keydown", (event) => event.key === "Enter" && multiSort(event), true);
      }}
      // 整格都能点。
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          event.currentTarget.querySelector<HTMLButtonElement>("button[data-part='head-content']")?.click();
        }
      }}
    >
      <Show
        when={hoverable()}
        fallback={
          <span data-part="head-content">
            <Content />
          </span>
        }
      >
        <DropdownMenu open={props.open} onOpenChange={props.onOpenChange}>
          <DropdownTrigger>
            <button type="button" data-part="head-content" aria-haspopup="menu" aria-expanded={props.open}>
              <Content />
            </button>
          </DropdownTrigger>
          <DropdownContent width={208} align="start" sideOffset={2}>
            <Show when={sortable}>
              <MenuItem
                value="asc"
                label="Sort ascending"
                icon={<Icon glyph={arrowUp} />}
                onSelect={() => props.table.setSorting([{ id: column.id, desc: false }])}
              />
              <MenuItem
                value="desc"
                label="Sort descending"
                icon={<Icon glyph={arrowDown} />}
                onSelect={() => props.table.setSorting([{ id: column.id, desc: true }])}
              />
              <Show when={sort()}>
                <MenuItem
                  value="clear"
                  label="Clear sort"
                  icon={<Icon glyph={close} />}
                  // 这一项会随之消失:等点击事件走完,菜单才收得到它、关得上。
                  onSelect={() =>
                    queueMicrotask(() =>
                      props.table.setSorting(props.table.sorting.filter((each) => each.id !== column.id)),
                    )
                  }
                />
              </Show>
            </Show>
            <Show when={filterable()}>
              <MenuItem
                value="filter"
                label="Filter"
                icon={<Icon glyph={filter} />}
                onSelect={() => {
                  if (props.table.columnFilters.some((each) => each.id === column.id)) {
                    batch(() => {
                      props.table.setFiltersHidden(false);
                      props.table.wiring.requestFilter(column.id);
                    });
                  } else props.table.addFilter(column.id);
                }}
              />
            </Show>
            <Show when={props.movable}>
              <MenuItem
                value="left"
                label="Move left"
                icon={<Icon glyph={arrowLeft} />}
                shortcut="alt+arrowleft"
                disabled={position() <= 0}
                onSelect={() => props.table.moveColumn(column.id, data()[position() - 1]?.id ?? null)}
              />
              <MenuItem
                value="right"
                label="Move right"
                icon={<Icon glyph={arrowRight} />}
                shortcut="alt+arrowright"
                disabled={position() >= data().length - 1}
                onSelect={() => props.table.moveColumn(column.id, data()[position() + 2]?.id ?? null)}
              />
            </Show>
            <Show when={pinnable()}>
              <MenuItem
                value="freeze"
                label={isLastFrozen() ? "Unfreeze columns" : "Freeze up to here"}
                icon={<Icon glyph={sidebar} />}
                onSelect={() => {
                  const visible = props.table.visibleColumns;
                  const end = visible.findIndex((each) => each.id === column.id);
                  const left = isLastFrozen()
                    ? visible.filter((each) => each.helper === "handle" || each.helper === "select")
                    : visible.slice(0, end + 1);
                  props.table.setColumnPinning({
                    left: left.map((each) => each.id),
                    right: props.table.pinning.right,
                  });
                }}
              />
            </Show>
          </DropdownContent>
        </DropdownMenu>
      </Show>
      <Show when={props.resizable}>
        <div
          data-part="resizer"
          data-column={column.id}
          role="separator"
          tabindex={0}
          aria-orientation="vertical"
          aria-label={`Resize ${label}`}
          aria-valuenow={Math.round(props.table.columnSizing[column.id] ?? column.width ?? 0) || undefined}
          aria-valuemin={64}
          onClick={(event) => event.stopPropagation()}
        />
      </Show>
    </TableHead>
  );
}

interface BodyRowProps<Row> {
  rows: Rows<Row>;
  node: DataTableNode<Row>;
  index: number;
  /** 下一行还是子行。 */
  inGroup: boolean;
}

function BodyRow<Row>(props: BodyRowProps<Row>): JSX.Element {
  const rows = untrack(() => props.rows);
  const id = untrack(() => props.node.id);
  const table = rows.table;
  const expandable = () => props.node.children.length > 0;
  const selectable = () => rows.columns().some((column) => column.helper === "select");
  const selected = createMemo(() => table().selection.has(id));
  const partial = createMemo(() => {
    if (selected() || !expandable()) return false;
    const node = table().nodesById.get(id);
    return node !== undefined && subtreeIds(node).some((each) => table().selection.has(each));
  });
  const expanded = createMemo(() => {
    const open = table().expanded;
    return expandable() && (open === true || open.includes(id));
  });
  const guide = () => (expanded() ? "start" : props.node.depth > 0 ? (props.inGroup ? "line" : "end") : undefined);
  const onMenuOpen = (open: boolean) => rows.setMenuRow(open ? id : null);
  const menu = () => (
    <For each={rows.actions()?.(props.node.row)}>
      {(action) => (
        <MenuItem
          value={action.label}
          label={action.label}
          icon={action.icon}
          destructive={action.destructive}
          disabled={action.disabled}
          onSelect={action.onSelect}
        />
      )}
    </For>
  );

  const cell = (column: DataTableColumn<Row>, at: Accessor<number>): JSX.Element => {
    const pin = () => rows.pins()[at()] as Pin;
    if (column.helper === "select") {
      return (
        <TableCell data-column={column.id} data-helper="select" {...pin()}>
          <span data-part="line-box">
            <Tooltip content={selected() ? "Unselect" : "Select"} shortcut="x" hoverable={false}>
              <Checkbox
                checked={selected()}
                indeterminate={partial()}
                onCheckedChange={() => {}}
                tabindex={-1}
                ariaLabel="Select row"
              />
            </Tooltip>
          </span>
        </TableCell>
      );
    }
    if (column.helper === "handle") {
      return (
        <TableCell data-column={column.id} data-helper="handle" {...pin()}>
          <Show when={rows.movableRows() && props.node.depth === 0}>
            <Tooltip content="Drag to move" shortcut="alt+arrowup+arrowdown" hoverable={false}>
              <button
                type="button"
                data-part="handle"
                tabindex={-1}
                aria-label="Drag to move row"
                aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
              >
                <Icon glyph={grip} />
              </button>
            </Tooltip>
          </Show>
        </TableCell>
      );
    }
    if (column.helper === "actions") {
      return (
        <TableCell data-column={column.id} data-helper="actions" {...pin()}>
          <span data-part="line-box">
            <DropdownMenu onOpenChange={onMenuOpen}>
              <DropdownTrigger>
                <Button variant="ghost" size="icon" data-part="row-actions" aria-label={column.label ?? "Row actions"}>
                  <Icon glyph={dots} />
                </Button>
              </DropdownTrigger>
              <DropdownContent width={224} align="end">
                {menu()}
              </DropdownContent>
            </DropdownMenu>
          </span>
        </TableCell>
      );
    }
    const cellLines = () => rows.lines()[at()];
    const editing = createMemo(() => column.editable === true && rows.editable());
    const Content = () => (
      <Show
        when={editing()}
        fallback={
          <div data-part="cell-content" data-lines={cellLines()}>
            <CellDisplay column={column} row={props.node.row} lines={cellLines()} />
          </div>
        }
      >
        <CellEditor
          column={column}
          row={props.node.row}
          lines={cellLines()}
          onChange={(value) => rows.onCellEdit?.({ rowId: id, row: props.node.row, columnId: column.id, value })}
        />
      </Show>
    );
    return (
      <TableCell
        data-column={column.id}
        {...pin()}
        align={column.align}
        data-numeric={column.type === "number" || column.type === "date" ? "" : undefined}
        data-editable={editing() ? "" : undefined}
        data-editor={editing() ? (column.type ?? "text") : undefined}
        data-guide={rows.tree() && at() === rows.firstData() ? guide() : undefined}
        // 弹层里的焦点事件也经 Portal 冒泡到这里。
        onFocusIn={(event) => {
          if (!editing()) return;
          // 只有编辑器冻结行序:展开按钮和链接拿到焦点时立刻放开,子行当场出现。
          if ((event.target as Element).closest("[data-part='expander'], [data-part='link']")) rows.unfreeze();
          else rows.hold(event.currentTarget);
        }}
        onFocusOut={() => editing() && rows.release()}
      >
        <Show when={rows.tree() && at() === rows.firstData()} fallback={<Content />}>
          <div data-part="tree">
            <span data-part="expander-slot">
              <Show when={expandable()}>
                <Tooltip content={`${expanded() ? "Collapse" : "Expand"} ${props.node.children.length}`} hoverable={false}>
                  <button
                    type="button"
                    data-part="expander"
                    tabindex={-1}
                    aria-expanded={expanded()}
                    aria-label={`${expanded() ? "Collapse" : "Expand"} ${props.node.children.length} ${props.node.children.length === 1 ? "sub-row" : "sub-rows"}`}
                    onClick={() => table().setExpanded(id, !expanded())}
                  >
                    <Icon glyph={chevronRight} />
                  </button>
                </Tooltip>
              </Show>
            </span>
            <Content />
          </div>
        </Show>
      </TableCell>
    );
  };

  const element = (trigger?: SlotProps) => (
    <TableRow
      {...(trigger as JSX.HTMLAttributes<HTMLTableRowElement>)}
      index={props.index}
      data-row-id={id}
      data-depth={props.node.depth}
      data-parent-id={props.node.parentId}
      data-selectable={selectable() ? "" : undefined}
      data-expandable={expandable() ? "" : undefined}
      data-expanded={expanded() ? "" : undefined}
      data-menu-open={rows.menuRow() === id ? "" : undefined}
      data-group-inner={props.inGroup ? "" : undefined}
      aria-selected={rows.focusable() && selectable() ? selected() : undefined}
      aria-level={rows.tree() && rows.focusable() ? props.node.depth + 1 : undefined}
      aria-expanded={rows.focusable() && expandable() ? expanded() : undefined}
      aria-posinset={rows.tree() && rows.focusable() ? props.node.position : undefined}
      aria-setsize={rows.tree() && rows.focusable() ? props.node.siblings : undefined}
      aria-rowindex={rows.focusable() ? table().pageIndex * table().pageSize + props.index + 2 : undefined}
    >
      <For each={rows.columns()}>{cell}</For>
    </TableRow>
  );

  return (
    <Show when={rows.actions()} fallback={element()}>
      <ContextMenu onOpenChange={onMenuOpen}>
        <ContextMenuTrigger asChild={element} />
        <ContextMenuContent width={224}>{menu()}</ContextMenuContent>
      </ContextMenu>
    </Show>
  );
}
