import type { CheckboxSize } from "@zerx-ui/core/checkbox";
import type { HTMLButtonAttributes } from "svelte/elements";

export { default as Checkbox } from "./Checkbox.svelte";
export type { CheckboxSize };

export type CheckboxProps = Omit<
  HTMLButtonAttributes,
  "type" | "value" | "name" | "onchange" | "children" | "disabled" | "id"
> & {
  checked?: boolean;
  defaultChecked?: boolean;
  indeterminate?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  disabled?: boolean;
  invalid?: boolean;
  size?: CheckboxSize;
  id?: string;
  name?: string;
  /** 默认 `on`。 */
  value?: string;
  required?: boolean;
  ariaLabel?: string;
  ref?: HTMLButtonElement | null;
};
