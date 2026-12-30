import type { NumberFieldFormat, NumberFieldOptions } from "@zerx-ui/core/number-field";
import type { InputSize } from "@zerx-ui/core/input";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const numberFieldProps = {
  /** 受控值,`null` 表示空;可用 `v-model:value`。 */
  value: { type: Number as PropType<number | null>, default: undefined },
  defaultValue: { type: Number as PropType<number | null>, default: null },
  min: Number,
  max: Number,
  step: Number,
  largeStep: Number,
  smallStep: Number,
  format: Object as PropType<NumberFieldFormat>,
  locale: String,
  size: String as PropType<InputSize>,
  steppers: { type: Boolean, default: true },
  disabled: Boolean,
  readOnly: Boolean,
  invalid: Boolean,
  required: Boolean,
  placeholder: String,
  /** 输入框的 id。 */
  id: String,
  /** 以此名称随表单提交原始数字。 */
  name: String,
  autoFocus: Boolean,
  ariaLabel: String,
  ariaLabelledby: String,
  ariaDescribedby: String,
};

export const numberFieldScrubAreaProps = {
  /** 默认 4。 */
  pixelsPerStep: Number,
};

export type NumberFieldProps = ExtractPublicPropTypes<typeof numberFieldProps>;
export type NumberFieldScrubAreaProps = ExtractPublicPropTypes<typeof numberFieldScrubAreaProps>;

export interface NumberFieldContext {
  options: () => NumberFieldOptions;
  inputId: () => string;
  input: () => Pick<
    NumberFieldProps,
    "placeholder" | "required" | "autoFocus" | "ariaLabel" | "ariaLabelledby" | "ariaDescribedby"
  >;
  /** `NumberFieldInput` 登记的按键回调,经行为执行,先于内置处理。 */
  keyDown: { current?: ((event: KeyboardEvent) => void) | undefined };
}

export const numberFieldKey: InjectionKey<NumberFieldContext> = Symbol("zx-number-field");

export function useNumberField(part: string): NumberFieldContext {
  const context = inject(numberFieldKey, null);
  if (!context) throw new Error(`${part} 要放在 NumberField 里`);
  return context;
}
