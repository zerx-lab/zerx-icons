<script setup lang="ts">
import { Badge, badgeColors } from "@zerx-ui/vue";

const variants = ["solid", "dot"] as const;
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 560px">
    <div v-for="variant in variants" :key="variant" style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
      <Badge v-for="color in badgeColors" :key="color" :variant="variant" :color="color">{{ color.charAt(0).toUpperCase() + color.slice(1) }}</Badge>
    </div>
  </div>
</template>
