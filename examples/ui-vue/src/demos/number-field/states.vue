<script setup lang="ts">
import { NumberField } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 176px">
    <NumberField :default-value="4" disabled aria-label="Columns" />
    <NumberField :default-value="2" :steppers="false" aria-label="Rows" />
  </div>
</template>
