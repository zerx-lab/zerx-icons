<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldGroupAttrs } from "@zerx-ui/core/field";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="fieldGroupAttrs()"><slot /></div>
</template>
