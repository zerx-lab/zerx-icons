<script setup lang="ts">
import "@zerx-ui/core/styles/color-picker.css";
import { colorTileProps } from "./color-picker.props.ts";

const props = defineProps(colorTileProps);
</script>

<template>
  <span
    aria-hidden="true"
    class="zx-color-tile"
    :style="{ '--zx-swatch': props.color, width: `${props.size}px`, height: `${props.size}px` }"
  ></span>
</template>
