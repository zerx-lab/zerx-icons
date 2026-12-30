<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { searchFieldBehavior, searchQuery } from "@zerx-ui/core/data-table";
import { search as searchGlyph } from "@zerx-ui/core/glyphs";
import { computed, shallowRef, useTemplateRef } from "vue";
import { useBehavior, vFieldValue } from "./adapter.ts";
import { dataTableSearchProps } from "./data-table.props.ts";
import Icon from "./Icon.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTableSearchProps);

const query = computed(() => searchQuery(props.table.search));
const label = computed(() => props.placeholder.replace(/…$/, ""));
const expanded = shallowRef(query.value !== "");
const open = computed(() => !props.collapsible || expanded.value || query.value !== "");
const input = useTemplateRef<HTMLInputElement>("input");
const button = useTemplateRef<HTMLButtonElement>("button");

const write = (next: string): void =>
  props.table.setSearch(props.column === undefined ? next : { column: props.column, query: next });

const field = useBehavior(searchFieldBehavior, () => ({
  open: open.value,
  width: props.width,
  onDismiss: () => {
    write("");
    expanded.value = false;
    if (props.collapsible) requestAnimationFrame(() => button.value?.focus());
  },
  firstRow: () => props.table.wiring.element?.querySelector<HTMLElement>("tbody tr[data-row-id][tabindex]"),
}));

function onBlur(): void {
  if (query.value === "") expanded.value = false;
}
function expand(): void {
  expanded.value = true;
  input.value?.focus();
}
</script>

<template>
  <div class="zx-data-table-search" :data-zx-size="props.size">
    <div data-part="field" :ref="field.ref">
      <Icon :glyph="searchGlyph" />
      <input
        ref="input"
        v-field-value="{ value: query }"
        type="search"
        :aria-label="label"
        :placeholder="props.placeholder"
        :tabindex="open ? undefined : -1"
        @input="write(($event.target as HTMLInputElement).value)"
        @blur="onBlur"
      />
      <Tooltip v-if="!open" :content="label">
        <button ref="button" type="button" :aria-label="label" @click="expand"></button>
      </Tooltip>
    </div>
  </div>
</template>
