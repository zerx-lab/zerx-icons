<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldContentAttrs } from "@zerx-ui/core/field";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="fieldContentAttrs()"><slot /></div>
</template>
