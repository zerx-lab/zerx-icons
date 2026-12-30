<script setup lang="ts">
import { minus, plus } from "@zerx-ui/core/glyphs";
import { numberFieldStepperAttrs, numberFieldStepperDisabled } from "@zerx-ui/core/number-field";
import type { PropType } from "vue";
import Icon from "./Icon.vue";
import { useNumberField } from "./number-field.props.ts";

const props = defineProps({
  direction: { type: Number as PropType<1 | -1>, required: true },
});
defineSlots<{ default?(): unknown }>();
const context = useNumberField(props.direction > 0 ? "NumberFieldIncrement" : "NumberFieldDecrement");

function attrs() {
  return numberFieldStepperAttrs(props.direction, {
    controls: context.inputId(),
    disabled: numberFieldStepperDisabled(context.options(), props.direction),
  });
}
</script>

<template>
  <button v-bind="attrs()">
    <slot><Icon :glyph="props.direction > 0 ? plus : minus" /></slot>
  </button>
</template>
