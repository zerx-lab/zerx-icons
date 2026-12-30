<script setup lang="ts">
import "@zerx-ui/core/styles/color-picker.css";
import { colorSwatchProps } from "./color-picker.props.ts";

const props = defineProps(colorSwatchProps);
</script>

<template>
  <button
    type="button"
    class="zx-color-swatch"
    :aria-label="`Select color ${props.color}`"
    :aria-pressed="props.selected"
    :data-selected="props.selected ? '' : undefined"
    :style="{ '--zx-swatch': props.color, width: `${props.size}px`, height: `${props.size}px` }"
  ></button>
</template>
