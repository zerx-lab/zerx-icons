<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";

const percent = (value: number) => `${value}%`;
</script>

<template>
  <div style="width: 288px">
    <Slider size="compact" label="Opacity" :default-value="75" :format-value="percent" />
  </div>
</template>
