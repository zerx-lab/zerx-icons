<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/data-table.css";
import {
  columnValue,
  dataTableAttrs,
  dataTableBehavior,
  dataTableSkeletonWidth,
  followRow,
  keyboardMove,
  subtreeIds,
  valueText,
  type DataTableBehaviorOptions,
  type DataTableNode,
} from "@zerx-ui/core/data-table";
import { grip } from "@zerx-ui/core/glyphs";
import {
  computed,
  onBeforeUnmount,
  shallowRef,
  useSlots,
  watch,
  watchPostEffect,
  type CSSProperties,
} from "vue";
import { useListening, useRenderedBehavior } from "./adapter.ts";
import Button from "./Button.vue";
import { useKeptFocus } from "./data-table-focus.ts";
import { dataTableProps, type DataTablePin, type DataTableRowLive, type DataTableRowMove } from "./data-table.props.ts";
import type { DataTableColumn } from "./data-table-state.ts";
import DataTableHeadCell from "./DataTableHeadCell.vue";
import DataTableRow from "./DataTableRow.vue";
import Dialog from "./Dialog.vue";
import DialogContent from "./DialogContent.vue";
import DialogDescription from "./DialogDescription.vue";
import DialogFooter from "./DialogFooter.vue";
import DialogHeader from "./DialogHeader.vue";
import DialogTitle from "./DialogTitle.vue";
import Icon from "./Icon.vue";
import TableBody from "./TableBody.vue";
import TableCell from "./TableCell.vue";
import TableEmpty from "./TableEmpty.vue";
import TableFrame from "./TableFrame.vue";
import TableHeader from "./TableHeader.vue";
import TableRow from "./TableRow.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps(dataTableProps);
const emit = defineEmits<{
  rowClick: [row: unknown];
  cellEdit: [edit: { rowId: string; row: unknown; columnId: string; value: unknown }];
  rowReorder: [move: DataTableRowMove<unknown>];
  undo: [];
  redo: [];
}>();
// `cell-<列 id>` 插槽定制单元格内容,参数是 `{ row, value }`。
const slots = useSlots();

// 监听了事件才启用对应功能。
const openable = useListening("onRowClick");
const editableTable = useListening("onCellEdit");
const reorderable = useListening("onRowReorder");
const undoable = useListening("onUndo");
const redoable = useListening("onRedo");

const columns = computed(() => props.table.visibleColumns);
const has = (helper: DataTableColumn<unknown>["helper"]) => columns.value.some((column) => column.helper === helper);
const selectable = computed(() => has("select"));
const movableRows = computed(() => has("handle") && reorderable.value);
const actions = computed(() => columns.value.find((column) => column.helper === "actions")?.actions);
const tree = computed(() => props.table.getSubRows !== undefined);
const editable = computed(() => editableTable.value && columns.value.some((column) => column.editable));
const focusable = computed(() => selectable.value || openable.value || movableRows.value || tree.value);
const hover = computed(
  () => props.rowHover ?? (focusable.value || actions.value !== undefined || has("handle") || editable.value),
);
const align = computed(() =>
  props.cellAlign === "auto"
    ? columns.value.some((column) => props.table.linesOf(column) === 2 || props.table.linesOf(column) === "wrap")
      ? "top"
      : "center"
    : props.cellAlign,
);
const firstData = computed(() => columns.value.findIndex((column) => !column.helper));

/* 编辑期间行序和所在页保持不变,只更新值。 */
const held = shallowRef<string[] | null>(null);
const epoch = shallowRef(0);
let releasing = 0;
let holding: HTMLElement | null = null;
const rows = computed<DataTableNode<unknown>[]>(() =>
  held.value
    ? held.value.flatMap((id) => {
        const node = props.table.nodesById.get(id);
        return node ? [node] : [];
      })
    : props.table.rows,
);
function hold(cell: HTMLElement): void {
  window.clearTimeout(releasing);
  // 焦点换到另一个单元格:上一次编辑已经结束,行先归位再按现在的顺序冻结。
  const moved = holding !== null && holding !== cell;
  holding = cell;
  if (!held.value || moved) held.value = props.table.rows.map((node) => node.id);
  if (moved) epoch.value++;
}
function unfreeze(): void {
  window.clearTimeout(releasing);
  if (holding === null) return;
  holding = null;
  held.value = null;
  epoch.value++;
}
function release(cell: HTMLElement, waiting = false): void {
  window.clearTimeout(releasing);
  // 弹层关闭把焦点还给触发器需要一点时间。
  releasing = window.setTimeout(() => {
    // 弹层挂在 body 下,焦点进弹层时单元格收不到事件:弹层开着就继续等,刚关上再等一轮。
    const open = cell.isConnected && cell.querySelector("[aria-expanded='true']:not([data-part='expander'])") !== null;
    if (open || waiting) release(cell, open);
    else if (!cell.contains(document.activeElement)) unfreeze();
  }, 60);
}
// 按下鼠标打开的弹层直接拿走焦点,单元格收不到 focusin:弹层一开就冻结。
let popups: MutationObserver | null = null;
function onPopups(records: MutationRecord[]): void {
  for (const { target } of records) {
    const trigger = target as Element;
    if (trigger.getAttribute("aria-expanded") !== "true" || trigger.matches("[data-part='expander']")) continue;
    const cell = trigger.closest<HTMLElement>("td[data-editable]");
    if (!cell) continue;
    hold(cell);
    release(cell);
  }
}
onBeforeUnmount(() => {
  window.clearTimeout(releasing);
  popups?.disconnect();
});

/* 大页分批挂载:已在屏上的行总是渲染。 */
/** 一页超过这么多行时分批挂载。 */
const BATCH = 30;
const limit = shallowRef(BATCH);
watch(
  () => props.table.pageIndex,
  () => (limit.value = BATCH),
);
let mounted = new Set<string>();
/** 占位高度按已挂载行的平均行高算;量到之前用默认行高。 */
let rowHeight = 0;
watchPostEffect((onCleanup) => {
  if (limit.value >= rows.value.length) return;
  const id = requestAnimationFrame(() => (limit.value += BATCH));
  onCleanup(() => cancelAnimationFrame(id));
});
const shown = computed(() => rows.value.filter((node, index) => index < limit.value || mounted.has(node.id)));
// 换序(列、行,含撤销)后焦点留在原来的元素上。
useKeptFocus(() => [shown.value, columns.value]);

const root = shallowRef<HTMLElement | null>(null);
watchPostEffect(() => {
  const list = shown.value;
  mounted = new Set(list.map((node) => node.id));
  if (list.length === rows.value.length) return;
  const elements = [...(root.value?.querySelectorAll<HTMLElement>("tbody > tr[data-row-id]") ?? [])];
  if (elements.length) rowHeight = elements.reduce((sum, row) => sum + row.offsetHeight, 0) / elements.length;
});

const openColumn = shallowRef<string | null>(null);
const menuRow = shallowRef<string | null>(null);
const columnDrag = shallowRef(false);
const dragSelect = shallowRef(false);
const sortPrompt = shallowRef<{ move: DataTableRowMove<unknown> | null } | null>(null);
let follow: string | null = null;

function moveOf(ids: string[], targetId: string, place: "before" | "after"): DataTableRowMove<unknown> | null {
  const moved = ids.flatMap((id) => props.table.nodesById.get(id)?.row ?? []);
  const target = props.table.nodesById.get(targetId)?.row;
  return target === undefined || moved.length === 0 ? null : { rows: moved, rowIds: ids, target, targetId, place };
}
function commitMove(move: DataTableRowMove<unknown> | null): void {
  if (!move) return;
  emit("rowReorder", move);
  epoch.value++;
}
function removeSorting(): void {
  props.table.setSorting([]);
  commitMove(sortPrompt.value?.move ?? null);
  sortPrompt.value = null;
  epoch.value++;
}

const sizeKey = computed(() =>
  columns.value.map((column) => `${column.id}:${props.table.linesOf(column) ?? ""}`).join("|"),
);
let measured: { columns: string; key: string } | null = null;
const measureKey = computed(() => {
  const real = `${props.table.data.length}:${props.table.pageSize}:${props.size ?? ""}:${sizeKey.value}:${rows.value.some((node) => node.depth > 0)}:${editable.value}`;
  if (!props.loading) measured = { columns: sizeKey.value, key: real };
  // 加载期间列没变就沿用按真实行量过的宽度。
  return props.loading && measured?.columns === sizeKey.value ? measured.key : `${real}:${props.loading}`;
});

const sideOf = (column: DataTableColumn<unknown>) =>
  props.table.pinning.left.includes(column.id)
    ? ("left" as const)
    : props.table.pinning.right.includes(column.id)
      ? ("right" as const)
      : undefined;

const behavior = useRenderedBehavior(dataTableBehavior, (): DataTableBehaviorOptions => {
  // 行换了也要让行为记下新位置。
  void shown.value;
  const visible = columns.value;
  const first = firstData.value;
  return {
    columns: visible.map((column) => ({
      id: column.id,
      helper: column.helper,
      pinned: sideOf(column),
      width: column.width,
      minWidth: column.minWidth,
      grow: column.grow,
      resizable: !column.helper && column.resizable !== false,
    })),
    resizeColumns: props.resizeColumns,
    reorderColumns: props.reorderColumns,
    sizing: props.table.columnSizing,
    onSizingChange: props.table.setColumnSizing,
    measureKey: measureKey.value,
    treeTexts:
      tree.value && first >= 0
        ? () => {
            const column = visible[first] as DataTableColumn<unknown>;
            return [...props.table.nodesById.values()].map((node) => valueText(columnValue(column, node.row)));
          }
        : undefined,
    flipKey: `${sizeKey.value}:${String(props.table.expanded)}:${epoch.value}`,
    fill: props.fill,
    focusable: focusable.value,
    selected: props.table.selection,
    openable: openable.value,
    movableRows: movableRows.value,
    rowMenu: actions.value !== undefined,
    onSelect: props.table.select,
    onSelectionReplace: props.table.replaceSelection,
    onSelectAll: () => selectable.value && props.table.selectAll(),
    onDragSelect: (dragging) => (dragSelect.value = dragging),
    onOpen: (id) => {
      const node = props.table.nodesById.get(id);
      if (node) emit("rowClick", node.row);
    },
    onExpand: props.table.setExpanded,
    onMoveRows: (ids, targetId, place) => {
      const move = moveOf(ids, targetId, place);
      // 排序中不静默清排序,也不让手柄没反应。
      if (props.table.sorting.length) sortPrompt.value = { move };
      else commitMove(move);
    },
    onMoveRowsBy: (id, delta) => {
      if (props.table.sorting.length) {
        sortPrompt.value = { move: null };
        return;
      }
      const ids = props.table.pageNodes.map((node) => node.id);
      const picked = ids.filter((each) => props.table.selection.has(each));
      const moving = picked.length ? picked : [id];
      const step = keyboardMove(ids, moving, delta);
      if (!step) return;
      follow = id;
      commitMove(moveOf(moving, step.target, step.place));
    },
    onMoveColumn: props.table.moveColumn,
    onColumnDrag: (dragging) => (columnDrag.value = dragging),
    onUndo: undoable.value ? () => emit("undo") : undefined,
    onRedo: redoable.value ? () => emit("redo") : undefined,
  };
});
function setRoot(element: unknown): void {
  if (element === root.value) return;
  root.value = element as HTMLElement | null;
  props.table.wiring.element = root.value;
  behavior.ref(root.value);
  popups?.disconnect();
  if (!root.value) return;
  popups = new MutationObserver(onPopups);
  popups.observe(root.value, { subtree: true, attributes: true, attributeFilter: ["aria-expanded"] });
}

watch(
  () => props.table.rows,
  () => {
    const id = follow;
    if (!id || !root.value) return;
    follow = null;
    followRow(root.value, id);
  },
  { flush: "post" },
);

const live: DataTableRowLive = {
  get table() {
    return props.table;
  },
  edit: (rowId, row, columnId, value) => emit("cellEdit", { rowId, row, columnId, value }),
  hold,
  release,
  unfreeze,
  setMenuRow: (id) => (menuRow.value = id),
};

const lines = computed(() => columns.value.map((column) => props.table.linesOf(column)));
const pins = computed<DataTablePin[]>(() =>
  columns.value.map((column, index) => {
    const side = sideOf(column);
    if (!side) return undefined;
    const style: CSSProperties = { [side === "left" ? "insetInlineStart" : "insetInlineEnd"]: `var(--zx-pin-${index}, 0px)` };
    return { "data-pinned": side, style };
  }),
);

const loaded = shallowRef(false);
watch(
  () => props.loading,
  (loading) => (loaded.value = !loading),
);
function onAnimationend(event: AnimationEvent): void {
  if (loaded.value && event.animationName === "zx-data-table-appear") loaded.value = false;
}

const allIds = computed(() => props.table.filtered.flatMap((node) => subtreeIds(node)));
const selection = computed(() => {
  const count = allIds.value.filter((id) => props.table.selection.has(id)).length;
  const all = allIds.value.length > 0 && count === allIds.value.length;
  return { all, some: count > 0 && !all, total: props.table.total };
});
const selectedIndices = computed(() =>
  shown.value.flatMap((node, index) => (props.table.selection.has(node.id) ? [index] : [])),
);
const openIndex = computed(() => columns.value.findIndex((column) => column.id === openColumn.value));
const gridAttrs = computed(() => ({
  role: focusable.value ? (tree.value ? "treegrid" : "grid") : undefined,
  "aria-label": props.ariaLabel,
  "aria-multiselectable": selectable.value ? "true" : undefined,
  "aria-rowcount": focusable.value ? String(props.table.total + 1) : undefined,
  "aria-busy": props.loading ? "true" : undefined,
}));
const partial = (node: DataTableNode<unknown>) =>
  !props.table.selection.has(node.id) &&
  node.children.length > 0 &&
  subtreeIds(node).some((each) => props.table.selection.has(each));
const expandedRow = (node: DataTableNode<unknown>) =>
  node.children.length > 0 && (props.table.expanded === true || props.table.expanded.includes(node.id));

/* 空状态:有筛选且没有另给说明时,给清除筛选的按钮。 */
const filterCount = computed(() => props.table.columnFilters.length);
const offerClear = computed(() => filterCount.value > 0 && !props.empty?.description && !props.empty?.action);
</script>

<template>
  <div
    v-bind="dataTableAttrs({ size: props.size, fill: props.fill, align })"
    :data-row-hover="hover ? undefined : 'off'"
    :data-row-click="openable ? '' : undefined"
    :data-has-handle="has('handle') ? '' : undefined"
    :data-loaded="loaded ? '' : undefined"
    :ref="setRoot"
    @animationend="onAnimationend"
  >
    <div data-part="viewport" data-zx-scroll>
      <TooltipGroup>
        <TableFrame
          :size="props.size"
          :selected-indices="selectedIndices"
          :snap-key="String(props.table.expanded)"
          :fast-selection="dragSelect"
          :open-head="openIndex < 0 ? undefined : openIndex"
          :hide-head-highlight="columnDrag"
          :grid-attrs="gridAttrs"
        >
          <template #marker>
            <span v-if="selectable && !props.table.pinning.left.includes('__select')" data-part="marker-box"></span>
            <span v-if="movableRows && !props.table.pinning.left.includes('__handle')" data-part="marker-grip">
              <Icon :glyph="grip" />
            </span>
          </template>
          <colgroup>
            <col v-for="column in columns" :key="column.id" :data-column="column.id" />
          </colgroup>
          <TableHeader>
            <TableRow :keep-rule="props.fill" :aria-rowindex="focusable ? 1 : undefined">
              <DataTableHeadCell
                v-for="(column, index) in columns"
                :key="column.id"
                :table="props.table"
                :column="column"
                :index="index"
                :pin="pins[index]"
                :resizable="props.resizeColumns && !column.helper && column.resizable !== false"
                :movable="props.reorderColumns && !column.helper && !props.table.pinning.right.includes(column.id)"
                :open="openColumn === column.id"
                :selection="selection"
                @open-change="openColumn = $event ? column.id : null"
              />
            </TableRow>
          </TableHeader>
          <TableBody>
            <template v-if="props.loading">
              <tr v-for="row in props.loadingRows ?? props.table.pageSize" :key="row - 1" data-part="row" aria-hidden="true">
                <TableCell
                  v-for="(column, index) in columns"
                  :key="column.id"
                  :data-column="column.id"
                  :data-helper="column.helper"
                  v-bind="pins[index]"
                >
                  <span v-if="column.helper === 'select'" data-part="skeleton" data-box=""></span>
                  <span
                    v-else-if="!column.helper"
                    data-part="skeleton"
                    :style="{ inlineSize: `${dataTableSkeletonWidth(row - 1, index)}%` }"
                  ></span>
                </TableCell>
              </tr>
            </template>
            <TableEmpty
              v-else-if="rows.length === 0"
              :columns="columns.length"
              :title="props.empty?.title ?? 'No results'"
              :description="offerClear ? 'Remove a filter to see more.' : props.empty?.description"
              :rows="Math.max(1, Math.min(props.table.pageSize, props.table.totalUnfiltered))"
            >
              <template v-if="offerClear || props.empty?.action" #action>
                <Button v-if="offerClear" variant="ghost" size="compact" @click="props.table.setColumnFilters([])">
                  {{ filterCount === 1 ? "Clear filter" : "Clear filters" }}
                </Button>
                <Button v-else variant="tertiary" size="compact" @click="props.empty!.action!.onSelect()">
                  {{ props.empty!.action!.label }}
                </Button>
              </template>
            </TableEmpty>
            <template v-else>
              <DataTableRow
                v-for="(node, index) in shown"
                :key="node.id"
                :live="live"
                :row="node.row"
                :id="node.id"
                :depth="node.depth"
                :parent-id="node.parentId"
                :position="node.position"
                :siblings="node.siblings"
                :child-count="node.children.length"
                :index="index"
                :in-group="(shown[index + 1]?.depth ?? 0) > 0"
                :selected="props.table.selection.has(node.id)"
                :partial="partial(node)"
                :expanded="expandedRow(node)"
                :row-index="props.table.pageIndex * props.table.pageSize + index + 2"
                :columns="columns"
                :pins="pins"
                :lines="lines"
                :first-data="firstData"
                :tree="tree"
                :focusable="focusable"
                :movable-rows="movableRows"
                :editable="editableTable"
                :actions="actions"
                :menu-open="menuRow === node.id"
                :cell-slots="slots"
              />
              <tr v-if="shown.length < rows.length" data-part="spacer" aria-hidden="true">
                <td
                  :colspan="columns.length"
                  :style="{ height: `${(rows.length - shown.length) * (rowHeight || (props.size === 'compact' ? 29 : 37))}px` }"
                ></td>
              </tr>
            </template>
          </TableBody>
        </TableFrame>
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
    <div v-if="props.fill" data-part="fade" data-side="bottom" aria-hidden="true"></div>
    <div data-part="drop-line" aria-hidden="true"></div>
    <div data-part="row-line" aria-hidden="true"></div>

    <Dialog :open="sortPrompt !== null" @open-change="(open) => !open && (sortPrompt = null)">
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Remove sorting?</DialogTitle>
          <DialogDescription>Rows can only be moved while the table isn’t sorted.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="ghost" @click="sortPrompt = null">Cancel</Button>
          <Button @click="removeSorting">Remove sorting</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>
</template>
