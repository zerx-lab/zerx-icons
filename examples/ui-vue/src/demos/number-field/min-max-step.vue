<script setup lang="ts">
import { NumberField } from "@zerx-ui/vue";
import { ref } from "vue";

const radius = ref<number | null>(8);
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 176px">
    <NumberField v-model:value="radius" :min="0" :max="24" :step="2" aria-label="Corner radius" />
    <span style="color: var(--zx-muted-foreground); font-size: 13px; font-variant-numeric: tabular-nums">
      Value: {{ radius ?? "empty" }}
    </span>
  </div>
</template>
