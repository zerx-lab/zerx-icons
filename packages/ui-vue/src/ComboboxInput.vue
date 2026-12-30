<script setup lang="ts">
/** 单选字段。 */
import { comboboxFieldProps } from "./combobox.props.ts";
import ComboboxField from "./ComboboxField.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(comboboxFieldProps);
defineSlots<{ icon?(): unknown }>();
</script>

<template>
  <ComboboxField v-bind="{ ...$attrs, ...props }">
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
  </ComboboxField>
</template>
