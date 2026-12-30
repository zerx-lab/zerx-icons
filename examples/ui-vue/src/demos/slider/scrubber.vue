<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";

const percent = (value: number) => `${value}%`;
</script>

<template>
  <div style="width: 288px">
    <Slider
      size="default"
      variant="scrubber"
      label="Volume"
      :default-value="50"
      :format-value="percent"
    />
  </div>
</template>
