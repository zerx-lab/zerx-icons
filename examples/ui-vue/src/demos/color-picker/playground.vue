<script setup lang="ts">
import { ColorPicker, ColorPickerPopover, type ColorFormat } from "@zerx-ui/vue";
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    popover?: boolean;
    format?: ColorFormat;
    swatches?: boolean;
    hideEyedropper?: boolean;
    size?: "auto" | "default" | "compact";
    triggerLabel?: string;
    triggerLabelPosition?: "left" | "right";
    triggerShowValue?: boolean;
    triggerShowRemove?: boolean;
  }>(),
  {
    popover: false,
    format: "hex",
    swatches: false,
    hideEyedropper: false,
    size: "auto",
    triggerLabel: "Fill",
    triggerLabelPosition: "left",
    triggerShowValue: true,
    triggerShowRemove: false,
  },
);

const presets = ["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];
const shared = computed(() => ({
  defaultValue: "#6B97FF",
  defaultFormat: props.format,
  swatches: props.swatches ? presets : undefined,
  hideEyedropper: props.hideEyedropper,
  size: props.size === "auto" ? undefined : props.size,
}));
</script>

<template>
  <ColorPickerPopover
    v-if="props.popover"
    :key="props.format"
    v-bind="shared"
    :trigger-label="props.triggerLabel || undefined"
    :trigger-label-position="props.triggerLabelPosition"
    :trigger-show-value="props.triggerShowValue"
    :trigger-show-remove="props.triggerShowRemove"
  />
  <ColorPicker v-else :key="`panel-${props.format}`" v-bind="shared" />
</template>
