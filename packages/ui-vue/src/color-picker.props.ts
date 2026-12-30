import { defaultColor, type ColorFormat, type ColorSwatchItem } from "@zerx-ui/core/color-picker";
import type { ExtractPublicPropTypes, PropType } from "vue";

/** 颜色与格式的状态,面板和弹层版共用。 */
export const colorStateProps = {
  /** 受控值,任意 CSS 颜色;可用 `v-model:value`。 */
  value: String,
  defaultValue: { type: String, default: defaultColor },
  /** 可用 `v-model:format`。 */
  format: String as PropType<ColorFormat>,
  defaultFormat: { type: String as PropType<ColorFormat>, default: "hex" },
};

export const colorPanelProps = {
  swatches: Array as PropType<ColorSwatchItem[]>,
  hideEyedropper: Boolean,
  formatOpen: { type: Boolean, default: undefined },
  defaultFormatOpen: Boolean,
  size: String as PropType<"default" | "compact">,
};

export const colorPickerProps = { ...colorStateProps, ...colorPanelProps };

export const colorPickerPopoverProps = {
  ...colorPickerProps,
  triggerLabel: String,
  triggerLabelPosition: { type: String as PropType<"left" | "right">, default: "left" },
  triggerShowValue: { type: Boolean, default: true },
  /** 打开后旁边多一个移除按钮,按下触发 `triggerRemove`。 */
  triggerShowRemove: Boolean,
  /** 可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
};

export const colorSwatchProps = {
  color: { type: String, required: true as const },
  size: { type: Number, default: 28 },
  selected: { type: Boolean, default: undefined },
};

export const colorTileProps = {
  color: { type: String, required: true as const },
  size: { type: Number, default: 24 },
};

export type ColorPickerProps = ExtractPublicPropTypes<typeof colorPickerProps>;
export type ColorPickerPopoverProps = ExtractPublicPropTypes<typeof colorPickerPopoverProps>;
export type ColorSwatchProps = ExtractPublicPropTypes<typeof colorSwatchProps>;
export type ColorTileProps = ExtractPublicPropTypes<typeof colorTileProps>;
