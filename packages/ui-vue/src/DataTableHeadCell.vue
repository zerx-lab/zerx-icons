<script setup lang="ts">
import { columnLabel, cycleSort } from "@zerx-ui/core/data-table";
import { arrowDown, arrowLeft, arrowRight, arrowUp, close, filter, sidebar } from "@zerx-ui/core/glyphs";
import { computed, type PropType } from "vue";
import Checkbox from "./Checkbox.vue";
import type { DataTablePin } from "./data-table.props.ts";
import type { DataTableColumn, DataTableState } from "./data-table-state.ts";
import DropdownContent from "./DropdownContent.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import MenuItem from "./MenuItem.vue";
import TableHead from "./TableHead.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps({
  table: { type: Object as PropType<DataTableState<unknown>>, required: true },
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  index: { type: Number, required: true },
  pin: Object as PropType<DataTablePin>,
  resizable: Boolean,
  movable: Boolean,
  open: Boolean,
  selection: { type: Object as PropType<{ all: boolean; some: boolean; total: number }>, required: true },
});
const emit = defineEmits<{ openChange: [open: boolean] }>();

const label = computed(() => columnLabel(props.column));
const sort = computed(() => props.table.sorting.find((each) => each.id === props.column.id));
const direction = computed(() => (sort.value ? (sort.value.desc ? "desc" : "asc") : undefined));
const sortable = computed(() => !props.column.helper && props.column.sortable !== false);
const filterable = computed(
  () => !props.column.helper && props.column.filterable !== false && props.table.wiring.chipRows > 0,
);
// 左右移动只在看得见、可移动的数据列之间数。
const data = computed(() =>
  props.table.visibleColumns.filter((each) => !each.helper && !props.table.pinning.right.includes(each.id)),
);
const position = computed(() => data.value.findIndex((each) => each.id === props.column.id));
const pinnable = computed(
  () =>
    props.table.pinningEnabled &&
    !props.column.helper &&
    props.column.pinnable !== false &&
    !props.table.pinning.right.includes(props.column.id),
);
const hoverable = computed(
  () => !props.column.helper && (props.movable || sortable.value || filterable.value || pinnable.value),
);
const isLastFrozen = computed(
  () => props.table.pinning.left.filter((id) => data.value.some((each) => each.id === id)).at(-1) === props.column.id,
);

function multiSort(event: MouseEvent | KeyboardEvent): void {
  if (!event.shiftKey || !sortable.value) return;
  event.preventDefault();
  event.stopPropagation();
  props.table.setSorting(cycleSort(props.table.sorting, props.column.id));
}
function onPointerdownCapture(event: PointerEvent): void {
  if (event.shiftKey && sortable.value) event.stopPropagation();
}
function onKeydownCapture(event: KeyboardEvent): void {
  if (event.key === "Enter") multiSort(event);
}
// 整格都能点。
function onClick(event: MouseEvent): void {
  const cell = event.currentTarget as HTMLElement;
  if (event.target === cell) cell.querySelector<HTMLButtonElement>("button[data-part='head-content']")?.click();
}
function addFilter(): void {
  const { id } = props.column;
  if (props.table.columnFilters.some((each) => each.id === id)) {
    props.table.setFiltersHidden(false);
    props.table.wiring.requestFilter(id);
  } else props.table.addFilter(id);
}
function freeze(): void {
  const visible = props.table.visibleColumns;
  const end = visible.findIndex((each) => each.id === props.column.id);
  const left = isLastFrozen.value
    ? visible.filter((each) => each.helper === "handle" || each.helper === "select")
    : visible.slice(0, end + 1);
  props.table.setColumnPinning({ left: left.map((each) => each.id), right: props.table.pinning.right });
}
</script>

<template>
  <TableHead v-if="props.column.helper" :data-column="props.column.id" :data-helper="props.column.helper" v-bind="props.pin">
    <span v-if="props.column.helper === 'select'" data-part="line-box">
      <Tooltip :content="`${props.selection.all ? 'Unselect' : 'Select'} all ${props.selection.total}`" :hoverable="false">
        <Checkbox
          :checked="props.selection.all"
          :indeterminate="props.selection.some"
          aria-label="Select all rows"
          @checked-change="props.selection.all ? props.table.clearSelection() : props.table.selectAll()"
        />
      </Tooltip>
    </span>
  </TableHead>
  <TableHead
    v-else
    :data-column="props.column.id"
    v-bind="props.pin"
    :hover-index="hoverable ? props.index : undefined"
    :align="props.column.align"
    :data-hoverable="hoverable ? '' : undefined"
    :data-movable="props.movable ? '' : undefined"
    :data-reorder-id="props.movable ? props.column.id : undefined"
    :data-sorted="sort ? '' : undefined"
    :data-popup-open="props.open ? '' : undefined"
    :aria-sort="sort ? (sort.desc ? 'descending' : 'ascending') : undefined"
    @pointerdown.capture="onPointerdownCapture"
    @click.capture="multiSort"
    @keydown.capture="onKeydownCapture"
    @click="onClick"
  >
    <DropdownMenu v-if="hoverable" :open="props.open" @open-change="emit('openChange', $event)">
      <DropdownTrigger>
        <button type="button" data-part="head-content" aria-haspopup="menu" :aria-expanded="props.open">
          <span v-if="props.column.icon !== undefined" data-part="head-icon" aria-hidden="true">
            <component :is="props.column.icon" />
          </span>
          <span data-part="head-label">{{ props.column.header ?? label }}</span>
          <span v-if="sortable" data-part="sort" :data-direction="direction" aria-hidden="true">
            <Icon :glyph="arrowUp" />
          </span>
        </button>
      </DropdownTrigger>
      <DropdownContent :width="208" align="start" :side-offset="2">
        <template v-if="sortable">
          <MenuItem value="asc" label="Sort ascending" @select="props.table.setSorting([{ id: props.column.id, desc: false }])">
            <template #icon><Icon :glyph="arrowUp" /></template>
          </MenuItem>
          <MenuItem value="desc" label="Sort descending" @select="props.table.setSorting([{ id: props.column.id, desc: true }])">
            <template #icon><Icon :glyph="arrowDown" /></template>
          </MenuItem>
          <MenuItem
            v-if="sort"
            value="clear"
            label="Clear sort"
            @select="props.table.setSorting(props.table.sorting.filter((each) => each.id !== props.column.id))"
          >
            <template #icon><Icon :glyph="close" /></template>
          </MenuItem>
        </template>
        <MenuItem v-if="filterable" value="filter" label="Filter" @select="addFilter">
          <template #icon><Icon :glyph="filter" /></template>
        </MenuItem>
        <template v-if="props.movable">
          <MenuItem
            value="left"
            label="Move left"
            shortcut="alt+arrowleft"
            :disabled="position <= 0"
            @select="props.table.moveColumn(props.column.id, data[position - 1]?.id ?? null)"
          >
            <template #icon><Icon :glyph="arrowLeft" /></template>
          </MenuItem>
          <MenuItem
            value="right"
            label="Move right"
            shortcut="alt+arrowright"
            :disabled="position >= data.length - 1"
            @select="props.table.moveColumn(props.column.id, data[position + 2]?.id ?? null)"
          >
            <template #icon><Icon :glyph="arrowRight" /></template>
          </MenuItem>
        </template>
        <MenuItem v-if="pinnable" value="freeze" :label="isLastFrozen ? 'Unfreeze columns' : 'Freeze up to here'" @select="freeze">
          <template #icon><Icon :glyph="sidebar" /></template>
        </MenuItem>
      </DropdownContent>
    </DropdownMenu>
    <span v-else data-part="head-content">
      <span v-if="props.column.icon !== undefined" data-part="head-icon" aria-hidden="true">
        <component :is="props.column.icon" />
      </span>
      <span data-part="head-label">{{ props.column.header ?? label }}</span>
      <span v-if="sortable" data-part="sort" :data-direction="direction" aria-hidden="true">
        <Icon :glyph="arrowUp" />
      </span>
    </span>
    <div
      v-if="props.resizable"
      data-part="resizer"
      :data-column="props.column.id"
      role="separator"
      tabindex="0"
      aria-orientation="vertical"
      :aria-label="`Resize ${label}`"
      :aria-valuenow="Math.round(props.table.columnSizing[props.column.id] ?? props.column.width ?? 0) || undefined"
      aria-valuemin="64"
      @click.stop
    ></div>
  </TableHead>
</template>
