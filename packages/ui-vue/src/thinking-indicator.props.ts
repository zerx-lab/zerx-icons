import type { ThinkingIndicatorSize } from "@zerx-ui/core/thinking-indicator";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const thinkingIndicatorProps = {
  showIcon: { type: Boolean, default: true },
  size: String as PropType<ThinkingIndicatorSize>,
};

export type ThinkingIndicatorProps = ExtractPublicPropTypes<typeof thinkingIndicatorProps>;
