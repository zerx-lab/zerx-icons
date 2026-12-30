<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldDescriptionAttrs } from "@zerx-ui/core/field";
import { useId } from "vue";
import { fieldDescriptionProps } from "./field.props.ts";

const props = defineProps(fieldDescriptionProps);
defineSlots<{ default?(): unknown }>();
const generated = useId();
</script>

<template>
  <p v-bind="fieldDescriptionAttrs({ id: props.id ?? generated })"><slot /></p>
</template>
