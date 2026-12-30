<script setup lang="ts">
import { menuEmptyAttrs } from "@zerx-ui/core/menu";
import { comboboxEmptyProps, useComboboxRows } from "./combobox.props.ts";

const props = defineProps(comboboxEmptyProps);
const slots = defineSlots<{ default?(): unknown; "all-selected"?(): unknown }>();

const rows = useComboboxRows();
const allSelected = () => rows().allSelected && (props.allSelected !== undefined || slots["all-selected"] !== undefined);
</script>

<template>
  <div v-bind="menuEmptyAttrs()">
    <template v-if="rows().empty">
      <slot v-if="allSelected()" name="all-selected">{{ props.allSelected }}</slot>
      <slot v-else />
    </template>
  </div>
</template>
