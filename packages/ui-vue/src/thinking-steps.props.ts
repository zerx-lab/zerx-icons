import type { BadgeColor } from "@zerx-ui/core/badge";
import type { ThinkingStepStatus, ThinkingStepsSize } from "@zerx-ui/core/thinking-steps";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const thinkingStepsProps = {
  open: { type: Boolean, default: undefined },
  /** 默认 `true`。 */
  defaultOpen: { type: Boolean, default: undefined },
  running: { type: Boolean, default: undefined },
  size: String as PropType<ThinkingStepsSize>,
};

export const thinkingStepsHeaderProps = {
  /** 富内容用 `meta` 插槽。 */
  meta: [String, Number],
};

export const thinkingStepProps = {
  label: { type: String, required: true as const },
  showIcon: { type: Boolean, default: true },
  description: String,
  meta: [String, Number],
  href: String,
  status: { type: String as PropType<ThinkingStepStatus>, default: "complete" },
  /** 内容淡入前的延迟(秒),默认 0.08。 */
  delay: Number,
  isLast: Boolean,
};

export const thinkingStepDetailsProps = {
  summary: { type: String, required: true as const },
  details: Array as PropType<readonly string[]>,
  defaultOpen: Boolean,
};

export const thinkingStepSourceProps = {
  color: { type: String as PropType<BadgeColor>, default: "gray" },
  delay: { type: Number, default: 0 },
};

export const thinkingStepImageProps = {
  src: { type: String, required: true as const },
  alt: { type: String, default: "" },
  caption: String,
  delay: { type: Number, default: 0 },
};

export type ThinkingStepsProps = ExtractPublicPropTypes<typeof thinkingStepsProps>;
export type ThinkingStepsHeaderProps = ExtractPublicPropTypes<typeof thinkingStepsHeaderProps>;
export type ThinkingStepProps = ExtractPublicPropTypes<typeof thinkingStepProps>;
export type ThinkingStepDetailsProps = ExtractPublicPropTypes<typeof thinkingStepDetailsProps>;
export type ThinkingStepSourceProps = ExtractPublicPropTypes<typeof thinkingStepSourceProps>;
export type ThinkingStepImageProps = ExtractPublicPropTypes<typeof thinkingStepImageProps>;

export interface ThinkingStepsContext {
  readonly open: boolean;
  readonly running: boolean;
  panelId: string;
  toggle(): void;
}

export const thinkingStepsKey: InjectionKey<ThinkingStepsContext> = Symbol("zx-thinking-steps");

export function useThinkingSteps(): ThinkingStepsContext {
  const context = inject(thinkingStepsKey, null);
  if (!context) throw new Error("ThinkingSteps 的部件要放在 <ThinkingSteps> 里");
  return context;
}
