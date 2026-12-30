<script setup lang="ts">
/** 表体的一行。属性只有决定画面的数据:数据一换节点对象全部重建,所以节点拆开传。 */
import type { DataTableLines } from "@zerx-ui/core/data-table";
import { chevronRight, dots, grip } from "@zerx-ui/core/glyphs";
import { computed, type PropType, type Slots } from "vue";
import Button from "./Button.vue";
import Checkbox from "./Checkbox.vue";
import type { DataTablePin, DataTableRowLive } from "./data-table.props.ts";
import type { DataTableColumn } from "./data-table-state.ts";
import DataTableCellDisplay from "./DataTableCellDisplay.vue";
import DataTableCellEditor from "./DataTableCellEditor.vue";
import DataTableRowMenu from "./DataTableRowMenu.vue";
import DropdownContent from "./DropdownContent.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import MenuItem from "./MenuItem.vue";
import TableCell from "./TableCell.vue";
import TableRow from "./TableRow.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps({
  live: { type: Object as PropType<DataTableRowLive>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  id: { type: String, required: true },
  depth: { type: Number, required: true },
  parentId: String,
  position: { type: Number, required: true },
  siblings: { type: Number, required: true },
  childCount: { type: Number, required: true },
  index: { type: Number, required: true },
  /** 下一行还是子行。 */
  inGroup: Boolean,
  selected: Boolean,
  partial: Boolean,
  expanded: Boolean,
  rowIndex: { type: Number, required: true },
  columns: { type: Array as PropType<DataTableColumn<unknown>[]>, required: true },
  pins: { type: Array as PropType<DataTablePin[]>, required: true },
  lines: { type: Array as PropType<(DataTableLines | undefined)[]>, required: true },
  firstData: { type: Number, required: true },
  tree: Boolean,
  focusable: Boolean,
  movableRows: Boolean,
  editable: Boolean,
  actions: Function as PropType<DataTableColumn<unknown>["actions"]>,
  menuOpen: Boolean,
  /** `DataTable` 的插槽,取 `cell-<id>`。 */
  cellSlots: { type: Object as PropType<Slots>, required: true },
});

const expandable = computed(() => props.childCount > 0);
const selectable = computed(() => props.columns.some((column) => column.helper === "select"));
const guide = computed(() =>
  props.expanded ? "start" : props.depth > 0 ? (props.inGroup ? "line" : "end") : undefined,
);
const items = computed(() => props.actions?.(props.row));
const expandText = computed(() => `${props.expanded ? "Collapse" : "Expand"} ${props.childCount}`);
const onMenuOpen = (open: boolean) => props.live.setMenuRow(open ? props.id : null);
const editing = (column: DataTableColumn<unknown>) => column.editable === true && props.editable;
const onFocusin = (column: DataTableColumn<unknown>) =>
  editing(column)
    ? (event: FocusEvent) => {
        // 只有编辑器冻结行序:展开按钮和链接拿到焦点时立刻放开,子行当场出现。
        if ((event.target as Element).closest("[data-part='expander'], [data-part='link']")) props.live.unfreeze();
        else props.live.hold(event.currentTarget as HTMLElement);
      }
    : undefined;
const onFocusout = (column: DataTableColumn<unknown>) =>
  editing(column) ? (event: FocusEvent) => props.live.release(event.currentTarget as HTMLElement) : undefined;
const change = (column: DataTableColumn<unknown>, value: unknown) =>
  props.live.edit(props.id, props.row, column.id, value);
const slotOf = (column: DataTableColumn<unknown>) => props.cellSlots[`cell-${column.id}`];
</script>

<template>
  <DataTableRowMenu :items="items" @open-change="onMenuOpen">
    <TableRow
      :index="props.index"
      :data-row-id="props.id"
      :data-depth="props.depth"
      :data-parent-id="props.parentId"
      :data-selectable="selectable ? '' : undefined"
      :data-expandable="expandable ? '' : undefined"
      :data-expanded="props.expanded ? '' : undefined"
      :data-menu-open="props.menuOpen ? '' : undefined"
      :data-group-inner="props.inGroup ? '' : undefined"
      :aria-selected="props.focusable && selectable ? props.selected : undefined"
      :aria-level="props.tree && props.focusable ? props.depth + 1 : undefined"
      :aria-expanded="props.focusable && expandable ? props.expanded : undefined"
      :aria-posinset="props.tree && props.focusable ? props.position : undefined"
      :aria-setsize="props.tree && props.focusable ? props.siblings : undefined"
      :aria-rowindex="props.focusable ? props.rowIndex : undefined"
    >
      <template v-for="(column, at) in props.columns" :key="column.id">
        <TableCell v-if="column.helper === 'select'" :data-column="column.id" data-helper="select" v-bind="props.pins[at]">
          <span data-part="line-box">
            <Tooltip :content="props.selected ? 'Unselect' : 'Select'" shortcut="x" :hoverable="false">
              <Checkbox :checked="props.selected" :indeterminate="props.partial" tabindex="-1" aria-label="Select row" />
            </Tooltip>
          </span>
        </TableCell>
        <TableCell v-else-if="column.helper === 'handle'" :data-column="column.id" data-helper="handle" v-bind="props.pins[at]">
          <Tooltip
            v-if="props.movableRows && props.depth === 0"
            content="Drag to move"
            shortcut="alt+arrowup+arrowdown"
            :hoverable="false"
          >
            <button
              type="button"
              data-part="handle"
              tabindex="-1"
              aria-label="Drag to move row"
              aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
            >
              <Icon :glyph="grip" />
            </button>
          </Tooltip>
        </TableCell>
        <TableCell v-else-if="column.helper === 'actions'" :data-column="column.id" data-helper="actions" v-bind="props.pins[at]">
          <span data-part="line-box">
            <DropdownMenu @open-change="onMenuOpen">
              <DropdownTrigger>
                <Button variant="ghost" size="icon" data-part="row-actions" :aria-label="column.label ?? 'Row actions'">
                  <Icon :glyph="dots" />
                </Button>
              </DropdownTrigger>
              <DropdownContent :width="224" align="end">
                <MenuItem
                  v-for="action in items"
                  :key="action.label"
                  :value="action.label"
                  :label="action.label"
                  :destructive="action.destructive"
                  :disabled="action.disabled"
                  @select="action.onSelect"
                >
                  <template v-if="action.icon" #icon><component :is="action.icon" /></template>
                </MenuItem>
              </DropdownContent>
            </DropdownMenu>
          </span>
        </TableCell>
        <TableCell
          v-else
          :data-column="column.id"
          v-bind="props.pins[at]"
          :align="column.align"
          :data-numeric="column.type === 'number' || column.type === 'date' ? '' : undefined"
          :data-editable="editing(column) ? '' : undefined"
          :data-editor="editing(column) ? (column.type ?? 'text') : undefined"
          :data-guide="props.tree && at === props.firstData ? guide : undefined"
          @focusin="onFocusin(column)?.($event)"
          @focusout="onFocusout(column)?.($event)"
        >
          <div v-if="props.tree && at === props.firstData" data-part="tree">
            <span data-part="expander-slot">
              <Tooltip v-if="expandable" :content="expandText" :hoverable="false">
                <button
                  type="button"
                  data-part="expander"
                  tabindex="-1"
                  :aria-expanded="props.expanded"
                  :aria-label="`${expandText} ${props.childCount === 1 ? 'sub-row' : 'sub-rows'}`"
                  @click="props.live.table.setExpanded(props.id, !props.expanded)"
                >
                  <Icon :glyph="chevronRight" />
                </button>
              </Tooltip>
            </span>
            <DataTableCellEditor
              v-if="editing(column)"
              :column="column"
              :row="props.row"
              :lines="props.lines[at]"
              :cell-slot="slotOf(column)"
              @change="change(column, $event)"
            />
            <div v-else data-part="cell-content" :data-lines="props.lines[at]">
              <DataTableCellDisplay :column="column" :row="props.row" :lines="props.lines[at]" :cell-slot="slotOf(column)" />
            </div>
          </div>
          <template v-else>
            <DataTableCellEditor
              v-if="editing(column)"
              :column="column"
              :row="props.row"
              :lines="props.lines[at]"
              :cell-slot="slotOf(column)"
              @change="change(column, $event)"
            />
            <div v-else data-part="cell-content" :data-lines="props.lines[at]">
              <DataTableCellDisplay :column="column" :row="props.row" :lines="props.lines[at]" :cell-slot="slotOf(column)" />
            </div>
          </template>
        </TableCell>
      </template>
    </TableRow>
  </DataTableRowMenu>
</template>
