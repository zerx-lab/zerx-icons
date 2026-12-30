<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    variant?: "pips" | "scrubber";
    label?: string;
    step?: number;
    disabled?: boolean;
    showSteps?: boolean;
    showValue?: boolean;
    valuePosition?: "left" | "right" | "top" | "bottom" | "tooltip";
  }>(),
  { variant: "pips", label: "", step: 1, showValue: true, valuePosition: "left" },
);
</script>

<template>
  <!-- 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。 -->
  <div style="width: 288px">
    <Slider
      :default-value="50"
      :variant="props.variant === 'pips' ? undefined : props.variant"
      :label="props.label || undefined"
      :step="props.step > 0 && props.step !== 1 ? props.step : undefined"
      :disabled="props.disabled"
      :show-steps="props.showSteps || undefined"
      :show-value="props.showValue ? undefined : false"
      :value-position="props.valuePosition === 'left' ? undefined : props.valuePosition"
    />
  </div>
</template>
