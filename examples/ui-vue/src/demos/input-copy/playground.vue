<script setup lang="ts">
import { InputCopy } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    value?: string;
    label?: string;
    variant?: "icon" | "button";
    align?: "right" | "left";
    size?: "default" | "compact";
    disabled?: boolean;
  }>(),
  { value: "npm install @zerx-ui/vue", label: "Install command", variant: "icon", align: "right", size: "default" },
);
</script>

<template>
  <div style="width: 288px; max-width: 100%">
    <InputCopy
      :key="props.variant"
      :value="props.value"
      :label="props.label || undefined"
      :variant="props.variant"
      :align="props.align"
      :size="props.size"
      :disabled="props.disabled"
    />
  </div>
</template>
