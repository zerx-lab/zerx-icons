<script setup lang="ts">
/** 多选字段:选中项显示为 chip。 */
import { comboboxFieldProps } from "./combobox.props.ts";
import ComboboxField from "./ComboboxField.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(comboboxFieldProps);
defineSlots<{ icon?(): unknown }>();
</script>

<template>
  <ComboboxField v-bind="{ ...$attrs, ...props }" chips>
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
  </ComboboxField>
</template>
