import type { InputSize } from "@zerx-ui/core/input";
import type { HTMLTextareaAttributes } from "svelte/elements";

export { default as Textarea } from "./Textarea.svelte";

export type TextareaProps = Omit<HTMLTextareaAttributes, "value" | "defaultValue" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  readOnly?: boolean;
  autoFocus?: boolean;
  maxLength?: number;
  ref?: HTMLTextAreaElement | null;
};
