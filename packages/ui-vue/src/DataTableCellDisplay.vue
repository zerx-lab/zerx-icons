<script setup lang="ts">
/** 单元格静止时的内容。 */
import { columnOptions, columnValue, dateKey, isEmptyValue, valueText, type DataTableLines } from "@zerx-ui/core/data-table";
import type { BadgeColor } from "@zerx-ui/core/badge";
import { dateFormatter, toUTCDate } from "@zerx-ui/core/date";
import { computed, type PropType, type Slot } from "vue";
import Badge from "./Badge.vue";
import type { DataTableColumn } from "./data-table-state.ts";
import { SlotOutlet } from "./menu-root.ts";

const props = defineProps({
  column: { type: Object as PropType<DataTableColumn<unknown>>, required: true },
  row: { type: null as unknown as PropType<unknown>, required: true },
  lines: [Number, String] as PropType<DataTableLines>,
  /** `DataTable` 的 `cell-<id>` 插槽。 */
  cellSlot: Function as PropType<Slot>,
});

const value = computed(() => columnValue(props.column, props.row));
const options = computed(() => columnOptions(props.column));
const tags = computed(() =>
  (value.value as unknown[]).map((each) => {
    const option = options.value.find((item) => item.value === String(each));
    return { color: (option?.color ?? "gray") as BadgeColor, label: option?.label ?? String(each) };
  }),
);
const picked = computed(() => options.value.find((each) => each.value === String(value.value)));
const date = computed(() => {
  if (props.column.type !== "date" && !(value.value instanceof Date)) return null;
  const key = dateKey(value.value);
  const formatted = key
    ? dateFormatter("en-US", { month: "short", day: "numeric", year: "numeric" }).format(toUTCDate(key))
    : "";
  return formatted || valueText(value.value);
});
const href = computed(() => {
  const text = String(value.value);
  if (props.column.href) return props.column.href.replace("{value}", encodeURIComponent(text));
  return /^[a-z][a-z0-9+.-]*:/i.test(text) ? text : `https://${text}`;
});
const external = computed(() => /^https?:/i.test(href.value));
</script>

<template>
  <SlotOutlet v-if="props.cellSlot" :render="() => props.cellSlot!({ row: props.row, value })" />
  <template v-else-if="props.column.type === 'tags'">
    <span v-if="Array.isArray(value)" data-part="tags" :data-lines="props.lines">
      <Badge v-for="(tag, index) in tags" :key="index" :color="tag.color">{{ tag.label }}</Badge>
    </span>
  </template>
  <template v-else-if="isEmptyValue(value)"></template>
  <template v-else-if="props.column.type === 'select'">
    <Badge v-if="picked?.color" variant="ghost" :color="picked.color as BadgeColor">{{ picked.label }}</Badge>
    <template v-else>{{ picked?.label ?? String(value) }}</template>
  </template>
  <template v-else-if="date !== null">{{ date }}</template>
  <a
    v-else-if="props.column.type === 'link'"
    data-part="link"
    :href="href"
    :target="external ? '_blank' : undefined"
    :rel="external ? 'noreferrer' : undefined"
  >{{ String(value) }}</a>
  <template v-else>{{ valueText(value) }}</template>
</template>
