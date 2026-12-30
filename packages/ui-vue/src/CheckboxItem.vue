<script setup lang="ts">
import { checkboxBoxAttrs, checkboxItemAttrs } from "@zerx-ui/core/checkbox-group";
import { computed, inject } from "vue";
import CheckboxMark from "./CheckboxMark.vue";
import { checkboxGroupKey, checkboxItemProps } from "./checkbox-group.props.ts";

const props = defineProps(checkboxItemProps);
const selected = inject(checkboxGroupKey, () => []);
const checked = computed(() => selected().includes(props.value));
</script>

<template>
  <div v-bind="checkboxItemAttrs({ value: props.value, label: props.label, checked })">
    <span v-bind="checkboxBoxAttrs(checked)"><CheckboxMark /></span>
    <span data-part="text">
      <span aria-hidden="true">{{ props.label }}</span>
      <span>{{ props.label }}</span>
    </span>
  </div>
</template>
