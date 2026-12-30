<script setup lang="ts">
import { columnLabel, columnValue, valueText, type DataTableLines } from "@zerx-ui/core/data-table";
import { computed, shallowRef, type PropType, type Slot } from "vue";
import { vFieldValue } from "./adapter.ts";
import type { DataTableColumn } from "./data-table-state.ts";
import DataTableCellDisplay from "./DataTableCellDisplay.vue";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  lines: [Number, String] as PropType<DataTableLines>,
  cellSlot: Function as PropType<Slot>,
});
const emit = defineEmits<{ change: [value: unknown] }>();

const value = computed(() => valueText(columnValue(props.column, props.row)));
const link = computed(() => props.column.type === "link");
const editing = shallowRef(false);
const single = computed(() => props.lines === undefined || props.lines === 1);
/**
 * 链接与单行文本静止时显示内容本身(放不下有省略号);文本域一直在(换节点会丢焦点)。
 * 静止的链接只占链接一个 tab stop。
 */
const resting = computed(() => !editing.value && value.value !== "" && (link.value || single.value));

function onFocus(event: FocusEvent): void {
  const fromRest = resting.value;
  editing.value = true;
  // 从静止态进来时光标放到末尾。
  if (fromRest) (event.target as HTMLTextAreaElement).setSelectionRange(value.value.length, value.value.length);
}
function onBlur(): void {
  editing.value = false;
  // 没带协议的链接补 https://。
  if (link.value && value.value && !/^[a-z][a-z0-9+.-]*:/i.test(value.value)) emit("change", `https://${value.value}`);
}
function onInput(event: Event): void {
  const text = (event.target as HTMLTextAreaElement).value;
  emit("change", single.value ? text.replaceAll("\n", " ") : text);
}
</script>

<template>
  <div data-part="editor" :data-kind="link ? 'link' : 'text'" :data-lines="props.lines">
    <div v-if="resting" data-part="cell-content">
      <DataTableCellDisplay :column="props.column" :row="props.row" :lines="props.lines" :cell-slot="props.cellSlot" />
    </div>
    <textarea
      v-field-value="{ value }"
      :rows="single ? 1 : 2"
      :placeholder="props.column.placeholder"
      :aria-label="columnLabel(props.column)"
      spellcheck="false"
      :data-resting="resting ? '' : undefined"
      :tabindex="resting && link ? -1 : undefined"
      @focus="onFocus"
      @blur="onBlur"
      @input="onInput"
    ></textarea>
  </div>
</template>
