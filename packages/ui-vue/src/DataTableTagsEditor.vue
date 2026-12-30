<script setup lang="ts">
import { columnLabel, columnOptions, columnValue, type DataTableLines } from "@zerx-ui/core/data-table";
import { computed, shallowRef, type PropType } from "vue";
import type { ComboboxItemData } from "./combobox.props.ts";
import Combobox from "./Combobox.vue";
import ComboboxChips from "./ComboboxChips.vue";
import ComboboxContent from "./ComboboxContent.vue";
import ComboboxEmpty from "./ComboboxEmpty.vue";
import ComboboxList from "./ComboboxList.vue";
import type { DataTableColumn } from "./data-table-state.ts";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  lines: [Number, String] as PropType<DataTableLines>,
});
const emit = defineEmits<{ change: [value: unknown] }>();

const value = computed(() => {
  const raw = columnValue(props.column, props.row);
  return Array.isArray(raw) ? raw.map(String) : [];
});
const created = shallowRef<string[]>([]);
const items = computed(() => {
  const list: ComboboxItemData[] = columnOptions(props.column).map((option) => ({
    value: option.value,
    label: option.label,
    color: option.color ?? "gray",
  }));
  for (const extra of [...value.value, ...created.value]) {
    if (!list.some((item) => item.value === extra)) list.push({ value: extra, label: extra, color: "gray" });
  }
  return list;
});
function create(query: string): ComboboxItemData {
  created.value = [...created.value, query];
  return { value: query, label: query, color: "gray" };
}
</script>

<template>
  <div data-part="editor" data-kind="tags" :data-lines="props.lines">
    <Combobox
      multiple
      :items="items"
      :value="value"
      :on-create="props.column.creatable ? create : undefined"
      @value-change="emit('change', $event)"
    >
      <ComboboxChips
        variant="borderless"
        :placeholder="props.column.placeholder ?? ''"
        :aria-label="columnLabel(props.column)"
      />
      <ComboboxContent>
        <ComboboxEmpty>No tags match</ComboboxEmpty>
        <ComboboxList />
      </ComboboxContent>
    </Combobox>
  </div>
</template>
