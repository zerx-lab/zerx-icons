<script lang="ts" generics="Row">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/data-table.css";
  import { cx } from "@zerx-ui/core/attrs";
  import {
    columnValue,
    dataTableAttrs,
    dataTableBehavior,
    dataTableSkeletonWidth,
    followRow,
    keyboardMove,
    subtreeIds,
    valueText,
  } from "@zerx-ui/core/data-table";
  import { grip } from "@zerx-ui/core/glyphs";
  import { tableCellAttrs } from "@zerx-ui/core/table";
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { behavior } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { DataTableProps, DataTableRowMove } from "./data-table";
  import type { DataTablePin } from "./data-table-helpers";
  import type { DataTableColumn } from "./data-table-state.svelte";
  import DataTableHeadCell from "./DataTableHeadCell.svelte";
  import DataTableRow from "./DataTableRow.svelte";
  import Dialog from "./Dialog.svelte";
  import DialogContent from "./DialogContent.svelte";
  import DialogDescription from "./DialogDescription.svelte";
  import DialogFooter from "./DialogFooter.svelte";
  import DialogHeader from "./DialogHeader.svelte";
  import DialogTitle from "./DialogTitle.svelte";
  import Icon from "./Icon.svelte";
  import Table from "./Table.svelte";
  import TableBody from "./TableBody.svelte";
  import TableEmpty from "./TableEmpty.svelte";
  import TableHeader from "./TableHeader.svelte";
  import TableRow from "./TableRow.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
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
    class: className,
    ref = $bindable(),
    ...rest
  }: DataTableProps<Row> = $props();

  /** 一页超过这么多行时分批挂载。 */
  const BATCH = 30;

  const columns = $derived(table.visibleColumns);
  const has = (helper: DataTableColumn<Row>["helper"]) => columns.some((column) => column.helper === helper);
  const selectable = $derived(has("select"));
  const movableRows = $derived(has("handle") && onRowReorder !== undefined);
  const actions = $derived(columns.find((column) => column.helper === "actions")?.actions);
  const tree = $derived(table.getSubRows !== undefined);
  const editable = $derived(onCellEdit !== undefined && columns.some((column) => column.editable));
  const focusable = $derived(selectable || onRowClick !== undefined || movableRows || tree);
  const hover = $derived(rowHover ?? (focusable || actions !== undefined || has("handle") || editable));
  const align = $derived(
    cellAlign === "auto"
      ? columns.some((column) => table.linesOf(column) === 2 || table.linesOf(column) === "wrap")
        ? "top"
        : "center"
      : cellAlign,
  );
  const firstData = $derived(columns.findIndex((column) => !column.helper));

  /* 编辑期间行序和所在页保持不变,只更新值。 */
  let held = $state.raw<string[] | null>(null);
  let epoch = $state(0);
  let releasing: ReturnType<typeof setTimeout> | undefined;
  let holding: HTMLElement | null = null;
  const rows = $derived(
    held
      ? held.flatMap((id) => {
          const node = table.nodesById.get(id);
          return node ? [node] : [];
        })
      : table.rows,
  );
  function unfreeze(): void {
    clearTimeout(releasing);
    if (holding === null) return;
    holding = null;
    held = null;
    epoch += 1;
  }
  function hold(cell: HTMLElement, target: Element): void {
    // 只有编辑器冻结行序:展开按钮和链接拿到焦点时立刻放开,子行当场出现。
    if (target.closest("[data-part='expander'], [data-part='link']")) return unfreeze();
    clearTimeout(releasing);
    // 焦点换到另一个单元格:上一次编辑已经结束,行先归位再按现在的顺序冻结。
    const moved = holding !== null && holding !== cell;
    holding = cell;
    if (held && !moved) return;
    held = table.rows.map((node) => node.id);
    if (moved) epoch += 1;
  }
  function release(cell: HTMLElement): void {
    clearTimeout(releasing);
    // 弹层关闭把焦点还给触发器需要一点时间。
    releasing = setTimeout(() => {
      // 单元格开着弹层时焦点在 portal 里(事件冒不回单元格),接着等。展开按钮的 aria-expanded 不算。
      if (cell.isConnected && cell.querySelector("[aria-expanded='true']:not([data-part='expander'])")) {
        return release(cell);
      }
      unfreeze();
    }, 60);
  }
  $effect(() => () => clearTimeout(releasing));

  /* 大页分批挂载:已在屏上的行总是渲染。 */
  let limit = $state(BATCH);
  let limitPage = untrack(() => table.pageIndex);
  $effect.pre(() => {
    const next = table.pageIndex;
    if (next === limitPage) return;
    limitPage = next;
    limit = BATCH;
  });
  let mounted = new Set<string>();
  /** 占位高度按已挂载行的平均行高算;量到之前用默认行高。 */
  let rowHeight = $state(0);
  $effect(() => {
    if (limit >= rows.length) return;
    const id = requestAnimationFrame(() => (limit += BATCH));
    return () => cancelAnimationFrame(id);
  });
  const shown = $derived(rows.filter((node, index) => index < limit || mounted.has(node.id)));
  let root = $state.raw<HTMLDivElement | null>(null);
  $effect(() => {
    mounted = new Set(shown.map((node) => node.id));
    if (shown.length === rows.length) return;
    const elements = [...(root?.querySelectorAll<HTMLElement>("tbody > tr[data-row-id]") ?? [])];
    if (elements.length) rowHeight = elements.reduce((sum, row) => sum + row.offsetHeight, 0) / elements.length;
  });

  let openColumn = $state.raw<string | null>(null);
  let menuRow = $state.raw<string | null>(null);
  let columnDrag = $state(false);
  let dragSelect = $state(false);
  let sortPrompt = $state.raw<{ move: DataTableRowMove<Row> | null } | null>(null);
  let follow: string | null = null;

  function moveOf(ids: string[], targetId: string, place: "before" | "after"): DataTableRowMove<Row> | null {
    const moved = ids.flatMap((id) => table.nodesById.get(id)?.row ?? []);
    const target = table.nodesById.get(targetId)?.row;
    return target === undefined || moved.length === 0 ? null : { rows: moved, rowIds: ids, target, targetId, place };
  }
  function commitMove(move: DataTableRowMove<Row> | null): void {
    if (!move) return;
    onRowReorder?.(move);
    epoch += 1;
  }

  const sizeKey = $derived(columns.map((column) => `${column.id}:${table.linesOf(column) ?? ""}`).join("|"));
  const realKey = $derived(
    `${table.data.length}:${table.pageSize}:${size ?? ""}:${sizeKey}:${rows.some((node) => node.depth > 0)}:${editable}`,
  );
  let measured: { columns: string; key: string } | null = null;
  // 加载期间列没变就沿用按真实行量过的宽度。
  const measureKey = $derived.by(() => {
    if (!loading) measured = { columns: sizeKey, key: realKey };
    return loading && measured?.columns === sizeKey ? measured.key : `${realKey}:${loading}`;
  });
  const layoutColumns = $derived(
    columns.map((column) => ({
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
  );

  const grid = behavior(dataTableBehavior, () => {
    // 行换了也要 update:固定偏移、边缘渐隐、记下新位置给下一次移动动画。
    void shown;
    return {
      columns: layoutColumns,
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
      onDragSelect: (next: boolean) => {
        dragSelect = next;
      },
      onOpen: (id: string) => {
        const node = table.nodesById.get(id);
        if (node) onRowClick?.(node.row);
      },
      onExpand: table.setExpanded,
      onMoveRows: (ids: string[], targetId: string, place: "before" | "after") => {
        const move = moveOf(ids, targetId, place);
        // 排序中不静默清排序,也不让手柄没反应。
        if (table.sorting.length) sortPrompt = { move };
        else commitMove(move);
      },
      onMoveRowsBy: (id: string, delta: -1 | 1) => {
        if (table.sorting.length) {
          sortPrompt = { move: null };
          return;
        }
        const ids = table.pageNodes.map((node) => node.id);
        const picked = ids.filter((each) => table.selection.has(each));
        const moving = picked.length ? picked : [id];
        const step = keyboardMove(ids, moving, delta);
        if (!step) return;
        follow = id;
        commitMove(moveOf(moving, step.target, step.place));
      },
      onMoveColumn: table.moveColumn,
      onColumnDrag: (next: boolean) => {
        columnDrag = next;
      },
      onUndo,
      onRedo,
    };
  });
  const attach: Attachment<HTMLDivElement> = (node) => {
    root = node;
    return grid(node);
  };

  $effect(() => {
    table.wiring.element = root;
  });
  $effect(() => {
    void table.rows;
    untrack(() => {
      const id = follow;
      if (!id || !root) return;
      follow = null;
      followRow(root, id);
    });
  });

  const sideOf = (column: DataTableColumn<Row>) =>
    table.pinning.left.includes(column.id) ? "left" : table.pinning.right.includes(column.id) ? "right" : "";
  const pinKey = $derived(columns.map(sideOf).join());
  const linesKey = $derived(columns.map((column) => table.linesOf(column) ?? "").join());
  // 两个数组只在内容变了时换新,行不跟着无关的状态重算。
  const pins = $derived.by(() => {
    const list = columns;
    void pinKey;
    return untrack(() =>
      list.map((column, index): DataTablePin | undefined => {
        const side = sideOf(column);
        if (!side) return undefined;
        const offset = `var(--zx-pin-${index}, 0px)`;
        return { side, start: side === "left" ? offset : undefined, end: side === "right" ? offset : undefined };
      }),
    );
  });
  const lines = $derived.by(() => {
    const list = columns;
    void linesKey;
    return untrack(() => list.map((column) => table.linesOf(column)));
  });

  let loaded = $state(false);
  let wasLoading = untrack(() => loading);
  $effect.pre(() => {
    if (loading === wasLoading) return;
    wasLoading = loading;
    loaded = !loading;
  });

  const allIds = $derived(table.filtered.flatMap((node) => subtreeIds(node)));
  const selectedCount = $derived(allIds.filter((id) => table.selection.has(id)).length);
  const allSelected = $derived(allIds.length > 0 && selectedCount === allIds.length);
  const selectedIndices = $derived(shown.flatMap((node, index) => (table.selection.has(node.id) ? [index] : [])));
  const openIndex = $derived(columns.findIndex((column) => column.id === openColumn));

  const filtered = $derived(table.columnFilters.length);
  const clearable = $derived(filtered > 0 && !empty?.description && !empty?.action);
</script>

{#snippet marker()}
  {#if selectable && !table.pinning.left.includes("__select")}<span data-part="marker-box"></span>{/if}
  {#if movableRows && !table.pinning.left.includes("__handle")}
    <span data-part="marker-grip"><Icon glyph={grip} /></span>
  {/if}
{/snippet}

{#snippet emptyAction()}
  {#if clearable}
    <Button variant="ghost" size="compact" onClick={() => table.setColumnFilters([])}>
      {filtered === 1 ? "Clear filter" : "Clear filters"}
    </Button>
  {:else if empty?.action}
    <Button variant="tertiary" size="compact" onClick={empty.action.onSelect}>{empty.action.label}</Button>
  {/if}
{/snippet}

<div
  bind:this={ref}
  {...rest}
  {...dataTableAttrs({ size, fill, align })}
  class={cx("zx-data-table", typeof className === "string" ? className : undefined)}
  data-row-hover={hover ? undefined : "off"}
  data-row-click={onRowClick ? "" : undefined}
  data-has-handle={has("handle") ? "" : undefined}
  data-loaded={loaded ? "" : undefined}
  onanimationend={(event) => {
    if (loaded && event.animationName === "zx-data-table-appear") loaded = false;
  }}
  {@attach attach}
>
  <div data-part="viewport" data-zx-scroll="true">
    <TooltipGroup>
      <Table
        {size}
        {selectedIndices}
        snapKey={String(table.expanded)}
        fastSelection={dragSelect}
        openHead={openIndex < 0 ? undefined : openIndex}
        hideHeadHighlight={columnDrag}
        {marker}
        tableProps={{
          role: focusable ? (tree ? "treegrid" : "grid") : undefined,
          "aria-label": label,
          "aria-multiselectable": selectable || undefined,
          "aria-rowcount": focusable ? table.total + 1 : undefined,
          "aria-busy": loading || undefined,
        }}
      >
        <colgroup>
          {#each columns as column (column.id)}
            <col data-column={column.id} />
          {/each}
        </colgroup>
        <TableHeader>
          <TableRow keepRule={fill} aria-rowindex={focusable ? 1 : undefined}>
            {#each columns as column, index (column.id)}
              <DataTableHeadCell
                {table}
                {column}
                {index}
                pin={pins[index]}
                resizable={resizeColumns && !column.helper && column.resizable !== false}
                movable={reorderColumns && !column.helper && !table.pinning.right.includes(column.id)}
                open={openColumn === column.id}
                onOpenChange={(open) => (openColumn = open ? column.id : null)}
                all={allSelected}
                some={selectedCount > 0 && !allSelected}
              />
            {/each}
          </TableRow>
        </TableHeader>
        <TableBody>
          {#if loading}
            {#each { length: loadingRows ?? table.pageSize } as _, row (row)}
              <tr data-part="row" aria-hidden="true">
                {#each columns as column, index (column.id)}
                  <td
                    {...tableCellAttrs()}
                    data-column={column.id}
                    data-helper={column.helper}
                    data-pinned={pins[index]?.side}
                    style:inset-inline-start={pins[index]?.start}
                    style:inset-inline-end={pins[index]?.end}
                  >
                    {#if column.helper === "select"}
                      <span data-part="skeleton" data-box=""></span>
                    {:else if !column.helper}
                      <span data-part="skeleton" style:inline-size={`${dataTableSkeletonWidth(row, index)}%`}></span>
                    {/if}
                  </td>
                {/each}
              </tr>
            {/each}
          {:else if rows.length === 0}
            <TableEmpty
              columns={columns.length}
              title={empty?.title ?? "No results"}
              description={clearable ? "Remove a filter to see more." : empty?.description}
              rows={Math.max(1, Math.min(table.pageSize, table.totalUnfiltered))}
              action={clearable || empty?.action ? emptyAction : undefined}
            />
          {:else}
            {#each shown as node, index (node.id)}
              <DataTableRow
                {table}
                {node}
                {index}
                inGroup={(shown[index + 1]?.depth ?? 0) > 0}
                selected={table.selection.has(node.id)}
                partial={!table.selection.has(node.id) &&
                  node.children.length > 0 &&
                  subtreeIds(node).some((each) => table.selection.has(each))}
                expanded={node.children.length > 0 && (table.expanded === true || table.expanded.includes(node.id))}
                rowIndex={table.pageIndex * table.pageSize + index + 2}
                {columns}
                {pins}
                {lines}
                {firstData}
                {tree}
                {focusable}
                {movableRows}
                editable={onCellEdit !== undefined}
                {actions}
                menuOpen={menuRow === node.id}
                setMenuRow={(id) => (menuRow = id)}
                {onCellEdit}
                {hold}
                {release}
              />
            {/each}
            {#if shown.length < rows.length}
              <tr data-part="spacer" aria-hidden="true">
                <td
                  colspan={columns.length}
                  style:height={`${(rows.length - shown.length) * (rowHeight || (size === "compact" ? 29 : 37))}px`}
                ></td>
              </tr>
            {/if}
          {/if}
        </TableBody>
      </Table>
    </TooltipGroup>
  </div>
  <div data-part="pin-overlay" data-side="start" aria-hidden="true" hidden>
    <div data-part="pin-inner"></div>
  </div>
  <div data-part="pin-overlay" data-side="end" aria-hidden="true" hidden>
    <div data-part="pin-inner"></div>
  </div>
  <div data-part="fade" data-side="start" aria-hidden="true"></div>
  <div data-part="fade" data-side="end" aria-hidden="true"></div>
  {#if fill}<div data-part="fade" data-side="bottom" aria-hidden="true"></div>{/if}
  <div data-part="drop-line" aria-hidden="true"></div>
  <div data-part="row-line" aria-hidden="true"></div>

  <Dialog bind:open={() => sortPrompt !== null, (open) => !open && (sortPrompt = null)}>
    <DialogContent size="sm">
      <DialogHeader>
        <DialogTitle>Remove sorting?</DialogTitle>
        <DialogDescription>Rows can only be moved while the table isn’t sorted.</DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <Button variant="ghost" onClick={() => (sortPrompt = null)}>Cancel</Button>
        <Button
          onClick={() => {
            table.setSorting([]);
            commitMove(sortPrompt?.move ?? null);
            sortPrompt = null;
            epoch += 1;
          }}
        >
          Remove sorting
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</div>
