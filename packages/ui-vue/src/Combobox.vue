<script setup lang="ts">
import { comboboxSelection, createListController, normalizeItems } from "@zerx-ui/core/combobox";
import { createItemLabel } from "@zerx-ui/core/menu";
import { computed, provide, shallowRef } from "vue";
import { useControllable } from "./adapter.ts";
import { comboboxKey, comboboxProps } from "./combobox.props.ts";
import { useMenuRootState } from "./menu-root.ts";

const props = defineProps(comboboxProps);
const emit = defineEmits<{
  "update:value": [value: string | string[]];
  valueChange: [value: string | string[]];
  "update:open": [open: boolean];
  openChange: [open: boolean];
}>();
defineSlots<{ default?(): unknown }>();

const controller = createListController();
const root = useMenuRootState(props, (next) => {
  emit("update:open", next);
  emit("openChange", next);
});
const value = useControllable<string | string[]>(
  () => props.value,
  props.defaultValue ?? (props.multiple ? [] : ""),
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const items = computed(() => normalizeItems(props.items));
const selected = computed(() => comboboxSelection(value.value));
const draft = shallowRef<string | null>(null);
const query = shallowRef("");

provide(comboboxKey, {
  controller,
  root,
  items: () => items.value,
  multiple: () => props.multiple,
  selected: () => selected.value,
  setSelected: (next) => (value.value = props.multiple ? next : (next[0] ?? "")),
  initial: comboboxSelection(props.defaultValue),
  draft: () => draft.value,
  setDraft: (next) => (draft.value = next),
  query: () => query.value,
  setQuery: (next) => (query.value = next),
  filter: () => props.filter,
  onCreate: () => props.onCreate,
  createLabel: (text) => (props.createLabel ?? createItemLabel)(text),
  hideSelected: () => props.hideSelected,
  name: () => props.name,
  required: () => props.required,
});
</script>

<template>
  <slot />
</template>
