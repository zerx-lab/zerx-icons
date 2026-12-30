import type { InputSize } from "@zerx-ui/core/input";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLInputAttributes } from "svelte/elements";

export { default as InputField } from "./InputField.svelte";
export { default as InputGroup } from "./InputGroup.svelte";

export type InputGroupProps = HTMLAttributes<HTMLDivElement> & { size?: InputSize; ref?: HTMLDivElement | null };

/** 多出来的原生属性和 `ref` 落到 input 上,`class` 落在字段外层。 */
export type InputFieldProps = Omit<HTMLInputAttributes, "value" | "defaultValue" | "size" | "children"> & {
  label: string;
  labelHidden?: boolean;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  icon?: Snippet;
  error?: string;
  readOnly?: boolean;
  autoComplete?: HTMLInputAttributes["autocomplete"];
  ref?: HTMLInputElement | null;
};
