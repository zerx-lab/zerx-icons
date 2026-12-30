<script setup lang="ts">
import { tableHeadAttrs } from "@zerx-ui/core/table";
import { computed } from "vue";
import { tableHeadProps } from "./table.props.ts";

const props = defineProps(tableHeadProps);
defineSlots<{ default?(): unknown }>();

// 定宽列三个都要给:只给宽度时自动表格布局仍会把它压窄。
const sizing = computed(() => {
  if (props.width === undefined) return undefined;
  const width = `${props.width}px`;
  return { inlineSize: width, minInlineSize: width, maxInlineSize: width };
});
</script>

<template>
  <th v-bind="tableHeadAttrs({ hoverIndex: props.hoverIndex, align: props.align })" :style="sizing">
    <slot />
  </th>
</template>
