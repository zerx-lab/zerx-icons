<script setup lang="ts">
import { tableCellAttrs } from "@zerx-ui/core/table";
import { tableCellProps } from "./table.props.ts";

const props = defineProps(tableCellProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <td v-bind="tableCellAttrs({ align: props.align })">
    <slot />
  </td>
</template>
