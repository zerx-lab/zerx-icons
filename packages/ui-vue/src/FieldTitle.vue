<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldTitleAttrs } from "@zerx-ui/core/field";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="fieldTitleAttrs()"><slot /></div>
</template>
