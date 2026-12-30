import type { InputCopyAlign, InputCopyOptions, InputCopyVariant } from "@zerx-ui/core/input-copy";
import type { HTMLAttributes } from "svelte/elements";

export { default as InputCopy } from "./InputCopy.svelte";
export type { InputCopyAlign, InputCopyVariant };

export type InputCopyProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> &
  InputCopyOptions & {
    value: string;
    label?: string;
    onCopy?: () => void;
    ref?: HTMLDivElement | null;
  };
