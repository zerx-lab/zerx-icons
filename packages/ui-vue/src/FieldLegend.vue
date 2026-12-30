<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldLegendAttrs } from "@zerx-ui/core/field";
import { fieldLegendProps } from "./field.props.ts";

const props = defineProps(fieldLegendProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <legend v-bind="fieldLegendAttrs(props)"><slot /></legend>
</template>
