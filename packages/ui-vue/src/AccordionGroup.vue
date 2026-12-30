<script setup lang="ts">
import { accordionAttrs } from "@zerx-ui/core/accordion";
import { useAccordionRoot } from "./accordion-root.ts";
import { accordionGroupProps } from "./accordion.props.ts";

const props = defineProps(accordionGroupProps);
const emit = defineEmits<{ "update:value": [value: string | string[]]; valueChange: [value: string | string[]] }>();
defineSlots<{ default?(): unknown }>();

const root = useAccordionRoot(
  props,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
  true,
);
</script>

<template>
  <div v-bind="accordionAttrs({ group: true, size: props.size })" :ref="root">
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="focus-ring" aria-hidden="true"></div>
    <slot />
  </div>
</template>
