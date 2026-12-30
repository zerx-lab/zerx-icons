<script setup lang="ts">
import { tableEmptyStyle } from "@zerx-ui/core/table";
import { tableEmptyProps } from "./table.props.ts";

const props = defineProps(tableEmptyProps);
defineSlots<{ default?(): unknown; action?(): unknown }>();
</script>

<template>
  <tr data-part="empty-row">
    <td data-part="empty" :colspan="props.columns" :style="tableEmptyStyle(props.rows)">
      <div data-part="empty-content">
        <p v-if="props.title" data-part="empty-title">{{ props.title }}</p>
        <p v-if="props.description" data-part="empty-description">{{ props.description }}</p>
        <slot />
        <div v-if="$slots.action" data-part="empty-action"><slot name="action" /></div>
      </div>
    </td>
  </tr>
</template>
