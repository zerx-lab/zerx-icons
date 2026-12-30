import type { InputSize } from "@zerx-ui/core/input";
import type { HTMLInputAttributes } from "svelte/elements";

export { default as Input } from "./Input.svelte";
export type { InputSize };

export type InputProps = Omit<HTMLInputAttributes, "size" | "value" | "defaultValue" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  readOnly?: boolean;
  autoFocus?: boolean;
  autoComplete?: HTMLInputAttributes["autocomplete"];
  maxLength?: number;
  onFilesChange?: (files: File[]) => void;
  ref?: HTMLInputElement | null;
};
