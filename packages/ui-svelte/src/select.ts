import type { SelectSize, SelectVariant } from "@zerx-ui/core/select";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";

export { default as Select } from "./Select.svelte";
export { default as SelectContent } from "./SelectContent.svelte";
export { default as SelectGroup } from "./SelectGroup.svelte";
export { default as SelectItem } from "./SelectItem.svelte";
export { default as SelectLabel } from "./SelectLabel.svelte";
export { default as SelectSeparator } from "./SelectSeparator.svelte";
export { default as SelectTrigger } from "./SelectTrigger.svelte";
export type { SelectSize, SelectVariant };

/** 只渲染一个 `<div>` 的部件。 */
type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export interface SelectProps {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  name?: string;
  required?: boolean;
  size?: SelectSize;
  children?: Snippet;
}

export type SelectTriggerProps = Omit<HTMLButtonAttributes, "value" | "type" | "children"> & {
  variant?: SelectVariant;
  icon?: Snippet | undefined;
  placeholder?: string;
  error?: string | undefined;
  ref?: HTMLButtonElement | null;
};

export type SelectContentProps = DivProps;

export type SelectItemProps = Omit<DivProps, "children"> & {
  value: string;
  label: string;
  icon?: Snippet | undefined;
  disabled?: boolean;
};

export type SelectGroupProps = DivProps;
export type SelectLabelProps = DivProps;
export type SelectSeparatorProps = Omit<DivProps, "children">;
