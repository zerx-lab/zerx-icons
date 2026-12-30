<script setup lang="ts">
import { Textarea } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    size?: "default" | "compact";
    placeholder?: string;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  }>(),
  { size: "default", placeholder: "Type your message here." },
);
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <Textarea
      :size="props.size"
      :placeholder="props.placeholder"
      :invalid="props.invalid"
      :disabled="props.disabled"
      :read-only="props.readOnly"
      aria-label="Message"
    />
  </div>
</template>
