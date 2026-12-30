import type { RadioGroupSize } from "@zerx-ui/core/radio-group";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as RadioGroup } from "./RadioGroup.svelte";
export { default as RadioItem } from "./RadioItem.svelte";
export type { RadioGroupSize };

export type RadioGroupProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: RadioGroupSize;
  name?: string;
  required?: boolean;
  ariaLabel?: string;
  children?: Snippet;
  ref?: HTMLDivElement | null;
};

export type RadioItemProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
  value: string;
  label: string;
  ref?: HTMLDivElement | null;
};
