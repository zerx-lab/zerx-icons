<script setup lang="ts">
import { Button } from "@zerx-ui/vue";
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    variant?: "primary" | "secondary" | "tertiary" | "ghost" | "destructive";
    size?: "default" | "compact";
    label?: string;
    iconOnly?: boolean;
    leadingIcon?: boolean;
    trailing?: "none" | "icon" | "shortcut";
    loading?: boolean;
    active?: boolean;
    disabled?: boolean;
  }>(),
  { variant: "primary", size: "default", label: "Get started", trailing: "none" },
);

const size = computed(() => {
  if (!props.iconOnly) return props.size;
  return props.size === "compact" ? "icon-compact" : "icon";
});

const plus = "M12 5v14M5 12h14";
const arrow = "M5 12h14M13 6l6 6-6 6";
</script>

<template>
  <Button
    :variant="props.variant"
    :size="size"
    :label="props.iconOnly ? props.label : undefined"
    :shortcut="props.trailing === 'shortcut' ? '⌘↵' : undefined"
    :loading="props.loading"
    :active="props.active"
    :disabled="props.disabled"
  >
    <template v-if="props.leadingIcon" #leadingIcon>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path :d="plus" />
      </svg>
    </template>
    <svg v-if="props.iconOnly" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path :d="plus" />
    </svg>
    <template v-else>{{ props.label }}</template>
    <template v-if="props.trailing === 'icon'" #trailingIcon>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path :d="arrow" />
      </svg>
    </template>
  </Button>
</template>
