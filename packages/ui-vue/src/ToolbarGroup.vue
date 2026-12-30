<script setup lang="ts">
import { accordionValues } from "@zerx-ui/core/accordion";
import { toolbarGroupAttrs, toolbarGroupToggle } from "@zerx-ui/core/toolbar";
import { provide } from "vue";
import { useControllable } from "./adapter.ts";
import { toolbarGroupKey, toolbarGroupProps } from "./toolbar.props.ts";

const props = defineProps(toolbarGroupProps);
const emit = defineEmits<{ "update:value": [value: string | string[]]; valueChange: [value: string | string[]] }>();
defineSlots<{ default?(): unknown }>();

const values = useControllable<readonly string[]>(
  () => (props.value === undefined ? undefined : accordionValues(props.value)),
  accordionValues(props.defaultValue),
  (next) => {
    const out = props.type === "single" ? (next[0] ?? "") : [...next];
    emit("update:value", out);
    emit("valueChange", out);
  },
);

provide(toolbarGroupKey, {
  type: () => props.type,
  values: () => values.value,
  toggle: (item) => {
    if (!props.type) return;
    const next = toolbarGroupToggle(values.value, item, props.type);
    if (next) values.value = next;
  },
});
</script>

<template>
  <div v-bind="toolbarGroupAttrs({ type: props.type, label: props.label })">
    <slot />
  </div>
</template>
