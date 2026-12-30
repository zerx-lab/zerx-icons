<script setup lang="ts">
import { dropdownLabelAttrs } from "@zerx-ui/core/dropdown";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="dropdownLabelAttrs()"><slot /></div>
</template>
