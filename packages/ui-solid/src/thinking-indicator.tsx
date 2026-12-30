import { cx } from "@zerx-ui/core/attrs";
import {
  THINKING_LABEL,
  THINKING_WORDS,
  thinkingGlyph,
  thinkingIndicatorAttrs,
  thinkingIndicatorBehavior,
  type ThinkingIndicatorOptions,
  type ThinkingIndicatorSize,
} from "@zerx-ui/core/thinking-indicator";
import { For, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-indicator.css";

export type { ThinkingIndicatorSize };

// core 把 `repeatCount` 写成 `string`,Solid 只收 `number | "indefinite"`:只收窄类型。
const animate = thinkingGlyph.animate as typeof thinkingGlyph.animate & { repeatCount: "indefinite" };

export type ThinkingIndicatorProps = JSX.HTMLAttributes<HTMLDivElement> & ThinkingIndicatorOptions;

export function ThinkingIndicator(props: ThinkingIndicatorProps): JSX.Element {
  const [local, rest] = splitProps(props, ["showIcon", "size", "class", "ref"]);
  const showIcon = () => local.showIcon ?? true;
  const behavior = createBehavior(thinkingIndicatorBehavior, () => ({ showIcon: showIcon() }));
  return (
    <div
      {...rest}
      {...domAttrs(thinkingIndicatorAttrs({ size: local.size }))}
      class={cx("zx-thinking-indicator", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <span data-part="sr">{THINKING_LABEL}</span>
      <Show when={showIcon()}>
        <svg data-part="glyph" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d={thinkingGlyph.rest}>
            <animate attributeName="d" {...animate} />
          </path>
        </svg>
      </Show>
      <span data-part="words" aria-hidden="true">
        <For each={THINKING_WORDS}>
          {(word, index) => (
            <span data-part="word" data-state={index() === 0 ? "active" : undefined}>
              <span data-zx-shimmer="">{word}</span>
            </span>
          )}
        </For>
      </span>
    </div>
  );
}
