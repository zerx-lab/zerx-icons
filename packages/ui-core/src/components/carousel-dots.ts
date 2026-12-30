/**
 * CarouselDots 的框架无关部分。样式在 `styles/carousel-dots.css`,手感记录在
 * `components/carousel-dots/craft.md`。
 *
 * 状态:框架持有当前下标 `value`(受控或非受控)。点击任意点(包括当前点)都调用
 * `onValueChange(index)`;自动播放填满时行为调 `onAdvance(next)`,框架按同一条路处理。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * <div {...carouselDotsAttrs()}>                                  ← carouselDotsBehavior
 *   <div data-part="highlight" aria-hidden="true"></div>
 *   逐点 i < count:
 *   <button {...carouselDotAttrs({ label, current: i === value })}>  onClick → onValueChange(i)
 *     <span data-part="track">
 *       i === value:  <span data-part="fill" aria-hidden="true"></span>
 *     </span>
 *   </button>
 * </div>
 * ```
 *
 * - `label` 用 `getLabel(i)`,默认 `carouselDotLabel(i)`。
 * - 胶囊的宽度动画是样式里的过渡;行为只写 fill 上的 `--zx-carousel-progress`。
 * - `progress` 每帧变化时点的元素不变,框架应复用它们,只让行为 `update`。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { frame, now, reducedMotion } from "../motion";
import * as highlight from "../primitives/highlight";

export interface CarouselAutoplay {
  /** 一页停留的毫秒数,默认 3000。 */
  duration?: number;
  paused?: boolean;
  /** 默认 `true`;`false` 时最后一页填满后停住。 */
  loop?: boolean;
}

export interface CarouselDotsOptions {
  count: number;
  /** 当前下标;超出范围时没有胶囊,也不自动播放。 */
  value: number;
  autoplay?: boolean | CarouselAutoplay;
  /** 外部驱动的 0..1,优先于 `autoplay`。 */
  progress?: number;
}

export interface CarouselDotsBehaviorOptions extends CarouselDotsOptions {
  /** 自动播放填满一页:要换到的下标。`value` 变化之前不会重复调用。 */
  onAdvance: (index: number) => void;
}

/** 一页的默认停留时间(ms),是翻页间隔,不是过渡时长。 */
const DWELL = 3000;
/** 两帧间隔达到它视为卡顿(后台标签页),这一帧不计时。 */
const STALL = 100;

export function carouselDotLabel(index: number): string {
  return `Go to slide ${index + 1}`;
}

export function carouselDotsAttrs(): Attrs {
  return { class: "zx-carousel-dots", role: "group", "aria-label": "Slides" };
}

export function carouselDotAttrs({ label, current }: { label: string; current: boolean }): Attrs {
  return {
    type: "button",
    "data-part": "dot",
    "data-zx-item": "",
    "aria-label": label,
    "aria-current": current ? "true" : undefined,
  };
}

export function carouselDotsBehavior(
  root: HTMLElement,
  initial: CarouselDotsBehaviorOptions,
): Behavior<CarouselDotsBehaviorOptions> {
  let options = initial;
  /** 本页已走过的比例。 */
  let elapsed = 0;
  let advanced = false;
  let last = 0;
  let cancelFrame: (() => void) | null = null;
  const hover = highlight.behavior(root, { axis: "x" });

  const autoplayOf = ({ autoplay }: CarouselDotsOptions): CarouselAutoplay | null =>
    autoplay === true ? {} : autoplay || null;

  /** 内部计时此刻该不该走。 */
  function running(): boolean {
    const autoplay = autoplayOf(options);
    const { value, count, progress } = options;
    return (
      autoplay !== null &&
      !autoplay.paused &&
      progress === undefined &&
      value >= 0 &&
      value < count &&
      !reducedMotion()
    );
  }

  function paint(): void {
    const fill = root.querySelector<HTMLElement>(':scope > [data-part="dot"] > [data-part="track"] > [data-part="fill"]');
    if (!fill) return;
    const { progress } = options;
    let shown = 1;
    if (progress !== undefined) shown = Math.min(1, Math.max(0, progress));
    else if (autoplayOf(options)) shown = reducedMotion() ? 0 : elapsed;
    fill.style.setProperty("--zx-carousel-progress", String(shown));
  }

  function tick(): void {
    cancelFrame = null;
    if (!running()) return paint();
    const time = now() * 1000;
    const delta = time - last;
    last = time;
    if (delta < STALL) elapsed = Math.min(1, elapsed + delta / (autoplayOf(options)?.duration ?? DWELL));
    paint();
    if (elapsed < 1) {
      cancelFrame = frame(tick);
      return;
    }
    const { value, count } = options;
    if (autoplayOf(options)?.loop === false && value === count - 1) return;
    advanced = true;
    options.onAdvance((value + 1) % count);
  }

  function sync(): void {
    paint();
    if (!running() || advanced) {
      cancelFrame?.();
      cancelFrame = null;
    } else if (!cancelFrame) {
      last = now() * 1000;
      cancelFrame = frame(tick);
    }
  }

  sync();

  return {
    update(next) {
      const restarted = next.value !== options.value || (autoplayOf(next) !== null && autoplayOf(options) === null);
      options = next;
      if (restarted) {
        elapsed = 0;
        advanced = false;
      }
      sync();
    },
    destroy() {
      cancelFrame?.();
      hover.destroy();
    },
  };
}
