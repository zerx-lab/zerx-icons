import type { BadgeOptions } from "@zerx-ui/core/badge";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { badgeColors, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/core/badge";
export { default as Badge } from "./Badge.svelte";

export type BadgeProps = Omit<HTMLAttributes<HTMLSpanElement>, "color" | "children"> &
  BadgeOptions & {
    children?: Snippet;
    ref?: HTMLSpanElement | null;
  };
