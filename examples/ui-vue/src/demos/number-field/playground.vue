<script setup lang="ts">
import { NumberField } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    size?: "default" | "compact";
    min?: number;
    max?: number;
    step?: number;
    steppers?: boolean;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  }>(),
  { size: "default", min: 0, max: 100, step: 1, steppers: true },
);
</script>

<template>
  <div style="width: 176px">
    <NumberField
      :size="props.size"
      :default-value="10"
      :min="props.min"
      :max="props.max"
      :step="props.step"
      :steppers="props.steppers"
      :invalid="props.invalid"
      :disabled="props.disabled"
      :read-only="props.readOnly"
      aria-label="Value"
    />
  </div>
</template>
