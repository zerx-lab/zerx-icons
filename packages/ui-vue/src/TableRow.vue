<script setup lang="ts">
import { tableRowAttrs } from "@zerx-ui/core/table";
import { computed, inject } from "vue";
import { tableRowProps, tableSelectionKey } from "./table.props.ts";

const props = defineProps(tableRowProps);
defineSlots<{ default?(): unknown }>();

const selection = inject(tableSelectionKey, null);
const selected = computed(() => props.index !== undefined && !!selection?.value.has(props.index));
</script>

<template>
  <tr v-bind="tableRowAttrs({ index: props.index, selected, keepRule: props.keepRule })">
    <slot />
  </tr>
</template>
