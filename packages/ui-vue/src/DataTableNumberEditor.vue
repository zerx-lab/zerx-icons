<script setup lang="ts">
import { columnLabel, columnOptions, columnValue, isEmptyValue } from "@zerx-ui/core/data-table";
import { computed, type PropType } from "vue";
import type { ComboboxItemData } from "./combobox.props.ts";
import Combobox from "./Combobox.vue";
import ComboboxContent from "./ComboboxContent.vue";
import ComboboxEmpty from "./ComboboxEmpty.vue";
import ComboboxInput from "./ComboboxInput.vue";
import ComboboxList from "./ComboboxList.vue";
import type { DataTableColumn } from "./data-table-state.ts";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
});
const emit = defineEmits<{ change: [value: unknown] }>();

const value = computed(() => {
  const raw = columnValue(props.column, props.row);
  return isEmptyValue(raw) ? "" : String(raw);
});
const items = computed(() => {
  const choices = new Set((props.column.options ? columnOptions(props.column) : []).map((option) => Number(option.value)));
  if (value.value) choices.add(Number(value.value));
  return [...choices].sort((a, b) => a - b).map((number) => ({ value: String(number), label: String(number) }));
});
const parse = (query: string) => Number(query.trim().replace(",", "."));
const filter = (item: ComboboxItemData, query: string) => item.label.startsWith(query.trim());
function create(query: string): ComboboxItemData | void {
  const number = parse(query);
  if (query.trim() && Number.isFinite(number)) return { value: String(number), label: String(number) };
}
const createLabel = (query: string) => `Use ${parse(query)}`;
</script>

<template>
  <div data-part="editor" data-kind="number">
    <Combobox
      :items="items"
      :value="value"
      :filter="filter"
      :on-create="create"
      :create-label="createLabel"
      @value-change="emit('change', $event === '' ? null : parse(String($event)))"
    >
      <ComboboxInput
        variant="borderless"
        :placeholder="props.column.placeholder ?? 'Empty'"
        :aria-label="columnLabel(props.column)"
      />
      <ComboboxContent>
        <ComboboxEmpty>Type a number</ComboboxEmpty>
        <ComboboxList />
      </ComboboxContent>
    </Combobox>
  </div>
</template>
