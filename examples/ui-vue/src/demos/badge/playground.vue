<script setup lang="ts">
import { Badge, type BadgeColor } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    variant?: "solid" | "dot" | "ghost";
    size?: "default" | "compact";
    color?: string;
    label?: string;
  }>(),
  { variant: "solid", size: "default", color: "gray", label: "Badge" },
);
</script>

<template>
  <Badge :variant="props.variant" :size="props.size" :color="props.color as BadgeColor">{{ props.label }}</Badge>
</template>
