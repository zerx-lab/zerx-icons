import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-indicator.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  THINKING_LABEL,
  THINKING_WORDS,
  thinkingGlyph,
  thinkingIndicatorAttrs,
  thinkingIndicatorBehavior,
  type ThinkingIndicatorOptions,
} from "@zerx-ui/core/thinking-indicator";
import type { ComponentPropsWithRef, ReactNode } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";

export type { ThinkingIndicatorSize } from "@zerx-ui/core/thinking-indicator";

export interface ThinkingIndicatorProps extends ComponentPropsWithRef<"div">, ThinkingIndicatorOptions {}

export function ThinkingIndicator({ showIcon = true, size, className, ref, ...props }: ThinkingIndicatorProps): ReactNode {
  const [behaviorRef] = useBehavior(thinkingIndicatorBehavior, { showIcon });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(thinkingIndicatorAttrs({ size }));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <span data-part="sr">{THINKING_LABEL}</span>
      {showIcon && (
        <svg data-part="glyph" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d={thinkingGlyph.rest}>
            <animate attributeName="d" {...thinkingGlyph.animate} />
          </path>
        </svg>
      )}
      <span data-part="words" aria-hidden="true">
        {THINKING_WORDS.map((word, index) => (
          <span key={word} data-part="word" data-state={index === 0 ? "active" : undefined}>
            <span data-zx-shimmer="">{word}</span>
          </span>
        ))}
      </span>
    </div>
  );
}
