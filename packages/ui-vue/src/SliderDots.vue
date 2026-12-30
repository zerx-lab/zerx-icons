<script setup lang="ts">
import type { SliderScale } from "@zerx-ui/core/slider";

const props = defineProps({
  scale: { type: Object, required: true },
  current: Number,
});
const scale = () => props.scale as SliderScale;
</script>

<template>
  <span data-part="dots">
    <span
      v-for="stop in scale().stops()"
      :key="stop"
      data-part="dot"
      :data-current="stop === props.current ? '' : undefined"
      :style="{ '--zx-slider-p': scale().percent(stop) }"
    ></span>
  </span>
</template>
