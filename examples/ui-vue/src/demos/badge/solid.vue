<script lang="ts">
export const badges = [
  ["violet", "Design"],
  ["amber", "Research"],
  ["green", "Stable"],
  ["blue", "Docs"],
  ["rose", "Urgent"],
] as const;
</script>

<script setup lang="ts">
import { Badge } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
    <Badge v-for="[color, label] in badges" :key="label" :color="color">{{ label }}</Badge>
  </div>
</template>
