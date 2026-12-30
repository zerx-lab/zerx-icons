/**
 * Table of Contents 的框架无关部分。样式在 `styles/table-of-contents.css`,
 * 手感记录在 `components/table-of-contents/craft.md`。
 *
 * ```
 * items 为空时什么都不渲染。
 * <nav {...tocAttrs({ label, side })}>                              ← tocBehavior(这个元素)
 *   <div data-part="panel">
 *     <div data-part="surface" aria-hidden="true" />
 *     <div data-part="viewport">
 *       <div data-part="list">
 *         <div data-part="highlight" aria-hidden="true" />
 *         <ul>
 *           <li>
 *             <a href="#id" {...tocLinkAttrs({ id, level })}>
 *               <span data-part="bar" aria-hidden="true" />
 *               <span data-part="label">
 *                 <span aria-hidden="true">{label}</span>          按 semibold 占宽
 *                 <span>{label}</span>
 *               </span>
 *             </a>
 *           </li>
 *         </ul>
 *       </div>
 *     </div>
 *   </div>
 * </nav>
 *
 * TableOfContentsAnchor
 * <div id={id}>{children}</div>
 * ```
 *
 * - 每个链接外面包 `Tooltip`(`side` 取正文一侧,`hoverable={false}`),
 *   只在 `onCutChange` 给出它的 id 时放行,否则 `open={false}`。
 * - 当前项(`aria-current="location"`)和 nav 的 `data-state` 由行为维护,框架不要写。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, frame, isAnimating, now, reducedMotion, stop } from "../motion";
import * as highlight from "../primitives/highlight";
import { lastInput, trackModality } from "../primitives/modality";
import { spring } from "../tokens";

export type TocSide = "left" | "right";
export type TocLevel = 1 | 2 | 3;

export interface TocItem<Label = string> {
  id: string;
  label: Label;
  level?: TocLevel;
}

export function tocAttrs({ label = "Table of contents", side = "left" }: { label?: string; side?: TocSide } = {}): Attrs {
  return { class: "zx-toc", "aria-label": label, "data-side": side };
}

export function tocLinkAttrs({ id, level = 1, cut }: { id: string; level?: TocLevel; cut?: boolean }): Attrs {
  return {
    "data-part": "link",
    "data-zx-item": "",
    "data-value": id,
    "data-level": String(level),
    "data-cut": flag(cut),
  };
}

export interface TocBehaviorOptions {
  items: readonly TocItem<unknown>[];
  side?: TocSide;
  /** `undefined`:跟随滚动;`null`:不标任何项。 */
  activeId?: string | null | undefined;
  onActiveChange?: (id: string | null) => void;
  /** 展开时指针或焦点所在的标签被截断了:给出它的 id,否则 `null`。 */
  onCutChange?: (id: string | null) => void;
}

const HOVER_OPEN = 100;
const HOVER_CLOSE = 150;
const HIT = 8;
const MARGIN = 8;
/** 落点:标题没写 `scroll-margin-top` 时用它。 */
const LANDING = 24;
/** 长轨道两端的淡出长度。 */
const RAIL_FADE = 32;
/** 没有当前项时标记停在轨道外。 */
const NO_MARK = -10;
const SCROLL_FALLBACK = 1000;
const SCROLL_IDLE = 150;

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), Math.max(min, max));

interface Metrics {
  row: number;
  pitch: number;
  pad: number;
  rowPad: number;
  gap: number;
}

export function tocBehavior(nav: HTMLElement, initial: TocBehaviorOptions): Behavior<TocBehaviorOptions> {
  trackModality();
  let options = initial;
  const query = (part: string) => nav.querySelector<HTMLElement>(`[data-part="${part}"]`) as HTMLElement;
  const panel = query("panel");
  const surface = query("surface");
  const viewport = query("viewport");
  const list = query("list");
  const links = () => [...list.querySelectorAll<HTMLElement>('[data-part="link"]')];
  const ownerDocument = nav.ownerDocument;
  const byId = (id: string) => (nav.getRootNode() as Document | ShadowRoot).getElementById(id);
  const events = new AbortController();
  const { signal } = events;

  // 两个不入文档的节点,只借动画引擎算值:展开量与标记头部。
  const spread = ownerDocument.createElement("span");
  const head = ownerDocument.createElement("span");

  const metrics: Metrics = { row: 28, pitch: 10, pad: 4, rowPad: 8, gap: 2 };
  let expanded = false;
  let railHeight = 0;
  /** 面板几何:布局像素,相对 nav。 */
  const box = { top: 0, delta: 0, originY: 0, anchor: 0 };
  /** 收起时用位移顶替的滚动量。 */
  let comp = 0;
  let tail = NO_MARK;
  let previousHead = NO_MARK;
  let lastTime = 0;
  let cancelTick: (() => void) | null = null;
  let openTimer: number | undefined;
  let closeTimer: number | undefined;
  /** 点过链接:指针离开过轨道之前不再因悬停打开。 */
  let blocked = false;
  let pointerInside = false;
  let pointerY = 0;

  /* ── 当前章节 ── */
  let internal: string | null = options.items[0]?.id ?? null;
  let reported: string | null | undefined;
  let marked: string | null | undefined;
  let scroller: HTMLElement | null = null;
  let locked = false;
  let lockTimer: number | undefined;
  let lockEvents: AbortController | null = null;
  let cancelScroll: (() => void) | null = null;

  const shownId = () => (options.activeId !== undefined ? options.activeId : internal);
  const tracking = () => options.activeId === undefined || options.onActiveChange !== undefined;
  const headValue = () => current(head, "x") ?? NO_MARK;

  function readMetrics(): void {
    const style = getComputedStyle(nav);
    const read = (name: string, fallback: number) => parseFloat(style.getPropertyValue(name)) || fallback;
    metrics.row = read("--zx-toc-row", 28);
    metrics.pitch = read("--zx-toc-pitch", 10);
    metrics.pad = read("--zx-toc-pad", 4);
    metrics.rowPad = read("--zx-toc-row-pad", 8);
    metrics.gap = read("--zx-toc-gap", 2);
  }

  const rowCenter = (index: number) => metrics.pad + index * (metrics.row + metrics.gap) + metrics.row / 2;

  /** 长轨道是一扇窗:滚动量让标记头部居中。 */
  function railScroll(): number {
    const total = options.items.length * metrics.pitch;
    if (total <= railHeight) return 0;
    const at = Math.max(headValue(), 0);
    return Math.round(clamp(at * metrics.pitch + metrics.pitch / 2 - railHeight / 2, 0, total - railHeight));
  }

  function zoomOf(element: HTMLElement): number {
    return element.offsetHeight ? element.getBoundingClientRect().height / element.offsetHeight || 1 : 1;
  }

  function layout(): void {
    readMetrics();
    const visible = scroller?.clientHeight ?? window.innerHeight;
    railHeight = Math.min(options.items.length * metrics.pitch, Math.max(visible - 48, 4 * metrics.pitch));
    nav.style.height = `${railHeight}px`;
  }

  /** 以 `anchor` 行为锚点摆好面板:它留在自己短线的行线上,再把列表拉回可见区域。 */
  function place(anchor: number): void {
    box.anchor = anchor;
    const zoom = zoomOf(nav);
    const navRect = nav.getBoundingClientRect();
    const scrollerRect = scroller?.getBoundingClientRect();
    const visibleTop = (Math.max(scrollerRect?.top ?? 0, 0) - navRect.top) / zoom;
    const visibleBottom = (Math.min(scrollerRect?.bottom ?? window.innerHeight, window.innerHeight) - navRect.top) / zoom;
    const height = list.offsetHeight;
    const available = Math.max(visibleBottom - visibleTop - 2 * MARGIN, metrics.row + 2 * metrics.pad);
    const tall = height > available;
    const shown = tall ? available : height;
    const railY = anchor * metrics.pitch + metrics.pitch / 2 - railScroll();
    const center = rowCenter(anchor);
    let scroll = 0;
    if (tall) scroll = clamp(center - (railY - (visibleTop + MARGIN)), 0, height - shown);
    const top = railY - (center - scroll);
    box.top = top;
    box.delta = clamp(top, visibleTop + MARGIN, visibleBottom - MARGIN - shown) - top;
    box.originY = center - scroll;
    viewport.style.maxHeight = tall ? `${shown}px` : "";
    viewport.toggleAttribute("data-zx-scroll", tall);
    if (tall) viewport.setAttribute("data-zx-scroll-fade", "y");
    else viewport.removeAttribute("data-zx-scroll-fade");
    viewport.style.overflow = tall ? "auto" : "";
    viewport.scrollTop = scroll;
    panel.style.top = `${top}px`;
    const edge = metrics.pad + metrics.rowPad;
    const originX = options.side === "right" ? panel.offsetWidth - edge : edge;
    panel.style.transformOrigin = `${originX}px ${box.originY}px`;
  }

  /** 按展开量与标记位置写样式:整块面板的缩放,各短线的深浅与归位。 */
  function render(): void {
    const s = current(spread, "x") ?? 0;
    const fade = current(spread, "opacity") ?? 1;
    const ratio = metrics.pitch / (metrics.row + metrics.gap);
    const k = ratio + (1 - ratio) * s;
    panel.style.transform = `translateY(${box.delta * s}px) scale(${k})`;

    // 短线淡完之前不裁切:它们要停在自己的行线上,可能在缩小的视口之外。
    const clipped = s > 0.12;
    const tall = viewport.style.maxHeight !== "";
    const overflow = clipped ? (expanded && comp === 0 ? "auto" : "hidden") : "visible";
    if (tall && viewport.style.overflow !== overflow) viewport.style.overflow = overflow;

    const content = `${Math.min(1, s / 0.3) * fade}`;
    surface.style.opacity = content;
    const lines = 1 - Math.min(1, s / 0.12);
    const scroll = railScroll();
    const total = options.items.length * metrics.pitch;
    const at = headValue();
    const low = Math.min(at, tail);
    const high = Math.max(at, tail);
    links().forEach((link, index) => {
      const label = link.lastElementChild as HTMLElement;
      label.style.opacity = content;
      const bar = link.firstElementChild as HTMLElement;
      const y = index * metrics.pitch + metrics.pitch / 2 - scroll;
      let line = y < 0 || y > railHeight ? 0 : lines;
      if (scroll > 0) line *= Math.min(1, y / RAIL_FADE);
      if (scroll < total - railHeight) line *= Math.min(1, (railHeight - y) / RAIL_FADE);
      const distance = index < low ? low - index : index > high ? index - high : 0;
      bar.style.opacity = `${(0.25 + 0.75 * Math.max(0, 1 - distance)) * Math.max(0, line)}`;
      if (s >= 0.12) {
        bar.style.transform = "";
        return;
      }
      const drawn = box.top + box.delta * s + box.originY + k * (rowCenter(index) - comp - box.originY);
      bar.style.transform = `translateY(${(y - drawn) / k}px) scale(${1 / k})`;
    });
  }

  function settle(): void {
    if (expanded) return;
    nav.removeAttribute("data-state");
    comp = 0;
    list.style.translate = "";
    viewport.style.maxHeight = "";
    viewport.style.overflow = "";
    viewport.removeAttribute("data-zx-scroll");
    viewport.removeAttribute("data-zx-scroll-fade");
    viewport.scrollTop = 0;
    rest();
  }

  /** 收起状态的几何:以标记所在行为锚点,键盘聚焦和下一次展开都从这里开始。 */
  function rest(): void {
    const anchor = Math.max(0, options.items.findIndex((item) => item.id === shownId()));
    box.anchor = anchor;
    box.delta = 0;
    box.originY = rowCenter(anchor);
    box.top = anchor * metrics.pitch + metrics.pitch / 2 - railScroll() - box.originY;
    panel.style.top = `${box.top}px`;
    const edge = metrics.pad + metrics.rowPad;
    panel.style.transformOrigin = `${options.side === "right" ? panel.offsetWidth - edge : edge}px ${box.originY}px`;
    render();
  }

  function tick(): void {
    cancelTick = null;
    const time = now();
    const step = Math.min(time - lastTime, 0.032);
    lastTime = time;
    const at = headValue();
    const tau = spring.moderate.duration / 4;
    // 尾部每帧向上一帧的头部位置靠拢。
    if (reducedMotion() || at === NO_MARK) tail = at;
    else tail += (previousHead - tail) * (1 - Math.exp(-step / tau));
    previousHead = at;
    const moving = isAnimating(spread) || isAnimating(head) || Math.abs(at - tail) >= 0.01;
    if (!moving) tail = at;
    render();
    if (moving) cancelTick = frame(tick);
    else if (!expanded && (current(spread, "x") ?? 0) === 0) settle();
  }

  function kick(): void {
    if (cancelTick) return;
    lastTime = now();
    cancelTick = frame(tick);
  }

  function setHead(index: number): void {
    const next = index < 0 ? NO_MARK : index;
    const from = headValue();
    if (next === from) return;
    if (next === NO_MARK || from === NO_MARK) {
      animate(head, { x: next }, "instant");
      tail = previousHead = next;
    } else {
      animate(head, { x: next }, "fast");
    }
    kick();
  }

  /** 把当前项写到链接上,标记跟过去。 */
  function mark(): void {
    const id = shownId();
    const all = links();
    let index = -1;
    all.forEach((link, i) => {
      if (link.dataset.value === id) {
        index = i;
        link.setAttribute("aria-current", "location");
      } else {
        link.removeAttribute("aria-current");
      }
    });
    marked = id;
    setHead(index);
  }

  function select(id: string | null): void {
    const before = reported === undefined ? shownId() : reported;
    if (options.activeId === undefined) {
      internal = id;
      mark();
    }
    reported = id;
    if (id !== before) options.onActiveChange?.(id);
  }

  function findScroller(): HTMLElement | null {
    const heading = options.items[0] && byId(options.items[0].id);
    let element = heading?.parentElement ?? null;
    while (element && element !== ownerDocument.body && element !== ownerDocument.documentElement) {
      const { overflowY } = getComputedStyle(element);
      if ((overflowY === "auto" || overflowY === "scroll") && element.scrollHeight > element.clientHeight) return element;
      element = element.parentElement;
    }
    return null;
  }

  function read(): void {
    cancelScroll = null;
    if (!tracking() || locked || options.items.length === 0) return;
    const rect = scroller?.getBoundingClientRect();
    const top = scroller && rect ? rect.top + scroller.clientTop : 0;
    const zoom = scroller ? zoomOf(scroller) : 1;
    let index = 0;
    options.items.forEach((item, i) => {
      const heading = byId(item.id);
      if (!heading) return;
      const landing = parseFloat(getComputedStyle(heading).scrollMarginTop) || LANDING;
      if ((heading.getBoundingClientRect().top - top) / zoom <= landing + 0.5) index = i;
    });
    const page = scroller ?? ownerDocument.scrollingElement;
    if (page && page.scrollHeight > page.clientHeight && page.scrollHeight - page.clientHeight - page.scrollTop <= 1) {
      index = options.items.length - 1;
    }
    select(options.items[index]?.id ?? null);
  }

  const resize = new ResizeObserver(() => rescan());
  let observed: (HTMLElement | null)[] = [];

  function rescan(): void {
    scroller = findScroller();
    const heading = options.items[0] && byId(options.items[0].id);
    const targets = [heading?.parentElement ?? null, scroller];
    // 目标没变就不重新观察:`observe` 必定再触发一次回调,在回调里重来会每帧循环。
    if (targets.some((target, i) => target !== observed[i])) {
      observed = targets;
      resize.disconnect();
      for (const target of targets) if (target) resize.observe(target);
    }
    layout();
    if (!expanded) rest();
    read();
  }

  function unlock(): void {
    locked = false;
    clearTimeout(lockTimer);
    lockEvents?.abort();
    lockEvents = null;
  }

  /** 点击引起的滚动结束前不追踪,否则标记把沿途每节走一遍。 */
  function lock(): void {
    unlock();
    locked = true;
    lockEvents = new AbortController();
    const target: EventTarget = scroller ?? ownerDocument;
    if ("onscrollend" in window) {
      target.addEventListener("scrollend", unlock, { signal: lockEvents.signal });
      lockTimer = window.setTimeout(unlock, SCROLL_FALLBACK);
    } else {
      const idle = () => {
        clearTimeout(lockTimer);
        lockTimer = window.setTimeout(unlock, SCROLL_IDLE);
      };
      target.addEventListener("scroll", idle, { signal: lockEvents.signal });
      idle();
    }
  }

  /* ── 开合 ── */
  const hover = highlight.behavior(list, { isSelected: () => false });

  function open(anchor: number, lit: boolean): void {
    clearTimeout(openTimer);
    clearTimeout(closeTimer);
    const reduced = reducedMotion();
    if (!expanded) {
      expanded = true;
      nav.setAttribute("data-state", "open");
      // 完全收起时才重新摆放;收回途中重新打开从当前帧继续。
      if ((current(spread, "x") ?? 0) === 0) {
        layout();
        place(anchor);
      } else if (comp) {
        list.style.translate = "";
        viewport.scrollTop = comp;
        comp = 0;
      }
      animate(spread, { x: 1 }, "moderate");
      animate(spread, { opacity: 1 }, "moderate", reduced ? { from: { opacity: 0 } } : undefined);
      kick();
    }
    if (lit) hover.setActive(links()[anchor] ?? null);
  }

  function close(): void {
    clearTimeout(openTimer);
    clearTimeout(closeTimer);
    if (!expanded) return;
    expanded = false;
    hover.setActive(null);
    options.onCutChange?.(null);
    if (viewport.scrollTop) {
      comp = viewport.scrollTop;
      viewport.scrollTop = 0;
      viewport.style.overflow = "hidden";
      list.style.translate = `0 ${-comp}px`;
      box.originY = rowCenter(box.anchor) - comp;
    }
    if (reducedMotion()) {
      // 不缩放:原地淡出,淡完再归位。
      animate(spread, { opacity: 0 }, { exit: "moderate" }, {
        onComplete: () => {
          animate(spread, { x: 0 }, "instant");
          kick();
        },
      });
    } else {
      animate(spread, { x: 0 }, { exit: "moderate" });
    }
    kick();
  }

  function pointedIndex(clientY: number): number {
    const zoom = zoomOf(nav);
    const offset = (clientY - nav.getBoundingClientRect().top) / zoom + railScroll();
    return clamp(Math.floor(offset / metrics.pitch), 0, options.items.length - 1);
  }

  function reportCut(link: HTMLElement | null): void {
    if (!link || !expanded) return;
    const label = link.querySelector<HTMLElement>('[data-part="label"] > :not([aria-hidden])');
    const cut = label !== null && label.scrollWidth > label.clientWidth + 0.5;
    options.onCutChange?.(cut ? (link.dataset.value ?? null) : null);
  }

  const linkOf = (target: EventTarget | null) => (target as Element | null)?.closest<HTMLElement>('[data-part="link"]') ?? null;

  nav.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType === "touch") return;
      pointerInside = true;
      pointerY = event.clientY;
      clearTimeout(closeTimer);
      if (blocked || expanded) return;
      openTimer = window.setTimeout(() => open(pointedIndex(pointerY), true), HOVER_OPEN);
    },
    { signal },
  );
  nav.addEventListener(
    "pointermove",
    (event) => {
      pointerY = event.clientY;
    },
    { signal },
  );
  nav.addEventListener("pointerover", (event) => reportCut(linkOf(event.target)), { signal });
  nav.addEventListener(
    "pointerleave",
    (event) => {
      if (event.pointerType === "touch") return;
      pointerInside = false;
      clearTimeout(openTimer);
      if (!expanded) return;
      closeTimer = window.setTimeout(() => {
        const focused = ownerDocument.activeElement;
        if (!(focused && nav.contains(focused) && focused.matches(":focus-visible"))) close();
      }, HOVER_CLOSE);
    },
    { signal },
  );
  nav.addEventListener(
    "pointerdown",
    (event) => {
      if (expanded || event.button !== 0) return;
      blocked = false;
      open(pointedIndex(event.clientY), event.pointerType !== "touch");
    },
    { signal },
  );
  ownerDocument.addEventListener(
    "pointerdown",
    (event) => {
      if (!nav.contains(event.target as Node)) close();
    },
    { signal, capture: true },
  );
  ownerDocument.addEventListener(
    "pointermove",
    (event) => {
      if (!blocked) return;
      const rect = nav.getBoundingClientRect();
      const out =
        event.clientX < rect.left - HIT ||
        event.clientX > rect.right + HIT ||
        event.clientY < rect.top - HIT ||
        event.clientY > rect.bottom + HIT;
      if (out) blocked = false;
    },
    { signal, passive: true },
  );
  nav.addEventListener(
    "focusin",
    (event) => {
      const link = linkOf(event.target);
      if (!link) return;
      if (lastInput() === "keyboard") open(links().indexOf(link), false);
      reportCut(link);
    },
    { signal },
  );
  nav.addEventListener(
    "focusout",
    (event) => {
      if (!nav.contains(event.relatedTarget as Node | null) && !pointerInside) close();
    },
    { signal },
  );
  nav.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Escape") {
        if (!expanded) return;
        event.preventDefault();
        close();
        return;
      }
      const link = linkOf(event.target);
      if (!link || event.altKey || event.ctrlKey || event.metaKey) return;
      const all = links();
      const at = all.indexOf(link);
      let next: number;
      if (event.key === "ArrowDown") next = Math.min(at + 1, all.length - 1);
      else if (event.key === "ArrowUp") next = Math.max(at - 1, 0);
      else if (event.key === "Home") next = 0;
      else if (event.key === "End") next = all.length - 1;
      else return;
      event.preventDefault();
      const target = all[next];
      if (!target) return;
      target.focus({ preventScroll: true, focusVisible: true } as FocusOptions);
      if (!expanded) open(next, false);
      // 只滚列表自己,不带动页面。
      if (viewport.style.maxHeight) {
        const top = rowCenter(next) - metrics.row / 2;
        viewport.scrollTop = clamp(viewport.scrollTop, top + metrics.row - viewport.clientHeight, top);
      }
    },
    { signal },
  );
  nav.addEventListener(
    "click",
    (event) => {
      const link = linkOf(event.target);
      const id = link?.dataset.value;
      if (!link || id === undefined) return;
      if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      select(id);
      const heading = byId(id);
      if (heading) {
        const rect = scroller?.getBoundingClientRect();
        const containerTop = scroller && rect ? rect.top + scroller.clientTop : 0;
        const zoom = scroller ? zoomOf(scroller) : 1;
        const landing = parseFloat(getComputedStyle(heading).scrollMarginTop) || LANDING;
        lock();
        (scroller ?? window).scrollBy({
          top: (heading.getBoundingClientRect().top - containerTop) / zoom - landing,
          behavior: reducedMotion() ? "instant" : "smooth",
        });
        if (!scroller) history.replaceState(history.state, "", `#${id}`);
        // 键盘触发的点击:焦点交给目标标题。
        if (event.detail === 0) focusHeading(heading);
      }
      blocked = true;
      close();
    },
    { signal },
  );

  function focusHeading(heading: HTMLElement): void {
    if (heading.isContentEditable) {
      heading.closest<HTMLElement>("[contenteditable]")?.focus({ preventScroll: true });
      ownerDocument.getSelection()?.collapse(heading, 0);
      return;
    }
    if (!heading.hasAttribute("tabindex")) {
      heading.tabIndex = -1;
      heading.style.outline = "none";
      heading.addEventListener(
        "blur",
        () => {
          heading.removeAttribute("tabindex");
          heading.style.outline = "";
        },
        { once: true },
      );
    }
    heading.focus({ preventScroll: true });
  }

  ownerDocument.addEventListener(
    "scroll",
    (event) => {
      const target = event.target as Node;
      const heading = options.items[0] && byId(options.items[0].id);
      // 只响应会移动这些标题的滚动。
      if (target !== ownerDocument && !(heading && target.contains(heading))) return;
      cancelScroll ??= frame(read);
    },
    { signal, capture: true, passive: true },
  );
  window.addEventListener("resize", rescan, { signal });

  animate(spread, { x: 0, opacity: 1 }, "instant");
  animate(head, { x: NO_MARK }, "instant");
  rescan();
  mark();

  return {
    update(next) {
      const before = options;
      options = next;
      const changed =
        before.side !== next.side ||
        before.items.length !== next.items.length ||
        before.items.some((item, index) => item.id !== next.items[index]?.id);
      if (changed) {
        if (!next.items.some((item) => item.id === internal)) internal = next.items[0]?.id ?? null;
        rescan();
        mark();
      } else if (shownId() !== marked) {
        mark();
      }
    },
    destroy() {
      events.abort();
      unlock();
      clearTimeout(openTimer);
      clearTimeout(closeTimer);
      cancelTick?.();
      cancelScroll?.();
      resize.disconnect();
      hover.destroy();
      stop(spread);
      stop(head);
    },
  };
}

export interface HeadingsOptions {
  /** 默认 `h2, h3`。 */
  selector?: string;
  onChange: (items: TocItem[]) => void;
}

/** 列出有 `id` 且有文字的标题,找到的最高级算 1 级;内容变化时更新,结果没变不回调。 */
export function headingsBehavior(container: Element, initial: HeadingsOptions): Behavior<HeadingsOptions> {
  let options = initial;
  let key = "";
  let cancel: (() => void) | null = null;

  function read(): void {
    cancel = null;
    const seen = new Set<string>();
    const found: { id: string; label: string; depth: number }[] = [];
    for (const heading of container.querySelectorAll(options.selector ?? "h2, h3")) {
      const label = heading.textContent?.trim();
      if (!heading.id || !label || seen.has(heading.id)) continue;
      seen.add(heading.id);
      found.push({ id: heading.id, label, depth: Number(heading.tagName.charAt(1)) || 1 });
    }
    const top = Math.min(...found.map((item) => item.depth));
    const items = found.map(({ id, label, depth }) => ({ id, label, level: Math.min(3, depth - top + 1) as TocLevel }));
    const next = JSON.stringify(items);
    if (next === key) return;
    key = next;
    options.onChange(items);
  }

  const mutations = new MutationObserver(() => {
    cancel ??= frame(read);
  });
  mutations.observe(container, {
    childList: true,
    subtree: true,
    characterData: true,
    attributes: true,
    attributeFilter: ["id"],
  });
  read();

  return {
    update(next) {
      const selector = options.selector;
      options = next;
      if (next.selector !== selector) read();
    },
    destroy() {
      mutations.disconnect();
      cancel?.();
    },
  };
}
