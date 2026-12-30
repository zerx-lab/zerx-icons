/**
 * 设计规范里的 `Layout`,外加列表项进出与跟随内容高度的区域。
 *
 * - `behavior(容器)`:子元素的集合或顺序变了,留下的项从旧位置滑到新位置(只动 `translate`);
 *   缩放、滚动、项内容变高引起的位移直接到位。容器带 `data-zx-layout`。
 * - `itemBehavior(项)`:进场与退场;退场的项带 `data-exiting`,先脱离布局流,播完回调。
 * - `regionBehavior(区域)`:`<div data-part="region"><div data-part="region-content">…`,
 *   按量出的像素高度开合,打开期间内容增减也改到新高度,不用 `height: auto`。
 * - `keepExiting`:框架用它把删掉的项留在原处直到退场播完。
 */
import type { Behavior } from "../behavior";
import { animate, current, frame, stop, type Tier, type Values } from "../motion";
import { offsetRect, part, type Rect } from "./dom";

export interface LayoutOptions {
  /** 参与补位的子元素,默认全部。 */
  items?: string;
  /** 默认 `fast`。 */
  tier?: Tier;
}

export function behavior(root: HTMLElement, initial: LayoutOptions = {}): Behavior<LayoutOptions> {
  let options = initial;
  const positions = new WeakMap<HTMLElement, Rect>();
  const observed = new WeakSet<HTMLElement>();

  function measure(play: boolean): void {
    const moves: [HTMLElement, number, number][] = [];
    for (const item of root.children as Iterable<HTMLElement>) {
      if (options.items && !item.matches(options.items)) continue;
      if (!observed.has(item)) {
        observed.add(item);
        resize.observe(item);
      }
      // 退场、进场和被拖着的项自己管位置。
      if (item.matches("[data-exiting], [data-entering], [data-dragging]")) {
        positions.delete(item);
        continue;
      }
      const rect = offsetRect(item, root);
      if (!rect) continue;
      const before = positions.get(item);
      positions.set(item, rect);
      if (play && before && (before.x !== rect.x || before.y !== rect.y)) {
        moves.push([item, before.x - rect.x, before.y - rect.y]);
      }
    }
    for (const [item, dx, dy] of moves) {
      const from = { x: (current(item, "x") ?? 0) + dx, y: (current(item, "y") ?? 0) + dy };
      animate(item, { x: 0, y: 0 }, options.tier ?? "fast", { from });
    }
  }

  const resize = new ResizeObserver(() => measure(false));
  const mutations = new MutationObserver((records) => {
    const changed = records.some((record) => (record.type === "childList" ? record.target === root : record.target.parentNode === root));
    if (changed) measure(true);
  });
  mutations.observe(root, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["data-exiting", "data-entering", "data-dragging"],
  });
  resize.observe(root);
  measure(false);
  // 晚一帧才算“之后追加的”,首次挂载的项不播进场。
  const cancel = frame(() => root.setAttribute("data-zx-layout-ready", ""));

  return {
    update(next) {
      options = next;
    },
    destroy() {
      cancel();
      mutations.disconnect();
      resize.disconnect();
      root.removeAttribute("data-zx-layout-ready");
    },
  };
}

export interface ItemOptions {
  exiting?: boolean;
  /** 进场起点与退场终点,默认 `{ opacity: 0, scale: 0.9 }`。 */
  hidden?: Values;
  /** 默认 `fast`。 */
  tier?: Tier;
  /** 进场延迟(秒)。 */
  delay?: number;
  /** 默认:所在的 `data-zx-layout` 容器已经挂好才播进场。 */
  appear?: boolean;
  onExitComplete?: () => void;
}

const HIDDEN: Values = { opacity: 0, scale: 0.9 };

function shownValues(hidden: Values): Values {
  const values: Values = {};
  for (const name in hidden) {
    values[name as keyof Values] = name === "opacity" || name.startsWith("scale") ? 1 : 0;
  }
  return values;
}

export function itemBehavior(root: HTMLElement, initial: ItemOptions = {}): Behavior<ItemOptions> {
  let options = initial;
  let exiting = false;
  let popped = false;
  const container = root.parentElement?.closest("[data-zx-layout]");
  const appear = options.appear ?? !(container && !container.hasAttribute("data-zx-layout-ready"));

  function enter(): void {
    const hidden = options.hidden ?? HIDDEN;
    animate(root, shownValues(hidden), options.tier ?? "fast", options.delay ? { delay: options.delay } : undefined);
  }

  function pop(): void {
    if (getComputedStyle(root).position === "absolute") return;
    const { offsetLeft, offsetTop, offsetWidth, offsetHeight, style } = root;
    style.position = "absolute";
    style.left = `${offsetLeft}px`;
    style.top = `${offsetTop}px`;
    style.width = `${offsetWidth}px`;
    style.height = `${offsetHeight}px`;
    style.margin = "0";
    popped = true;
  }

  function unpop(): void {
    if (!popped) return;
    popped = false;
    for (const name of ["position", "left", "top", "width", "height", "margin"]) root.style.removeProperty(name);
  }

  function sync(): void {
    const next = options.exiting === true;
    if (next === exiting) return;
    exiting = next;
    root.inert = exiting;
    if (exiting) {
      pop();
      animate(root, options.hidden ?? HIDDEN, { exit: options.tier ?? "fast" }, {
        onComplete: () => options.onExitComplete?.(),
      });
    } else {
      unpop();
      enter();
    }
  }

  if (appear) {
    animate(root, options.hidden ?? HIDDEN, "instant");
    enter();
  }
  sync();

  return {
    update(next) {
      options = next;
      sync();
    },
    destroy() {
      stop(root);
      unpop();
    },
  };
}

export interface RegionOptions {
  open: boolean;
  /** 收起时同时淡出,默认 `true`。 */
  fade?: boolean;
  /** 默认 `moderate`。 */
  tier?: Tier;
}

export function regionBehavior(root: HTMLElement, initial: RegionOptions): Behavior<RegionOptions> {
  let options = initial;
  let open = initial.open;
  /** 当前要去的高度;`null` 表示还没量到。 */
  let target: number | null = null;
  const content = part(root, "region-content") as HTMLElement;

  function follow(): void {
    if (!open) return;
    const height = content.offsetHeight;
    // 整个区域还没排版(在隐藏的弹层里)时量到的是 0,不能当结果。
    if (height === 0 && root.offsetParent === null) return;
    if (height === target) return;
    animate(root, { height }, target === null ? "instant" : (options.tier ?? "moderate"));
    target = height;
  }

  function close(instant: boolean): void {
    const tier = options.tier ?? "moderate";
    target = 0;
    const done = () => {
      if (!open) root.hidden = true;
    };
    if (instant) {
      animate(root, { height: 0 }, "instant");
      done();
      return;
    }
    animate(root, { height: 0 }, { exit: tier }, { onComplete: done });
    if (options.fade !== false) animate(content, { opacity: 0 }, { exit: tier });
  }

  root.style.overflow = "clip";
  root.inert = !open;
  if (open) follow();
  else close(true);
  const resize = new ResizeObserver(follow);
  resize.observe(content);

  return {
    update(next) {
      options = next;
      if (next.open === open) return;
      open = next.open;
      root.inert = !open;
      if (!open) {
        close(false);
        return;
      }
      if (root.hidden) {
        root.hidden = false;
        animate(root, { height: 0 }, "instant");
        if (options.fade !== false) animate(content, { opacity: 0 }, "instant");
      }
      // 从 0 或收到一半的高度接着走。
      target = current(root, "height") ?? 0;
      follow();
      animate(content, { opacity: 1 }, options.tier ?? "moderate");
    },
    destroy() {
      resize.disconnect();
      stop(root);
      stop(content);
    },
  };
}

export interface ListEntry<T> {
  key: string;
  item: T;
  exiting: boolean;
}

/** 按 `items` 的顺序排,删掉的项留在原来的下标上并标记为退场。 */
export function keepExiting<T>(
  previous: readonly ListEntry<T>[],
  items: readonly T[],
  keyOf: (item: T) => string,
): ListEntry<T>[] {
  const next: ListEntry<T>[] = items.map((item) => ({ key: keyOf(item), item, exiting: false }));
  const present = new Set(next.map((entry) => entry.key));
  previous.forEach((entry, index) => {
    if (present.has(entry.key)) return;
    next.splice(Math.min(index, next.length), 0, entry.exiting ? entry : { ...entry, exiting: true });
  });
  return next;
}
