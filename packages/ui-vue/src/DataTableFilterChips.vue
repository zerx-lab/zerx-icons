<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import type { DataTableFilter } from "@zerx-ui/core/data-table";
import { plus } from "@zerx-ui/core/glyphs";
import * as collapse from "@zerx-ui/core/primitives/collapse";
import * as layout from "@zerx-ui/core/primitives/layout";
import { spring } from "@zerx-ui/core/tokens";
import { computed, onBeforeUnmount, onMounted, shallowRef, watch } from "vue";
import { useBehavior } from "./adapter.ts";
import Button from "./Button.vue";
import { addableColumns, dataTablePartProps } from "./data-table.props.ts";
import { dataTableGutter } from "./data-table-state.ts";
import DataTableChip from "./DataTableChip.vue";
import DataTableColumnPicker from "./DataTableColumnPicker.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import { useExiting } from "./list.ts";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTablePartProps);
defineSlots<{
  /** 排在 chip 行末尾,比如保存视图的按钮。 */
  actions?(): unknown;
}>();

onMounted(() => props.table.wiring.setChipRows(1));
onBeforeUnmount(() => props.table.wiring.setChipRows(-1));

const open = computed(() => props.table.columnFilters.length > 0 && !props.table.filtersHidden);
// 退场时内容保持最后的样子。
const filters = computed<DataTableFilter[]>((previous) =>
  open.value ? props.table.columnFilters : (previous ?? props.table.columnFilters),
);
const filterKey = (filter: DataTableFilter) => filter.id;
const { entries, remove } = useExiting(() => filters.value, filterKey);

// 整行收起分两步:各项先淡出(exit-fast),之后高度再收。
const lingering = shallowRef(open.value);
// 整行刚出现时在场的 chip 错开进场;首次渲染与加进已有行里的不错开。
const arriving = shallowRef<readonly string[]>([]);
watch(open, (value, _previous, onCleanup) => {
  arriving.value = value ? filters.value.map(filterKey) : [];
  if (value) {
    lingering.value = true;
    return;
  }
  const timer = window.setTimeout(() => (lingering.value = false), spring.fast.exit * 1000);
  onCleanup(() => window.clearTimeout(timer));
});
const arrivalOf = (key: string) => (arriving.value.includes(key) ? arriving.value.indexOf(key) : undefined);

const root = useBehavior(collapse.behavior, () => ({ open: open.value || lingering.value, tier: "moderate" as const }));
const CHIP_LIST = { tier: "moderate" } as const;
const list = useBehavior(layout.behavior, () => CHIP_LIST);
const adding = shallowRef(false);
</script>

<template>
  <div
    class="zx-data-table-chips"
    :data-zx-size="props.size"
    data-part="collapse"
    :data-closing="!open && lingering ? '' : undefined"
    :ref="root.ref"
    :style="{ '--zx-dt-gutter': `${dataTableGutter(props.table)}px` }"
  >
    <div data-part="collapse-content">
      <div data-part="list" class="zx-reveal-product-subtle" data-zx-layout="" :ref="list.ref">
        <DataTableChip
          v-for="entry in entries"
          :key="entry.key"
          :table="props.table"
          :filter="entry.item"
          :exiting="entry.exiting"
          :arriving="arrivalOf(entry.key)"
          @exited="remove"
        />
        <DropdownMenu v-if="addableColumns(props.table).length > 0" :open="adding" @open-change="adding = $event">
          <Tooltip content="Add filter" :open="adding ? false : undefined">
            <DropdownTrigger>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Add filter"
                :data-arriving="arriving.length ? '' : undefined"
                :style="arriving.length ? { '--zx-dt-chip-index': arriving.length - 1 } : undefined"
              >
                <Icon :glyph="plus" />
              </Button>
            </DropdownTrigger>
          </Tooltip>
          <DataTableColumnPicker :table="props.table" align="start" />
        </DropdownMenu>
        <slot name="actions" />
      </div>
    </div>
  </div>
</template>
