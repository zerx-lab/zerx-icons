<script setup lang="ts">
import { ColorPicker } from "@zerx-ui/vue";

const swatches = ["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];
</script>

<template>
  <ColorPicker default-value="#6B97FF" :swatches="swatches" />
</template>
