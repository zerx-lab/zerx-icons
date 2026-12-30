<script setup lang="ts">
import { Slider } from "@zerx-ui/vue";

const levels = ["Off", "Low", "Medium", "High", "Ultra"];
const level = (value: number) => levels[value] ?? String(value);
</script>

<template>
  <div style="width: 288px">
    <Slider
      size="default"
      label="Quality"
      :min="0"
      :max="4"
      :default-value="2"
      :format-value="level"
    />
  </div>
</template>
