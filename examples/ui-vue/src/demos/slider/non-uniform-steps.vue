<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";

const amps = (value: number) => `${value} A`;
</script>

<template>
  <div style="width: 288px">
    <Slider
      label="Rating"
      :steps="[0.1, 0.5, 0.7, 1.1, 1.3]"
      :default-value="0.7"
      show-steps
      :format-value="amps"
    />
  </div>
</template>
