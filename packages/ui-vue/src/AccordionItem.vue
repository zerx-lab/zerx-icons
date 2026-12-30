<script setup lang="ts">
import { accordionIds, accordionItemAttrs } from "@zerx-ui/core/accordion";
import { computed, inject, provide, useId } from "vue";
import { accordionItemKey, accordionItemProps, accordionKey } from "./accordion.props.ts";

const props = defineProps(accordionItemProps);
defineSlots<{ default?(): unknown }>();

const root = inject(accordionKey, null);
if (!root) throw new Error("AccordionItem 要放在 <Accordion> 或 <AccordionGroup> 里");
const open = computed(() => root.open().includes(props.value));
provide(accordionItemKey, {
  value: () => props.value,
  open: () => open.value,
  disabled: () => props.disabled,
  ids: accordionIds(useId()),
});
</script>

<template>
  <div
    v-bind="
      accordionItemAttrs({
        value: props.value,
        open,
        disabled: props.disabled,
        highlight: root.highlight() ?? props.highlight,
      })
    "
  >
    <div data-part="tint" aria-hidden="true"></div>
    <slot />
  </div>
</template>
