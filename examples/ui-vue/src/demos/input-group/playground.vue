<script setup lang="ts">
import { InputField, InputGroup } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    size?: "default" | "compact";
    label?: string;
    placeholder?: string;
    error?: string;
    labelHidden?: boolean;
    disabled?: boolean;
  }>(),
  { size: "default", label: "Email", placeholder: "you@example.com", error: "" },
);
</script>

<template>
  <InputGroup :size="props.size">
    <InputField
      :label="props.label"
      :label-hidden="props.labelHidden"
      :placeholder="props.placeholder"
      :error="props.error || undefined"
      :disabled="props.disabled"
    >
      <template #icon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 7.5L12 13l8.5-5.5" />
        </svg>
      </template>
    </InputField>
  </InputGroup>
</template>
