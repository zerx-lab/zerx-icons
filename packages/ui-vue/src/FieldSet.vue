<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldSetAttrs } from "@zerx-ui/core/field";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <fieldset v-bind="fieldSetAttrs()"><slot /></fieldset>
</template>
