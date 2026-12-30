<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/command-menu.css";
import { commandMenuAttrs, commandMenuBehavior, commandMenuSections } from "@zerx-ui/core/command-menu";
import { computed, inject, provide, shallowRef, useId } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import {
  commandDialogKey,
  commandMenuKey,
  commandMenuProps,
  type CommandMenuItemData,
} from "./command-menu.props.ts";

const props = defineProps(commandMenuProps);
const emit = defineEmits<{
  /** 在行自身的 `onSelect` 之后。 */
  select: [item: CommandMenuItemData];
  "update:query": [query: string];
  queryChange: [query: string];
}>();
defineSlots<{ default?(): unknown }>();

const close = inject(commandDialogKey, null);
const query = useControllable<string>(
  () => props.query,
  props.defaultQuery,
  (next) => {
    emit("update:query", next);
    emit("queryChange", next);
  },
);
const draft = shallowRef<string | null>(null);
const active = shallowRef<string | null>(null);
const tabs = shallowRef(false);
const sections = computed(() =>
  commandMenuSections({
    items: props.items,
    query: query.value,
    filter: props.filter,
    suggestions: props.suggestions,
    suggestionsLabel: props.suggestionsLabel,
  }),
);
const menu = useBehavior(commandMenuBehavior, () => ({
  inDialog: close !== null,
  onInput: (next: string, composing: boolean) => {
    draft.value = composing ? next : null;
    if (!composing) query.value = next;
  },
  onActiveChange: (next: string | null) => (active.value = next),
}));

provide(commandMenuKey, {
  id: useId(),
  items: () => props.items,
  sections: () => sections.value,
  text: () => draft.value ?? query.value,
  setDraft: (next) => (draft.value = next),
  active: () => active.value,
  tabs: () => tabs.value,
  setTabs: (next) => (tabs.value = next),
  inDialog: close !== null,
  pick: (value) => {
    const item = props.items.find((other) => other.value === value);
    if (item) emit("select", item);
    if (props.closeOnSelect) close?.();
  },
});
</script>

<template>
  <div v-bind="commandMenuAttrs({ size: props.size })" :ref="menu.ref">
    <slot />
  </div>
</template>
