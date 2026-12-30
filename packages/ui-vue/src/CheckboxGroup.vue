<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox-group.css";
import { checkboxGroupAttrs, checkboxGroupBehavior } from "@zerx-ui/core/checkbox-group";
import { provide } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { checkboxGroupKey, checkboxGroupProps } from "./checkbox-group.props.ts";

const props = defineProps(checkboxGroupProps);
const emit = defineEmits<{ "update:value": [value: string[]]; valueChange: [value: string[]] }>();
defineSlots<{ default?(): unknown }>();

const selected = useControllable<string[]>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
provide(checkboxGroupKey, () => selected.value);

const group = useBehavior(checkboxGroupBehavior, () => ({
  value: selected.value,
  onValueChange: (next: string[]) => (selected.value = next),
}));
</script>

<template>
  <div v-bind="checkboxGroupAttrs({ size: props.size, ariaLabel: props.ariaLabel })" :ref="group.ref">
    <div data-part="merge-layer" aria-hidden="true"></div>
    <div data-part="highlight" aria-hidden="true"></div>
    <slot />
    <div data-part="focus-ring" aria-hidden="true"></div>
  </div>
</template>
