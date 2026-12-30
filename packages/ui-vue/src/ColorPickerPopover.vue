<script setup lang="ts">
import "@zerx-ui/core/styles/color-picker.css";
import {
  colorFieldAttrs,
  colorFieldBehavior,
  colorRemoveAttrs,
  colorTriggerAttrs,
  hexText,
  triggerText,
  type ColorFormat,
  type ParsedColor,
} from "@zerx-ui/core/color-picker";
import { close } from "@zerx-ui/core/glyphs";
import { computed, mergeProps, type ComponentPublicInstance } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { colorPickerPopoverProps } from "./color-picker.props.ts";
import { useColor } from "./color-state.ts";
import ColorPickerPanel from "./ColorPickerPanel.vue";
import ColorPickerTrigger from "./ColorPickerTrigger.vue";
import Icon from "./Icon.vue";
import Popover from "./Popover.vue";

// 有弹层就是多根节点:透传的属性交给触发器。
defineOptions({ inheritAttrs: false });
const props = defineProps(colorPickerPopoverProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string, parsed: ParsedColor];
  "update:format": [format: ColorFormat];
  formatChange: [format: ColorFormat];
  "update:open": [open: boolean];
  openChange: [open: boolean];
  triggerRemove: [];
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
const open = useControllable<boolean>(
  () => props.open,
  props.defaultOpen,
  (next) => {
    emit("update:open", next);
    emit("openChange", next);
  },
);
const color = computed(() => state.model.value.color);

let trigger: HTMLElement | null = null;
// 只在模板里赋值,类型检查看不到;直接写 `: HTMLElement | null = null` 会被收窄成 `null`。
let panel = null as HTMLElement | null;
const field = useBehavior(colorFieldBehavior, () => ({}));
function setTrigger(instance: Element | ComponentPublicInstance | null): void {
  trigger = instance && ((instance as ComponentPublicInstance).$el as HTMLElement);
}
function toggle(event: MouseEvent): void {
  if (!event.defaultPrevented) open.value = !open.value;
}
const popover = {
  onOpenChange: (next: boolean) => (open.value = next),
  anchor: () => (props.triggerShowRemove ? field.element() : trigger),
  initialFocus: () => panel?.querySelector<HTMLElement>("[data-part='square']"),
  returnFocus: () => trigger,
};
const triggerBindings = computed(() => ({
  color: `#${hexText(color.value)}`,
  text: props.triggerShowValue ? triggerText(props.value, color.value) : undefined,
  label: props.triggerLabel,
  labelPosition: props.triggerLabelPosition,
  ...colorTriggerAttrs({ open: open.value, size: props.size }),
}));
</script>

<template>
  <div v-if="props.triggerShowRemove" v-bind="colorFieldAttrs({ size: props.size })" :ref="field.ref">
    <div data-part="highlight" aria-hidden="true"></div>
    <!-- 必填的两项单独写一次:`mergeProps` 的返回类型不带具体字段。 -->
    <ColorPickerTrigger
      :color="triggerBindings.color"
      :label-position="triggerBindings.labelPosition"
      v-bind="mergeProps($attrs, triggerBindings)"
      :ref="setTrigger"
      @click="toggle"
    />
    <button type="button" v-bind="colorRemoveAttrs()" @click="emit('triggerRemove')">
      <Icon :glyph="close" />
    </button>
  </div>
  <ColorPickerTrigger
    v-else
    :color="triggerBindings.color"
    :label-position="triggerBindings.labelPosition"
    v-bind="mergeProps($attrs, triggerBindings)"
    :ref="setTrigger"
    @click="toggle"
  />
  <Popover
    shield
    :open="open"
    :options="popover"
    :panel="{ class: 'zx-color-popover', size: props.size }"
    :panel-ref="(element) => (panel = element as HTMLElement | null)"
  >
    <ColorPickerPanel
      :state="state"
      in-popover
      :swatches="props.swatches"
      :hide-eyedropper="props.hideEyedropper"
      :format-open="props.formatOpen"
      :default-format-open="props.defaultFormatOpen"
      :size="props.size"
    />
  </Popover>
</template>
