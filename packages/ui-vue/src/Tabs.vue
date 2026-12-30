<script setup lang="ts">
import { provide, shallowRef, useId } from "vue";
import { tabsKey, tabsProps } from "./tabs.props.ts";

const props = defineProps(tabsProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();
defineSlots<{ default?(): unknown }>();

const inner = shallowRef(props.defaultValue);

provide(tabsKey, {
  value: () => props.value ?? inner.value,
  setValue: (next) => {
    if (props.value === undefined) inner.value = next;
    emit("update:value", next);
    emit("valueChange", next);
  },
  setFallback: (next) => (inner.value ??= next),
  baseId: useId(),
  activeLabel: () => props.activeLabel,
  size: () => props.size,
});
</script>

<template>
  <slot />
</template>
