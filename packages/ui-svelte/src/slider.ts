import type { SliderSize, SliderValue, SliderValuePosition, SliderVariant } from "@zerx-ui/core/slider";
import type { HTMLAttributes } from "svelte/elements";

export { default as Slider } from "./Slider.svelte";
export type { SliderSize, SliderValue, SliderValuePosition, SliderVariant };

export type SliderProps = Omit<HTMLAttributes<HTMLDivElement>, "children" | "defaultValue" | "onchange"> & {
  value?: SliderValue;
  defaultValue?: SliderValue;
  onValueChange?: (value: SliderValue) => void;
  min?: number;
  max?: number;
  step?: number;
  steps?: number[];
  size?: SliderSize;
  variant?: SliderVariant;
  label?: string;
  formatValue?: (value: number) => string;
  disabled?: boolean;
  showSteps?: boolean;
  showValue?: boolean;
  valuePosition?: SliderValuePosition;
  hideFill?: boolean;
  trackBackground?: string;
  fillBackground?: string;
  thumbColor?: string;
  thumbBorderColor?: string;
  ref?: HTMLDivElement | null;
};
