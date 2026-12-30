import type { ThinkingIndicatorOptions } from "@zerx-ui/core/thinking-indicator";
import type { HTMLAttributes } from "svelte/elements";

export { default as ThinkingIndicator } from "./ThinkingIndicator.svelte";
export type { ThinkingIndicatorSize } from "@zerx-ui/core/thinking-indicator";

export type ThinkingIndicatorProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> &
  ThinkingIndicatorOptions & { ref?: HTMLDivElement | null };
