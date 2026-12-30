<script setup lang="ts">
import { dropdownEmptyAttrs } from "@zerx-ui/core/dropdown";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="dropdownEmptyAttrs()"><slot /></div>
</template>
