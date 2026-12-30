<script setup lang="ts">
/** 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。 */
import { columnLabel } from "@zerx-ui/core/data-table";
import { computed, shallowRef, type PropType } from "vue";
import { addableColumns } from "./data-table.props.ts";
import type { DataTableState } from "./data-table-state.ts";
import DropdownContent from "./DropdownContent.vue";
import DropdownEmpty from "./DropdownEmpty.vue";
import DropdownSearch from "./DropdownSearch.vue";
import MenuItem from "./MenuItem.vue";

const props = defineProps({
  table: { type: Object as PropType<DataTableState<unknown>>, required: true },
  align: { type: String as PropType<"start" | "end">, required: true },
});

const query = shallowRef("");
const columns = computed(() =>
  addableColumns(props.table).filter((column) => columnLabel(column).toLowerCase().includes(query.value.trim().toLowerCase())),
);

function pick(id: string): void {
  props.table.addFilter(id);
  props.table.setPageIndex(0);
}
</script>

<template>
  <DropdownContent :width="224" :align="props.align">
    <DropdownSearch placeholder="Filter by…" :value="query" @value-change="query = $event" />
    <MenuItem v-for="column in columns" :key="column.id" :value="column.id" :label="columnLabel(column)" @select="pick(column.id)">
      <template v-if="column.icon" #icon><component :is="column.icon" /></template>
    </MenuItem>
    <DropdownEmpty v-if="columns.length === 0">No columns match</DropdownEmpty>
  </DropdownContent>
</template>
