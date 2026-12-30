<script setup lang="ts">
import { cardPartAttrs } from "@zerx-ui/core/card";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="cardPartAttrs('description')"><slot /></div>
</template>
