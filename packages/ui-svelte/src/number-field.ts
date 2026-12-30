import type { NumberFieldFormat, NumberFieldOptions } from "@zerx-ui/core/number-field";
import type { HTMLAttributes, HTMLButtonAttributes, HTMLInputAttributes, HTMLLabelAttributes } from "svelte/elements";

export { parseNumber } from "@zerx-ui/core/number-field";
export { default as NumberField } from "./NumberField.svelte";
export { default as NumberFieldDecrement } from "./NumberFieldDecrement.svelte";
export { default as NumberFieldGroup } from "./NumberFieldGroup.svelte";
export { default as NumberFieldIncrement } from "./NumberFieldIncrement.svelte";
export { default as NumberFieldInput } from "./NumberFieldInput.svelte";
export { default as NumberFieldScrubArea } from "./NumberFieldScrubArea.svelte";
export type { NumberFieldFormat };

/** 写在 `NumberField` 上、落到输入框的属性。 */
export interface NumberFieldInputOwnProps {
  placeholder?: string;
  required?: boolean;
  autoFocus?: boolean;
  ariaLabel?: string;
  ariaLabelledby?: string;
  ariaDescribedby?: string;
}

export type NumberFieldProps = Omit<HTMLAttributes<HTMLDivElement>, "id" | "placeholder" | "autofocus"> &
  Omit<NumberFieldOptions, "value"> &
  NumberFieldInputOwnProps & {
    value?: number | null;
    defaultValue?: number | null;
    onValueChange?: (value: number | null) => void;
    /** 输入框的 id。 */
    id?: string;
    /** 以此名称随表单提交原始数字。 */
    name?: string;
    ref?: HTMLDivElement | null;
  };

export type NumberFieldScrubAreaProps = HTMLLabelAttributes & {
  /** 默认 4。 */
  pixelsPerStep?: number;
  ref?: HTMLLabelElement | null;
};

export type NumberFieldGroupProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type NumberFieldInputProps = Omit<HTMLInputAttributes, "value" | "defaultValue" | "onkeydown" | "size" | "type"> & {
  /** 先于内置按键处理执行;阻止默认行为即跳过内置处理。`event.target` 是输入框。 */
  onKeyDown?: (event: KeyboardEvent) => void;
  onkeydown?: (event: KeyboardEvent) => void;
  ref?: HTMLInputElement | null;
};

export type NumberFieldDecrementProps = HTMLButtonAttributes & { ref?: HTMLButtonElement | null };
export type NumberFieldIncrementProps = NumberFieldDecrementProps;
