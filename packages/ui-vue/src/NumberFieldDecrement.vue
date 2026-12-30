<script setup lang="ts">
import NumberFieldStepper from "./NumberFieldStepper.vue";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <NumberFieldStepper :direction="-1">
    <template v-if="$slots.default" #default><slot /></template>
  </NumberFieldStepper>
</template>
