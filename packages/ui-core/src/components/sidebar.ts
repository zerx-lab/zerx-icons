/**
 * Sidebar 的框架无关部分。样式在 `styles/sidebar.css`,手感记录在 `components/sidebar/craft.md`。
 *
 * 框架持有:`open`、`openMobile`、`isMobile`、`peeking`、`dragging`、`width`、`side`。
 * 所有部件的元素用 `sidebarPart(部件名)`,菜单行、拖动条等另有专门的属性函数。
 *
 * ```
 * SidebarProvider
 * <div {...sidebarPart("provider")} style=sidebarProviderVars(width, widthMobile)>   ← sidebarProviderBehavior
 *
 * Sidebar(桌面;`collapsible="none"` 时同样的结构,不挂行为)
 * <div {...sidebarAttrs({ side, variant, collapsible, bordered, open })}>          ← sidebarBehavior
 *   <div data-part="clip">
 *     <div data-part="panel" data-sidebar="panel">
 *       <div {...sidebarPart("card")} data-surface=sidebarSurface(substrate)>{children}</div>
 *     </div>
 *     <button {...sidebarRailAttrs({ lit })} />                                     外面包 Tooltip
 *   </div>
 *   <button {...sidebarPeekEdgeAttrs({ peeking })} />                               `peek` 不是 none 时
 * </div>
 *
 * Sidebar(窄屏抽屉,portal;退场结束后卸载)
 * <div {...sidebarPart("scrim")} aria-hidden="true" />
 * <div {...sidebarDrawerAttrs({ side, substrate })} style=sidebarProviderVars()>{children}</div>   ← sidebarDrawerBehavior
 *
 * SidebarTrigger:ghost 图标 `Button`(label),属性合上 sidebarTriggerAttrs({ side }),
 *   图标 glyphs.sidebar;外面包 Tooltip(side="bottom",sidebarTriggerLabel(open),快捷键)。
 * SidebarInset     <main {...sidebarPart("inset")}>
 * Header / Footer  <div {...sidebarPart("header" | "footer")}>
 * SidebarSeparator <div {...sidebarPart("separator")} role="separator" />
 * SidebarInput     <input {...sidebarPart("input")} />
 * SidebarContent   <div {...sidebarPart("content")}>                                ← sidebarContentBehavior
 *                    <div data-part="viewport" data-zx-scroll-fade="y"><div data-part="viewport-content">…
 *                    <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 * SidebarGroup     <div {...sidebarPart("group")} data-state data-collapsible>
 *                    <div data-part="group-header">{标签与分区动作}</div>
 *                    可折叠时其后内容进:
 *                    <div data-part="collapse" data-open id>                        ← sidebarCollapseBehavior
 *                      <div data-part="collapse-content">{其余}</div>
 * SidebarGroupLabel <div|button {...sidebarPart("group-label")}>
 *                     <span data-part="group-text">{文字}</span>{其后元素}
 *                     可折叠时末尾 <span data-part="group-chevron" aria-hidden="true">chevronRight</span>
 * SidebarGroupAction(s)  <button {...sidebarPart("group-action")} /> / <div {...sidebarPart("group-actions")}>(包 TooltipGroup)
 * SidebarMenu      <div {...sidebarPart("menu")} data-zx-size>                      ← sidebarMenuBehavior
 *                    <div data-part="highlight" aria-hidden="true" />
 *                    <div data-part="indicator" aria-hidden="true" />
 *                    <div data-part="focus-ring" aria-hidden="true" />
 *                    <ul data-part="menu-list">…</ul>
 * SidebarMenuItem  <li {...sidebarPart("menu-item")}>
 * SidebarMenuButton <button {...sidebarMenuButtonAttrs()}>
 *                     <span data-part="icon">图标</span> 或
 *                     <span data-part="icon"><span data-part="dot" data-dot /></span>
 *                     <span data-part="label"><span aria-hidden="true">{文字}</span><span>{文字}</span></span>
 *                     {其后元素}
 *                     status="unread" 时 <span data-part="sr-only">, unread</span>
 * SidebarMenuBadge <span {...sidebarPart("menu-badge")}>
 * SidebarMenuAction(s) <button {...sidebarPart("menu-action")}> / <div {...sidebarPart("menu-actions")}>
 *                     只随悬停显示的另写 data-show-on-hover。
 * SidebarMenuSkeleton <div {...sidebarPart("skeleton")}> <span data-part="skeleton-icon" /> <span data-part="skeleton-text" />
 * SidebarMenuSub   <div {...sidebarPart("sub")} data-open>                          ← sidebarSubBehavior
 *                    <div data-part="collapse-content">
 *                      <div data-part="sub-list"><div data-part="indicator" aria-hidden="true" /><ul>…
 * SidebarMenuSubItem <li {...sidebarPart("menu-item")}>
 * SidebarMenuSubButton <a {...sidebarMenuSubButtonAttrs()}>  内容同 SidebarMenuButton
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, frame, isAnimating, now, reducedMotion, stop, type Transition } from "../motion";
import * as collapse from "../primitives/collapse";
import * as scrollbar from "../primitives/scrollbar";
import { inheritContext, isDisabled, offsetRect, part } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as indicator from "../primitives/indicator";
import * as layer from "../primitives/layer";
import { trackModality } from "../primitives/modality";

export type SidebarSide = "left" | "right";
export type SidebarVariant = "sidebar" | "floating" | "inset";
export type SidebarCollapsible = "offcanvas" | "none";
export type SidebarPeek = "none" | "hover" | "click";
export type SidebarSize = "default" | "compact";
export type SidebarStatus = "active" | "unread" | "idle";
export type SidebarDot = "filled" | "ring";

export const SIDEBAR_WIDTH = "16rem";
export const SIDEBAR_WIDTH_MOBILE = "18rem";
export const SIDEBAR_BREAKPOINT = 768;
/** 加在侧栏里下拉菜单的弹层上:对齐侧栏行的两条竖线。 */
export const SIDEBAR_POPUP = "zx-sidebar-popup";

const MIN_WIDTH = 160;
const MAX_WIDTH = 360;
/** 拖到比最小宽度再窄 56px 时预览收起。 */
const COLLAPSE_AT = MIN_WIDTH - 56;
const DRAG_SLOP = 4;
/** 拖动中收起状态翻转后,这段时间内(秒)的指针移动继续用弹簧改目标。 */
const FLIP_WINDOW = 0.26;
const PEEK_OPEN = 150;
const PEEK_CLOSE = 250;
const PEEK_REACH = 8;
/** 从浮层固定展开后,主区顶栏晚这么久淡回。 */
const TOPBAR_RETURN = 200;
/** 抽屉退场的兜底时间。 */
const DRAWER_FALLBACK = 260;

const PROVIDER = '.zx-sidebar[data-part="provider"]';
const ROWS = "[data-sidebar-row]";

export function sidebarShortcut(side: SidebarSide, shortcut: string | null | undefined): string | null {
  return shortcut === undefined ? (side === "right" ? "]" : "[") : shortcut;
}

export function writeSidebarCookie(open: boolean): void {
  document.cookie = `sidebar_state=${open}; path=/; max-age=604800`;
}

export function sidebarPart(name: string): Attrs {
  return { class: "zx-sidebar", "data-part": name };
}

export function sidebarProviderVars(
  width: string = SIDEBAR_WIDTH,
  widthMobile: string = SIDEBAR_WIDTH_MOBILE,
): Record<`--${string}`, string> {
  return { "--sidebar-width": width, "--sidebar-width-mobile": widthMobile };
}

export function sidebarAttrs({
  side = "left",
  variant = "sidebar",
  collapsible = "offcanvas",
  bordered = true,
  open = true,
}: {
  side?: SidebarSide;
  variant?: SidebarVariant;
  collapsible?: SidebarCollapsible;
  bordered?: boolean;
  open?: boolean;
}): Attrs {
  return {
    ...sidebarPart("root"),
    "data-side": side,
    "data-variant": variant,
    "data-collapsible": collapsible,
    "data-bordered": flag(bordered),
    "data-state": open || collapsible === "none" ? "expanded" : "collapsed",
  };
}

/** 卡片(floating 与浮层)比所在级别高 1,抽屉高 2,最高 8。 */
export function sidebarSurface(substrate = 1, drawer = false): number {
  return Math.min(substrate + (drawer ? 2 : 1), 8);
}

export function sidebarDrawerAttrs({ side = "left", substrate }: { side?: SidebarSide; substrate?: number }): Attrs {
  return {
    ...sidebarPart("drawer"),
    role: "dialog",
    "aria-modal": "true",
    "aria-label": "Sidebar",
    "data-side": side,
    "data-surface": String(sidebarSurface(substrate, true)),
  };
}

export function sidebarTriggerAttrs({ side = "left" }: { side?: SidebarSide } = {}): Attrs {
  return { "data-sidebar": "trigger", "data-side": side };
}

export function sidebarTriggerLabel(open: boolean): string {
  return open ? "Collapse sidebar" : "Expand sidebar";
}

export function sidebarRailAttrs({ lit }: { lit?: boolean } = {}): Attrs {
  return { ...sidebarPart("rail"), type: "button", tabindex: -1, "aria-label": "Resize or collapse sidebar", "data-lit": flag(lit) };
}

export function sidebarPeekEdgeAttrs({ peeking }: { peeking: boolean }): Attrs {
  return {
    ...sidebarPart("peek-edge"),
    type: "button",
    "data-sidebar": "peek-edge",
    "aria-label": "Peek sidebar",
    "aria-expanded": String(peeking),
  };
}

function rowAttrs(name: string, active: boolean, disabled: boolean | undefined): Attrs {
  return {
    ...sidebarPart(name),
    "data-sidebar-row": "",
    "aria-current": active ? "page" : undefined,
    "data-selected": flag(active),
    // 不用原生 `disabled`:行仍要能读出来。
    "aria-disabled": disabled ? "true" : undefined,
    "data-disabled": flag(disabled),
  };
}

export function sidebarMenuButtonAttrs({
  isActive,
  status,
  size = "default",
  variant = "default",
  disabled,
}: {
  isActive?: boolean;
  status?: SidebarStatus;
  size?: "default" | "sm" | "lg";
  variant?: "default" | "outline";
  disabled?: boolean;
}): Attrs {
  return {
    ...rowAttrs("menu-button", isActive === true || status === "active", disabled),
    "data-size": size,
    "data-variant": variant,
    "data-status": status,
  };
}

export function sidebarMenuSubButtonAttrs({ isActive, size = "md" }: { isActive?: boolean; size?: "sm" | "md" }): Attrs {
  return { ...rowAttrs("sub-button", isActive === true, false), "data-size": size };
}

/** 状态点的外观;`dot` 覆盖 `status` 推出的样式。 */
export function sidebarDot(status?: SidebarStatus, dot?: SidebarDot): SidebarDot | undefined {
  return dot ?? (status === undefined ? undefined : status === "idle" ? "ring" : "filled");
}

/* ── Provider:快捷键、断点、浮层 ───────────────────────────── */

export interface SidebarProviderBehaviorOptions {
  open: boolean;
  /** 已换算好的快捷键,`null` 关闭。 */
  shortcut: string | null;
  peek: SidebarPeek;
  peeking: boolean;
  dragging: boolean;
  breakpoint: number;
  onToggle: () => void;
  onPeekingChange: (peeking: boolean) => void;
  onMobileChange: (mobile: boolean) => void;
}

interface ProviderEntry {
  root: HTMLElement;
  options: SidebarProviderBehaviorOptions;
}

const providers = new Set<ProviderEntry>();
let shortcutEvents: AbortController | null = null;

const outermost = (entries: ProviderEntry[]) =>
  entries.find((entry) => !entries.some((other) => other !== entry && other.root.contains(entry.root)));

/** 一次按键只有一个 Provider 响应。 */
function respond(key: string): ProviderEntry | undefined {
  let candidates = [...providers]
    .filter((entry) => entry.options.shortcut?.toLowerCase() === key)
    .sort((a, b) => (a.root.compareDocumentPosition(b.root) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  const focused = document.activeElement;
  if (focused && focused !== document.body) {
    const scope = focused.closest("[data-keyboard-scope]");
    if (scope) candidates = candidates.filter((entry) => scope.contains(entry.root));
    // 祖先链按文档顺序排在后代之前,最后一个就是最内层。
    const containing = candidates.filter((entry) => entry.root.contains(focused));
    if (containing.length) return containing[containing.length - 1];
    const wrapped = candidates.filter((entry) => focused.contains(entry.root));
    if (wrapped.length) return outermost(wrapped);
  }
  return outermost(candidates);
}

function onShortcut(event: KeyboardEvent): void {
  if (event.defaultPrevented || event.repeat || event.metaKey || event.ctrlKey || event.altKey || event.isComposing) return;
  const target = event.target as Element;
  if (target.closest?.('input, textarea, select, [contenteditable]:not([contenteditable="false"])')) return;
  const entry = respond(event.key.toLowerCase());
  if (!entry) return;
  event.preventDefault();
  entry.options.onToggle();
}

export function sidebarProviderBehavior(
  root: HTMLElement,
  initial: SidebarProviderBehaviorOptions,
): Behavior<SidebarProviderBehaviorOptions> {
  const entry: ProviderEntry = { root, options: initial };
  providers.add(entry);
  if (!shortcutEvents) {
    shortcutEvents = new AbortController();
    document.addEventListener("keydown", onShortcut, { signal: shortcutEvents.signal });
  }
  const events = new AbortController();
  const { signal } = events;

  /* 断点 */
  let breakpoint = -1;
  let media: MediaQueryList | null = null;
  let mediaEvents: AbortController | null = null;
  let mobile = false;
  function watch(width: number): void {
    breakpoint = width;
    mediaEvents?.abort();
    mediaEvents = new AbortController();
    media = window.matchMedia(`(max-width: ${width - 1}px)`);
    const report = () => {
      mobile = media?.matches ?? false;
      entry.options.onMobileChange(mobile);
    };
    media.addEventListener("change", report, { signal: mediaEvents.signal });
    report();
  }

  /* 浮层:窄边条、收起态的触发按钮、浮层共用一个计时器。 */
  let openTimer: number | undefined;
  let closeTimer: number | undefined;
  const enabled = () => {
    const { peek, open, dragging } = entry.options;
    return peek !== "none" && !open && !mobile && !dragging;
  };
  const owned = (element: Element | null | undefined): HTMLElement | null =>
    element && element.closest(PROVIDER) === root ? (element as HTMLElement) : null;
  const handleOf = (target: EventTarget | null) =>
    owned((target as Element | null)?.closest('[data-sidebar="peek-edge"], [data-sidebar="trigger"]'));
  const panel = () => [...root.querySelectorAll<HTMLElement>('[data-sidebar="panel"]')].find((node) => owned(node)) ?? null;

  function cancelClose(): void {
    clearTimeout(closeTimer);
    closeTimer = undefined;
  }

  function setPeeking(next: boolean): void {
    clearTimeout(openTimer);
    cancelClose();
    if (entry.options.peeking !== next) entry.options.onPeekingChange(next);
  }

  function scheduleClose(): void {
    closeTimer ??= window.setTimeout(() => setPeeking(false), PEEK_CLOSE);
  }

  root.addEventListener(
    "pointerover",
    (event) => {
      const handle = handleOf(event.target);
      if (!handle || event.pointerType === "touch") return;
      cancelClose();
      if (entry.options.peek !== "hover" || !enabled() || entry.options.peeking) return;
      if (handle.contains(event.relatedTarget as Node | null)) return;
      clearTimeout(openTimer);
      openTimer = window.setTimeout(() => {
        if (enabled()) setPeeking(true);
      }, PEEK_OPEN);
    },
    { signal },
  );
  root.addEventListener(
    "pointerout",
    (event) => {
      const handle = handleOf(event.target);
      if (handle && !handle.contains(event.relatedTarget as Node | null)) clearTimeout(openTimer);
    },
    { signal },
  );
  root.addEventListener(
    "click",
    (event) => {
      const handle = handleOf(event.target);
      if (handle?.dataset.sidebar === "peek-edge" && enabled()) setPeeking(true);
    },
    { signal },
  );
  // 按指针坐标判断有没有离开:浮层里打开的 tooltip 或菜单会抢走命中。
  document.addEventListener(
    "pointermove",
    (event) => {
      if (!entry.options.peeking || entry.options.peek !== "hover" || event.pointerType === "touch") return;
      const rect = panel()?.getBoundingClientRect();
      const inside =
        handleOf(event.target) !== null ||
        (rect !== undefined &&
          event.clientX >= rect.left - PEEK_REACH &&
          event.clientX <= rect.right + PEEK_REACH &&
          event.clientY >= rect.top - PEEK_REACH &&
          event.clientY <= rect.bottom + PEEK_REACH);
      if (inside) cancelClose();
      else scheduleClose();
    },
    { signal, passive: true },
  );
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Escape" || event.defaultPrevented || !entry.options.peeking) return;
      event.preventDefault();
      setPeeking(false);
    },
    { signal },
  );
  document.addEventListener(
    "pointerdown",
    (event) => {
      if (!entry.options.peeking) return;
      const target = event.target as Element;
      if (handleOf(target) || panel()?.contains(target)) return;
      // portal 出去的菜单与 tooltip 属于浮层。
      if (target.closest(".zx-menu-positioner, .zx-menu-shield, .zx-tooltip, .zx-popover, [role=menu], [role=listbox]")) return;
      setPeeking(false);
    },
    { signal, capture: true },
  );

  /* 主区顶栏:浮层出现时淡出,固定展开后延迟淡回。 */
  let topbarTimer: number | undefined;
  function topbar(before: SidebarProviderBehaviorOptions, next: SidebarProviderBehaviorOptions): void {
    if (next.peeking) {
      clearTimeout(topbarTimer);
      root.setAttribute("data-topbar-hidden", "");
    } else if (before.peeking) {
      clearTimeout(topbarTimer);
      topbarTimer = window.setTimeout(() => root.removeAttribute("data-topbar-hidden"), next.open ? TOPBAR_RETURN : 0);
    }
  }

  watch(initial.breakpoint);

  return {
    update(next) {
      const before = entry.options;
      entry.options = next;
      if (next.breakpoint !== breakpoint) watch(next.breakpoint);
      topbar(before, next);
      if (next.open || next.peek === "none" || mobile || next.dragging) {
        clearTimeout(openTimer);
        cancelClose();
        if (next.peeking) next.onPeekingChange(false);
      }
    },
    destroy() {
      events.abort();
      mediaEvents?.abort();
      clearTimeout(openTimer);
      clearTimeout(topbarTimer);
      cancelClose();
      providers.delete(entry);
      if (providers.size === 0) {
        shortcutEvents?.abort();
        shortcutEvents = null;
      }
    },
  };
}

/* ── 桌面列:开合、浮层进出、拖动条、跨断点 ───────────────── */

export interface SidebarBehaviorOptions {
  open: boolean;
  side: SidebarSide;
  peeking: boolean;
  /** 视口已窄过断点:淡出后回调 `onDissolved`。 */
  mobile: boolean;
  /** 从抽屉换回来时淡入。 */
  appear?: boolean;
  /** 当前宽度,只用来发现变化。 */
  width: string;
  onOpenChange: (open: boolean) => void;
  /** 拖动改宽,像素。 */
  onResize: (width: number) => void;
  onDraggingChange: (dragging: boolean) => void;
  onDissolved: () => void;
}

export function sidebarBehavior(root: HTMLElement, initial: SidebarBehaviorOptions): Behavior<SidebarBehaviorOptions> {
  let options = initial;
  const clip = part(root, "clip") as HTMLElement;
  const panel = part(clip, "panel") as HTMLElement;
  const events = new AbortController();
  const { signal } = events;
  let flippedAt = -Infinity;
  let cancelDissolve: (() => void) | null = null;

  /** 展开时的像素宽度。 */
  function measure(): number {
    const previous = root.style.width;
    root.style.width = "var(--sidebar-width)";
    const width = root.offsetWidth;
    root.style.width = previous;
    return width;
  }

  let target = initial.open ? measure() : 0;

  function hidePanel(): void {
    const shown = options.open || options.peeking;
    panel.inert = !shown;
    // 列还在收起途中时面板要看得见。
    panel.style.visibility = shown || root.hasAttribute("data-peek") || isAnimating(root) ? "" : "hidden";
  }

  function settle(): void {
    forget(root, "width");
    root.style.width = "";
    if (root.getAttribute("data-peek") === "pinning") root.removeAttribute("data-peek");
    hidePanel();
  }

  function resizeTo(width: number, transition: Transition, done?: () => void): void {
    if (!isAnimating(root)) animate(root, { width: target }, "instant");
    target = width;
    animate(root, { width }, transition, {
      onComplete: () => {
        settle();
        done?.();
      },
    });
  }

  const offscreen = () => (options.side === "left" ? -1.08 : 1.08) * panel.offsetWidth;

  function peek(next: SidebarBehaviorOptions): void {
    const state = root.getAttribute("data-peek");
    if (next.peeking) {
      if (state === "open") return;
      root.setAttribute("data-peek", "open");
      panel.inert = false;
      panel.style.visibility = "";
      animate(panel, { x: 0 }, "moderate", state === "closing" ? undefined : { from: { x: offscreen() } });
    } else if (state === "open" && next.open) {
      // 固定展开:浮层原地变成固定栏,列宽动画期间不裁切。
      root.setAttribute("data-peek", "pinning");
      animate(panel, { x: 0 }, "moderate");
    } else if (state === "open") {
      root.setAttribute("data-peek", "closing");
      panel.inert = true;
      animate(panel, { x: offscreen() }, { exit: "moderate" }, {
        onComplete: () => {
          root.removeAttribute("data-peek");
          animate(panel, { x: 0 }, "instant");
          hidePanel();
        },
      });
    }
  }

  function dissolve(): void {
    if (reducedMotion()) {
      cancelDissolve = frame(() => options.onDissolved());
      return;
    }
    animate(root, { opacity: 0 }, { exit: "slow" });
    resizeTo(0, { exit: "slow" }, () => options.onDissolved());
  }

  hidePanel();
  if (initial.mobile) cancelDissolve = frame(() => options.onDissolved());
  else if (initial.appear && !reducedMotion()) animate(root, { opacity: 1 }, "slow", { from: { opacity: 0 } });
  if (initial.peeking) peek(initial);

  /* 拖动条 */
  let drag: { id: number; x: number; width: number; moved: boolean; open: boolean } | null = null;
  const railOf = (event: Event) => {
    const rail = (event.target as Element).closest<HTMLElement>('.zx-sidebar[data-part="rail"]');
    return rail?.closest('.zx-sidebar[data-part="root"]') === root ? rail : null;
  };

  function endDrag(): void {
    if (!drag) return;
    const { moved } = drag;
    drag = null;
    root.removeAttribute("data-dragging");
    if (moved) options.onDraggingChange(false);
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      const rail = railOf(event);
      if (!rail || event.button !== 0) return;
      event.preventDefault();
      rail.setPointerCapture(event.pointerId);
      drag = { id: event.pointerId, x: event.clientX, width: options.open ? measure() : 0, moved: false, open: options.open };
    },
    { signal },
  );
  root.addEventListener(
    "pointermove",
    (event) => {
      if (!drag || event.pointerId !== drag.id) return;
      const delta = event.clientX - drag.x;
      if (!drag.moved) {
        if (Math.abs(delta) < DRAG_SLOP) return;
        drag.moved = true;
        root.setAttribute("data-dragging", "");
        options.onDraggingChange(true);
      }
      const raw = drag.width + (options.side === "left" ? delta : -delta);
      const open = raw >= COLLAPSE_AT;
      if (open !== drag.open) {
        drag.open = open;
        flippedAt = now();
        options.onOpenChange(open);
      }
      options.onResize(open ? Math.min(Math.max(raw, MIN_WIDTH), MAX_WIDTH) : MIN_WIDTH);
    },
    { signal },
  );
  root.addEventListener(
    "pointerup",
    (event) => {
      if (!drag || event.pointerId !== drag.id) return;
      if (!drag.moved) options.onOpenChange(!options.open);
      endDrag();
    },
    { signal },
  );
  root.addEventListener("pointercancel", endDrag, { signal });
  root.addEventListener("lostpointercapture", endDrag, { signal });

  return {
    update(next) {
      const before = options;
      options = next;
      if (next.mobile !== before.mobile) {
        cancelDissolve?.();
        if (next.mobile) dissolve();
        else {
          animate(root, { opacity: 1 }, reducedMotion() ? "instant" : "slow");
          resizeTo(next.open ? measure() : 0, "slow");
        }
        return;
      }
      if (next.peeking !== before.peeking) peek(next);
      if (next.open !== before.open) {
        const flipping = drag !== null;
        const tier = flipping ? "moderate" : "slow";
        panel.style.visibility = "";
        panel.inert = !next.open && !next.peeking;
        resizeTo(next.open ? measure() : 0, next.open ? tier : { exit: tier });
      } else if (next.open && next.width !== before.width) {
        if (now() - flippedAt < FLIP_WINDOW) {
          resizeTo(measure(), "moderate");
        } else {
          stop(root);
          settle();
          target = measure();
        }
      } else {
        hidePanel();
      }
    },
    destroy() {
      events.abort();
      cancelDissolve?.();
      if (current(root, "width") !== undefined) stop(root);
      stop(panel);
    },
  };
}

/* ── 窄屏抽屉 ──────────────────────────────────────────────── */

export interface SidebarDrawerOptions {
  open: boolean;
  side: SidebarSide;
  /** 抽屉在 portal 里:主题、尺寸、圆角照抄这个元素所在处。 */
  source: () => Element | null;
  onOpenChange: (open: boolean) => void;
  onExitComplete: () => void;
}

export function sidebarDrawerBehavior(root: HTMLElement, initial: SidebarDrawerOptions): Behavior<SidebarDrawerOptions> {
  let options = initial;
  let open = false;
  let modal: layer.LayerHandle | null = null;
  let fallback: number | undefined;
  const scrim = root.previousElementSibling as HTMLElement;
  const offscreen = () => (options.side === "left" ? -1 : 1) * root.offsetWidth;

  const source = options.source();
  if (source) {
    inheritContext(root, source);
    inheritContext(scrim, source);
  }
  root.tabIndex = -1;

  function mark(): void {
    root.setAttribute("data-state", open ? "open" : "closed");
    root.inert = !open;
    scrim.style.pointerEvents = open ? "" : "none";
  }

  function enter(): void {
    clearTimeout(fallback);
    open = true;
    mark();
    modal = layer.behavior(root, {
      modal: true,
      backdrop: () => scrim,
      onDismiss: () => options.onOpenChange(false),
      initialFocus: () => root,
    });
    animate(root, { x: 0 }, "moderate");
    animate(scrim, { opacity: 1 }, "moderate");
  }

  function finished(): void {
    clearTimeout(fallback);
    fallback = undefined;
    if (!open) options.onExitComplete();
  }

  function exit(): void {
    open = false;
    mark();
    modal?.destroy();
    modal = null;
    animate(root, { x: offscreen() }, { exit: "moderate" });
    animate(scrim, { opacity: 0 }, { exit: "moderate" }, { onComplete: finished });
    fallback = window.setTimeout(finished, DRAWER_FALLBACK);
  }

  animate(root, { x: offscreen() }, "instant");
  animate(scrim, { opacity: 0 }, "instant");
  const cancelEnter = frame(() => {
    if (options.open) enter();
    else options.onExitComplete();
  });

  return {
    update(next) {
      options = next;
      if (next.open === open) return;
      cancelEnter();
      if (next.open) enter();
      else exit();
    },
    destroy() {
      cancelEnter();
      clearTimeout(fallback);
      modal?.destroy();
      stop(root);
      stop(scrim);
    },
  };
}

/* ── 内容区:覆盖式滚动条;有内容滚出时画分隔线 ────────────── */

export function sidebarContentBehavior(root: HTMLElement): Behavior<undefined> {
  const viewport = part(root, "viewport") as HTMLElement;
  // 抽屉里这条轨道被样式藏掉,滚动走原生。
  const track = part(root, "scrollbar");
  const bar = track && scrollbar.behavior(track, viewport);
  let cancel: (() => void) | null = null;
  const read = () => {
    cancel = null;
    const { scrollTop, scrollHeight, clientHeight } = viewport;
    root.toggleAttribute("data-more-above", scrollTop > 0.5);
    root.toggleAttribute("data-more-below", scrollHeight - clientHeight - scrollTop > 0.5);
  };
  const schedule = () => {
    cancel ??= frame(read);
  };
  const resize = new ResizeObserver(schedule);
  resize.observe(viewport);
  if (viewport.firstElementChild) resize.observe(viewport.firstElementChild);
  viewport.addEventListener("scroll", schedule, { passive: true });

  return {
    update: schedule,
    destroy() {
      bar?.destroy();
      resize.disconnect();
      cancel?.();
      viewport.removeEventListener("scroll", schedule);
    },
  };
}

/* ── 分组与子菜单的折叠 ──────────────────────────────────── */

export function sidebarCollapseBehavior(root: HTMLElement, initial: { open: boolean }): Behavior<{ open: boolean }> {
  const options = ({ open }: { open: boolean }): collapse.CollapseOptions => ({ open, tier: "moderate" });
  const folding = collapse.behavior(root, options(initial));
  return {
    update: (next) => folding.update(options(next)),
    destroy: folding.destroy,
  };
}

/** `SidebarMenuSub`:折叠加本层的选中底。 */
export function sidebarSubBehavior(root: HTMLElement, initial: { open: boolean }): Behavior<{ open: boolean }> {
  const list = root.querySelector<HTMLElement>(':scope > [data-part="collapse-content"] > [data-part="sub-list"]');
  const selected = list ? indicator.behavior(list, { items: ROWS }) : null;
  const folding = sidebarCollapseBehavior(root, initial);
  return {
    update: folding.update,
    destroy() {
      selected?.destroy();
      folding.destroy();
    },
  };
}

/* ── 菜单:高亮、选中底、焦点环、键盘 ─────────────────────── */

export interface SidebarMenuBehaviorOptions {
  /** 默认 `true`。 */
  focusRing?: boolean;
}

export function sidebarMenuBehavior(
  root: HTMLElement,
  initial: SidebarMenuBehaviorOptions = {},
): Behavior<SidebarMenuBehaviorOptions> {
  trackModality();
  let options = initial;
  const events = new AbortController();
  const { signal } = events;

  const disabled = (row: HTMLElement) => {
    if (isDisabled(row)) return true;
    const inert = row.closest("[inert]");
    return inert !== null && root.contains(inert);
  };
  const rows = () => [...root.querySelectorAll<HTMLElement>(ROWS)];

  const hover = highlight.behavior(root, {
    items: ROWS,
    isSelected: () => false,
    isDisabled: disabled,
    // 行尾浮着的动作与徽标算作它那一行。
    retarget: (node) => {
      const extra = (node as Element).closest?.(
        '[data-part="menu-action"], [data-part="menu-actions"], [data-part="menu-badge"]',
      );
      return extra?.parentElement?.querySelector(`:scope > ${ROWS}`) ?? node;
    },
    // 侧栏里有弹出菜单打开着:折叠行的 `aria-expanded` 不算。
    frozen: () =>
      root
        .closest(`${PROVIDER}, .zx-sidebar[data-part="drawer"]`)
        ?.querySelector('[aria-haspopup]:not([aria-haspopup="false"])[aria-expanded="true"]') != null,
  });
  const selection = indicator.behavior(root, { items: ROWS });

  /* 焦点环:一个框在行间移动。子菜单各自是一层指示器,环要跨层,所以单独画。 */
  const ring = part(root, "focus-ring");
  let ringed: HTMLElement | null = null;
  if (ring) animate(ring, { opacity: 0 }, "instant");

  function place(moving: boolean): void {
    if (!ring || !ringed) return;
    const rect = offsetRect(ringed, root);
    if (rect) animate(ring, { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, moving ? "fast" : "instant");
  }

  function setRing(row: HTMLElement | null): void {
    if (!ring || row === ringed) return;
    const moving = ringed !== null;
    ringed = row;
    if (!row) {
      animate(ring, { opacity: 0 }, { exit: "fast" });
      return;
    }
    place(moving);
    animate(ring, { opacity: 1 }, moving ? "fast" : "instant");
  }

  /** 每个菜单一个 Tab 停靠点:所有当前行,没有当前行时首行。 */
  function tabStops(): void {
    const all = rows();
    const visible = all.filter((row) => !disabled(row));
    const active = visible.filter((row) => row.hasAttribute("aria-current"));
    const stops = active.length ? active : visible.slice(0, 1);
    for (const row of all) {
      const index = stops.includes(row) ? 0 : -1;
      if (row.tabIndex !== index) row.tabIndex = index;
    }
  }

  root.addEventListener(
    "focusin",
    (event) => {
      const row = (event.target as Element).closest<HTMLElement>(ROWS);
      setRing(options.focusRing !== false && row === event.target && row?.matches(":focus-visible") ? row : null);
    },
    { signal },
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (!root.contains(event.relatedTarget as Node | null)) setRing(null);
    },
    { signal },
  );
  root.addEventListener("pointerdown", () => setRing(null), { signal });
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      const from = event.target as HTMLElement;
      if (!from.matches(ROWS)) return;
      const list = rows().filter((row) => !disabled(row));
      const at = list.indexOf(from);
      const rtl = getComputedStyle(root).direction === "rtl";
      const { key } = event;
      let next: HTMLElement | undefined;
      if (key === "ArrowDown" || key === (rtl ? "ArrowLeft" : "ArrowRight")) next = list[(at + 1) % list.length];
      else if (key === "ArrowUp" || key === (rtl ? "ArrowRight" : "ArrowLeft")) {
        next = list[(at + list.length - 1) % list.length];
      } else if (key === "Home") next = list[0];
      else if (key === "End") next = list[list.length - 1];
      else return;
      event.preventDefault();
      event.stopPropagation();
      next?.focus({ focusVisible: true } as FocusOptions);
    },
    { signal },
  );

  const resize = new ResizeObserver(() => place(false));
  resize.observe(root);
  const mutations = new MutationObserver(() => {
    tabStops();
    place(false);
  });
  mutations.observe(root, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["aria-current", "aria-disabled", "data-disabled", "disabled", "inert"],
  });
  tabStops();

  return {
    update(next) {
      options = next;
      if (next.focusRing === false) setRing(null);
      // 选中状态不在高亮观察的属性里,跟着渲染重新量一次。
      selection.remeasure();
      hover.remeasure();
    },
    destroy() {
      events.abort();
      resize.disconnect();
      mutations.disconnect();
      hover.destroy();
      selection.destroy();
      if (ring) stop(ring);
    },
  };
}

/* ── 页脚提示卡堆叠 ────────────────────────────────────────── */

export interface SidebarCalloutsOptions {
  /** 行式卡片悬停时展开为竖列。 */
  expandable?: boolean;
  /** 点了 `[data-part="callout-close"]`,退场播完后回调卡片的 `data-value`。 */
  onDismiss: (value: string) => void;
}

/**
 * ```
 * <div {...sidebarPart("callouts")}>                       ← sidebarCalloutsBehavior
 *   <div data-part="callout" data-value={id}>…<button data-part="callout-close" /></div>   最前一张在前
 * ```
 */
export function sidebarCalloutsBehavior(
  root: HTMLElement,
  initial: SidebarCalloutsOptions,
): Behavior<SidebarCalloutsOptions> {
  let options = initial;
  let hovered = false;
  let mounted = false;
  const seen = new WeakSet<HTMLElement>();
  const leaving = new Set<HTMLElement>();
  const events = new AbortController();
  const { signal } = events;

  function layout(): void {
    const cards = [...root.querySelectorAll<HTMLElement>(':scope > [data-part="callout"]')].filter(
      (card) => !leaving.has(card),
    );
    const previous = root.style.height;
    for (const card of cards) card.style.height = "";
    const heights = cards.map((card) => card.offsetHeight);
    root.style.height = previous;
    const front = heights[0] ?? 0;
    const expanded = options.expandable === true && hovered;
    let offset = 0;
    cards.forEach((card, index) => {
      const behind = !expanded && index > 0;
      card.style.height = behind ? `${front}px` : "";
      card.style.zIndex = String(cards.length - index);
      card.inert = behind;
      const to = expanded
        ? { y: -offset, scale: 1, opacity: 1 }
        : index <= 2
          ? { y: -12 * index, scale: 1 - 0.05 * index, opacity: 1 }
          : { y: -24, scale: 0.9, opacity: 0 };
      offset += (heights[index] ?? 0) + 4;
      if (!seen.has(card)) {
        seen.add(card);
        if (mounted) animate(card, to, "moderate", { from: { y: to.y + 14, scale: 0.96, opacity: 0 } });
        else animate(card, to, "instant");
      } else {
        animate(card, to, "moderate");
      }
    });
    const height = expanded ? Math.max(0, offset - 4) : front + 12 * Math.max(0, Math.min(cards.length - 1, 2));
    // 缓出,容器高度不回弹。
    animate(root, { height }, mounted ? { exit: "moderate" } : "instant");
    mounted = true;
  }

  root.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType === "touch") return;
      hovered = true;
      if (options.expandable) layout();
    },
    { signal },
  );
  root.addEventListener(
    "pointerleave",
    () => {
      hovered = false;
      if (options.expandable) layout();
    },
    { signal },
  );
  root.addEventListener(
    "click",
    (event) => {
      const close = (event.target as Element).closest('[data-part="callout-close"]');
      const card = close?.closest<HTMLElement>('[data-part="callout"]');
      if (!card || leaving.has(card)) return;
      leaving.add(card);
      card.inert = true;
      animate(card, { scale: 0.9, opacity: 0 }, { exit: "moderate" }, {
        onComplete: () => options.onDismiss(card.dataset.value ?? ""),
      });
      layout();
    },
    { signal },
  );
  const mutations = new MutationObserver(layout);
  mutations.observe(root, { childList: true });
  layout();

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      mutations.disconnect();
      stop(root);
    },
  };
}
