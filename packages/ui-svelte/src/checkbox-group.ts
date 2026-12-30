import type { CheckboxSize } from "@zerx-ui/core/checkbox";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as CheckboxGroup } from "./CheckboxGroup.svelte";
export { default as CheckboxItem } from "./CheckboxItem.svelte";

export type CheckboxGroupProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "children"> & {
  value?: string[];
  defaultValue?: string[];
  onValueChange?: (value: string[]) => void;
  size?: CheckboxSize;
  ariaLabel?: string;
  children?: Snippet;
  ref?: HTMLDivElement | null;
};

export type CheckboxItemProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
  value: string;
  label: string;
  ref?: HTMLDivElement | null;
};
