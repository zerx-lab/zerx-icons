<script setup lang="ts">
import { Badge } from "@zerx-ui/vue";

const runs = [
  ["green", "Passed"],
  ["blue", "Running"],
  ["gray", "Queued"],
  ["red", "Broken"],
] as const;
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 16px; color: var(--zx-muted-foreground)">
    <Badge v-for="[color, label] in runs" :key="label" variant="ghost" :color="color">{{ label }}</Badge>
  </div>
</template>
