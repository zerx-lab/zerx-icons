<script setup lang="ts">
import { dialogHeaderAttrs } from "@zerx-ui/core/dialog";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="dialogHeaderAttrs()"><slot /></div>
</template>
