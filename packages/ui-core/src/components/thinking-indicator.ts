/**
 * ThinkingIndicator 的框架无关部分。样式在 `styles/thinking-indicator.css`,手感记录在
 * `components/thinking-indicator/craft.md`。
 *
 * ```
 * <div {...thinkingIndicatorAttrs({ size })}>                  ← thinkingIndicatorBehavior
 *   <span data-part="sr">{THINKING_LABEL}</span>
 *   [showIcon: <svg data-part="glyph" viewBox="0 0 24 24" fill="none" aria-hidden="true">
 *       <path d={thinkingGlyph.rest}>
 *         <animate attributeName="d" {...thinkingGlyph.animate} />
 *       </path>
 *     </svg>]
 *   <span data-part="words" aria-hidden="true">
 *     逐个 THINKING_WORDS(第一个带 data-state="active",之后归行为改):
 *       <span data-part="word" data-state="active"><span data-zx-shimmer="">{词}</span></span>
 *   </span>
 * </div>
 * ```
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { reducedMotion } from "../motion";
import { timings } from "../tokens";

export type ThinkingIndicatorSize = "default" | "compact";

export interface ThinkingIndicatorOptions {
  /** 默认 `true`。 */
  showIcon?: boolean | undefined;
  size?: ThinkingIndicatorSize | undefined;
}

export const THINKING_LABEL = "Thinking…";
export const THINKING_WORDS: readonly string[] = ["Thinking", "Pondering", "Planning", "Refining"];

/** 每个词停留的毫秒数。 */
const WORD_MS = 4000;

/* ── 图形:起点 + 4 段三次贝塞尔 + 闭合,控制点一一对应,逐点插值即可变形 ── */
const C = 12;
const R = 4;
const K = 2.21;
const W = 7;
const H = 3.5;
const U = 2;

function path(start: readonly [number, number], ...curves: number[][]): string {
  return `M${start.join(" ")} ${curves.map((curve) => `C${curve.join(" ")}`).join(" ")}Z`;
}

/** 从正上方起顺时针。 */
export const THINKING_CIRCLE_A = path(
  [C, C - R],
  [C + K, C - R, C + R, C - K, C + R, C],
  [C + R, C + K, C + K, C + R, C, C + R],
  [C - K, C + R, C - R, C + K, C - R, C],
  [C - R, C - K, C - K, C - R, C, C - R],
);

/** 从正下方起逆时针,与 A 绕向相反,穿过无穷号时一直朝一个方向流动。 */
export const THINKING_CIRCLE_B = path(
  [C, C + R],
  [C + K, C + R, C + R, C + K, C + R, C],
  [C + R, C - K, C + K, C - R, C, C - R],
  [C - K, C - R, C - R, C - K, C - R, C],
  [C - R, C + K, C - K, C + R, C, C + R],
);

export const THINKING_INFINITY = path(
  [C, C],
  [C + U, C - H, C + W, C - H, C + W, C],
  [C + W, C + H, C + U, C + H, C, C],
  [C - U, C - H, C - W, C - H, C - W, C],
  [C - W, C + H, C - U, C + H, C, C],
);

/** `rest` 是没有动画时(含减少动态效果)的静止图形;`animate` 是 SMIL 属性。 */
export const thinkingGlyph = {
  rest: THINKING_INFINITY,
  animate: {
    values: [THINKING_CIRCLE_A, THINKING_INFINITY, THINKING_CIRCLE_B, THINKING_INFINITY, THINKING_CIRCLE_A].join(";"),
    keyTimes: "0;0.25;0.5;0.75;1",
    keySplines: Array.from({ length: 4 }, () => timings.loopGlyph.curve.join(" ")).join(";"),
    calcMode: "spline" as const,
    dur: `${timings.loopGlyph.duration}s`,
    repeatCount: "indefinite",
  },
};

export function thinkingIndicatorAttrs({ size }: Pick<ThinkingIndicatorOptions, "size"> = {}): Attrs {
  return { class: "zx-thinking-indicator", role: "status", "data-zx-size": size };
}

export type ThinkingIndicatorBehaviorOptions = Pick<ThinkingIndicatorOptions, "showIcon">;

export function thinkingIndicatorBehavior(
  root: HTMLElement,
  _initial: ThinkingIndicatorBehaviorOptions = {},
): Behavior<ThinkingIndicatorBehaviorOptions> {
  const query = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)");
  const started = performance.now();
  let timer: number | undefined;
  let shown = 0;
  let reduced = false;

  function show(index: number): void {
    if (index === shown) return;
    const words = root.querySelectorAll('[data-part="word"]');
    words.forEach((word, i) => {
      if (i === index) word.setAttribute("data-state", "active");
      else if (i === shown) word.setAttribute("data-state", "exit");
      else word.removeAttribute("data-state");
    });
    shown = index;
  }

  /** 按经过的时间取词:页面切回来直接是当前的词,不补播积压的换词。 */
  function tick(): void {
    const elapsed = performance.now() - started;
    show(Math.floor(elapsed / WORD_MS) % THINKING_WORDS.length);
    timer = window.setTimeout(tick, WORD_MS - (elapsed % WORD_MS));
  }

  function glyph(): void {
    const svg = root.querySelector<SVGSVGElement>('[data-part="glyph"]');
    if (!svg) return;
    if (reduced) {
      // 四分之一处的关键帧就是无穷号。
      svg.setCurrentTime(timings.loopGlyph.duration / 4);
      svg.pauseAnimations();
    } else svg.unpauseAnimations();
  }

  function apply(): void {
    reduced = reducedMotion();
    clearTimeout(timer);
    if (reduced) show(0);
    else tick();
    glyph();
  }

  query?.addEventListener("change", apply);
  apply();

  return {
    update: glyph,
    destroy() {
      clearTimeout(timer);
      query?.removeEventListener("change", apply);
    },
  };
}
