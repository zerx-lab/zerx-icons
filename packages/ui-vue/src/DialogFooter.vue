<script setup lang="ts">
import { dialogFooterAttrs } from "@zerx-ui/core/dialog";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="dialogFooterAttrs()"><slot /></div>
</template>
