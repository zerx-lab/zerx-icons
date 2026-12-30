import type { SliderSize, SliderValue, SliderValuePosition, SliderVariant } from "@zerx-ui/core/slider";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const sliderProps = {
  /** 受控值,可用 `v-model:value`。传两个数为范围模式。 */
  value: [Number, Array] as PropType<SliderValue>,
  defaultValue: [Number, Array] as PropType<SliderValue>,
  min: Number,
  max: Number,
  step: { type: Number, default: 1 },
  steps: Array as PropType<number[]>,
  size: String as PropType<SliderSize>,
  variant: { type: String as PropType<SliderVariant>, default: "pips" },
  label: String,
  formatValue: Function as PropType<(value: number) => string>,
  disabled: Boolean,
  // 下面三个「传没传」决定用哪套设计,布尔默认值要是 undefined。
  showSteps: { type: Boolean, default: undefined },
  showValue: { type: Boolean, default: undefined },
  hideFill: { type: Boolean, default: undefined },
  valuePosition: String as PropType<SliderValuePosition>,
  trackBackground: String,
  fillBackground: String,
  thumbColor: String,
  thumbBorderColor: String,
};

export type SliderProps = ExtractPublicPropTypes<typeof sliderProps>;
