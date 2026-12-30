<script setup lang="ts">
import { columnLabel, columnOptions, columnValue, valueText, type DataTableLines } from "@zerx-ui/core/data-table";
import { computed, type PropType, type Slot } from "vue";
import { badgeDot } from "./data-table.props.ts";
import type { DataTableColumn } from "./data-table-state.ts";
import DataTableCellDisplay from "./DataTableCellDisplay.vue";
import DropdownContent from "./DropdownContent.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import MenuItem from "./MenuItem.vue";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  lines: [Number, String] as PropType<DataTableLines>,
  cellSlot: Function as PropType<Slot>,
});
const emit = defineEmits<{ change: [value: unknown] }>();

const value = computed(() => valueText(columnValue(props.column, props.row)));
</script>

<template>
  <div data-part="editor" data-kind="select">
    <DropdownMenu>
      <DropdownTrigger>
        <button type="button" data-part="select-trigger" :aria-label="`${columnLabel(props.column)}: ${value || 'empty'}`">
          <DataTableCellDisplay v-if="value" :column="props.column" :row="props.row" :lines="props.lines" :cell-slot="props.cellSlot" />
          <span v-else data-part="placeholder">{{ props.column.placeholder ?? "Select" }}</span>
        </button>
      </DropdownTrigger>
      <DropdownContent :width="224" align="start">
        <MenuItem
          v-for="option in columnOptions(props.column)"
          :key="option.value"
          :value="option.value"
          :label="option.label"
          :checked="option.value === value"
          @select="emit('change', option.value)"
        >
          <template v-if="option.color" #leading>
            <span class="zx-data-table-dot" :style="{ background: badgeDot(option.color) }"></span>
          </template>
        </MenuItem>
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
