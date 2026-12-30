import {
  changeColor,
  createColorModel,
  syncColorModel,
  type ColorFormat,
  type ColorModel,
  type ColorState,
  type ParsedColor,
} from "@zerx-ui/core/color-picker";
import { shallowRef, watch, type ShallowRef, type WritableComputedRef } from "vue";
import { useControllable } from "./adapter.ts";

export interface ColorController {
  /** 事件处理里直接读 `.value` 就是最新状态。 */
  model: Readonly<ShallowRef<ColorModel>>;
  change: (next: ColorState, as?: ColorFormat) => void;
  format: WritableComputedRef<ColorFormat>;
  selectFormat: (format: ColorFormat) => void;
}

export function useColor(
  props: {
    value?: string | undefined;
    defaultValue: string;
    format?: ColorFormat | undefined;
    defaultFormat: ColorFormat;
  },
  onValueChange: (value: string, parsed: ParsedColor) => void,
  onFormatChange: (format: ColorFormat) => void,
): ColorController {
  const model = shallowRef(createColorModel(props.value ?? props.defaultValue));
  // 同步触发:拖动中一帧里可能连着改几次,下一次要接着上一次的结果算。
  watch(
    () => props.value,
    (value) => (model.value = syncColorModel(model.value, value)),
    { flush: "sync" },
  );
  const format = useControllable<ColorFormat>(() => props.format, props.defaultFormat, onFormatChange);
  function change(next: ColorState, as: ColorFormat = format.value): void {
    const result = changeColor(model.value, next, as);
    model.value = result.model;
    onValueChange(result.value, result.parsed);
  }
  function selectFormat(next: ColorFormat): void {
    format.value = next;
    // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
    change(model.value, next);
  }
  return { model, change, format, selectFormat };
}
