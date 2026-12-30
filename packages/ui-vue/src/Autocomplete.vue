<script setup lang="ts">
import {
  autocompleteCompletion,
  autocompletePopup,
  autocompleteRows,
  createAutocompleteController,
  type AutocompletePopup,
} from "@zerx-ui/core/autocomplete";
import { normalizeItems } from "@zerx-ui/core/combobox";
import { computed, onScopeDispose, provide, shallowRef } from "vue";
import { useControllable } from "./adapter.ts";
import { autocompleteKey, autocompleteProps } from "./autocomplete.props.ts";
import { useMenuRootState } from "./menu-root.ts";

const props = defineProps(autocompleteProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string];
  "update:open": [open: boolean];
  openChange: [open: boolean];
}>();
defineSlots<{ default?(): unknown }>();

const controller = createAutocompleteController();
const root = useMenuRootState(props, (next) => {
  emit("update:open", next);
  emit("openChange", next);
});
const value = useControllable<string>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const draft = shallowRef<string | null>(null);
const data = computed(() => normalizeItems(props.items));
const highlight = shallowRef(controller.snapshot);
onScopeDispose(controller.subscribe(() => (highlight.value = controller.snapshot)));
const rows = computed(() =>
  autocompleteRows({ items: data.value, query: value.value, filter: props.filter, limit: props.limit }),
);
// 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动。
const popup = computed<AutocompletePopup>((previous) =>
  autocompletePopup({
    open: root.open() && !props.disabled,
    query: value.value,
    rows: rows.value.rows.length,
    loading: props.loading,
    wasShown: previous?.shown ?? false,
    wasEmpty: previous?.wasEmpty ?? false,
  }),
);
const text = computed(() => draft.value ?? value.value);
const completion = computed(() =>
  props.inlineComplete && popup.value.shown && draft.value === null
    ? autocompleteCompletion(text.value, rows.value.rows, highlight.value)
    : null,
);

provide(autocompleteKey, {
  controller,
  root,
  shown: () => popup.value.shown,
  empty: () => popup.value.empty,
  loading: () => props.loading,
  items: () => data.value,
  value: () => value.value,
  setValue: (next) => (value.value = next),
  text: () => text.value,
  setDraft: (next) => (draft.value = next),
  completion: () => completion.value,
  rows: () => rows.value,
});
</script>

<template>
  <slot />
</template>
