import type { TooltipScope, TooltipSide } from "@zerx-ui/core/tooltip";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const tooltipProps = {
  /** 气泡内容;富内容用 `#content` 插槽。 */
  content: String,
  /** 每键一个键帽;键名带空格时传数组。 */
  shortcut: [String, Array] as PropType<string | readonly string[]>,
  side: String as PropType<TooltipSide>,
  sideOffset: Number,
  delayDuration: Number,
  followCursor: String as PropType<"x" | "y">,
  hoverable: { type: Boolean, default: true },
  /** 强制打开或关闭;不传按悬停与焦点。 */
  open: { type: Boolean, default: undefined },
};

export const tooltipGroupProps = {
  delayDuration: Number,
  /** 一个关闭后,这段时间内打开下一个不再等延迟。 */
  skipDelayDuration: Number,
};

export type TooltipProps = ExtractPublicPropTypes<typeof tooltipProps>;
export type TooltipGroupProps = ExtractPublicPropTypes<typeof tooltipGroupProps>;
export type TooltipProviderProps = TooltipGroupProps;

/** `TooltipProvider` 与 `TooltipGroup` 共用,取最近的一层。 */
export const tooltipKey: InjectionKey<TooltipScope> = Symbol("zx-tooltip");
