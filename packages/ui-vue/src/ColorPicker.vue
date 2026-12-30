<script setup lang="ts">
import type { ColorFormat, ParsedColor } from "@zerx-ui/core/color-picker";
import { colorPickerProps } from "./color-picker.props.ts";
import { useColor } from "./color-state.ts";
import ColorPickerPanel from "./ColorPickerPanel.vue";

const props = defineProps(colorPickerProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string, parsed: ParsedColor];
  "update:format": [format: ColorFormat];
  formatChange: [format: ColorFormat];
}>();

const state = useColor(
  props,
  (value, parsed) => {
    emit("update:value", value);
    emit("valueChange", value, parsed);
  },
  (format) => {
    emit("update:format", format);
    emit("formatChange", format);
  },
);
</script>

<template>
  <ColorPickerPanel
    :state="state"
    :swatches="props.swatches"
    :hide-eyedropper="props.hideEyedropper"
    :format-open="props.formatOpen"
    :default-format-open="props.defaultFormatOpen"
    :size="props.size"
  />
</template>
