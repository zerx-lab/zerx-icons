import {
  changeColor,
  createColorModel,
  syncColorModel,
  type ColorFormat,
  type ColorModel,
  type ColorState,
  type ParsedColor,
} from "@zerx-ui/core/color-picker";
import { untrack } from "svelte";

export interface ColorController {
  /** 读到的总是最新一次改动后的状态。 */
  readonly model: ColorModel;
  readonly format: ColorFormat;
  change: (next: ColorState, as?: ColorFormat) => void;
  selectFormat: (format: ColorFormat) => void;
}

/** ColorPicker 与 ColorPickerPopover 共用的颜色状态,在组件初始化时调用。 */
export function createColor({
  value,
  setValue,
  initialValue,
  onValueChange,
  format,
}: {
  value: () => string | undefined;
  setValue: (next: string) => void;
  initialValue: string;
  onValueChange: (value: string, parsed: ParsedColor) => void;
  format: { current: ColorFormat };
}): ColorController {
  let model = $state.raw(untrack(() => createColorModel(value() ?? initialValue)));
  $effect.pre(() => {
    const next = value();
    untrack(() => {
      model = syncColorModel(model, next);
    });
  });
  function change(next: ColorState, as: ColorFormat = format.current): void {
    const result = changeColor(model, next, as);
    model = result.model;
    setValue(result.value);
    onValueChange(result.value, result.parsed);
  }
  return {
    get model() {
      return model;
    },
    get format() {
      return format.current;
    },
    change,
    selectFormat(next) {
      format.current = next;
      // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
      change(model, next);
    },
  };
}
