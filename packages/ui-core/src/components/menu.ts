/**
 * 菜单引擎:dropdown、context-menu、select、combobox、autocomplete、command-menu 共用。
 * 样式在 `styles/menu.css`,手感记录以 `components/dropdown/craft.md` 为底。
 *
 * 接缝:
 * - 焦点:`MenuPopupOptions.focus`。`rows`(默认)是真实焦点落在行上;`none` 时焦点不动
 *   (combobox 一类),键盘由输入框自己处理,用 `handle.list.setActive`、`enabledItems` 移动高亮。
 * - 锚点:默认是触发元素;右键菜单用 `anchor: () => pointAnchor(x, y)`,并给 `returnFocus`。
 * - 过滤:引擎不过滤。使用者只渲染命中的行;`filterByQuery`、`canCreate` 是现成的纯函数。
 * - 选中后延迟关闭(select):`selectCloseDelay`。打开时聚焦哪一行:`initialItem`。
 *
 * 标记。弹层只在打开或退场中时渲染,挂到 `document.body`(或预览用的 portal 容器),
 * 子菜单的弹层同样挂在那里,不嵌在父弹层里。`[...]` 是条件部件:
 *
 * ```
 * [<div {...menuShieldAttrs()} />]                      只有根菜单;必须紧挨在 positioner 前面
 * <div {...menuPositionerAttrs({ sub })}>               ← menuPopupBehavior(这个元素)
 *   <div {...menuPopupAttrs(...)}>
 *     <div data-part="viewport">
 *       <div data-part="list">
 *         [<div {...menuSearchAttrs()}>                 ← menuSearchBehavior;必须是 list 的第一个子元素
 *            <svg>glyphs.search</svg>
 *            <input type="text" {...menuSearchInputAttrs(...)} value placeholder
 *                   autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" />
 *          </div>]
 *         非 multiple:<div data-part="indicator" aria-hidden="true" />
 *         multiple:   <div data-part="merge-layer" aria-hidden="true" />
 *         <div data-part="highlight" aria-hidden="true" />
 *         行、分组标题、分隔线、[无结果提示]
 *       </div>
 *     </div>
 *     <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 *   </div>
 * </div>
 *
 * 行
 * <div {...menuItemAttrs(...)}>                         ← menuItemBehavior;框架不要另绑 click
 *   [<span data-part="leading">{leading}</span>]
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="text">
 *     <span aria-hidden="true">{label}</span>           按 semibold 占宽
 *     <span>{label}</span>
 *   </span>
 *   [checked 给了(哪怕是 false)就渲染:
 *     <span data-part="check" aria-hidden="true">
 *       <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
 *            stroke-linecap="round" stroke-linejoin="round"><path d={menuCheckPath} pathLength="1" /></svg>
 *     </span>]
 *   [<span {...kbdGroupAttrs()} dir="ltr" data-part="shortcut" aria-hidden="true">
 *      按 kbdGroupCaps(shortcut, mac) 逐项 <kbd {...kbdAttrs({ text: cap })}>{cap}</kbd>(见 kbd.ts)
 *    </span>]
 * </div>
 *
 * 子菜单触发行:同上,属性换成 menuSubTriggerAttrs,行为换成 menuSubTriggerBehavior,
 * 末尾加 <span data-part="chevron" aria-hidden="true"><svg>glyphs.chevronRight</svg></span>。
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { frame, isAnimating, now } from "../motion";
import { inheritContext, isDisabled, part, queryItems } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as indicator from "../primitives/indicator";
import * as layer from "../primitives/layer";
import * as merge from "../primitives/merge";
import { lastInput, trackModality } from "../primitives/modality";
import * as position from "../primitives/position";
import * as presence from "../primitives/presence";
import { behavior as menuScrollbarBehavior } from "../primitives/scrollbar";
import * as scrollFade from "../primitives/scroll-fade";
import { spring } from "../tokens";

export type MenuSize = "default" | "compact";
export type MenuSide = presence.Side;
export type MenuAlign = position.Align;
export type { VirtualElement } from "../primitives/position";
/** `track` 是 `[data-part="scrollbar"]`,见 `primitives/scrollbar.ts`。 */
export { menuScrollbarBehavior };
/** 打开后焦点落在哪里。 */
export type MenuIntent = "first" | "last" | "none";

const ITEM = "[data-zx-item]";
const LIST = "data-zx-list";
const SELECT_EVENT = "zx-menu-select";
/** 悬停打开前指针要静止的时间。 */
const HOVER_DELAY = 100;
/** 按下到松开超过它才算拖选;悬停打开后这么久之内的点击不选任何行。 */
const PRESS_GUARD = 200;
const TYPEAHEAD_RESET = 0.5;

/* ── 纯函数 ── */

/** 行尾勾的路径(24 视口,线宽 2)。 */
export const menuCheckPath = "M4 12 L9 17 L20 6";

/** 菜单面板的表面层级:比所在表面高 2 级,最高 8。子级弹层以它作 `substrate`。 */
export function menuSurface(substrate = 1): number {
  return Math.min(substrate + 2, 8);
}

/** `id` 是框架生成的稳定 id;trigger(或子菜单触发行)与面板的 id 由它派生。 */
export function menuIds(id: string): { trigger: string; content: string } {
  return { trigger: `${id}-trigger`, content: `${id}-content` };
}

export interface Typeahead {
  /** 上一次按键还在 500ms 内:此时空格算查找内容。 */
  readonly pending: boolean;
  /** 返回命中的下标,没有则 -1。`current` 是当前行下标,-1 表示没有。 */
  search(key: string, labels: readonly string[], current: number): number;
}

export function createTypeahead(): Typeahead {
  let typed = "";
  let at = -Infinity;
  /** 这次连续输入开始时所在的行。 */
  let origin = -1;
  return {
    get pending() {
      return typed !== "" && now() - at <= TYPEAHEAD_RESET;
    },
    search(key, labels, current) {
      const time = now();
      if (time - at > TYPEAHEAD_RESET) {
        typed = "";
        origin = current;
      }
      at = time;
      typed += key.toLowerCase();
      // 连按同一个字母:在以它开头的项之间轮换。
      const repeated = [...typed].every((char) => char === typed[0]);
      const needle = repeated ? typed.charAt(0) : typed;
      const start = (repeated ? current : origin) + 1;
      for (let i = 0; i < labels.length; i++) {
        const index = (start + i) % labels.length;
        if (labels[index]?.trim().toLowerCase().startsWith(needle)) return index;
      }
      return -1;
    },
  };
}

/** 不区分大小写的包含匹配,保持原顺序。 */
export function filterByQuery<T>(items: readonly T[], query: string, textOf: (item: T) => string): T[] {
  const needle = query.trim().toLowerCase();
  return needle ? items.filter((item) => textOf(item).toLowerCase().includes(needle)) : [...items];
}

/** 查询非空且与任何标签都不完全相同时,可以由它新建一项(排在所有匹配之后)。 */
export function canCreate(query: string, labels: Iterable<string>): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) return false;
  for (const label of labels) {
    if (label.toLowerCase() === needle) return false;
  }
  return true;
}

export function createItemLabel(query: string): string {
  return `Create “${query.trim()}”`;
}

/** 视口坐标上的 0×0 锚点(右键菜单)。 */
export function pointAnchor(x: number, y: number, contextElement?: Element): position.VirtualElement {
  return {
    getBoundingClientRect: () => new DOMRect(x, y, 0, 0),
    ...(contextElement && { contextElement }),
  };
}

/** `list` 里可用的行,按文档顺序。 */
export function enabledItems(list: HTMLElement): HTMLElement[] {
  return queryItems(list, ITEM, LIST).filter((item) => !isDisabled(item) && !item.closest("[hidden]"));
}

function itemOf(node: EventTarget | null, list: HTMLElement): HTMLElement | null {
  const item = node instanceof Element ? node.closest<HTMLElement>(ITEM) : null;
  return item && item.closest(`[${LIST}]`) === list ? item : null;
}

/* ── 属性 ── */

export interface MenuItemOptions {
  /** 行的稳定唯一标识。 */
  value: string;
  /** 行文字,也用于 typeahead 和可访问名称。 */
  label: string;
  /** 给了(哪怕是 `false`)就是可选行。框架的可选布尔属性默认值要保持 `undefined`。 */
  checked?: boolean | undefined;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
  /** 默认 `true`;`multiple` 面板里的可选行默认 `false`。 */
  closeOnClick?: boolean | undefined;
}

export function menuItemAttrs(options: MenuItemOptions & { multiple?: boolean | undefined }): Attrs {
  const { value, label, checked, disabled, destructive, multiple } = options;
  const checkable = checked !== undefined;
  const close = options.closeOnClick ?? !(multiple && checkable);
  return {
    role: checkable ? (multiple ? "menuitemcheckbox" : "menuitemradio") : "menuitem",
    tabindex: -1,
    "data-part": "item",
    "data-zx-item": "",
    "data-zx-label": label,
    "data-value": value,
    "data-selected": flag(checked),
    "data-disabled": flag(disabled),
    "data-destructive": flag(destructive),
    "data-keep-open": flag(!close),
    "aria-label": label,
    "aria-checked": checkable ? String(checked) : undefined,
    "aria-disabled": disabled ? "true" : undefined,
  };
}

export interface MenuOptionAttrsOptions {
  /** `aria-activedescendant` 指向它(虚拟焦点的列表)。 */
  id?: string | undefined;
  value: string;
  label: string;
  /** 不给就不写 `aria-selected`(由行为按高亮写,或本来没有选中态)。 */
  selected?: boolean | undefined;
  disabled?: boolean | undefined;
  /** 点选后弹层不自己关:开合由调用方决定。 */
  keepOpen?: boolean | undefined;
}

/** `role="option"` 的行(select、combobox、autocomplete),行为同 `menuItemBehavior`。 */
export function menuOptionAttrs({ id, value, label, selected, disabled, keepOpen }: MenuOptionAttrsOptions): Attrs {
  return {
    id,
    role: "option",
    tabindex: -1,
    "data-part": "item",
    "data-zx-item": "",
    "data-zx-label": label,
    "data-value": value,
    "data-selected": flag(selected),
    "data-disabled": flag(disabled),
    "data-keep-open": flag(keepOpen),
    "aria-selected": selected === undefined ? undefined : String(selected),
    "aria-disabled": disabled ? "true" : undefined,
  };
}

/** 参与原生表单的隐藏 `<select>`。 */
export function menuNativeAttrs(): Attrs {
  return { class: "zx-menu-native", "data-part": "native", tabindex: -1, "aria-hidden": "true" };
}

export interface MenuSubTriggerAttrsOptions {
  id: string;
  open: boolean;
  value: string;
  label: string;
  disabled?: boolean | undefined;
}

export function menuSubTriggerAttrs({ id, open, value, label, disabled }: MenuSubTriggerAttrsOptions): Attrs {
  const ids = menuIds(id);
  return {
    ...menuItemAttrs({ value, label, disabled }),
    id: ids.trigger,
    "aria-haspopup": "menu",
    "aria-expanded": String(open),
    "aria-controls": open ? ids.content : undefined,
  };
}

export interface MenuPopupAttrsOptions {
  id: string;
  sub?: boolean | undefined;
  size?: MenuSize | undefined;
  /** 所在表面的层级,页面是 1。 */
  substrate?: number | undefined;
}

export function menuPopupAttrs({ id, sub, size, substrate }: MenuPopupAttrsOptions): Attrs {
  const ids = menuIds(id);
  return {
    class: "zx-menu zx-menu-popup",
    id: ids.content,
    role: "menu",
    tabindex: -1,
    "aria-labelledby": ids.trigger,
    "data-part": "popup",
    "data-sub": flag(sub),
    "data-surface": String(menuSurface(substrate)),
    "data-zx-size": size,
  };
}

export function menuPositionerAttrs({ sub }: { sub?: boolean | undefined } = {}): Attrs {
  return { class: "zx-menu-positioner", "data-part": "positioner", "data-sub": flag(sub) };
}

export function menuShieldAttrs(): Attrs {
  return { class: "zx-menu-shield", "data-part": "shield", "aria-hidden": "true" };
}

export function menuSearchAttrs(): Attrs {
  return { "data-part": "search" };
}

export function menuSearchInputAttrs(options: { placeholder?: string | undefined; autoFocus?: boolean | undefined } = {}): Attrs {
  return {
    role: "searchbox",
    "aria-label": options.placeholder ?? "Search…",
    "data-part": "input",
    "data-autofocus": flag(options.autoFocus ?? true),
  };
}

export function menuLabelAttrs(): Attrs {
  return { "data-part": "group-label" };
}

export function menuSeparatorAttrs(): Attrs {
  return { role: "separator", "data-part": "separator" };
}

export function menuEmptyAttrs(): Attrs {
  return { role: "status", "aria-live": "polite", "data-part": "empty" };
}

/* ── 菜单树 ── */

/** 一个菜单(根或子菜单)在各行为之间共享的状态。框架只负责创建和传递。 */
export class Menu {
  readonly parent: Menu | null;
  readonly children = new Set<Menu>();
  /** trigger 或子菜单触发行。 */
  anchor: Element | null = null;
  /** 弹层的定位元素,挂着时才有。 */
  popup: HTMLElement | null = null;
  /** 常驻面板:自己关不掉,只收起子菜单。 */
  inline = false;
  open = false;
  intent: MenuIntent | null = null;
  /** 悬停打开的预览:焦点不动,没有遮挡层。 */
  preview = false;
  openedAt = 0;
  /** 下一次关闭不归还焦点。 */
  quiet = false;
  /** 指针正在穿过安全区去往本菜单。 */
  guard = false;
  setOpen: (open: boolean) => void = () => {};
  /** 把预览固定成普通打开。 */
  pin: (focus: boolean) => void = () => {};
  focusFirst: () => void = () => {};
  /** 子菜单收起后,把高亮交给合适的行。 */
  handoff: () => void = () => {};

  constructor(parent: Menu | null = null) {
    this.parent = parent;
  }

  requestOpen(intent: MenuIntent): void {
    this.intent = intent;
    this.open = true;
    this.setOpen(true);
  }

  requestClose(): void {
    this.open = false;
    this.setOpen(false);
  }

  /** 这棵弹层树里最外面的那个:根菜单,或常驻面板的第一级子菜单。 */
  head(): Menu {
    let menu: Menu = this;
    while (menu.parent && !menu.parent.inline) menu = menu.parent;
    return menu;
  }

  /** 整棵弹层一起关。`quiet`:焦点留在用户去的地方。 */
  closeTree(quiet = false): void {
    const head = this.head();
    head.quiet = quiet;
    head.requestClose();
  }

  nodes(): Element[] {
    const nodes: Element[] = [];
    if (this.anchor) nodes.push(this.anchor);
    if (this.popup) nodes.push(this.popup);
    for (const child of this.children) nodes.push(...child.nodes());
    return nodes;
  }

  contains(node: Node): boolean {
    return this.nodes().some((element) => element.contains(node));
  }
}

/** 根菜单不传 `parent`;子菜单传它所在菜单(或常驻面板)的那一个。 */
export function createMenu(parent: Menu | null = null): Menu {
  return new Menu(parent);
}

function openChild(menu: Menu): Menu | null {
  for (const child of menu.children) if (child.open) return child;
  return null;
}

function closeChildren(menu: Menu, keep: Element | null): void {
  for (const child of menu.children) if (child.open && child.anchor !== keep) child.requestClose();
}

function openSub(parent: Menu, child: Menu): void {
  if (child.anchor && isDisabled(child.anchor)) return;
  closeChildren(parent, child.anchor);
  if (child.open && child.popup) child.focusFirst();
  else child.requestOpen("first");
}

/* ── 列表:高亮与选中背景 ── */

export interface MenuListOptions {
  multiple?: boolean | undefined;
  /** 指针点亮行时把真实焦点也移过去。虚拟焦点和常驻面板保持 `false`。 */
  focusOnHover?: boolean | undefined;
  /** 返回非空时高亮只能停在它上面(子菜单开着时的触发行、退场中的面板)。 */
  held?: (() => HTMLElement | null) | undefined;
  /** 高亮换行或熄灭。 */
  onActiveChange?: ((item: HTMLElement | null) => void) | undefined;
}

export interface MenuListHandle extends Behavior<MenuListOptions> {
  readonly active: HTMLElement | null;
  setActive(item: HTMLElement | null): void;
}

export function menuListBehavior(list: HTMLElement, initial: MenuListOptions = {}): MenuListHandle {
  // `onActiveChange` 只报告最终停住的行:被 `held` 拉回去的那一下不算。
  let options = initial;
  let multiple = options.multiple ?? false;
  const createSelected = () => (multiple ? merge.behavior(list) : indicator.behavior(list));
  let selected: Behavior<object> = createSelected();

  const hoverOptions = (): highlight.HighlightOptions => ({
    focusOnHover: options.focusOnHover ?? false,
    // 选中行照常悬停(在选中背景上再叠一层);不给 `from`,高亮永远不从选中行出发。
    isSelected: () => false,
    onActiveChange: (item) => {
      const held = options.held?.();
      if (held && item !== held && held.isConnected) hover.setActive(held);
      else options.onActiveChange?.(item);
    },
  });
  const hover = highlight.behavior(list, hoverOptions());
  if (options.focusOnHover) list.tabIndex = -1;

  const events = new AbortController();
  // 焦点在搜索框里时没有任何行亮着,Enter 因此选不中任何东西。
  list.addEventListener(
    "focusin",
    (event) => {
      if ((event.target as Element).matches("input, textarea")) hover.setActive(null);
    },
    { signal: events.signal },
  );

  return {
    get active() {
      return hover.active;
    },
    setActive: (item) => hover.setActive(item),
    update(next) {
      options = next;
      if ((next.multiple ?? false) !== multiple) {
        multiple = next.multiple ?? false;
        selected.destroy();
        selected = createSelected();
      } else selected.update({});
      if (next.focusOnHover) list.tabIndex = -1;
      hover.update(hoverOptions());
    },
    destroy() {
      events.abort();
      selected.destroy();
      hover.destroy();
    },
  };
}

/* ── 键盘 ── */

function focusRow(handle: MenuListHandle, item: HTMLElement | undefined): void {
  if (!item) return;
  handle.setActive(item);
  item.focus({ preventScroll: true });
  item.scrollIntoView({ block: "nearest" });
}

function focusSearch(input: HTMLInputElement): void {
  input.focus({ preventScroll: true });
  input.setSelectionRange(input.value.length, input.value.length);
}

interface KeyContext {
  menu: Menu | null;
  list: HTMLElement;
  handle: MenuListHandle;
  typeahead: Typeahead | null;
  loop: boolean;
  /** 常驻面板:左右键也在行间移动。 */
  horizontal: boolean;
}

function rowKeydown(event: KeyboardEvent, { menu, list, handle, typeahead, loop, horizontal }: KeyContext): void {
  if (event.defaultPrevented || event.isComposing || event.keyCode === 229) return;
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const target = event.target as Element;
  if (target.matches("input, textarea") || target.closest('[data-part="leading"]')) return;

  const { key } = event;
  const items = enabledItems(list);
  const current = itemOf(document.activeElement, list) ?? handle.active;
  const at = current ? items.indexOf(current) : -1;
  const search = list.querySelector<HTMLInputElement>(':scope > [data-part="search"] input');
  const rtl = getComputedStyle(list).direction === "rtl";
  const forward = rtl ? "ArrowLeft" : "ArrowRight";
  const back = rtl ? "ArrowRight" : "ArrowLeft";
  const child = menu && current ? [...menu.children].find((sub) => sub.anchor === current) : undefined;

  function go(item: HTMLElement | undefined): void {
    if (menu && item) closeChildren(menu, item);
    focusRow(handle, item);
  }

  if (menu && child && key === forward) {
    event.preventDefault();
    openSub(menu, child);
    return;
  }
  if (menu?.parent && key === back) {
    event.preventDefault();
    menu.requestClose();
    if (menu.anchor instanceof HTMLElement) menu.anchor.focus({ preventScroll: true });
    return;
  }

  const step =
    key === "ArrowDown" || (horizontal && key === forward)
      ? 1
      : key === "ArrowUp" || (horizontal && key === back)
        ? -1
        : 0;
  if (step !== 0) {
    event.preventDefault();
    // 有搜索框时,它是行组成的环上的一站。
    if (search && at >= 0 && at === (step > 0 ? items.length - 1 : 0)) {
      focusSearch(search);
      const viewport = list.parentElement;
      if (viewport?.getAttribute("data-part") === "viewport") viewport.scrollTop = 0;
      return;
    }
    let next = at < 0 ? (step > 0 ? 0 : items.length - 1) : at + step;
    if (loop) next = (next + items.length) % items.length;
    go(items[next]);
    return;
  }
  if (key === "Home" || key === "PageUp" || key === "End" || key === "PageDown") {
    event.preventDefault();
    go(items[key === "Home" || key === "PageUp" ? 0 : items.length - 1]);
    return;
  }
  if (key === "Enter" || (key === " " && !typeahead?.pending)) {
    event.preventDefault();
    if (menu && child) openSub(menu, child);
    else current?.click();
    return;
  }
  if (search) {
    // 不阻止默认行为:焦点换过去后,这次按键的字符或删除落在输入框里。
    if (key === "Backspace" || (key.length === 1 && key !== " ")) {
      event.stopPropagation();
      focusSearch(search);
    }
    return;
  }
  if (typeahead && key.length === 1) {
    event.preventDefault();
    const labels = items.map((item) => item.getAttribute("data-zx-label") ?? item.textContent ?? "");
    go(items[typeahead.search(key, labels, at)]);
  }
}

/** 带子菜单的列表:指针或焦点换行时收起别的子菜单,收起后交还高亮。 */
function submenuHost(menu: Menu, list: HTMLElement, handle: MenuListHandle, signal: AbortSignal): void {
  let point: { x: number; y: number } | null = null;
  document.addEventListener("pointermove", (event) => (point = { x: event.clientX, y: event.clientY }), {
    capture: true,
    passive: true,
    signal,
  });

  function follow(event: Event): void {
    const item = itemOf(event.target, list);
    if (!item) return;
    for (const child of menu.children) {
      // 指针还在安全区里时由安全区决定。
      if (child.open && !child.guard && child.anchor !== item) child.requestClose();
    }
  }
  list.addEventListener("pointerover", follow, { signal });
  list.addEventListener("focusin", follow, { signal });

  menu.handoff = () => {
    if (!menu.open) return;
    let item = itemOf(document.activeElement, list);
    if (!item && point) item = itemOf(document.elementFromPoint(point.x, point.y), list);
    handle.setActive(item);
  };
}

/* ── 安全区 ── */

interface Box {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

/** 换到"弹层在右侧"的坐标系,四个方向共用一套判断。 */
function orient(side: MenuSide, x: number, y: number): [number, number] {
  if (side === "left") return [-x, y];
  if (side === "bottom") return [y, x];
  if (side === "top") return [-y, x];
  return [x, y];
}

function orientBox(side: MenuSide, { left, right, top, bottom }: DOMRect): Box {
  const [x1, y1] = orient(side, left, top);
  const [x2, y2] = orient(side, right, bottom);
  return { left: Math.min(x1, x2), right: Math.max(x1, x2), top: Math.min(y1, y2), bottom: Math.max(y1, y2) };
}

function inBox({ left, right, top, bottom }: Box, x: number, y: number): boolean {
  return x >= left && x <= right && y >= top && y <= bottom;
}

function inPolygon(points: readonly (readonly [number, number])[], x: number, y: number): boolean {
  let inside = false;
  for (let i = 0, j = points.length - 1; i < points.length; j = i++) {
    const [xi, yi] = points[i] as [number, number];
    const [xj, yj] = points[j] as [number, number];
    if (yi >= y !== yj >= y && x <= ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

interface SafeArea {
  /** 指针离开触发元素时调用。 */
  leave(event: PointerEvent): void;
  stop(): void;
}

/** 指针从触发元素斜着移向弹层时不关闭它。期间整页不接收指针事件。 */
function createSafeArea(
  menu: Menu,
  trigger: HTMLElement,
  close: () => void,
  closeDelay: () => number = () => 0,
): SafeArea {
  let listeners: AbortController | null = null;
  let originX = 0;
  let originY = 0;
  let lastX = 0;
  let lastY = 0;
  let lastTime = 0;
  let landed = false;
  let blocked: HTMLElement | null = null;
  let idle: number | undefined;
  let pending: number | undefined;

  function block(): void {
    blocked = menu.popup;
    document.body.style.pointerEvents = "none";
    // 遮挡层自己写了 `pointer-events`,靠这个属性关掉。
    document.body.setAttribute("data-zx-safe-area", "");
    trigger.style.pointerEvents = "auto";
    if (blocked) blocked.style.pointerEvents = "auto";
  }

  function unblock(): void {
    if (!document.body.hasAttribute("data-zx-safe-area")) return;
    document.body.style.pointerEvents = "";
    document.body.removeAttribute("data-zx-safe-area");
    trigger.style.pointerEvents = "";
    if (blocked) blocked.style.pointerEvents = "";
    blocked = null;
  }

  function stop(): void {
    if (!listeners) return;
    listeners.abort();
    listeners = null;
    clearTimeout(idle);
    clearTimeout(pending);
    pending = undefined;
    unblock();
    menu.guard = false;
  }

  function finish(): void {
    stop();
    close();
  }

  function dismiss(): void {
    const delay = closeDelay();
    if (delay > 0) pending ??= window.setTimeout(finish, delay);
    else finish();
  }

  function keep(): void {
    clearTimeout(pending);
    pending = undefined;
  }

  function move(event: PointerEvent): void {
    const { clientX, clientY, timeStamp } = event;
    clearTimeout(idle);
    const popup = menu.popup && menu.popup.style.visibility !== "hidden" ? menu.popup : null;
    const popupRect = popup?.getBoundingClientRect();
    if (popupRect && inBox(popupRect, clientX, clientY)) {
      landed = true;
      keep();
      unblock();
      return;
    }
    const triggerRect = trigger.getBoundingClientRect();
    if (inBox(triggerRect, clientX, clientY)) {
      stop();
      return;
    }
    if (popup && popup !== blocked && document.body.hasAttribute("data-zx-safe-area")) block();

    /** 判定仍在路上:菜单外面的列表不能看到这次移动。 */
    const hold = () => {
      keep();
      if (!menu.contains(event.target as Node)) event.stopPropagation();
    };
    if (!popup || !popupRect || openChild(menu)) {
      hold();
      return;
    }
    const side = (popup.getAttribute("data-side") ?? "right") as MenuSide;
    const [ax, ay] = orient(side, originX, originY);
    const [x, y] = orient(side, clientX, clientY);
    const from = orientBox(side, triggerRect);
    const to = orientBox(side, popupRect);
    // 从背向弹层的一侧离开。
    if (ax <= from.left + 1) return dismiss();
    const short = to.bottom - to.top < from.bottom - from.top ? to : from;
    if (inBox({ left: from.right - 1, right: to.left + 1, top: short.top, bottom: short.bottom }, x, y)) return hold();
    if (landed) return dismiss();
    const elapsed = timeStamp - lastTime;
    const travelled = Math.hypot(clientX - lastX, clientY - lastY);
    lastX = clientX;
    lastY = clientY;
    lastTime = timeStamp;
    // 停下来了,不是在赶路。
    if (elapsed > 0 && travelled / elapsed < 0.1) return dismiss();

    const taller = to.bottom - to.top > from.bottom - from.top;
    const spread = taller ? 0.25 : 2;
    const below = ay > (to.top + to.bottom) / 2;
    const near = to.left + 0.5;
    const polygon: [number, number][] = [
      [ax - 0.5, ay + (taller || below ? spread : -spread)],
      [ax - 0.5, ay - (taller || !below ? spread : -spread)],
      [!taller && !below ? to.right : near, to.top],
      [!taller && below ? to.right : near, to.bottom],
    ];
    if (!inPolygon(polygon, x, y)) return dismiss();
    hold();
    idle = window.setTimeout(dismiss, 40);
  }

  return {
    leave(event) {
      if (event.pointerType === "touch" || !menu.open) return;
      stop();
      originX = lastX = event.clientX;
      originY = lastY = event.clientY;
      lastTime = event.timeStamp;
      landed = false;
      menu.guard = true;
      block();
      listeners = new AbortController();
      const { signal } = listeners;
      document.addEventListener("pointermove", move, { capture: true, signal });
      window.addEventListener(
        "pointerdown",
        (press) => {
          if (!document.body.hasAttribute("data-zx-safe-area")) return;
          const target = press.target as Node;
          if (trigger.contains(target) || menu.popup?.contains(target)) return;
          // 整页本来就不接收指针:这次按压不能被当成点了外部。
          press.stopPropagation();
          press.preventDefault();
          stop();
        },
        { capture: true, signal },
      );
    },
    stop,
  };
}

/* ── 行 ── */

export interface MenuItemBehaviorOptions {
  onSelect?: (() => void) | undefined;
}

/** 行的激活:点击、Enter、Space、缝隙点击、拖选松开都走这一个入口。 */
export function menuItemBehavior(row: HTMLElement, initial: MenuItemBehaviorOptions = {}): Behavior<MenuItemBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  row.addEventListener(
    "click",
    (event) => {
      if (isDisabled(row) || (event.target as Element).closest('[data-part="leading"]')) return;
      const close = !row.hasAttribute("data-keep-open");
      options.onSelect?.();
      if (close) row.dispatchEvent(new CustomEvent(SELECT_EVENT, { bubbles: true }));
    },
    { signal: events.signal },
  );
  return {
    update(next) {
      options = next;
    },
    destroy: () => events.abort(),
  };
}

/* ── 搜索框 ── */

export interface MenuSearchOptions {
  /** 弹层的打开状态;常驻面板不传(不做清空)。 */
  open?: boolean | undefined;
  value: string;
  /** 默认 `true`。 */
  clearOnClose?: boolean | undefined;
  onValueChange: (value: string) => void;
}

export function menuSearchBehavior(band: HTMLElement, initial: MenuSearchOptions): Behavior<MenuSearchOptions> {
  let options = initial;
  const input = band.querySelector("input");
  const events = new AbortController();
  const { signal } = events;

  function clear(): void {
    if (options.open !== undefined && (options.clearOnClose ?? true) && options.value !== "") options.onValueChange("");
  }

  // 整条带子都是输入框的热区。
  band.addEventListener(
    "pointerdown",
    (event) => {
      if (event.target === input) return;
      event.preventDefault();
      input?.focus({ preventScroll: true });
    },
    { signal },
  );
  band.addEventListener(
    "keydown",
    (event) => {
      if (event.target !== input) return;
      if (event.isComposing || event.keyCode === 229) {
        event.stopPropagation();
        return;
      }
      // 这两个归菜单处理。
      if (event.key === "Escape" || event.key === "Tab") return;
      event.stopPropagation();
      if (event.key === "Enter") {
        event.preventDefault();
        return;
      }
      if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
      const list = band.closest<HTMLElement>(`[${LIST}]`);
      if (!list) return;
      event.preventDefault();
      const items = enabledItems(list);
      const item = items[event.key === "ArrowDown" ? 0 : items.length - 1];
      item?.focus({ preventScroll: true });
      item?.scrollIntoView({ block: "nearest" });
    },
    { signal },
  );
  clear();

  return {
    update(next) {
      const reopened = next.open === true && options.open === false;
      options = next;
      if (reopened) clear();
    },
    destroy() {
      events.abort();
      clear();
    },
  };
}

/* ── trigger ── */

export interface MenuTriggerOptions {
  menu: Menu;
  open: boolean;
  disabled?: boolean | undefined;
  openOnHover?: boolean | undefined;
  /** ms,默认 100。 */
  delay?: number | undefined;
  /** ms,默认 0。 */
  closeDelay?: number | undefined;
  onOpenChange: (open: boolean) => void;
}

export function menuTriggerBehavior(trigger: HTMLElement, initial: MenuTriggerOptions): Behavior<MenuTriggerOptions> {
  trackModality();
  let options = initial;
  const { menu } = options;
  const events = new AbortController();
  const { signal } = events;
  /** 鼠标按下已经处理过开合,随后的 `click` 忽略。 */
  let pressed = false;
  let drag: AbortController | null = null;
  let hoverTimer: number | undefined;
  const area = createSafeArea(
    menu,
    trigger,
    () => {
      if (menu.preview) menu.requestClose();
    },
    () => options.closeDelay ?? 0,
  );

  menu.anchor = trigger;
  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);

  function disabled(): boolean {
    return !!options.disabled || isDisabled(trigger);
  }

  function open(intent: MenuIntent, preview = false): void {
    clearTimeout(hoverTimer);
    menu.preview = preview;
    menu.openedAt = performance.now();
    menu.requestOpen(intent);
  }

  function pin(): void {
    area.stop();
    menu.preview = false;
    menu.pin(true);
  }

  /** 按住拖到某一行松开,等于点了它;松在外面关闭,松在 trigger 上保持打开。 */
  function trackRelease(downAt: number): void {
    drag?.abort();
    drag = new AbortController();
    const release = drag;
    document.addEventListener(
      "pointerup",
      (event) => {
        release.abort();
        const hit = document.elementFromPoint(event.clientX, event.clientY);
        if (hit && trigger.contains(hit)) return;
        // 松在别处不会再有 `click`。
        pressed = false;
        if (!hit || !menu.contains(hit)) {
          menu.closeTree(true);
          return;
        }
        if (event.timeStamp - downAt <= PRESS_GUARD || hit.closest('[data-part="leading"]')) return;
        const row = hit.closest<HTMLElement>(ITEM);
        if (row && !isDisabled(row)) row.click();
      },
      { capture: true, signal: release.signal },
    );
    document.addEventListener("pointercancel", () => release.abort(), { signal: release.signal });
  }

  trigger.addEventListener(
    "pointerdown",
    (event) => {
      pressed = false;
      if (event.pointerType === "touch" || event.button !== 0 || event.ctrlKey || disabled()) return;
      pressed = true;
      clearTimeout(hoverTimer);
      if (options.open && menu.preview) return pin();
      if (options.open) return menu.requestClose();
      open("first");
      trackRelease(event.timeStamp);
    },
    { signal },
  );
  // 焦点交给弹层,trigger 不在按下时抢走它,拖选也不选中页面文字。
  trigger.addEventListener(
    "mousedown",
    (event) => {
      if (pressed) event.preventDefault();
    },
    { signal },
  );
  trigger.addEventListener(
    "click",
    () => {
      // 触屏轻点和读屏的虚拟点击走这里。
      if (pressed) {
        pressed = false;
        return;
      }
      if (disabled()) return;
      if (options.open && menu.preview) pin();
      else if (options.open) menu.requestClose();
      else open("first");
    },
    { signal },
  );
  trigger.addEventListener(
    "keydown",
    (event) => {
      const { key } = event;
      if (key !== "Enter" && key !== " " && key !== "ArrowDown" && key !== "ArrowUp") return;
      if (event.defaultPrevented || disabled()) return;
      event.preventDefault();
      pressed = false;
      if (event.repeat) return;
      const intent = key === "ArrowUp" ? "last" : "first";
      if (options.open && menu.preview) pin();
      else if (!options.open) open(intent);
      else if (key === "Enter" || key === " ") menu.requestClose();
      else menu.focusFirst();
    },
    { signal },
  );

  function rest(event: PointerEvent): void {
    if (!options.openOnHover || event.pointerType === "touch") return;
    clearTimeout(hoverTimer);
    if (options.open || disabled() || event.buttons !== 0) return;
    hoverTimer = window.setTimeout(() => open("none", true), options.delay ?? HOVER_DELAY);
  }

  trigger.addEventListener(
    "pointerenter",
    (event) => {
      area.stop();
      rest(event);
    },
    { signal },
  );
  trigger.addEventListener("pointermove", rest, { signal });
  trigger.addEventListener(
    "pointerleave",
    (event) => {
      clearTimeout(hoverTimer);
      if (options.open && menu.preview) area.leave(event);
    },
    { signal },
  );

  return {
    update(next) {
      options = next;
      menu.open = next.open;
      if (!next.open) area.stop();
    },
    destroy() {
      events.abort();
      drag?.abort();
      clearTimeout(hoverTimer);
      area.stop();
      if (menu.anchor === trigger) menu.anchor = null;
    },
  };
}

/* ── 子菜单触发行 ── */

export interface MenuSubTriggerOptions {
  /** 子菜单自己的 `Menu`(`createMenu(parent)`)。 */
  menu: Menu;
  open: boolean;
  disabled?: boolean | undefined;
  onOpenChange: (open: boolean) => void;
}

export function menuSubTriggerBehavior(row: HTMLElement, initial: MenuSubTriggerOptions): Behavior<MenuSubTriggerOptions> {
  trackModality();
  let options = initial;
  const { menu } = options;
  const events = new AbortController();
  const { signal } = events;
  let hoverTimer: number | undefined;
  const area = createSafeArea(menu, row, () => menu.requestClose());

  menu.anchor = row;
  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);
  menu.parent?.children.add(menu);

  function open(intent: MenuIntent): void {
    clearTimeout(hoverTimer);
    if (menu.parent) closeChildren(menu.parent, row);
    menu.requestOpen(intent);
  }

  function rest(event: PointerEvent): void {
    if (event.pointerType === "touch") return;
    clearTimeout(hoverTimer);
    if (menu.open || isDisabled(row)) return;
    hoverTimer = window.setTimeout(() => open("none"), HOVER_DELAY);
  }

  row.addEventListener(
    "pointerenter",
    (event) => {
      area.stop();
      rest(event);
    },
    { signal },
  );
  row.addEventListener("pointermove", rest, { signal });
  row.addEventListener(
    "pointerleave",
    (event) => {
      clearTimeout(hoverTimer);
      area.leave(event);
    },
    { signal },
  );
  row.addEventListener(
    "click",
    (event) => {
      if (isDisabled(row)) return;
      const intent = event.detail === 0 && lastInput() === "keyboard" ? "first" : "none";
      if (!menu.open) open(intent);
      else if (intent === "first") menu.focusFirst();
    },
    { signal },
  );

  return {
    update(next) {
      options = next;
      menu.open = next.open;
      if (!next.open) area.stop();
    },
    destroy() {
      events.abort();
      clearTimeout(hoverTimer);
      area.stop();
      menu.parent?.children.delete(menu);
      if (menu.anchor === row) menu.anchor = null;
    },
  };
}

/* ── 弹层 ── */

export interface MenuPopupOptions {
  menu: Menu;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** 退场播完(或兜底定时器到点):现在卸载。 */
  onExitComplete?: (() => void) | undefined;
  multiple?: boolean | undefined;
  /** 默认 `bottom`;子菜单默认朝阅读方向末端。 */
  side?: MenuSide | undefined;
  /** 默认 `start`。 */
  align?: MenuAlign | undefined;
  /** 默认 6。 */
  sideOffset?: number | undefined;
  /** 默认 0,子菜单 -4(第一行与触发行齐平)。 */
  alignOffset?: number | undefined;
  collisionBoundary?: Element | null | undefined;
  /** 默认 0。 */
  collisionPadding?: number | undefined;
  /** 面板宽度(px)。默认取 288 与 trigger 宽度的较大者,子菜单 224。 */
  width?: number | undefined;
  /** 默认是 trigger 或子菜单触发行。 */
  anchor?: (() => Element | position.VirtualElement | null | undefined) | undefined;
  /** 关闭后焦点回到谁,默认锚点元素。 */
  returnFocus?: (() => HTMLElement | null | undefined) | undefined;
  /** `none`:焦点不动,键盘由调用方处理。默认 `rows`。 */
  focus?: "rows" | "none" | undefined;
  /** 打开时聚焦的行,默认第一个可用行。 */
  initialItem?: ((items: HTMLElement[]) => HTMLElement | null | undefined) | undefined;
  /** 方向键首尾相接,默认 `true`。 */
  loop?: boolean | undefined;
  /** 选中一行后再停多久才关(ms),默认 0。 */
  selectCloseDelay?: number | undefined;
  /** 根菜单铺不铺遮挡层,默认 `true`。 */
  shield?: boolean | undefined;
  /** 放不下时翻转、平移,默认 `true`。 */
  avoidCollisions?: boolean | undefined;
  /** 高亮换行或熄灭。 */
  onActiveChange?: ((item: HTMLElement | null) => void) | undefined;
}

export interface MenuPopupHandle extends Behavior<MenuPopupOptions> {
  readonly list: MenuListHandle;
}

function required(root: HTMLElement, name: string): HTMLElement {
  const element = part(root, name);
  if (!element) throw new Error(`菜单缺少部件 ${name}`);
  return element;
}

function canScroll(element: Element, dx: number, dy: number): boolean {
  const style = getComputedStyle(element);
  const scrolls = (overflow: string) => overflow === "auto" || overflow === "scroll";
  if (dy !== 0 && scrolls(style.overflowY)) {
    if (dy < 0 ? element.scrollTop > 0 : element.scrollTop + element.clientHeight < element.scrollHeight - 1) return true;
  }
  if (dx !== 0 && scrolls(style.overflowX)) {
    const max = element.scrollWidth - element.clientWidth;
    const left = Math.abs(element.scrollLeft);
    const towardStart = style.direction === "rtl" ? dx > 0 : dx < 0;
    if (towardStart ? left > 0 : left < max - 1) return true;
  }
  return false;
}

export function menuPopupBehavior(positioner: HTMLElement, initial: MenuPopupOptions): MenuPopupHandle {
  trackModality();
  let options = initial;
  const { menu } = options;
  const sub = menu.parent !== null;
  const popup = required(positioner, "popup");
  const viewport = required(popup, "viewport");
  const list = required(viewport, "list");
  const track = part(popup, "scrollbar");
  const before = positioner.previousElementSibling;
  const shield = !sub && before instanceof HTMLElement && before.getAttribute("data-part") === "shield" ? before : null;

  let shown = false;
  let closing = false;
  let exited = false;
  let preview = false;
  let pendingFocus = false;
  let shieldPressed = false;
  let lastActive: HTMLElement | null = null;
  let lastFocused: HTMLElement | null = null;
  let heldHeight = 0;
  let layering: layer.LayerHandle | null = null;
  let whileOpen: AbortController | null = null;
  let selectTimer: number | undefined;
  let exitTimer: number | undefined;
  const events = new AbortController();
  const { signal } = events;
  const typeahead = createTypeahead();

  const virtual = () => options.focus === "none";
  const listOptions = (): MenuListOptions => ({
    multiple: options.multiple,
    focusOnHover: !virtual() && !preview,
    onActiveChange: options.onActiveChange,
    held: () => {
      if (closing) return lastActive;
      const anchor = openChild(menu)?.anchor;
      return anchor instanceof HTMLElement ? anchor : null;
    },
  });
  const hover = menuListBehavior(list, listOptions());
  submenuHost(menu, list, hover, signal);
  const scrollbar = track ? menuScrollbarBehavior(track, viewport) : null;

  // 搜索框挡住顶边,那一边不再渐隐。
  const fadeOptions = (): scrollFade.ScrollFadeOptions => {
    const search = list.querySelector(':scope > [data-part="search"]') !== null;
    viewport.toggleAttribute("data-search", search);
    return { edges: search ? "end" : "both" };
  };
  const fade = scrollFade.behavior(viewport, fadeOptions());

  const anchorOf = () => options.anchor?.() ?? menu.anchor;
  const contextOf = (): Element | null => {
    const anchor = anchorOf();
    if (!anchor) return null;
    return anchor instanceof Element ? anchor : (anchor.contextElement ?? null);
  };

  function inherit(): void {
    const source = contextOf();
    if (source) inheritContext(positioner, source);
  }

  function sizing(): void {
    if (options.width === undefined) positioner.style.removeProperty("--zx-menu-width");
    else positioner.style.setProperty("--zx-menu-width", `${options.width}px`);
  }

  function cutShield(): void {
    if (!shield) return;
    // 锚点处挖空:再按 trigger 落在 trigger 上,combobox 的字段照常可用。
    const rect = anchorOf()?.getBoundingClientRect();
    shield.style.clipPath =
      rect && rect.width > 0 && rect.height > 0
        ? `polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, ${rect.left}px ${rect.top}px, ${rect.left}px ${rect.bottom}px, ${rect.right}px ${rect.bottom}px, ${rect.right}px ${rect.top}px, ${rect.left}px ${rect.top}px)`
        : "";
  }

  function syncShield(): void {
    if (!shield) return;
    if (shown && !preview && options.shield !== false) {
      shield.setAttribute("data-active", "");
      cutShield();
    } else if (!shieldPressed) shield.removeAttribute("data-active");
  }

  function positionOptions(): position.PositionOptions & { boundary?: () => Element | null } {
    const source = contextOf();
    const rtl = source !== null && getComputedStyle(source).direction === "rtl";
    const { collisionBoundary } = options;
    return {
      anchor: anchorOf,
      side: options.side ?? (sub ? (rtl ? "left" : "right") : "bottom"),
      align: options.align ?? "start",
      offset: options.sideOffset ?? 6,
      alignOffset: options.alignOffset ?? (sub ? -4 : 0),
      padding: options.collisionPadding ?? 0,
      avoidCollisions: options.avoidCollisions,
      ...(collisionBoundary && { boundary: () => collisionBoundary }),
      onPlace: () => {
        if (shown) cutShield();
        focusStart();
      },
    };
  }

  function focusStart(): void {
    // 定位好之前不可见,聚焦不上;`onPlace` 会再来。
    if (!shown || !pendingFocus || positioner.style.visibility === "hidden") return;
    pendingFocus = false;
    const intent = menu.intent ?? (sub ? "none" : "first");
    menu.intent = null;
    if (virtual() || preview || intent === "none") return;
    const input = list.querySelector<HTMLInputElement>(':scope > [data-part="search"] [data-autofocus]');
    if (input) {
      hover.setActive(null);
      input.focus({ preventScroll: true });
      return;
    }
    const items = enabledItems(list);
    // 默认不落在已选行上:高亮不能从选中行起步再滑走。
    const item = intent === "last" ? items[items.length - 1] : (options.initialItem?.(items) ?? items[0]);
    if (item) focusRow(hover, item);
    else popup.focus({ preventScroll: true });
  }

  const returnTarget = () =>
    options.returnFocus?.() ?? (menu.anchor instanceof HTMLElement ? menu.anchor : null);

  function layerOptions(): layer.LayerOptions {
    return {
      onDismiss: (reason) => {
        if (reason === "escape") menu.requestClose();
        else menu.closeTree(true);
      },
      initialFocus: false,
      inside: () => menu.head().nodes(),
      backdrop: () => shield,
      returnFocus: returnTarget,
    };
  }

  function finishExit(): void {
    if (shown || exited) return;
    exited = true;
    clearTimeout(exitTimer);
    options.onExitComplete?.();
  }

  /** 后台标签页里动画停摆,靠定时器兜底卸载。 */
  function exitFallback(): void {
    exitTimer = window.setTimeout(() => {
      if (!document.hidden && isAnimating(popup)) exitFallback();
      else finishExit();
    }, spring.fast.exit * 1000 + 100);
  }

  function enter(): void {
    const reopening = closing;
    shown = true;
    closing = false;
    exited = false;
    clearTimeout(exitTimer);
    menu.open = true;
    preview = menu.preview;
    inherit();
    layering = layer.behavior(positioner, layerOptions());
    whileOpen = new AbortController();
    document.addEventListener(
      "focusin",
      (event) => {
        if (!preview && menu.head() === menu && !menu.contains(event.target as Node)) menu.closeTree(true);
      },
      { signal: whileOpen.signal },
    );
    // 退场途中重开:高亮在新位置原地淡入,不从关闭前那一行滑过去。
    if (reopening) hover.setActive(null);
    hover.update(listOptions());
    syncShield();
    pendingFocus = true;
    frame(focusStart);
  }

  function leave(): void {
    const inside = positioner.contains(document.activeElement);
    const quiet = menu.quiet || virtual() || ((sub || preview) && !inside);
    lastActive = hover.active;
    shown = false;
    closing = true;
    pendingFocus = false;
    clearTimeout(selectTimer);
    menu.quiet = false;
    menu.open = false;
    closeChildren(menu, null);
    whileOpen?.abort();
    layering?.update({ ...layerOptions(), returnFocus: quiet ? false : returnTarget });
    layering?.destroy();
    layering = null;
    preview = false;
    menu.preview = false;
    menu.intent = null;
    syncShield();
    if (sub) menu.parent?.handoff();
    exitFallback();
  }

  menu.popup = positioner;
  menu.setOpen = (open) => options.onOpenChange(open);
  menu.focusFirst = () => {
    menu.intent = "first";
    pendingFocus = true;
    focusStart();
  };
  menu.pin = (focus) => {
    if (!preview) return;
    preview = false;
    menu.preview = false;
    hover.update(listOptions());
    syncShield();
    if (focus) menu.focusFirst();
  };

  popup.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Tab") {
        if (virtual() || event.defaultPrevented) return;
        // 先把焦点放回触发处,浏览器再按页面顺序从那里走下一步。
        const head = menu.head();
        popup.inert = true;
        if (head.anchor instanceof HTMLElement) head.anchor.focus({ preventScroll: true });
        else options.returnFocus?.()?.focus({ preventScroll: true });
        menu.closeTree(true);
        return;
      }
      if (virtual()) return;
      rowKeydown(event, {
        menu,
        list,
        handle: hover,
        typeahead: list.querySelector(':scope > [data-part="search"]') ? null : typeahead,
        loop: options.loop ?? true,
        horizontal: false,
      });
    },
    { signal },
  );
  popup.addEventListener(
    "click",
    (event) => {
      if (!preview || performance.now() - menu.openedAt >= PRESS_GUARD) return;
      if (!(event.target as Element).closest(ITEM)) return;
      event.stopPropagation();
      event.preventDefault();
    },
    { capture: true, signal },
  );
  popup.addEventListener("pointerdown", () => menu.pin(false), { capture: true, signal });
  popup.addEventListener(
    SELECT_EVENT,
    () => {
      clearTimeout(selectTimer);
      const delay = options.selectCloseDelay ?? 0;
      if (delay > 0) selectTimer = window.setTimeout(() => menu.closeTree(), delay);
      else menu.closeTree();
    },
    { signal },
  );
  popup.addEventListener("focusin", (event) => (lastFocused = event.target as HTMLElement), { signal });
  // 捕获阶段跑在框架重新渲染之前:记下的是过滤前的可见高度。
  popup.addEventListener(
    "input",
    () => {
      if (list.querySelector(ITEM)) heldHeight = Math.min(list.offsetHeight, viewport.clientHeight);
    },
    { capture: true, signal },
  );

  window.addEventListener(
    "pointerdown",
    (event) => (shieldPressed = shield !== null && event.target === shield),
    { capture: true, signal },
  );
  for (const type of ["pointerup", "pointercancel"] as const) {
    window.addEventListener(
      type,
      () => {
        if (!shieldPressed) return;
        shieldPressed = false;
        syncShield();
      },
      { signal },
    );
  }
  shield?.addEventListener("contextmenu", (event) => event.preventDefault(), { signal });
  shield?.addEventListener(
    "wheel",
    (event) => {
      shield.style.pointerEvents = "none";
      let target = document.elementFromPoint(event.clientX, event.clientY);
      shield.style.pointerEvents = "";
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? window.innerHeight : 1;
      const left = event.deltaX * unit;
      const top = event.deltaY * unit;
      // 页面本身由浏览器照常滚动,这里只转给内层的滚动容器。
      for (; target && target !== document.body && target !== document.documentElement; target = target.parentElement) {
        if (!canScroll(target, left, top)) continue;
        event.preventDefault();
        target.scrollBy({ left, top });
        return;
      }
    },
    { passive: false, signal },
  );

  const mutations = new MutationObserver(() => {
    fade.update(fadeOptions());
    const empty = !list.querySelector(ITEM) && list.querySelector(':scope > [data-part="empty"]');
    list.style.minHeight = empty && heldHeight ? `${heldHeight}px` : "";
    // 聚焦的行被删掉后焦点掉到页面上,按键就收不到了。
    if (shown && lastFocused && !lastFocused.isConnected && document.activeElement === document.body) {
      popup.focus({ preventScroll: true });
    }
  });
  mutations.observe(list, { childList: true, subtree: true });

  inherit();
  sizing();
  const placement = position.behavior(positioner, positionOptions());
  const motion = presence.behavior(popup, { open: options.open, kind: "popup", onExitComplete: finishExit });
  if (options.open) enter();

  return {
    list: hover,
    update(next) {
      options = next;
      sizing();
      placement.update(positionOptions());
      if (next.open && !shown) enter();
      else if (!next.open && shown) leave();
      else {
        // 受控方没有接受关闭请求时,把请求里先改掉的状态还原。
        menu.open = shown;
        if (shown) popup.inert = false;
        hover.update(listOptions());
        syncShield();
      }
      motion.update({ open: next.open, kind: "popup", onExitComplete: finishExit });
    },
    destroy() {
      events.abort();
      whileOpen?.abort();
      clearTimeout(selectTimer);
      clearTimeout(exitTimer);
      mutations.disconnect();
      shown = false;
      preview = false;
      closeChildren(menu, null);
      layering?.destroy();
      motion.destroy();
      placement.destroy();
      fade.destroy();
      scrollbar?.destroy();
      hover.destroy();
      if (menu.popup === positioner) {
        menu.popup = null;
        menu.open = false;
        menu.preview = false;
      }
    },
  };
}

/* ── 原生表单 ── */

export interface MenuFormOptions {
  /** 键盘落到隐藏控件上(校验失败后浏览器会聚焦它)时换到可见控件。 */
  focusTarget: () => HTMLElement | null | undefined;
  /** 表单 `reset`:恢复初始值。 */
  onReset: () => void;
}

/** `root` 是框架渲染的隐藏 `<select>`(`menuNativeAttrs`),值由框架绑定。 */
export function menuFormBehavior(root: HTMLSelectElement, initial: MenuFormOptions): Behavior<MenuFormOptions> {
  let options = initial;
  const events = new AbortController();
  const { signal } = events;
  // 原生 reset 把控件退回 `defaultSelected`:让它等于当前值,退回初始值只走 `onReset`。
  const keep = () => {
    for (const option of root.options) option.defaultSelected = option.selected;
  };
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Tab") return;
      event.preventDefault();
      options.focusTarget()?.focus();
    },
    { signal },
  );
  document.addEventListener(
    "reset",
    (event) => {
      if (event.target === root.form && !event.defaultPrevented) options.onReset();
    },
    { signal },
  );
  keep();
  return {
    update(next) {
      options = next;
      keep();
    },
    destroy: () => events.abort(),
  };
}

/* ── 常驻面板 ── */

export interface MenuPanelOptions {
  /** 面板里有子菜单时,它们以这个 `Menu` 为父级。 */
  menu?: Menu | undefined;
  multiple?: boolean | undefined;
}

/**
 * 常驻在页面里的面板:指针只点亮,键盘移动真实焦点,整组一个 Tab 停靠点,
 * 键盘聚焦时画一个在行间移动的焦点环(`data-part="focus-ring"`)。
 */
export function menuPanelBehavior(panel: HTMLElement, initial: MenuPanelOptions = {}): Behavior<MenuPanelOptions> {
  trackModality();
  let options = initial;
  const events = new AbortController();
  const { signal } = events;
  const menu = options.menu ?? createMenu();
  menu.inline = true;
  menu.open = true;

  const listOptions = (): MenuListOptions => ({
    multiple: options.multiple,
    held: () => {
      const anchor = openChild(menu)?.anchor;
      return anchor instanceof HTMLElement ? anchor : null;
    },
  });
  const hover = menuListBehavior(panel, listOptions());
  submenuHost(menu, panel, hover, signal);

  let ringed: HTMLElement | null = null;
  const ringElement = part(panel, "focus-ring");
  const ring = ringElement
    ? indicator.behavior(panel, { indicator: ringElement, tier: "fast", isSelected: (item) => item === ringed })
    : null;

  /** 停靠点:焦点所在行,否则第一个选中行,否则第一个可用行。 */
  function tabStops(): void {
    const enabled = enabledItems(panel);
    const stop =
      itemOf(document.activeElement, panel) ?? enabled.find((item) => item.hasAttribute("data-selected")) ?? enabled[0];
    for (const item of queryItems(panel, ITEM, LIST)) item.tabIndex = item === stop ? 0 : -1;
  }

  function setRing(item: HTMLElement | null): void {
    ringed = item;
    ring?.remeasure();
  }

  panel.addEventListener(
    "focusin",
    (event) => {
      const item = itemOf(event.target, panel);
      // 指针聚焦不画环。
      setRing(item?.matches(":focus-visible") ? item : null);
      tabStops();
    },
    { signal },
  );
  panel.addEventListener(
    "focusout",
    (event) => {
      if (panel.contains(event.relatedTarget as Node | null)) return;
      setRing(null);
      queueMicrotask(tabStops);
    },
    { signal },
  );
  panel.addEventListener(
    "keydown",
    (event) => {
      rowKeydown(event, { menu, list: panel, handle: hover, typeahead: null, loop: true, horizontal: true });
    },
    { signal },
  );

  const mutations = new MutationObserver(tabStops);
  mutations.observe(panel, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["data-selected", "data-disabled", "aria-disabled", "hidden"],
  });
  tabStops();

  return {
    update(next) {
      options = next;
      hover.update(listOptions());
      tabStops();
    },
    destroy() {
      events.abort();
      mutations.disconnect();
      closeChildren(menu, null);
      menu.open = false;
      ring?.destroy();
      hover.destroy();
    },
  };
}
