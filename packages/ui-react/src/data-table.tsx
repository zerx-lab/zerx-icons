import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/data-table.css";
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
import { arrowDown, arrowLeft, arrowRight, arrowUp, chevronRight, close, dots, filter, grip, sidebar } from "@zerx-ui/core/glyphs";
import {
  startTransition,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ComponentPropsWithRef,
  type CSSProperties,
  type MouseEvent,
  type ReactNode,
  memo,
  useMemo,
  type RefObject,
} from "react";
import { useBehavior, useMergedRefs } from "./adapter.ts";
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

export interface DataTableProps<Row> extends Omit<ComponentPropsWithRef<"div">, "children"> {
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
}

/** 一页超过这么多行时分批挂载。 */
const BATCH = 30;

export function DataTable<Row>({
  table,
  size,
  empty,
  onRowClick,
  rowHover,
  resizeColumns = false,
  reorderColumns = false,
  cellAlign = "auto",
  fill = false,
  loading = false,
  loadingRows,
  onCellEdit,
  onRowReorder,
  onUndo,
  onRedo,
  "aria-label": label,
  className,
  style,
  ref,
  ...props
}: DataTableProps<Row>): ReactNode {
  const columns = table.visibleColumns;
  const has = (helper: DataTableColumn<Row>["helper"]) => columns.some((column) => column.helper === helper);
  const selectable = has("select");
  const movableRows = has("handle") && onRowReorder !== undefined;
  const actions = columns.find((column) => column.helper === "actions")?.actions;
  const tree = table.getSubRows !== undefined;
  const editable = onCellEdit !== undefined && columns.some((column) => column.editable);
  const focusable = selectable || onRowClick !== undefined || movableRows || tree;
  const hover = rowHover ?? (focusable || actions !== undefined || has("handle") || editable);
  const align =
    cellAlign === "auto"
      ? columns.some((column) => table.linesOf(column) === 2 || table.linesOf(column) === "wrap")
        ? "top"
        : "center"
      : cellAlign;
  const firstData = columns.findIndex((column) => !column.helper);

  /* 编辑期间行序和所在页保持不变,只更新值。 */
  const [held, setHeld] = useState<string[] | null>(null);
  const [epoch, setEpoch] = useState(0);
  const releasing = useRef(0);
  const rows = held
    ? held.flatMap((id) => {
        const node = table.nodesById.get(id);
        return node ? [node] : [];
      })
    : table.rows;
  const holding = useRef<HTMLElement | null>(null);
  function hold(cell: HTMLElement): void {
    window.clearTimeout(releasing.current);
    // 焦点换到另一个单元格:上一次编辑已经结束,行先归位再按现在的顺序冻结。
    const moved = holding.current !== null && holding.current !== cell;
    holding.current = cell;
    setHeld((current) => (current && !moved ? current : table.rows.map((node) => node.id)));
    if (moved) setEpoch((value) => value + 1);
  }
  function unfreeze(): void {
    window.clearTimeout(releasing.current);
    if (holding.current === null) return;
    holding.current = null;
    setHeld(null);
    setEpoch((value) => value + 1);
  }
  function release(): void {
    window.clearTimeout(releasing.current);
    // 弹层关闭把焦点还给触发器需要一点时间。
    releasing.current = window.setTimeout(unfreeze, 60);
  }
  useEffect(() => () => window.clearTimeout(releasing.current), []);

  /* 大页分批挂载:已在屏上的行总是渲染。 */
  const [limit, setLimit] = useState(BATCH);
  const [limitPage, setLimitPage] = useState(table.pageIndex);
  if (limitPage !== table.pageIndex) {
    setLimitPage(table.pageIndex);
    setLimit(BATCH);
  }
  const mounted = useRef(new Set<string>());
  /** 占位高度按已挂载行的平均行高算;量到之前用默认行高。 */
  const rowHeight = useRef(0);
  useEffect(() => {
    if (limit >= rows.length) return;
    const id = requestAnimationFrame(() => startTransition(() => setLimit((value) => value + BATCH)));
    return () => cancelAnimationFrame(id);
  }, [limit, rows.length]);
  const shown = rows.filter((node, index) => index < limit || mounted.current.has(node.id));
  useLayoutEffect(() => {
    mounted.current = new Set(shown.map((node) => node.id));
    if (shown.length === rows.length) return;
    const elements = [...(root.current?.querySelectorAll<HTMLElement>("tbody > tr[data-row-id]") ?? [])];
    if (elements.length) {
      rowHeight.current = elements.reduce((sum, row) => sum + row.offsetHeight, 0) / elements.length;
    }
  });

  const [openColumn, setOpenColumn] = useState<string | null>(null);
  const [menuRow, setMenuRow] = useState<string | null>(null);
  const [columnDrag, setColumnDrag] = useState(false);
  const [dragSelect, setDragSelect] = useState(false);
  const [sortPrompt, setSortPrompt] = useState<{ move: DataTableRowMove<Row> | null } | null>(null);
  const follow = useRef<string | null>(null);
  const root = useRef<HTMLDivElement>(null);

  function moveOf(ids: string[], targetId: string, place: "before" | "after"): DataTableRowMove<Row> | null {
    const moved = ids.flatMap((id) => table.nodesById.get(id)?.row ?? []);
    const target = table.nodesById.get(targetId)?.row;
    return target === undefined || moved.length === 0 ? null : { rows: moved, rowIds: ids, target, targetId, place };
  }
  function commitMove(move: DataTableRowMove<Row> | null): void {
    if (!move) return;
    onRowReorder?.(move);
    setEpoch((value) => value + 1);
  }

  const sizeKey = columns.map((column) => `${column.id}:${table.linesOf(column) ?? ""}`).join("|");
  const realKey = `${table.data.length}:${table.pageSize}:${size ?? ""}:${sizeKey}:${rows.some((node) => node.depth > 0)}:${editable}`;
  const measured = useRef<{ columns: string; key: string } | null>(null);
  if (!loading) measured.current = { columns: sizeKey, key: realKey };
  // 加载期间列没变就沿用按真实行量过的宽度。
  const measureKey =
    loading && measured.current?.columns === sizeKey ? measured.current.key : `${realKey}:${loading}`;

  const [behaviorRef] = useBehavior(dataTableBehavior, {
    columns: columns.map((column) => ({
      id: column.id,
      helper: column.helper,
      pinned: table.pinning.left.includes(column.id)
        ? ("left" as const)
        : table.pinning.right.includes(column.id)
          ? ("right" as const)
          : undefined,
      width: column.width,
      minWidth: column.minWidth,
      grow: column.grow,
      resizable: !column.helper && column.resizable !== false,
    })),
    resizeColumns,
    reorderColumns,
    sizing: table.columnSizing,
    onSizingChange: table.setColumnSizing,
    measureKey,
    treeTexts:
      tree && firstData >= 0
        ? () => {
            const column = columns[firstData] as DataTableColumn<Row>;
            return [...table.nodesById.values()].map((node) => valueText(columnValue(column, node.row)));
          }
        : undefined,
    flipKey: `${sizeKey}:${String(table.expanded)}:${epoch}`,
    fill,
    focusable,
    selected: table.selection,
    openable: onRowClick !== undefined,
    movableRows,
    rowMenu: actions !== undefined,
    onSelect: table.select,
    onSelectionReplace: table.replaceSelection,
    onSelectAll: () => selectable && table.selectAll(),
    onDragSelect: setDragSelect,
    onOpen: (id) => {
      const node = table.nodesById.get(id);
      if (node) onRowClick?.(node.row);
    },
    onExpand: table.setExpanded,
    onMoveRows: (ids, targetId, place) => {
      const move = moveOf(ids, targetId, place);
      // 排序中不静默清排序,也不让手柄没反应。
      if (table.sorting.length) setSortPrompt({ move });
      else commitMove(move);
    },
    onMoveRowsBy: (id, delta) => {
      if (table.sorting.length) {
        setSortPrompt({ move: null });
        return;
      }
      const ids = table.pageNodes.map((node) => node.id);
      const picked = ids.filter((each) => table.selection.has(each));
      const moving = picked.length ? picked : [id];
      const step = keyboardMove(ids, moving, delta);
      if (!step) return;
      follow.current = id;
      commitMove(moveOf(moving, step.target, step.place));
    },
    onMoveColumn: table.moveColumn,
    onColumnDrag: setColumnDrag,
    onUndo,
    onRedo,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(root, behaviorRef, ref);

  useLayoutEffect(() => {
    table.wiring.element = root.current;
  });
  useLayoutEffect(() => {
    const id = follow.current;
    if (!id || !root.current) return;
    follow.current = null;
    followRow(root.current, id);
  }, [table.rows]);

  /* 行是记忆化的:回调经这个 ref 取最新值,传给行的只有决定它画面的数据。 */
  const live = useRef<LiveRow<Row>>(null as unknown as LiveRow<Row>);
  useLayoutEffect(() => {
    live.current = { table, onCellEdit, hold, release, unfreeze };
  });
  const sideOf = (column: DataTableColumn<Row>) =>
    table.pinning.left.includes(column.id) ? "left" : table.pinning.right.includes(column.id) ? "right" : "";
  const linesKey = columns.map((column) => table.linesOf(column) ?? "").join();
  const lines = useMemo(() => columns.map((column) => table.linesOf(column)), [columns, linesKey]);

  const [loaded, setLoaded] = useState(false);
  const [wasLoading, setWasLoading] = useState(loading);
  if (loading !== wasLoading) {
    setWasLoading(loading);
    setLoaded(!loading);
  }

  const allIds = table.filtered.flatMap((node) => subtreeIds(node));
  const selectedCount = allIds.filter((id) => table.selection.has(id)).length;
  const allSelected = allIds.length > 0 && selectedCount === allIds.length;
  const selectedIndices = shown.flatMap((node, index) => (table.selection.has(node.id) ? [index] : []));
  const openIndex = columns.findIndex((column) => column.id === openColumn);

  const pinOf = (column: DataTableColumn<Row>, index: number) => {
    const side = table.pinning.left.includes(column.id) ? "left" : table.pinning.right.includes(column.id) ? "right" : null;
    return side
      ? {
          "data-pinned": side,
          style: {
            [side === "left" ? "insetInlineStart" : "insetInlineEnd"]: `var(--zx-pin-${index}, 0px)`,
          } as CSSProperties,
        }
      : {};
  };

  const pinKey = columns.map(sideOf).join();
  const pins = useMemo(() => columns.map(pinOf), [columns, pinKey]);

  return (
    <div
      {...props}
      {...dataTableAttrs({ size, fill, align })}
      className={cx("zx-data-table", className)}
      style={style}
      data-row-hover={hover ? undefined : "off"}
      data-row-click={onRowClick ? "" : undefined}
      data-has-handle={has("handle") ? "" : undefined}
      data-loaded={loaded ? "" : undefined}
      onAnimationEnd={(event) => {
        if (loaded && event.animationName === "zx-data-table-appear") setLoaded(false);
      }}
      ref={rootRef}
    >
      <div data-part="viewport" data-zx-scroll>
        <TooltipGroup>
          <TableFrame
            size={size}
            selectedIndices={selectedIndices}
            snapKey={String(table.expanded)}
            fastSelection={dragSelect}
            openHead={openIndex < 0 ? undefined : openIndex}
            hideHeadHighlight={columnDrag}
            marker={
              <>
                {has("select") && table.pinning.left.includes("__select") === false && <span data-part="marker-box" />}
                {movableRows && !table.pinning.left.includes("__handle") && (
                  <span data-part="marker-grip">
                    <Icon glyph={grip} />
                  </span>
                )}
              </>
            }
            tableProps={{
              role: focusable ? (tree ? "treegrid" : "grid") : undefined,
              "aria-label": label,
              "aria-multiselectable": selectable || undefined,
              "aria-rowcount": focusable ? table.total + 1 : undefined,
              "aria-busy": loading || undefined,
            }}
          >
            <colgroup>
              {columns.map((column) => (
                <col key={column.id} data-column={column.id} />
              ))}
            </colgroup>
            <TableHeader>
              <TableRow keepRule={fill} aria-rowindex={focusable ? 1 : undefined}>
                {columns.map((column, index) => (
                  <HeadCell
                    key={column.id}
                    table={table}
                    column={column}
                    index={index}
                    pin={pinOf(column, index)}
                    resizable={resizeColumns && !column.helper && column.resizable !== false}
                    movable={reorderColumns && !column.helper && !table.pinning.right.includes(column.id)}
                    open={openColumn === column.id}
                    onOpenChange={(open) => setOpenColumn(open ? column.id : null)}
                    selection={{ all: allSelected, some: selectedCount > 0 && !allSelected, total: table.total }}
                  />
                ))}
              </TableRow>
            </TableHeader>
            <TableBody>
              {loading ? (
                Array.from({ length: loadingRows ?? table.pageSize }, (_, row) => (
                  <tr key={row} data-part="row" aria-hidden="true">
                    {columns.map((column, index) => (
                      <TableCell key={column.id} data-column={column.id} data-helper={column.helper} {...pinOf(column, index)}>
                        {column.helper === "select" ? (
                          <span data-part="skeleton" data-box="" />
                        ) : column.helper ? null : (
                          <span data-part="skeleton" style={{ inlineSize: `${dataTableSkeletonWidth(row, index)}%` }} />
                        )}
                      </TableCell>
                    ))}
                  </tr>
                ))
              ) : rows.length === 0 ? (
                <EmptyBody table={table} columns={columns.length} empty={empty} />
              ) : (
                <>
                  {shown.map((node, index) => (
                    <MemoBodyRow
                      key={node.id}
                      live={live}
                      node={node}
                      index={index}
                      inGroup={(shown[index + 1]?.depth ?? 0) > 0}
                      selected={table.selection.has(node.id)}
                      partial={
                        !table.selection.has(node.id) &&
                        node.children.length > 0 &&
                        subtreeIds(node).some((each) => table.selection.has(each))
                      }
                      expanded={node.children.length > 0 && (table.expanded === true || table.expanded.includes(node.id))}
                      rowIndex={table.pageIndex * table.pageSize + index + 2}
                      columns={columns}
                      pins={pins}
                      lines={lines}
                      firstData={firstData}
                      tree={tree}
                      focusable={focusable}
                      movableRows={movableRows}
                      editable={onCellEdit !== undefined}
                      actions={actions}
                      menuOpen={menuRow === node.id}
                      setMenuRow={setMenuRow}
                    />
                  ))}
                  {shown.length < rows.length && (
                    <tr data-part="spacer" aria-hidden="true">
                      <td
                        colSpan={columns.length}
                        style={{ height: (rows.length - shown.length) * (rowHeight.current || (size === "compact" ? 29 : 37)) }}
                      />
                    </tr>
                  )}
                </>
              )}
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
      {fill && <div data-part="fade" data-side="bottom" aria-hidden="true" />}
      <div data-part="drop-line" aria-hidden="true" />
      <div data-part="row-line" aria-hidden="true" />

      <Dialog open={sortPrompt !== null} onOpenChange={(open) => !open && setSortPrompt(null)}>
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
                table.setSorting([]);
                commitMove(sortPrompt?.move ?? null);
                setSortPrompt(null);
                setEpoch((value) => value + 1);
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

const MemoBodyRow = memo(BodyRow, sameRow) as typeof BodyRow;

function EmptyBody<Row>({
  table,
  columns,
  empty = {},
}: {
  table: DataTableState<Row>;
  columns: number;
  empty: DataTableProps<Row>["empty"];
}): ReactNode {
  const filtered = table.columnFilters.length;
  const clear = filtered > 0 && !empty.description && !empty.action;
  const action = empty.action;
  return (
    <TableEmpty
      columns={columns}
      title={empty.title ?? "No results"}
      description={clear ? "Remove a filter to see more." : empty.description}
      rows={Math.max(1, Math.min(table.pageSize, table.totalUnfiltered))}
      action={
        clear ? (
          <Button variant="ghost" size="compact" onClick={() => table.setColumnFilters([])}>
            {filtered === 1 ? "Clear filter" : "Clear filters"}
          </Button>
        ) : action ? (
          <Button variant="tertiary" size="compact" onClick={action.onSelect}>
            {action.label}
          </Button>
        ) : undefined
      }
    />
  );
}

interface Pin {
  "data-pinned"?: string;
  style?: CSSProperties;
}

function HeadCell<Row>({
  table,
  column,
  index,
  pin,
  resizable,
  movable,
  open,
  onOpenChange,
  selection,
}: {
  table: DataTableState<Row>;
  column: DataTableColumn<Row>;
  index: number;
  pin: Pin;
  resizable: boolean;
  movable: boolean;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  selection: { all: boolean; some: boolean; total: number };
}): ReactNode {
  const label = columnLabel(column);
  const sort = table.sorting.find((each) => each.id === column.id);
  const direction = sort ? (sort.desc ? "desc" : "asc") : undefined;
  const sortable = !column.helper && column.sortable !== false;
  const filterable = !column.helper && column.filterable !== false && table.wiring.chipRows > 0;
  // 左右移动只在看得见、可移动的数据列之间数。
  const data = table.visibleColumns.filter((each) => !each.helper && !table.pinning.right.includes(each.id));
  const position = data.findIndex((each) => each.id === column.id);
  const pinnable =
    table.pinningEnabled && !column.helper && column.pinnable !== false && !table.pinning.right.includes(column.id);
  const hoverable = !column.helper && (movable || sortable || filterable || pinnable);

  if (column.helper) {
    return (
      <TableHead data-column={column.id} data-helper={column.helper} {...pin}>
        {column.helper === "select" && (
          <span data-part="line-box">
            <Tooltip content={`${selection.all ? "Unselect" : "Select"} all ${selection.total}`} hoverable={false}>
              <Checkbox
                checked={selection.all}
                indeterminate={selection.some}
                onCheckedChange={() => (selection.all ? table.clearSelection() : table.selectAll())}
                ariaLabel="Select all rows"
              />
            </Tooltip>
          </span>
        )}
      </TableHead>
    );
  }

  function multiSort(event: { shiftKey: boolean; preventDefault: () => void; stopPropagation: () => void }): void {
    if (!event.shiftKey || !sortable) return;
    event.preventDefault();
    event.stopPropagation();
    table.setSorting(cycleSort(table.sorting, column.id));
  }

  const content = (
    <>
      {column.icon !== undefined && (
        <span data-part="head-icon" aria-hidden="true">
          {column.icon}
        </span>
      )}
      <span data-part="head-label">{column.header ?? label}</span>
      {sortable && (
        <span data-part="sort" data-direction={direction} aria-hidden="true">
          <Icon glyph={arrowUp} />
        </span>
      )}
    </>
  );

  const frozen = table.pinning.left.filter((id) => data.some((each) => each.id === id));
  const isLastFrozen = frozen.at(-1) === column.id;

  return (
    <TableHead
      data-column={column.id}
      {...pin}
      hoverIndex={hoverable ? index : undefined}
      align={column.align}
      data-hoverable={hoverable ? "" : undefined}
      data-movable={movable ? "" : undefined}
      data-reorder-id={movable ? column.id : undefined}
      data-sorted={sort ? "" : undefined}
      data-popup-open={open ? "" : undefined}
      aria-sort={sort ? (sort.desc ? "descending" : "ascending") : undefined}
      onPointerDownCapture={(event) => {
        if (event.shiftKey && sortable) event.stopPropagation();
      }}
      onClickCapture={multiSort}
      onKeyDownCapture={(event) => {
        if (event.key === "Enter") multiSort(event);
      }}
      // 整格都能点。
      onClick={(event: MouseEvent<HTMLTableCellElement>) => {
        if (event.target === event.currentTarget) {
          event.currentTarget.querySelector<HTMLButtonElement>("button[data-part='head-content']")?.click();
        }
      }}
    >
      {hoverable ? (
        <DropdownMenu open={open} onOpenChange={onOpenChange}>
          <DropdownTrigger>
            <button type="button" data-part="head-content" aria-haspopup="menu" aria-expanded={open}>
              {content}
            </button>
          </DropdownTrigger>
          <DropdownContent width={208} align="start" sideOffset={2}>
            {sortable && (
              <>
                <MenuItem
                  value="asc"
                  label="Sort ascending"
                  icon={<Icon glyph={arrowUp} />}
                  onSelect={() => table.setSorting([{ id: column.id, desc: false }])}
                />
                <MenuItem
                  value="desc"
                  label="Sort descending"
                  icon={<Icon glyph={arrowDown} />}
                  onSelect={() => table.setSorting([{ id: column.id, desc: true }])}
                />
                {sort && (
                  <MenuItem
                    value="clear"
                    label="Clear sort"
                    icon={<Icon glyph={close} />}
                    onSelect={() => table.setSorting(table.sorting.filter((each) => each.id !== column.id))}
                  />
                )}
              </>
            )}
            {filterable && (
              <MenuItem
                value="filter"
                label="Filter"
                icon={<Icon glyph={filter} />}
                onSelect={() => {
                  if (table.columnFilters.some((each) => each.id === column.id)) {
                    table.setFiltersHidden(false);
                    table.wiring.requestFilter(column.id);
                  } else table.addFilter(column.id);
                }}
              />
            )}
            {movable && (
              <>
                <MenuItem
                  value="left"
                  label="Move left"
                  icon={<Icon glyph={arrowLeft} />}
                  shortcut="alt+arrowleft"
                  disabled={position <= 0}
                  onSelect={() => table.moveColumn(column.id, data[position - 1]?.id ?? null)}
                />
                <MenuItem
                  value="right"
                  label="Move right"
                  icon={<Icon glyph={arrowRight} />}
                  shortcut="alt+arrowright"
                  disabled={position >= data.length - 1}
                  onSelect={() => table.moveColumn(column.id, data[position + 2]?.id ?? null)}
                />
              </>
            )}
            {pinnable && (
              <MenuItem
                value="freeze"
                label={isLastFrozen ? "Unfreeze columns" : "Freeze up to here"}
                icon={<Icon glyph={sidebar} />}
                onSelect={() => {
                  const visible = table.visibleColumns;
                  const end = visible.findIndex((each) => each.id === column.id);
                  const left = isLastFrozen
                    ? visible.filter((each) => each.helper === "handle" || each.helper === "select")
                    : visible.slice(0, end + 1);
                  table.setColumnPinning({ left: left.map((each) => each.id), right: table.pinning.right });
                }}
              />
            )}
          </DropdownContent>
        </DropdownMenu>
      ) : (
        <span data-part="head-content">{content}</span>
      )}
      {resizable && (
        <div
          data-part="resizer"
          data-column={column.id}
          role="separator"
          tabIndex={0}
          aria-orientation="vertical"
          aria-label={`Resize ${label}`}
          aria-valuenow={Math.round(table.columnSizing[column.id] ?? column.width ?? 0) || undefined}
          aria-valuemin={64}
          onClick={(event) => event.stopPropagation()}
        />
      )}
    </TableHead>
  );
}

interface LiveRow<Row> {
  table: DataTableState<Row>;
  onCellEdit: DataTableProps<Row>["onCellEdit"];
  hold: (cell: HTMLElement) => void;
  release: () => void;
  unfreeze: () => void;
}

interface BodyRowProps<Row> {
  live: RefObject<LiveRow<Row>>;
  node: DataTableNode<Row>;
  index: number;
  /** 下一行还是子行。 */
  inGroup: boolean;
  selected: boolean;
  partial: boolean;
  expanded: boolean;
  rowIndex: number;
  columns: DataTableColumn<Row>[];
  pins: Pin[];
  lines: (DataTableLines | undefined)[];
  firstData: number;
  tree: boolean;
  focusable: boolean;
  movableRows: boolean;
  editable: boolean;
  actions: DataTableColumn<Row>["actions"];
  menuOpen: boolean;
  setMenuRow: (id: string | null) => void;
}

/** 数据一换节点对象全部重建,按行对象和它在树里的位置比;其余属性按引用比。 */
function sameRow<Row>(before: BodyRowProps<Row>, after: BodyRowProps<Row>): boolean {
  for (const key in after) {
    const name = key as keyof BodyRowProps<Row>;
    if (name !== "node" && !Object.is(before[name], after[name])) return false;
  }
  const a = before.node;
  const b = after.node;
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

function BodyRow<Row>({
  live,
  node,
  index,
  inGroup,
  selected,
  partial,
  expanded,
  rowIndex,
  columns,
  pins,
  lines: columnLines,
  firstData,
  tree,
  focusable,
  movableRows,
  editable,
  actions,
  menuOpen,
  setMenuRow,
}: BodyRowProps<Row>): ReactNode {
  const { id, row, depth } = node;
  const expandable = node.children.length > 0;
  const selectable = columns.some((column) => column.helper === "select");
  const guide = expanded ? "start" : depth > 0 ? (inGroup ? "line" : "end") : undefined;
  const onMenuOpen = (open: boolean) => setMenuRow(open ? id : null);
  const items = actions?.(row);
  const menu = items?.map((action) => (
    <MenuItem
      key={action.label}
      value={action.label}
      label={action.label}
      icon={action.icon}
      destructive={action.destructive}
      disabled={action.disabled}
      onSelect={action.onSelect}
    />
  ));

  const element = (
    <TableRow
      index={index}
      data-row-id={id}
      data-depth={depth}
      data-parent-id={node.parentId}
      data-selectable={selectable ? "" : undefined}
      data-expandable={expandable ? "" : undefined}
      data-expanded={expanded ? "" : undefined}
      data-menu-open={menuOpen ? "" : undefined}
      data-group-inner={inGroup ? "" : undefined}
      aria-selected={focusable && selectable ? selected : undefined}
      aria-level={tree && focusable ? depth + 1 : undefined}
      aria-expanded={focusable && expandable ? expanded : undefined}
      aria-posinset={tree && focusable ? node.position : undefined}
      aria-setsize={tree && focusable ? node.siblings : undefined}
      aria-rowindex={focusable ? rowIndex : undefined}
    >
      {columns.map((column, at) => {
        const pin = pins[at] as Pin;
        if (column.helper === "select") {
          return (
            <TableCell key={column.id} data-column={column.id} data-helper="select" {...pin}>
              <span data-part="line-box">
                <Tooltip content={selected ? "Unselect" : "Select"} shortcut="x" hoverable={false}>
                  <Checkbox
                    checked={selected}
                    indeterminate={partial}
                    onCheckedChange={() => {}}
                    tabIndex={-1}
                    ariaLabel="Select row"
                  />
                </Tooltip>
              </span>
            </TableCell>
          );
        }
        if (column.helper === "handle") {
          return (
            <TableCell key={column.id} data-column={column.id} data-helper="handle" {...pin}>
              {movableRows && depth === 0 && (
                <Tooltip content="Drag to move" shortcut="alt+arrowup+arrowdown" hoverable={false}>
                  <button
                    type="button"
                    data-part="handle"
                    tabIndex={-1}
                    aria-label="Drag to move row"
                    aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
                  >
                    <Icon glyph={grip} />
                  </button>
                </Tooltip>
              )}
            </TableCell>
          );
        }
        if (column.helper === "actions") {
          return (
            <TableCell key={column.id} data-column={column.id} data-helper="actions" {...pin}>
              <span data-part="line-box">
                <DropdownMenu onOpenChange={onMenuOpen}>
                  <DropdownTrigger>
                    <Button variant="ghost" size="icon" data-part="row-actions" aria-label={column.label ?? "Row actions"}>
                      <Icon glyph={dots} />
                    </Button>
                  </DropdownTrigger>
                  <DropdownContent width={224} align="end">
                    {menu}
                  </DropdownContent>
                </DropdownMenu>
              </span>
            </TableCell>
          );
        }
        const lines = columnLines[at];
        const editing = column.editable === true && editable;
        const content = editing ? (
          <CellEditor
            column={column}
            row={row}
            lines={lines}
            onChange={(value) => live.current.onCellEdit?.({ rowId: id, row, columnId: column.id, value })}
          />
        ) : (
          <div data-part="cell-content" data-lines={lines}>
            <CellDisplay column={column} row={row} lines={lines} />
          </div>
        );
        const first = tree && at === firstData;
        return (
          <TableCell
            key={column.id}
            data-column={column.id}
            {...pin}
            align={column.align}
            data-numeric={column.type === "number" || column.type === "date" ? "" : undefined}
            data-editable={editing ? "" : undefined}
            data-editor={editing ? (column.type ?? "text") : undefined}
            data-guide={first ? guide : undefined}
            onFocus={
              editing
                ? (event) => {
                    // 只有编辑器冻结行序:展开按钮和链接拿到焦点时立刻放开,子行当场出现。
                    if ((event.target as Element).closest("[data-part='expander'], [data-part='link']")) live.current.unfreeze();
                    else live.current.hold(event.currentTarget);
                  }
                : undefined
            }
            onBlur={editing ? () => live.current.release() : undefined}
          >
            {first ? (
              <div data-part="tree">
                <span data-part="expander-slot">
                  {expandable && (
                    <Tooltip content={`${expanded ? "Collapse" : "Expand"} ${node.children.length}`} hoverable={false}>
                      <button
                        type="button"
                        data-part="expander"
                        tabIndex={-1}
                        aria-expanded={expanded}
                        aria-label={`${expanded ? "Collapse" : "Expand"} ${node.children.length} ${node.children.length === 1 ? "sub-row" : "sub-rows"}`}
                        onClick={() => live.current.table.setExpanded(id, !expanded)}
                      >
                        <Icon glyph={chevronRight} />
                      </button>
                    </Tooltip>
                  )}
                </span>
                {content}
              </div>
            ) : (
              content
            )}
          </TableCell>
        );
      })}
    </TableRow>
  );

  if (!menu) return element;
  return (
    <ContextMenu onOpenChange={onMenuOpen}>
      <ContextMenuTrigger asChild>{element}</ContextMenuTrigger>
      <ContextMenuContent width={224}>{menu}</ContextMenuContent>
    </ContextMenu>
  );
}
