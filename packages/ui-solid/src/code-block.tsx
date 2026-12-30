import { cx } from "@zerx-ui/core/attrs";
import {
  CODE_CHECK_PATH,
  CODE_COPY_IDLE,
  CODE_CROSS_PATHS,
  CODE_RESULT_VIEWBOX,
  codeBlockAttrs,
  codeBlockBehavior,
  codeBlockLines,
  codeBodyAttrs,
  codeCopyTooltip,
  type CodeBlockOptions,
  type CodeBlockSize,
  type CodeCopyState,
  type CodeToken,
} from "@zerx-ui/core/code-block";
import { copy } from "@zerx-ui/core/glyphs";
import * as swap from "@zerx-ui/core/primitives/swap";
import { children, createMemo, createSignal, For, Index, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/code-block.css";

export type { CodeBlockSize };

export type CodeBlockProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "title" | "onCopy"> &
  CodeBlockOptions & {
    title?: JSX.Element;
    onCopy?: () => void;
  };

function tokens(line: readonly CodeToken[]): JSX.Element {
  return line.map(({ type, text }) => (type === "plain" ? text : <span data-token={type}>{text}</span>));
}

function CopyButton(props: { state: CodeCopyState }): JSX.Element {
  const swapping = createBehavior(swap.behavior, () => ({}));
  return (
    <>
      <Tooltip
        content={codeCopyTooltip(props.state)}
        open={props.state.result && props.state.engaged ? true : undefined}
      >
        <Button variant="ghost" size="icon-compact" label="Copy code" data-part="copy">
          <span ref={swapping.ref} class="zx-swap" data-part="copy-icon">
            <span data-part="swap-item" data-active={props.state.result ? undefined : ""}>
              <Icon glyph={copy} />
            </span>
            <span data-part="swap-item" data-result="copied" data-active={props.state.result === "copied" ? "" : undefined}>
              <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
                <path d={CODE_CHECK_PATH} pathLength={1} />
              </svg>
            </span>
            <span data-part="swap-item" data-result="failed" data-active={props.state.result === "failed" ? "" : undefined}>
              <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
                <For each={CODE_CROSS_PATHS}>{(path) => <path d={path} pathLength={1} />}</For>
              </svg>
            </span>
          </span>
        </Button>
      </Tooltip>
      <span data-part="sr" role="status" aria-live="polite" />
    </>
  );
}

export function CodeBlock(props: CodeBlockProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "code",
    "language",
    "title",
    "highlight",
    "children",
    "lineNumbers",
    "wrap",
    "maxHeight",
    "hideHeader",
    "onCopy",
    "size",
    "class",
    "ref",
  ]);
  const [state, setState] = createSignal(CODE_COPY_IDLE);
  const behavior = createBehavior(codeBlockBehavior, () => ({
    code: local.code,
    onCopy: local.onCopy,
    onCopyStateChange: setState,
  }));
  // 节点类的 prop 每读一次就新建一份 DOM,先解析成一份。
  const content = children(() => local.children);
  const title = children(() => local.title);
  const custom = createMemo(() => {
    const value = content();
    return value !== undefined && value !== null && value !== false;
  });
  const lines = createMemo(() =>
    custom()
      ? null
      : codeBlockLines({
          code: local.code,
          language: local.language,
          highlight: local.highlight,
          lineNumbers: local.lineNumbers,
        }),
  );

  return (
    <div
      {...rest}
      {...domAttrs(
        codeBlockAttrs({
          size: local.size,
          wrap: local.wrap,
          hideHeader: local.hideHeader,
          lineNumbers: local.lineNumbers && !custom(),
        }),
      )}
      class={cx("zx-code-block", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show
        when={!local.hideHeader}
        fallback={<CopyButton state={state()} />}
      >
        <div data-part="header">
          <span data-part="title" dir="auto">
            {title() || local.language}
          </span>
          <CopyButton state={state()} />
        </div>
      </Show>
      <div
        {...domAttrs(codeBodyAttrs({ maxHeight: local.maxHeight }))}
        style={local.maxHeight === undefined ? undefined : { "max-height": `${local.maxHeight}px` }}
      >
        <Show when={lines()} fallback={content()}>
          {(current) => (
            <pre data-part="pre">
              <code data-part="code">
                <Show when={local.lineNumbers} fallback={tokens(current().rows[0] ?? [])}>
                  <Index each={current().rows}>
                    {(line, index) => (
                      <span data-part="line">
                        <span data-part="number" aria-hidden="true" style={{ width: `${current().digits}ch` }}>
                          {index + 1}
                        </span>
                        <span data-part="text">{tokens(line())}</span>
                      </span>
                    )}
                  </Index>
                </Show>
              </code>
            </pre>
          )}
        </Show>
      </div>
    </div>
  );
}
