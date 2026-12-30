/**
 * 整组共用的选中指示器(标签页的底块、分段控件的滑块)。框架渲染一个
 * `<div data-part="indicator" aria-hidden="true">`,选中项带 `data-selected`。
 */
import type { Behavior } from "../behavior";
import { animate, current, frame, stop, type Tier } from "../motion";
import { isSelected, layoutAttributes, offsetRect, part, queryItems, sameRect, type Rect } from "./dom";

export interface IndicatorOptions {
  /** 项的选择器,默认 `[data-zx-item]`。 */
  items?: string;
  /** 指示器元素,默认 `:scope > [data-part="indicator"]`。 */
  indicator?: HTMLElement | null;
  /** 默认:带 `data-selected`。 */
  isSelected?: (item: HTMLElement) => boolean;
  /** 默认 `moderate`。 */
  tier?: Tier;
  /** `false` 时从无到有、从有到无都当帧切换,不做淡入淡出。默认淡入淡出。 */
  fade?: boolean;
}

export interface IndicatorHandle extends Behavior<IndicatorOptions> {
  remeasure(): void;
}

const MARKER = "data-zx-indicator";

export function behavior(root: HTMLElement, initial: IndicatorOptions = {}): IndicatorHandle {
  let options = initial;
  let element = options.indicator ?? part(root, "indicator");
  let selected: HTMLElement | null = null;
  let shown: Rect | undefined;
  let mounted = false;
  let retries = 3;
  let cancelFrame: (() => void) | null = null;
  const observed = new Set<HTMLElement>();

  function schedule(): void {
    cancelFrame ??= frame(run);
  }

  function invalidate(): void {
    retries = 3;
    schedule();
  }

  const resize = new ResizeObserver(invalidate);
  const mutations = new MutationObserver(invalidate);

  function run(): void {
    cancelFrame = null;
    if (!element) return;
    const items = queryItems(root, options.items ?? "[data-zx-item]", MARKER);
    for (const item of items) {
      if (observed.has(item)) continue;
      observed.add(item);
      resize.observe(item);
    }
    const next = items.find(options.isSelected ?? isSelected) ?? null;
    if (!next) {
      if (selected) {
        animate(element, { opacity: 0 }, options.fade === false ? "instant" : { exit: options.tier ?? "moderate" });
      }
      selected = null;
      shown = undefined;
      mounted = true;
      return;
    }
    const rect = offsetRect(next, root);
    if (!rect) {
      if (retries-- > 1) schedule();
      return;
    }
    const to = { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
    const tier = options.tier ?? "moderate";
    if (!shown) {
      animate(element, to, "instant");
      // 首次挂载直接显示;从「无选中」变为有选中时淡入。
      animate(element, { opacity: 1 }, mounted && options.fade !== false ? "fast" : "instant");
    } else if (!sameRect(shown, rect)) {
      // 换了选中项,或滑动途中目标变了:弹簧;静止时的布局变化:直接到位。
      const moving = current(element, "x") !== shown.x || current(element, "width") !== shown.width;
      animate(element, to, next !== selected || moving ? tier : "instant");
    }
    selected = next;
    shown = rect;
    mounted = true;
  }

  root.setAttribute(MARKER, "");
  if (element) animate(element, { opacity: 0 }, "instant");
  resize.observe(root);
  mutations.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: layoutAttributes });
  schedule();

  return {
    remeasure: invalidate,
    update(next) {
      options = next;
      const nextElement = next.indicator ?? part(root, "indicator");
      if (nextElement !== element) {
        element = nextElement;
        shown = undefined;
        mounted = false;
      }
      invalidate();
    },
    destroy() {
      resize.disconnect();
      mutations.disconnect();
      cancelFrame?.();
      if (element) stop(element);
      root.removeAttribute(MARKER);
    },
  };
}
