<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";
</script>

<template>
  <div style="width: 288px">
    <Slider size="default" label="Roundness" :min="0" :max="4" :default-value="2" />
  </div>
</template>
