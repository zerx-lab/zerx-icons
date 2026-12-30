import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/code-block.css";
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
  type CodeCopyState,
  type CodeToken,
} from "@zerx-ui/core/code-block";
import { copy } from "@zerx-ui/core/glyphs";
import * as swap from "@zerx-ui/core/primitives/swap";
import { useMemo, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";

export type { CodeBlockSize } from "@zerx-ui/core/code-block";

export interface CodeBlockProps extends Omit<HTMLAttributes<HTMLDivElement>, "title" | "onCopy">, CodeBlockOptions {
  title?: ReactNode;
  onCopy?: () => void;
  ref?: Ref<HTMLDivElement>;
}

function tokens(line: readonly CodeToken[]): ReactNode {
  return line.map(({ type, text }, index) =>
    type === "plain" ? (
      text
    ) : (
      <span key={index} data-token={type}>
        {text}
      </span>
    ),
  );
}

function CopyButton({ state }: { state: CodeCopyState }): ReactNode {
  const [swapRef] = useBehavior(swap.behavior, {});
  return (
    <>
      <Tooltip content={codeCopyTooltip(state)} open={state.result && state.engaged ? true : undefined}>
        <Button variant="ghost" size="icon-compact" label="Copy code" data-part="copy">
          <span ref={swapRef} className="zx-swap" data-part="copy-icon">
            <span data-part="swap-item" data-active={state.result ? undefined : ""}>
              <Icon glyph={copy} />
            </span>
            <span data-part="swap-item" data-result="copied" data-active={state.result === "copied" ? "" : undefined}>
              <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
                <path d={CODE_CHECK_PATH} pathLength={1} />
              </svg>
            </span>
            <span data-part="swap-item" data-result="failed" data-active={state.result === "failed" ? "" : undefined}>
              <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
                {CODE_CROSS_PATHS.map((path) => (
                  <path key={path} d={path} pathLength={1} />
                ))}
              </svg>
            </span>
          </span>
        </Button>
      </Tooltip>
      <span data-part="sr" role="status" aria-live="polite" />
    </>
  );
}

export function CodeBlock({
  code,
  language,
  title,
  highlight,
  children,
  lineNumbers,
  wrap,
  maxHeight,
  hideHeader,
  onCopy,
  size,
  className,
  ref,
  ...props
}: CodeBlockProps): ReactNode {
  const [state, setState] = useState(CODE_COPY_IDLE);
  const [behaviorRef] = useBehavior(codeBlockBehavior, { code, onCopy, onCopyStateChange: setState });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const custom = children !== undefined && children !== null && children !== false;
  const lines = useMemo(
    () => (custom ? null : codeBlockLines({ code, language, highlight, lineNumbers })),
    [custom, code, language, highlight, lineNumbers],
  );
  const attrs = reactProps(codeBlockAttrs({ size, wrap, hideHeader, lineNumbers: lineNumbers && !custom }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      {hideHeader ? (
        <CopyButton state={state} />
      ) : (
        <div data-part="header">
          <span data-part="title" dir="auto">
            {title || language}
          </span>
          <CopyButton state={state} />
        </div>
      )}
      <div {...reactProps(codeBodyAttrs({ maxHeight }))} style={maxHeight === undefined ? undefined : { maxHeight }}>
        {lines ? (
          <pre data-part="pre">
            <code data-part="code">
              {lineNumbers
                ? lines.rows.map((line, index) => (
                    <span key={index} data-part="line">
                      <span data-part="number" aria-hidden="true" style={{ width: `${lines.digits}ch` }}>
                        {index + 1}
                      </span>
                      <span data-part="text">{tokens(line)}</span>
                    </span>
                  ))
                : tokens(lines.rows[0] ?? [])}
            </code>
          </pre>
        ) : (
          children
        )}
      </div>
    </div>
  );
}
