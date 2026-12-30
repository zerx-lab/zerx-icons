<script setup lang="ts">
import {
  numberFieldScrubAttrs,
  numberFieldScrubSizerAttrs,
  numberFieldScrubTextAttrs,
} from "@zerx-ui/core/number-field";
import { numberFieldScrubAreaProps, useNumberField } from "./number-field.props.ts";

const props = defineProps(numberFieldScrubAreaProps);
defineSlots<{ default?(): unknown }>();
const context = useNumberField("NumberFieldScrubArea");

function attrs() {
  const { disabled, readOnly } = context.options();
  return numberFieldScrubAttrs({ pixelsPerStep: props.pixelsPerStep, disabled, readOnly });
}
</script>

<template>
  <label v-bind="attrs()" :for="context.inputId()">
    <span v-bind="numberFieldScrubSizerAttrs()"><slot /></span>
    <span v-bind="numberFieldScrubTextAttrs()"><slot /></span>
  </label>
</template>
