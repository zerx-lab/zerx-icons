import type { TooltipGroupOptions, TooltipOptions, TooltipSide } from "@zerx-ui/core/tooltip";
import type { Snippet } from "svelte";
import type { ChildProps } from "./adapter.svelte";

export { tooltipRichAttrs } from "@zerx-ui/core/tooltip";
export { default as Tooltip } from "./Tooltip.svelte";
export { default as TooltipGroup } from "./TooltipGroup.svelte";
export { default as TooltipProvider } from "./TooltipProvider.svelte";
export type { TooltipSide };

export interface TooltipProps extends Pick<
  TooltipOptions,
  "shortcut" | "side" | "sideOffset" | "delayDuration" | "followCursor" | "hoverable" | "open" | "onOpenChange"
> {
  content: string | Snippet;
  /** 触发元素:把收到的属性展开到唯一的元素上。 */
  child: Snippet<[ChildProps]>;
}

export interface TooltipGroupProps extends TooltipGroupOptions {
  children?: Snippet;
}

export type TooltipProviderProps = TooltipGroupProps;
