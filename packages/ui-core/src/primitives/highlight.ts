/**
 * 一组选项共用的悬停高亮。框架在容器里渲染一个
 * `<div data-part="highlight" aria-hidden="true">`(放在所有项之前),项匹配 `[data-zx-item]`。
 * 亮着的项带 `data-highlighted`,只有离开和到达的两项会被改动。
 */
import type { Behavior } from "../behavior";
import { animate, current, frame, stop } from "../motion";
import { isDisabled, isSelected, layoutAttributes, offsetRect, part, queryItems, sameRect, type Rect } from "./dom";
import { lastInput, trackModality } from "./modality";

export type Axis = "x" | "y" | "xy";

export interface HighlightOptions {
  /** 项的选择器,默认 `[data-zx-item]`。 */
  items?: string;
  /** 高亮元素,默认 `:scope > [data-part="highlight"]`。 */
  highlight?: HTMLElement | null;
  /** `nearest` 时按哪个方向找最近项,默认 `"y"`。 */
  axis?: Axis;
  /** 空白处也点亮离指针最近的项。默认只亮指针所在的项。 */
  nearest?: boolean;
  /** 点在项间缝隙时是否转给亮着的项,默认开;`maxDistance` 限制距离(px)。 */
  gapClick?: boolean | { maxDistance: number };
  /** 指针不动、内容滚动时高亮跟到指针下的项。只用于纯悬停的列表(如表格行)。 */
  followScroll?: boolean;
  /** 指针点亮某项时同时聚焦它(菜单类:亮着的就是 Enter 会选中的)。 */
  focusOnHover?: boolean;
  /** 键盘焦点是否点亮高亮,默认开;焦点环已经够用、高亮只表示指针的地方(卡片组)传 `false`。 */
  followKeyboard?: boolean;
  /** 默认:`disabled`、`data-disabled` 或 `aria-disabled="true"`。 */
  isDisabled?: (item: HTMLElement) => boolean;
  /** 选中项不参与悬停。默认:带 `data-selected`。 */
  isSelected?: (item: HTMLElement) => boolean;
  /** 重新进入时高亮从哪里滑出(日历选范围时是起点),默认原地淡入。 */
  from?: () => Rect | null;
  /** `false` 时重新进入直接不透明,一般与 `from` 搭配。 */
  fadeIn?: boolean;
  /** 返回 `true` 时停止跟踪指针(移动和移出),高亮停在原处:弹出菜单打开着时用。 */
  frozen?: () => boolean;
  /** 返回 `true` 时这一次移动直接到位(方向键自动重复)。 */
  instant?: () => boolean;
  /** 指针下的节点记到哪个节点上:行尾浮着的动作按钮算作它那一行。 */
  retarget?: (target: Node) => Node;
  /**
   * 两项之间不许滑过去时返回 `true`:旧高亮原地淡出,新高亮在目标处淡入。
   * 需要框架再渲染一个 `ghost`,两个元素轮流当高亮。
   */
  crosses?: (from: HTMLElement, to: HTMLElement) => boolean;
  /** `crosses` 用的第二个高亮元素,默认 `:scope > [data-part="highlight-ghost"]`。 */
  ghost?: HTMLElement | null;
  onActiveChange?: (item: HTMLElement | null, previous: HTMLElement | null) => void;
}

export interface HighlightHandle extends Behavior<HighlightOptions> {
  readonly active: HTMLElement | null;
  /** 键盘或程序移动高亮(虚拟焦点的列表用);之后滚动不会抢走它。 */
  setActive(item: HTMLElement | null): void;
  /** 项的位置在没有尺寸变化的情况下挪了(比如只改了 `transform` 之外的样式)时调用。 */
  remeasure(): void;
}

const LIST = "data-zx-list";
const KEYBOARD = "data-zx-keyboard";
// 行间距是 2px。指针在这样的缝里仍算在两项之间,亮着的项保持不灭。
const SEAM = 4;
const activators =
  "a[href], button, input, [tabindex], [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox], [role=option], [role=radio], [role=checkbox], [role=tab], [role=link], [role=button]";
const controls =
  "input, textarea, select, button, a, summary, [contenteditable], [role=textbox], [role=searchbox], [role=button]";

function distance(rect: Rect, x: number, y: number): number {
  return Math.hypot(Math.max(rect.x - x, 0, x - rect.x - rect.width), Math.max(rect.y - y, 0, y - rect.y - rect.height));
}

/**
 * 指针所在的项优先;否则取中心离指针最近的一项,相等时取靠前的。
 * 坐标与 `rectOf` 在同一坐标系。
 */
export function pickNearest<T>(
  items: Iterable<T>,
  rectOf: (item: T) => Rect | undefined,
  x: number,
  y: number,
  axis: Axis = "y",
): T | null {
  let nearest: T | null = null;
  let containing: T | null = null;
  let best = Infinity;
  for (const item of items) {
    const rect = rectOf(item);
    if (!rect) continue;
    const dx = x - rect.x - rect.width / 2;
    const dy = y - rect.y - rect.height / 2;
    const inX = x >= rect.x && x <= rect.x + rect.width;
    const inY = y >= rect.y && y <= rect.y + rect.height;
    if (axis === "xy" ? inX && inY : axis === "x" ? inX : inY) containing = item;
    const gap = axis === "xy" ? Math.hypot(dx, dy) : Math.abs(axis === "x" ? dx : dy);
    if (gap < best) {
      best = gap;
      nearest = item;
    }
  }
  return containing ?? nearest;
}

export function behavior(root: HTMLElement, initial: HighlightOptions = {}): HighlightHandle {
  trackModality();
  let options = initial;
  let element = options.highlight ?? part(root, "highlight");
  let ghost = options.ghost ?? part(root, "highlight-ghost");
  let items: HTMLElement[] = [];
  let rects = new Map<HTMLElement, Rect>();
  let dirty = true;
  let retries = 3;
  let active: HTMLElement | null = null;
  /** 高亮元素当前要去的位置;`undefined` 表示没在显示。 */
  let shown: Rect | undefined;
  let point: { x: number; y: number; target: Node } | null = null;
  let lastX = NaN;
  let lastY = NaN;
  let pointerDirty = false;
  let scrolled = false;
  let sessionPending = false;
  let focusing = false;
  /** 高亮现在归键盘管:滚动和原地不动的指针事件不能抢走。 */
  let keyboard = false;
  let cancelFrame: (() => void) | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const observed = new Set<HTMLElement>();

  const disabled = (item: HTMLElement) => (options.isDisabled ?? isDisabled)(item);
  const selected = (item: HTMLElement) => (options.isSelected ?? isSelected)(item);
  const selector = () => options.items ?? "[data-zx-item]";

  function schedule(): void {
    cancelFrame ??= frame(run);
  }

  function invalidate(): void {
    dirty = true;
    retries = 3;
    schedule();
  }

  const resize = new ResizeObserver(invalidate);
  const mutations = new MutationObserver(invalidate);

  function measure(): boolean {
    if (root.offsetWidth === 0 && root.offsetHeight === 0) return false;
    items = queryItems(root, selector(), LIST);
    const next = new Map<HTMLElement, Rect>();
    for (const item of items) {
      const rect = offsetRect(item, root);
      if (rect) next.set(item, rect);
    }
    if (items.length > 0 && next.size === 0) return false;
    rects = next;
    for (const item of observed) {
      if (next.has(item)) continue;
      resize.unobserve(item);
      observed.delete(item);
    }
    for (const item of next.keys()) {
      if (observed.has(item)) continue;
      observed.add(item);
      resize.observe(item);
    }
    return true;
  }

  function run(): void {
    cancelFrame = null;
    if (dirty) {
      if (!measure()) {
        // 弹层可能挂上 DOM 一帧后才排版。量不到时保留上一次的结果,不发布零值。
        if (retries-- > 1) schedule();
        return;
      }
      dirty = false;
    }
    if (pointerDirty && point) {
      if (scrolled) {
        const under = document.elementFromPoint(point.x, point.y);
        // 别的层盖在上面时指针归它管,高亮不动。
        if (under && root.contains(under)) point.target = under;
      }
      commit(itemAt(point.x, point.y, point.target), true);
    }
    pointerDirty = false;
    scrolled = false;
    relayout();
  }

  /** 视口坐标换成容器的布局坐标;弹层缩放进场中途也成立。 */
  function toLocal(clientX: number, clientY: number): [number, number] {
    const box = root.getBoundingClientRect();
    const scaleX = root.offsetWidth ? box.width / root.offsetWidth : 1;
    const scaleY = root.offsetHeight ? box.height / root.offsetHeight : 1;
    return [
      (clientX - box.left) / (scaleX || 1) - root.clientLeft + root.scrollLeft,
      (clientY - box.top) / (scaleY || 1) - root.clientTop + root.scrollTop,
    ];
  }

  /** 指针落在亮着的项与另一项之间的缝里时返回亮着的项。 */
  function seamHold(x: number, y: number): HTMLElement | null {
    if (!active || disabled(active)) return null;
    const own = rects.get(active);
    if (!own) return null;
    const away = distance(own, x, y);
    if (away === 0 || away > SEAM) return null;
    for (const [item, rect] of rects) {
      if (item === active || item.contains(active) || active.contains(item) || disabled(item)) continue;
      const other = distance(rect, x, y);
      if (other > 0 && other <= SEAM) return active;
    }
    return null;
  }

  function itemAt(clientX: number, clientY: number, target: Node): HTMLElement | null {
    target = options.retarget?.(target) ?? target;
    const [x, y] = toLocal(clientX, clientY);
    if (options.nearest) {
      return pickNearest(items, (item) => (disabled(item) ? undefined : rects.get(item)), x, y, options.axis);
    }
    // 项可以嵌套(侧栏行里的子行),取最内层。
    let hit: HTMLElement | null = null;
    for (const item of items) {
      if (item.contains(target) && !disabled(item) && (!hit || hit.contains(item))) hit = item;
    }
    const held = seamHold(x, y);
    return held && held !== hit && (!hit || hit.contains(held)) ? held : hit;
  }

  function commit(next: HTMLElement | null, fromPointer: boolean): void {
    if (next && selected(next)) next = null;
    let fresh = false;
    if (fromPointer) {
      if (sessionPending && next !== active) {
        sessionPending = false;
        fresh = true;
      } else if (next && next === active) {
        sessionPending = false;
      }
      // 空白处熄灭,下一项在原地淡入,不从上一项滑过去。
      if (next === null) sessionPending = true;
    }
    apply(next, fresh);
    if (fromPointer && options.focusOnHover) followFocus(next);
  }

  function followFocus(next: HTMLElement | null): void {
    const focused = document.activeElement;
    if (next === focused) return;
    focusing = true;
    if (next) next.focus({ preventScroll: true });
    else if (focused instanceof HTMLElement && items.includes(focused)) root.focus({ preventScroll: true });
    focusing = false;
  }

  function apply(next: HTMLElement | null, fresh: boolean): void {
    const previous = active;
    if (next === previous && !fresh) return;
    active = next;
    if (next !== previous) {
      previous?.removeAttribute("data-highlighted");
      next?.setAttribute("data-highlighted", "");
    }
    let leap = false;
    if (element && ghost && previous && next && previous !== next && options.crosses?.(previous, next)) {
      animate(element, { opacity: 0 }, { exit: "fast" });
      [element, ghost] = [ghost, element];
      shown = undefined;
      leap = true;
    }
    paint(fresh || leap || previous === null);
    if (next !== previous) options.onActiveChange?.(next, previous);
  }

  function paint(fresh: boolean): void {
    if (!element) return;
    if (!active) {
      shown = undefined;
      animate(element, { opacity: 0 }, { exit: "fast" });
      return;
    }
    const rect = rects.get(active);
    if (!rect) {
      // 还没量到:先不显示,下一轮测量后淡入。
      shown = undefined;
      animate(element, { opacity: 0 }, "instant");
      return;
    }
    shown = rect;
    if (!fresh) {
      const tier = options.instant?.() ? "instant" : "fast";
      animate(element, { x: rect.x, y: rect.y, width: rect.width, height: rect.height, opacity: 1 }, tier);
      return;
    }
    const to = { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
    const origin = options.from?.();
    let inPlace = false;
    if (origin) {
      animate(element, to, "fast", { from: origin });
    } else {
      inPlace = current(element, "x") === rect.x && current(element, "y") === rect.y;
      animate(element, to, "instant");
    }
    if (options.fadeIn === false) animate(element, { opacity: 1 }, "instant");
    else animate(element, { opacity: 1 }, "fast", inPlace ? undefined : { from: { opacity: 0 } });
  }

  /** 布局或选项变了:直接到位;只有高亮本来就在滑动时才改目标继续滑。 */
  function relayout(): void {
    if (!active) return;
    const rect = rects.get(active);
    if (!active.isConnected || !rect || disabled(active) || selected(active)) {
      apply(null, false);
      return;
    }
    if (!element || sameRect(shown, rect)) return;
    if (!shown) {
      paint(true);
      return;
    }
    const moving = current(element, "x") !== shown.x || current(element, "y") !== shown.y;
    shown = rect;
    animate(element, { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, moving ? "fast" : "instant");
  }

  /** `data-zx-keyboard` 决定列表里的焦点环画不画(见 `base.css`)。 */
  function takeOver(): void {
    keyboard = true;
    point = null;
    pointerDirty = false;
    root.setAttribute(KEYBOARD, "");
  }

  function setActive(item: HTMLElement | null): void {
    point = null;
    pointerDirty = false;
    if (lastInput() === "keyboard") takeOver();
    commit(item, false);
    schedule();
  }

  root.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType !== "touch") sessionPending = true;
    },
    listen,
  );
  root.addEventListener(
    "pointermove",
    (event) => {
      // 触屏没有悬停。
      if (event.pointerType === "touch" || options.frozen?.()) return;
      // 有的浏览器在滚动后补发坐标不变的 move,键盘操作中不能因此抢走高亮。
      if (keyboard && event.clientX === lastX && event.clientY === lastY) return;
      lastX = event.clientX;
      lastY = event.clientY;
      keyboard = false;
      // 焦点跟着指针走的列表,环不能跟着悬停跑。
      if (options.focusOnHover) root.removeAttribute(KEYBOARD);
      point = { x: lastX, y: lastY, target: event.target as Node };
      pointerDirty = true;
      schedule();
    },
    listen,
  );
  root.addEventListener(
    "pointerleave",
    (event) => {
      if (event.pointerType === "touch" || options.frozen?.()) return;
      // 键盘滚动把表格移出指针下方时也会补发 leave,指针没动就不熄灭。
      if (options.followScroll && keyboard && event.clientX === lastX && event.clientY === lastY) return;
      point = null;
      pointerDirty = false;
      apply(null, false);
      if (options.focusOnHover) followFocus(null);
    },
    listen,
  );
  root.addEventListener("keydown", takeOver, { signal: events.signal, capture: true });
  root.addEventListener(
    "focusin",
    (event) => {
      if (focusing || options.followKeyboard === false || lastInput() !== "keyboard") return;
      const item = (event.target as Element).closest<HTMLElement>(selector());
      if (!item || item.closest(`[${LIST}]`) !== root) return;
      setActive(item);
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (!focusing && !point && !root.contains(event.relatedTarget as Node | null)) apply(null, false);
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      // 项自己的点击、项之间的控件(菜单里的搜索框)都不转发;
      // 点击过程中已被移除的行也不算缝隙。
      if (!target.isConnected || items.some((item) => item.contains(target))) return;
      const control = target.closest(controls);
      if (control && control !== root && root.contains(control)) return;
      if (options.gapClick === false) return;
      const [x, y] = toLocal(event.clientX, event.clientY);
      // 高亮晚一帧更新,不带 `nearest` 时只认缝隙保持,避免大空白处误点。
      const item = options.nearest ? active : seamHold(x, y);
      if (!item || disabled(item)) return;
      const rect = rects.get(item);
      if (typeof options.gapClick === "object" && rect && distance(rect, x, y) > options.gapClick.maxDistance) return;
      const activator = item.matches(activators) ? item : (item.querySelector<HTMLElement>(activators) ?? item);
      activator.click();
    },
    listen,
  );
  window.addEventListener(
    "scroll",
    () => {
      if (!options.followScroll || !point || !matchMedia("(hover: hover)").matches) return;
      pointerDirty = true;
      scrolled = true;
      schedule();
    },
    { signal: events.signal, capture: true, passive: true },
  );

  root.setAttribute(LIST, "");
  if (lastInput() === "keyboard") root.setAttribute(KEYBOARD, "");
  if (options.focusOnHover && !root.hasAttribute("tabindex")) root.tabIndex = -1;
  if (element) animate(element, { opacity: 0 }, "instant");
  if (ghost) animate(ghost, { opacity: 0 }, "instant");
  resize.observe(root);
  mutations.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: layoutAttributes });
  schedule();

  return {
    get active() {
      return active;
    },
    setActive,
    remeasure: invalidate,
    update(next) {
      const before = selector();
      options = next;
      const nextElement = next.highlight ?? part(root, "highlight");
      // `crosses` 轮换过后两个元素角色对调,仍是同一对就不动。
      if (nextElement !== element && nextElement !== ghost) {
        element = nextElement;
        shown = undefined;
      }
      if (selector() !== before) invalidate();
      else schedule();
    },
    destroy() {
      events.abort();
      resize.disconnect();
      mutations.disconnect();
      cancelFrame?.();
      if (element) stop(element);
      if (ghost) stop(ghost);
      active?.removeAttribute("data-highlighted");
      active = null;
      root.removeAttribute(LIST);
      root.removeAttribute(KEYBOARD);
    },
  };
}
