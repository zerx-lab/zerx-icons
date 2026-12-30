<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/slider.css";
import {
  sliderAttrs,
  sliderBehavior,
  sliderDesign,
  sliderScale,
  sliderThumbAttrs,
  sliderValueWidth,
  type SliderSize,
  type SliderValue,
} from "@zerx-ui/core/slider";
import { computed, shallowRef } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { sliderProps } from "./slider.props.ts";
import SliderBubble from "./SliderBubble.vue";
import SliderDots from "./SliderDots.vue";
import SliderNumber from "./SliderNumber.vue";

const props = defineProps(sliderProps);
const emit = defineEmits<{ "update:value": [value: SliderValue]; valueChange: [value: SliderValue] }>();

const outerSize = shallowRef<SliderSize>("default");
const design = computed(() => sliderDesign(props, outerSize.value));
const scale = computed(() => sliderScale({ min: props.min, max: props.max, step: props.step, steps: props.steps }));
const current = useControllable<SliderValue>(
  () => props.value,
  props.defaultValue ?? scale.value.min,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const range = computed(() => Array.isArray(current.value));
// 复制一份:使用者原地改范围数组时行为也能收到更新。
const values = computed<number[]>(() => (Array.isArray(current.value) ? [...current.value] : [current.value]));
const position = computed(() => props.valuePosition ?? "left");
const before = computed(() => position.value === "left" || position.value === "top");
const format = computed(() => props.formatValue ?? String);
const thumbs = computed(() =>
  values.value.map((_, index) =>
    sliderThumbAttrs({
      index,
      values: values.value,
      scale: scale.value,
      label: props.label,
      disabled: props.disabled,
      formatValue: props.formatValue,
    }),
  ),
);
const attrs = computed(() => ({
  ...sliderAttrs({
    design: design.value,
    variant: props.variant,
    values: values.value,
    valuePosition: props.valuePosition,
    disabled: props.disabled,
    size: props.size,
    thumbBorder: props.thumbBorderColor !== undefined,
  }),
  style: {
    "--zx-slider-track": props.trackBackground,
    "--zx-slider-fill": props.fillBackground,
    "--zx-slider-thumb": props.thumbColor,
    "--zx-slider-thumb-border": props.thumbBorderColor,
  },
}));
const rowText = computed(() => format.value(values.value[0] ?? scale.value.min));
const rowWidth = computed(() => ({ minInlineSize: `${sliderValueWidth(scale.value, format.value)}ch` }));

const slider = useBehavior(sliderBehavior, () => ({
  design: design.value,
  values: values.value,
  onValueChange: (next: number[]) =>
    (current.value = range.value ? [next[0] as number, next[1] as number] : (next[0] as number)),
  min: props.min,
  max: props.max,
  step: props.step,
  steps: props.steps,
  disabled: props.disabled,
  variant: props.variant,
  showValue: props.showValue,
  valuePosition: props.valuePosition,
  formatValue: props.formatValue,
  onSizeChange: (size: SliderSize) => (outerSize.value = size),
}));
</script>

<template>
  <!-- 换设计即换一套子节点:两个分支是不同的根元素,行为随之重建。 -->
  <div v-if="design === 'row'" v-bind="attrs" :ref="slider.ref">
    <div data-part="hit">
      <div data-part="row">
        <template v-if="props.variant === 'pips'">
          <SliderDots :scale="scale" :current="values[0]" />
          <span data-part="mask" aria-hidden="true">
            <span data-part="mask-label">{{ props.label }}</span>
            <span data-part="mask-value" :style="rowWidth">{{ rowText }}</span>
          </span>
        </template>
        <span data-part="fill"></span>
        <span data-part="preview"></span>
        <span data-part="line"></span>
        <span data-part="label">{{ props.label }}</span>
        <span data-part="number" :style="rowWidth">{{ rowText }}</span>
        <span v-if="props.variant === 'scrubber'" data-part="grip"></span>
      </div>
    </div>
    <SliderBubble />
    <span v-bind="thumbs[0]"></span>
  </div>
  <div v-else v-bind="attrs" :ref="slider.ref">
    <SliderNumber
      v-if="(props.showValue ?? true) && position !== 'tooltip' && before"
      :values="values"
      :min="scale.min"
      :max="scale.max"
      :format="format"
      :label="props.label"
    />
    <div data-part="area">
      <div data-part="hit">
        <span data-part="track">
          <span v-if="!props.hideFill" data-part="fill"></span>
          <span data-part="preview"></span>
        </span>
        <SliderDots v-if="props.showSteps" :scale="scale" />
        <span v-for="(thumb, index) in thumbs" :key="index" v-bind="thumb">
          <span data-part="knob"></span>
        </span>
      </div>
      <template v-if="props.showValue ?? true">
        <template v-if="position === 'tooltip'">
          <SliderBubble v-for="(_, index) in values" :key="index" />
        </template>
        <SliderBubble v-else />
      </template>
    </div>
    <SliderNumber
      v-if="(props.showValue ?? true) && position !== 'tooltip' && !before"
      :values="values"
      :min="scale.min"
      :max="scale.max"
      :format="format"
      :label="props.label"
    />
  </div>
</template>
