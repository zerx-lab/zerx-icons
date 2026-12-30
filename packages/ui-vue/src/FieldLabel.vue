<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldLabelAttrs } from "@zerx-ui/core/field";
import { fieldLabelProps } from "./field.props.ts";

const props = defineProps(fieldLabelProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <!-- 原生的 `for` 经透传写到同一个属性上,两种写法都行。 -->
  <label v-bind="fieldLabelAttrs()" :for="props.htmlFor"><slot /></label>
</template>
