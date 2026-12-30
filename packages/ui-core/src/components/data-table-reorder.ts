/**
 * DataTable 里三处拖动排序(表头、视图标签、Columns 菜单)共用的行为:4px 起拖,
 * 副本 1:1 跟手,落点看指针,边缘自动滚动,`Esc` 或 `pointercancel` 放弃。
 */
import type { Behavior } from "../behavior";

/** 边缘这么多像素内开始自动滚动。 */
export const EDGE = 48;
const SPEED = 720;
const THRESHOLD = 4;

/** 指针离边缘越近滚得越快;按时间计,单帧最多算 50ms。返回停止函数。 */
export function edgeScroll(step: (seconds: number) => void): () => void {
  let previous = performance.now();
  let id = requestAnimationFrame(function run(time) {
    step(Math.min(0.05, Math.max(0, time - previous) / 1000));
    previous = time;
    id = requestAnimationFrame(run);
  });
  return () => cancelAnimationFrame(id);
}

/** `position` 距两端的距离换算成这一帧要滚的像素。 */
export function edgeDelta(position: number, start: number, end: number, seconds: number): number {
  if (position < start + EDGE) return -SPEED * Math.min(1, (start + EDGE - position) / EDGE) * seconds;
  if (position > end - EDGE) return SPEED * Math.min(1, (position - end + EDGE) / EDGE) * seconds;
  return 0;
}

/** 吞掉拖动结束后紧跟着的那次 click。 */
export function swallowClick(): void {
  const events = new AbortController();
  window.addEventListener(
    "click",
    (event) => {
      event.preventDefault();
      event.stopPropagation();
    },
    { capture: true, signal: events.signal },
  );
  setTimeout(() => events.abort(), 0);
}

export interface ReorderOptions {
  /** 参与排序的元素,带 `data-reorder-id`。 */
  items: string;
  axis: "x" | "y";
  /** 只有按在它里面才能拖;默认整个元素。 */
  handle?: string;
  /** 按在这些元素上不拖。 */
  ignore?: string;
  /** `Alt + 方向键` 把聚焦的元素挪一位。 */
  keys?: boolean | undefined;
  /** 落点线;不给就只回报。 */
  line?: (() => HTMLElement | null) | undefined;
  /** 自动滚动的容器,只在横向时用。 */
  scroller?: (() => HTMLElement | null) | undefined;
  disabled?: boolean | undefined;
  onStart?: ((id: string) => void) | undefined;
  onEnd?: (() => void) | undefined;
  /** `beforeId` 为 `null` 表示放到最后;`offset` 是松手时副本相对原位的位移。 */
  onMove: (id: string, beforeId: string | null, offset: number) => void;
}

export function reorderBehavior(root: HTMLElement, initial: ReorderOptions): Behavior<ReorderOptions> {
  let options = initial;
  let cancel: (() => void) | null = null;
  const events = new AbortController();

  function start(event: PointerEvent): void {
    if (event.button !== 0 || options.disabled || cancel) return;
    const target = event.target as Element;
    if (options.ignore && target.closest(options.ignore)) return;
    if (options.handle && !target.closest(options.handle)) return;
    const found = target.closest<HTMLElement>(options.items);
    if (!found || !root.contains(found)) return;
    const item: HTMLElement = found;
    const horizontal = options.axis === "x";
    const rtl = getComputedStyle(root).direction === "rtl";
    const origin = { x: event.clientX, y: event.clientY };
    const id = item.dataset.reorderId as string;
    const drag = new AbortController();
    let ghost: HTMLElement | null = null;
    let cover: HTMLElement | null = null;
    let stopScroll: (() => void) | null = null;
    let pointer = origin;
    let scrolled = 0;
    let box: DOMRect;
    let drop: { before: string | null } | null = null;
    let offset = 0;
    // 纵向时其余项会让位;落点按起拖时的位置判断,让位中的项不影响结果。
    let rests: DOMRect[] = [];
    let pitch = 0;

    const siblings = () => [...root.querySelectorAll<HTMLElement>(options.items)];

    function begin(): void {
      options.onStart?.(id);
      box = item.getBoundingClientRect();
      ghost = item.cloneNode(true) as HTMLElement;
      ghost.classList.add("zx-data-table-ghost");
      for (const resizer of ghost.querySelectorAll('[data-part="resizer"]')) resizer.remove();
      // 副本不能带着固定列与可移动列的标记:前者改掉它的定位,后者让它被算作落点。
      for (const name of ["data-reorder-id", "data-pinned", "data-movable"]) ghost.removeAttribute(name);
      ghost.setAttribute("aria-hidden", "true");
      ghost.inert = true;
      const style = getComputedStyle(item);
      ghost.style.cssText = `left:${box.left}px;top:${box.top}px;width:${box.width}px;height:${box.height}px;font:${style.font};color:${style.color};padding:${style.padding};font-variation-settings:${style.fontVariationSettings}`;
      cover = document.createElement("div");
      cover.className = "zx-data-table-cover";
      // 挂在组件根里,跟着主题与尺寸。
      root.append(ghost, cover);
      item.setAttribute("data-reorder-source", "");
      if (!horizontal) {
        const items = siblings();
        rests = items.map((each) => each.getBoundingClientRect());
        pitch = rests.length > 1 ? (rests[1] as DOMRect).top - (rests[0] as DOMRect).top : box.height;
        for (const each of items) each.setAttribute("data-shifting", "");
      }
      const scroller = options.scroller?.();
      if (scroller) {
        stopScroll = edgeScroll((seconds) => {
          const view = scroller.getBoundingClientRect();
          const delta = edgeDelta(pointer.x, view.left, view.right, seconds);
          if (!delta) return;
          const before = scroller.scrollLeft;
          scroller.scrollLeft += delta;
          scrolled += scroller.scrollLeft - before;
          move();
        });
      }
    }

    function move(): void {
      if (!ghost) return;
      const bounds = (options.scroller?.() ?? root).getBoundingClientRect();
      const raw = horizontal ? pointer.x - origin.x : pointer.y - origin.y;
      const low = horizontal ? bounds.left - box.left : bounds.top - box.top;
      const high = horizontal ? bounds.right - box.right : bounds.bottom - box.bottom;
      offset = Math.min(Math.max(raw, Math.min(low, 0)), Math.max(high, 0));
      ghost.style.translate = horizontal ? `${offset}px 0` : `0 ${offset}px`;

      const items = siblings();
      const position = horizontal ? pointer.x : pointer.y;
      const reversed = horizontal && rtl;
      const next = items.find((each, index) => {
        const rect = rests[index] ?? each.getBoundingClientRect();
        const center = horizontal ? rect.left + rect.width / 2 : rect.top + rect.height / 2;
        return reversed ? position > center : position < center;
      });
      const ids = items.map((each) => each.dataset.reorderId as string);
      const before = next?.dataset.reorderId ?? null;
      // 落点等于原位时不画线。
      const unchanged = before === id || before === (ids[ids.indexOf(id) + 1] ?? null);
      drop = unchanged ? null : { before };
      if (!horizontal) shift(items, unchanged ? ids.indexOf(id) : next ? items.indexOf(next) : items.length);

      const line = options.line?.();
      if (!line) return;
      const anchor = next ?? items.at(-1);
      if (!drop || !anchor) {
        line.removeAttribute("data-shown");
        return;
      }
      const rect = anchor.getBoundingClientRect();
      const base = (line.offsetParent ?? root).getBoundingClientRect();
      const atStart = next !== undefined;
      if (horizontal) {
        const edge = atStart !== rtl ? rect.left : rect.right;
        line.style.left = `${Math.min(Math.max(edge, bounds.left), bounds.right) - base.left - 1}px`;
        line.style.top = `${rect.top - base.top}px`;
        line.style.height = `${Math.max(rect.height, bounds.bottom - rect.top)}px`;
      } else {
        line.style.top = `${(atStart ? rect.top : rect.bottom) - base.top - 1}px`;
        line.style.left = `${rect.left - base.left}px`;
        line.style.width = `${rect.width}px`;
      }
      line.setAttribute("data-shown", "");
    }

    /** 源与落点之间的项挪出一格。 */
    function shift(items: HTMLElement[], to: number): void {
      const from = items.indexOf(item);
      items.forEach((each, index) => {
        const step = index > from && index < to ? -pitch : index < from && index >= to ? pitch : 0;
        each.style.translate = step ? `0 ${step}px` : "";
      });
    }

    function finish(commit: boolean): void {
      drag.abort();
      cancel = null;
      stopScroll?.();
      if (!ghost) return;
      const released = ghost.getBoundingClientRect().top;
      ghost.remove();
      cover?.remove();
      item.removeAttribute("data-reorder-source");
      options.line?.()?.removeAttribute("data-shown");
      if (!horizontal) {
        for (const each of siblings()) {
          each.removeAttribute("data-shifting");
          each.style.translate = "";
        }
      }
      swallowClick();
      options.onEnd?.();
      if (commit && drop) options.onMove(id, drop.before, offset + (horizontal ? scrolled : 0));
      if (!horizontal) settle(released);
    }

    /** 从松手处落到新位置:等框架按新顺序排好,再交给样式过渡。 */
    function settle(released: number): void {
      requestAnimationFrame(() => {
        item.style.translate = `0 ${released - item.getBoundingClientRect().top}px`;
        requestAnimationFrame(() => {
          item.setAttribute("data-shifting", "");
          item.style.translate = "";
          item.addEventListener("transitionend", () => item.removeAttribute("data-shifting"), { once: true });
        });
      });
    }

    cancel = () => finish(false);
    const listen = { signal: drag.signal };
    document.addEventListener(
      "pointermove",
      (next) => {
        if (next.pointerId !== event.pointerId) return;
        pointer = { x: next.clientX, y: next.clientY };
        if (!ghost) {
          if (Math.abs(horizontal ? pointer.x - origin.x : pointer.y - origin.y) < THRESHOLD) return;
          begin();
        }
        next.preventDefault();
        move();
      },
      listen,
    );
    document.addEventListener("pointerup", () => finish(true), listen);
    document.addEventListener("pointercancel", () => finish(false), listen);
    window.addEventListener("blur", () => finish(false), listen);
    document.addEventListener(
      "keydown",
      (key) => {
        if (key.key !== "Escape" || !ghost) return;
        key.preventDefault();
        key.stopPropagation();
        finish(false);
      },
      { capture: true, signal: drag.signal },
    );
  }

  function keydown(event: KeyboardEvent): void {
    if (!options.keys || !event.altKey) return;
    const horizontal = options.axis === "x";
    const back = horizontal ? "ArrowLeft" : "ArrowUp";
    if (event.key !== back && event.key !== (horizontal ? "ArrowRight" : "ArrowDown")) return;
    event.preventDefault();
    event.stopPropagation();
    const id = (event.target as Element).closest<HTMLElement>(options.items)?.dataset.reorderId;
    const ids = [...root.querySelectorAll<HTMLElement>(options.items)].map((each) => each.dataset.reorderId as string);
    const at = id === undefined ? -1 : ids.indexOf(id);
    const mirrored = horizontal && getComputedStyle(root).direction === "rtl";
    const step = (event.key === back) !== mirrored ? -1 : 1;
    if (at < 0 || ids[at + step] === undefined) return;
    options.onMove(ids[at] as string, (step < 0 ? ids[at - 1] : ids[at + 2]) ?? null, 0);
  }

  root.addEventListener("pointerdown", start, { signal: events.signal });
  // 捕获阶段:菜单自己的方向键处理之前拿到。
  root.addEventListener("keydown", keydown, { capture: true, signal: events.signal });

  return {
    update(next) {
      options = next;
    },
    destroy() {
      cancel?.();
      events.abort();
    },
  };
}
