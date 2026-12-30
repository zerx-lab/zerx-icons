<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { dataTableTitleProps } from "./data-table.props.ts";
import { dataTableGutter } from "./data-table-state.ts";
import { Tag } from "./adapter.ts";

const props = defineProps(dataTableTitleProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <Tag :tag="props.as" class="zx-data-table-title" :data-zx-size="props.size" :style="{ '--zx-dt-gutter': `${dataTableGutter(props.table)}px` }">
    <slot />
  </Tag>
</template>
