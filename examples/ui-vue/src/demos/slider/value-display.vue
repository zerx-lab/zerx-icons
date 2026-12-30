<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 24px; width: 288px">
    <Slider label="Volume" value-position="left" :default-value="40" />
    <Slider label="Volume" value-position="right" :default-value="60" />
    <Slider value-position="tooltip" :default-value="50" />
  </div>
</template>
