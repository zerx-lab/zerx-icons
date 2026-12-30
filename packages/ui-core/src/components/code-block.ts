/**
 * CodeBlock 的框架无关部分。样式在 `styles/code-block.css`,分词器在 `components/code-tokenizer.ts`,
 * 手感记录在 `components/code-block/craft.md`。
 *
 * 状态:框架持有行为报来的 `copy: CodeCopyState`(初值 `CODE_COPY_IDLE`)。
 *
 * ```
 * <div {...codeBlockAttrs({ size, wrap, hideHeader, lineNumbers })}>   ← codeBlockBehavior
 *   [!hideHeader: <div data-part="header">
 *       <span data-part="title" dir="auto">{title ?? language}</span>
 *       {复制}
 *     </div>]
 *   [hideHeader: {复制}]
 *   <div {...codeBodyAttrs({ maxHeight })} style="max-height: …px">
 *     {children}  或  <pre data-part="pre"><code data-part="code">{行}</code></pre>
 *   </div>
 * </div>
 *
 * 复制:
 * <Tooltip content={codeCopyTooltip(copy)} open={copy.result && copy.engaged ? true : undefined}>
 *   <Button variant="ghost" size="icon-compact" label="Copy code" data-part="copy">
 *     <span class="zx-swap" data-part="copy-icon">                      ← primitives/swap
 *       <span data-part="swap-item" data-active={!copy.result}>glyphs.copy</span>
 *       <span data-part="swap-item" data-active={copy.result === "copied"} data-result="copied">
 *         <svg viewBox={CODE_RESULT_VIEWBOX}><path d={CODE_CHECK_PATH} pathLength="1" /></svg>
 *       </span>
 *       <span …同上 "failed",CODE_CROSS_PATHS 两条 path>
 *     </span>
 *   </Button>
 * </Tooltip>
 * <span data-part="sr" role="status" aria-live="polite"></span>        永远不渲染子节点,归行为用
 *
 * 行,`lines = codeBlockLines({ code, language, highlight, lineNumbers })`:
 * 没有行号:lines.rows[0] 里逐个 token:`plain` 直接是文字,其余 <span data-token={type}>
 * 有行号:逐行 <span data-part="line">
 *           <span data-part="number" aria-hidden="true" style="width: {lines.digits}ch">{i + 1}</span>
 *           <span data-part="text">{token…}</span>
 *         </span>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { tokenize, tokenLines, type CodeToken } from "./code-tokenizer";
import { copyText } from "./input-copy";

export { codeLanguage, tokenize, tokenLines } from "./code-tokenizer";
export type { CodeLanguage, CodeToken, CodeTokenType } from "./code-tokenizer";

export type CodeBlockSize = "default" | "compact";

export interface CodeBlockOptions {
  code: string;
  language?: string | undefined;
  /** 默认 `true`。 */
  highlight?: boolean | undefined;
  lineNumbers?: boolean | undefined;
  wrap?: boolean | undefined;
  maxHeight?: number | undefined;
  hideHeader?: boolean | undefined;
  size?: CodeBlockSize | undefined;
}

export const CODE_RESULT_VIEWBOX = "2 4 20 16";
export const CODE_CHECK_PATH = "M6 12l4 4 8-8";
export const CODE_CROSS_PATHS: readonly string[] = ["M9 9l6 6", "M15 9l-6 6"];

export function codeBlockAttrs({
  size,
  wrap,
  hideHeader,
  lineNumbers,
}: Pick<CodeBlockOptions, "size" | "wrap" | "hideHeader" | "lineNumbers">): Attrs {
  return {
    class: "zx-code-block",
    "data-zx-size": size,
    "data-wrap": flag(wrap),
    "data-headerless": flag(hideHeader),
    "data-numbered": flag(lineNumbers),
  };
}

/** 代码区固定从左到右;有限高时纵向渐隐,否则横向。 */
export function codeBodyAttrs({ maxHeight }: Pick<CodeBlockOptions, "maxHeight">): Attrs & { dir: "ltr" } {
  return {
    "data-part": "body",
    "data-zx-scroll-fade": maxHeight === undefined ? "x" : "y",
    tabindex: 0,
    dir: "ltr",
  };
}

export interface CodeBlockLines {
  /** 没有行号时只有一行(token 里带换行)。 */
  rows: CodeToken[][];
  /** 行号的位数。 */
  digits: number;
}

/** 只在 `code`、`language`、`highlight`、`lineNumbers` 变化时需要重算。 */
export function codeBlockLines({
  code,
  language,
  highlight = true,
  lineNumbers,
}: Pick<CodeBlockOptions, "code" | "language" | "highlight" | "lineNumbers">): CodeBlockLines {
  const source = lineNumbers && code.endsWith("\n") ? code.slice(0, -1) : code;
  const tokens = tokenize(source, highlight ? language : undefined);
  const rows = lineNumbers ? tokenLines(tokens) : [tokens];
  return { rows, digits: String(rows.length).length };
}

export type CodeCopyResult = "copied" | "failed";

export interface CodeCopyState {
  /** 显示中的结果,2000ms 后清空。 */
  result: CodeCopyResult | null;
  /** tooltip 文字对应的结果:淡出过程中保持,下一次悬停或聚焦才复位。 */
  tip: CodeCopyResult | null;
  /** 指针在按钮上,或键盘焦点在按钮上。 */
  engaged: boolean;
}

export const CODE_COPY_IDLE: CodeCopyState = { result: null, tip: null, engaged: false };

export function codeCopyTooltip({ tip }: CodeCopyState): string {
  return tip === "copied" ? "Copied" : tip === "failed" ? "Copy failed" : "Copy";
}

export interface CodeBlockBehaviorOptions {
  code: string;
  onCopy?: (() => void) | undefined;
  onCopyStateChange: (state: CodeCopyState) => void;
}

const RESULT_MS = 2000;

export function codeBlockBehavior(
  root: HTMLElement,
  initial: CodeBlockBehaviorOptions,
): Behavior<CodeBlockBehaviorOptions> {
  let options = initial;
  let state = CODE_COPY_IDLE;
  let timer: number | undefined;
  let destroyed = false;
  const events = new AbortController();

  function set(next: Partial<CodeCopyState>): void {
    state = { ...state, ...next };
    options.onCopyStateChange(state);
  }

  function announce(text: string): void {
    const region = root.querySelector('[role="status"]');
    if (region) region.textContent = text;
  }

  function finish(result: CodeCopyResult): void {
    if (destroyed) return;
    clearTimeout(timer);
    // 同一结果再来一次时图标没有切换,重画要自己拨回起点。
    for (const path of root.querySelectorAll(`[data-result="${result}"] path`)) {
      for (const animation of path.getAnimations()) {
        animation.currentTime = 0;
        animation.play();
      }
    }
    set({ result, tip: result });
    announce(result === "copied" ? "Copied" : "Copy failed");
    timer = window.setTimeout(() => {
      announce("");
      set({ result: null });
    }, RESULT_MS);
  }

  const button = (event: Event) => (event.target as Element).closest<HTMLElement>('[data-part="copy"]');

  function engage(engaged: boolean): void {
    if (engaged === state.engaged) return;
    set(engaged && !state.result ? { engaged, tip: null } : { engaged });
  }

  const listen = { signal: events.signal };
  root.addEventListener(
    "click",
    (event) => {
      if (!button(event)) return;
      void copyText(options.code, root).then((copied) => {
        if (copied) options.onCopy?.();
        finish(copied ? "copied" : "failed");
      });
    },
    listen,
  );
  root.addEventListener(
    "pointerover",
    (event) => {
      if (event.pointerType !== "touch" && button(event)) engage(true);
    },
    listen,
  );
  root.addEventListener(
    "pointerout",
    (event) => {
      const from = button(event);
      if (from && !from.contains(event.relatedTarget as Node | null)) engage(false);
    },
    listen,
  );
  root.addEventListener(
    "focusin",
    (event) => {
      if (button(event)?.matches(":focus-visible")) engage(true);
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (button(event)) engage(false);
    },
    listen,
  );

  return {
    update(next) {
      options = next;
    },
    destroy() {
      destroyed = true;
      clearTimeout(timer);
      events.abort();
    },
  };
}
