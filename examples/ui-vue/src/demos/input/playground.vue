<script setup lang="ts">
import { Input } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    type?: "text" | "email" | "password" | "number" | "file";
    size?: "default" | "compact";
    placeholder?: string;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  }>(),
  { type: "text", size: "default", placeholder: "Type something" },
);
</script>

<template>
  <div style="width: 320px; max-width: 100%">
    <Input
      :key="props.type"
      :type="props.type"
      :size="props.size"
      :placeholder="props.placeholder"
      :invalid="props.invalid"
      :disabled="props.disabled"
      :read-only="props.readOnly"
      aria-label="Playground"
    />
  </div>
</template>
