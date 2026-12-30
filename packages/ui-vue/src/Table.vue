<script setup lang="ts">
import { tableProps } from "./table.props.ts";
import TableFrame from "./TableFrame.vue";

const props = defineProps(tableProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <TableFrame :size="props.size" :selected-indices="props.selectedIndices" :snap-key="props.snapKey">
    <slot />
  </TableFrame>
</template>
