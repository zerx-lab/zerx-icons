<script setup lang="ts">
/** 各类型单元格的编辑器。 */
import { columnLabel, columnValue, dateKey, writeDate, type DataTableLines } from "@zerx-ui/core/data-table";
import type { CalendarValue } from "@zerx-ui/core/calendar";
import type { PropType, Slot } from "vue";
import type { DataTableColumn } from "./data-table-state.ts";
import DataTableNumberEditor from "./DataTableNumberEditor.vue";
import DataTableSelectEditor from "./DataTableSelectEditor.vue";
import DataTableTagsEditor from "./DataTableTagsEditor.vue";
import DataTableTextEditor from "./DataTableTextEditor.vue";
import DatePicker from "./DatePicker.vue";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  lines: [Number, String] as PropType<DataTableLines>,
  cellSlot: Function as PropType<Slot>,
});
const emit = defineEmits<{ change: [value: unknown] }>();

function pickDate(next: CalendarValue): void {
  emit("change", writeDate(columnValue(props.column, props.row), typeof next === "string" ? next : null));
}
</script>

<template>
  <DataTableNumberEditor
    v-if="props.column.type === 'number'"
    :column="props.column"
    :row="props.row"
    @change="emit('change', $event)"
  />
  <DataTableTagsEditor
    v-else-if="props.column.type === 'tags'"
    :column="props.column"
    :row="props.row"
    :lines="props.lines"
    @change="emit('change', $event)"
  />
  <DataTableSelectEditor
    v-else-if="props.column.type === 'select'"
    :column="props.column"
    :row="props.row"
    :lines="props.lines"
    :cell-slot="props.cellSlot"
    @change="emit('change', $event)"
  />
  <div v-else-if="props.column.type === 'date'" data-part="editor" data-kind="date">
    <DatePicker
      variant="ghost"
      :aria-label="columnLabel(props.column)"
      :placeholder="props.column.placeholder ?? 'Pick a date'"
      :value="dateKey(columnValue(props.column, props.row))"
      @value-change="pickDate"
    />
  </div>
  <DataTableTextEditor
    v-else
    :column="props.column"
    :row="props.row"
    :lines="props.lines"
    :cell-slot="props.cellSlot"
    @change="emit('change', $event)"
  />
</template>
