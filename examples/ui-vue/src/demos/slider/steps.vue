<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 16px; width: 288px">
    <Slider :default-value="50" :step="25" show-steps />
    <Slider :default-value="50" :step="10" show-steps />
  </div>
</template>
