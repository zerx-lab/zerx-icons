<script setup lang="ts">
import { Badge } from "@zerx-ui/vue";
import { badges } from "./solid.vue";
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
    <Badge v-for="[color, label] in badges" :key="label" variant="dot" :color="color">{{ label }}</Badge>
  </div>
</template>
