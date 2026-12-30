/**
 * Context menu 的框架无关部分:dropdown 的弹层与行,锚点换成指针处的 0×0 点。
 * 手感记录在 `components/context-menu/craft.md`。
 *
 * ```
 * ContextMenu            不渲染元素;`const context = createContextMenu()`,保存 `open`
 *
 * ContextMenuTrigger     默认一个块级 div,`asChild` 时属性和行为加到唯一子元素上
 * <div {...contextMenuTriggerAttrs({ asChild })}>            ← contextMenuTriggerBehavior
 *
 * ContextMenuContent     标记与 DropdownContent 相同(见 dropdown.ts),属性换成
 *                        contextMenuContentAttrs,弹层行为的选项并上 contextMenuPopupOptions(context)
 * ```
 * 内容里的行、子菜单、搜索框、分组标题与分隔线直接用 dropdown 的。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import {
  createMenu,
  menuPopupAttrs,
  pointAnchor,
  type Menu,
  type MenuPopupAttrsOptions,
  type MenuPopupOptions,
  type VirtualElement,
} from "./menu";

/** 一个根与它的多个触发区共用的状态。框架只负责创建和传递。 */
export class ContextMenuState {
  readonly menu: Menu = createMenu();
  /** 打开菜单的触发区。 */
  area: HTMLElement | null = null;
  anchor: VirtualElement | null = null;
  /** 打开前持有焦点的元素;在页面主体上时是 `null`。 */
  focusBefore: HTMLElement | null = null;
}

export function createContextMenu(): ContextMenuState {
  return new ContextMenuState();
}

export function contextMenuTriggerAttrs({ asChild }: { asChild?: boolean | undefined } = {}): Attrs {
  return asChild ? {} : { class: "zx-context-menu", "data-part": "trigger" };
}

export function contextMenuContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  const attrs = menuPopupAttrs(options);
  // 没有可以给菜单命名的 trigger。
  delete attrs["aria-labelledby"];
  return { ...attrs, "aria-label": "Context menu" };
}

export function contextMenuPopupOptions(
  context: ContextMenuState,
): Pick<MenuPopupOptions, "side" | "align" | "sideOffset" | "anchor" | "returnFocus"> {
  return {
    side: "bottom",
    align: "start",
    sideOffset: 2,
    anchor: () => context.anchor,
    returnFocus: () => {
      if (context.focusBefore?.isConnected) return context.focusBefore;
      const { area } = context;
      // 回到触发区:它不可聚焦时补上 `tabindex`。
      if (area && !area.hasAttribute("tabindex")) area.tabIndex = -1;
      return area;
    },
  };
}

export interface ContextMenuTriggerOptions {
  context: ContextMenuState;
  open: boolean;
  /** 根或本区域任一禁用。 */
  disabled?: boolean | undefined;
  filter?: ((target: Element) => boolean) | undefined;
  onOpen?: (() => void) | undefined;
  onOpenChange: (open: boolean) => void;
}

const EDITABLE = 'input, textarea, select, [contenteditable]:not([contenteditable="false"])';
/** 已经被内层触发区认领的事件,不论它开没开菜单。 */
const claimed = new WeakSet<Event>();

export function contextMenuTriggerBehavior(
  area: HTMLElement,
  initial: ContextMenuTriggerOptions,
): Behavior<ContextMenuTriggerOptions> {
  let options = initial;
  const { context } = options;
  const { menu } = context;
  const events = new AbortController();
  const { signal } = events;
  /** 右键按在遮挡层上:这次只关闭,系统菜单与新菜单都不出。 */
  let swallow = false;

  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);

  const allowed = (target: Element) =>
    !options.disabled && !target.closest(EDITABLE) && (options.filter?.(target) ?? true);

  function remember(): void {
    const focused = document.activeElement;
    context.focusBefore = focused instanceof HTMLElement && focused !== document.body ? focused : null;
  }

  function open(x: number, y: number): void {
    context.area = area;
    context.anchor = pointAnchor(x, y, area);
    area.setAttribute("data-open", "");
    options.onOpen?.();
    menu.requestOpen("first");
  }

  // 捕获阶段:按下还没有挪走焦点。
  area.addEventListener("pointerdown", remember, { capture: true, signal });
  area.addEventListener(
    "contextmenu",
    (event) => {
      if (claimed.has(event)) return;
      claimed.add(event);
      if (event.defaultPrevented || !allowed(event.target as Element)) return;
      event.preventDefault();
      open(event.clientX, event.clientY);
    },
    { signal },
  );
  area.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "ContextMenu" && !(event.key === "F10" && event.shiftKey)) return;
      const target = event.target as Element;
      if (event.defaultPrevented || !allowed(target)) return;
      // 同时拦下浏览器随这次按键发出的 `contextmenu`。
      event.preventDefault();
      event.stopPropagation();
      remember();
      const rect = target.getBoundingClientRect();
      const rtl = getComputedStyle(target).direction === "rtl";
      open(rtl ? rect.right - 8 : rect.left + 8, rect.bottom);
    },
    { signal },
  );
  window.addEventListener(
    "pointerdown",
    (event) => {
      swallow = event.button === 2 && (event.target as Element).closest?.(".zx-menu-shield[data-active]") != null;
    },
    { capture: true, signal },
  );
  // Windows 在松手后才发 `contextmenu`,那时遮挡层已经撤掉。
  window.addEventListener(
    "contextmenu",
    (event) => {
      if (!swallow) return;
      swallow = false;
      event.preventDefault();
      event.stopPropagation();
    },
    { capture: true, signal },
  );

  return {
    update(next) {
      options = next;
      menu.open = next.open;
      area.toggleAttribute("data-open", next.open && context.area === area);
    },
    destroy() {
      events.abort();
      area.removeAttribute("data-open");
      if (context.area === area) context.area = null;
    },
  };
}
