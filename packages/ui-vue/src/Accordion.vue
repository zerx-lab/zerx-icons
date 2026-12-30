<script setup lang="ts">
import { accordionAttrs } from "@zerx-ui/core/accordion";
import { useAccordionRoot } from "./accordion-root.ts";
import { accordionProps } from "./accordion.props.ts";

const props = defineProps(accordionProps);
const emit = defineEmits<{ "update:value": [value: string | string[]]; valueChange: [value: string | string[]] }>();
defineSlots<{ default?(): unknown }>();

const root = useAccordionRoot(
  props,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
  false,
);
</script>

<template>
  <div v-bind="accordionAttrs({ size: props.size })" :ref="root">
    <slot />
  </div>
</template>
