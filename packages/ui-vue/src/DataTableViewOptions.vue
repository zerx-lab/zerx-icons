<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { columnLabel, reorderBehavior, type DataTableLines } from "@zerx-ui/core/data-table";
import { grip, sliders } from "@zerx-ui/core/glyphs";
import { computed, nextTick, shallowRef, type ComponentPublicInstance } from "vue";
import { useBehavior } from "./adapter.ts";
import Button from "./Button.vue";
import { useKeptFocus } from "./data-table-focus.ts";
import { dataTableViewOptionsProps } from "./data-table.props.ts";
import DropdownContent from "./DropdownContent.vue";
import DropdownLabel from "./DropdownLabel.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownSeparator from "./DropdownSeparator.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import MenuItem from "./MenuItem.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTableViewOptionsProps);

const open = shallowRef(false);
const data = computed(() => props.table.columns.filter((column) => !column.helper));
useKeptFocus(() => data.value);
const listed = computed(() => data.value.filter((column) => column.hideable !== false));
const wrappable = computed(() => data.value.filter((column) => column.lines !== undefined));
const wrapped = computed(
  () => wrappable.value.length > 0 && wrappable.value.every((column) => props.table.linesOf(column) === "wrap"),
);
const list = useBehavior(reorderBehavior, () => ({
  items: "[data-reorder-id]",
  axis: "y" as const,
  handle: ".zx-data-table-grip",
  keys: true,
  onMove: props.table.moveColumn,
}));
// 弹层经 Teleport,组件引用拿不到面板:从里面的标题往外找。引用写入时节点还没插进面板,等这一轮补丁做完。
function panelRef(label: Element | ComponentPublicInstance | null): void {
  const element = label && "$el" in label ? (label.$el as Element) : null;
  if (!element) return list.ref(null);
  void nextTick(() => list.ref(element.closest(".zx-menu-popup")));
}

function wrap(next: boolean): void {
  const lines: Record<string, DataTableLines> = { ...props.table.columnLines };
  for (const column of wrappable.value) {
    lines[column.id] = next ? "wrap" : column.lines === "wrap" ? 1 : (column.lines as DataTableLines);
  }
  props.table.setColumnLines(lines);
}
const visible = (id: string) => props.table.columnVisibility[id] !== false;
const toggle = (id: string): void => props.table.setColumnVisibility({ ...props.table.columnVisibility, [id]: !visible(id) });
</script>

<template>
  <DropdownMenu :open="open" :size="props.size" @open-change="open = $event">
    <Tooltip :content="props.label" :open="open ? false : undefined">
      <DropdownTrigger>
        <Button :data-zx-size="props.size" variant="ghost" size="icon" :aria-label="props.label">
          <Icon :glyph="sliders" />
        </Button>
      </DropdownTrigger>
    </Tooltip>
    <DropdownContent align="end" :width="224" multiple>
      <template v-if="wrappable.length > 0">
        <MenuItem value="__wrap" label="Wrap text" :checked="wrapped" :close-on-click="false" @select="wrap(!wrapped)" />
        <DropdownSeparator />
      </template>
      <DropdownLabel :ref="panelRef">{{ props.label }}</DropdownLabel>
      <MenuItem
        v-for="column in listed"
        :key="column.id"
        :value="column.id"
        :label="columnLabel(column)"
        :checked="visible(column.id)"
        :close-on-click="false"
        :data-reorder-id="column.id"
        @select="toggle(column.id)"
      >
        <template v-if="column.icon" #icon><component :is="column.icon" /></template>
        <template #leading>
          <span class="zx-data-table-grip" aria-hidden="true"><Icon :glyph="grip" /></span>
        </template>
      </MenuItem>
    </DropdownContent>
  </DropdownMenu>
</template>
