import type { ThinkingStepStatus, ThinkingStepsOptions } from "@zerx-ui/core/thinking-steps";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";
import type { BadgeProps } from "./badge";

export { default as ThinkingStep } from "./ThinkingStep.svelte";
export { default as ThinkingStepDetails } from "./ThinkingStepDetails.svelte";
export { default as ThinkingStepImage } from "./ThinkingStepImage.svelte";
export { default as ThinkingStepSource } from "./ThinkingStepSource.svelte";
export { default as ThinkingStepSources } from "./ThinkingStepSources.svelte";
export { default as ThinkingSteps } from "./ThinkingSteps.svelte";
export { default as ThinkingStepsContent } from "./ThinkingStepsContent.svelte";
export { default as ThinkingStepsHeader } from "./ThinkingStepsHeader.svelte";
export type { ThinkingStepStatus, ThinkingStepsSize } from "@zerx-ui/core/thinking-steps";

export type ThinkingStepsProps = HTMLAttributes<HTMLDivElement> & ThinkingStepsOptions & { ref?: HTMLDivElement | null };

export type ThinkingStepsHeaderProps = HTMLButtonAttributes & {
  meta?: string | Snippet;
};

export interface ThinkingStepsContentProps {
  children?: Snippet;
}

export interface ThinkingStepProps {
  label: string;
  icon?: Snippet;
  showIcon?: boolean;
  description?: string;
  meta?: string | Snippet;
  href?: string;
  status?: ThinkingStepStatus;
  /** 内容淡入前的延迟(秒),默认 0.08。 */
  delay?: number;
  isLast?: boolean;
  children?: Snippet;
}

export interface ThinkingStepDetailsProps {
  summary: string;
  details?: readonly string[];
  defaultOpen?: boolean;
  children?: Snippet;
}

export interface ThinkingStepSourcesProps {
  children?: Snippet;
}

export interface ThinkingStepSourceProps {
  children?: Snippet;
  color?: BadgeProps["color"];
  delay?: number;
}

export interface ThinkingStepImageProps {
  src: string;
  alt?: string;
  caption?: string;
  delay?: number;
}
