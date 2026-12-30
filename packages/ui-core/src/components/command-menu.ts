/**
 * Command menu 的框架无关部分。高亮与滚动条来自 `components/menu.ts`,对话框用 Dialog,
 * 页签用 Tabs。样式在 `styles/command-menu.css`,手感记录在 `components/command-menu/craft.md`。
 *
 * 状态由框架持有:`query`(支持受控)、`draft`(输入法组合中的文字,否则 `null`);
 * `id` 是框架生成的稳定 id。分段与过滤用 `commandMenuSections`。行点击由框架先调行的
 * `onSelect`、再调根的 `onSelect`,在对话框里且 `closeOnSelect` 时关闭。
 *
 * ```
 * <div {...commandMenuAttrs({ size })}>                      ← commandMenuBehavior
 *   CommandMenuInput
 *   <div {...commandMenuInputRowAttrs()}>
 *     [<span data-part="icon" aria-hidden="true">{icon,默认 glyphs.search}</span>]
 *     <input type="text" {...commandMenuInputAttrs({ id, autoFocus })} value placeholder
 *            autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" />
 *   </div>
 *   CommandMenuTabs
 *   <div data-part="tabs" data-zx-size="compact"><Tabs/><TabsList/><TabsItem/>…{children}</div>
 *   CommandMenuFilters
 *   <div data-part="filters" data-zx-size="compact">{children}</div>
 *   CommandMenuList
 *   <div data-part="frame">
 *     <div data-part="viewport">
 *       <div {...commandMenuListAttrs(id)}>
 *         <div data-part="highlight" aria-hidden="true" />
 *         每段:<div {...commandMenuGroupAttrs(id, index, 有标题)}>
 *                 [<div {...commandMenuHeadingAttrs(id, index)}>{标题}</div>] 行…
 *               </div>
 *         <div {...commandMenuEmptyAttrs()}>{无匹配时的内容}</div>
 *       </div>
 *     </div>
 *     <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 *   </div>
 *   CommandMenuFooter
 *   <div data-part="footer">
 *     每条提示:<span data-part="hint">{文字}<KbdGroup keys/></span>
 *     [<span data-part="action"><span data-part="action-label">{动作名}</span><KbdGroup keys="enter"/></span>]
 *   </div>
 * </div>
 *
 * 行
 * <div {...commandMenuItemAttrs({ id, value, label, disabled, destructive })}>   ← menuItemBehavior
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="body">
 *     {children,否则 <span data-part="label">{label}</span>[<span data-part="description">…</span>]}
 *   </span>
 *   [<KbdGroup data-part="shortcut" keys={shortcut} aria-hidden="true" />]
 * </div>
 *
 * CommandMenuDialog:本库的 Dialog(`size="lg"`、无关闭按钮、类 `COMMAND_MENU_DIALOG`),
 * 标题与说明加 `DIALOG_SR_ONLY`。原地另放一个 `<span hidden>` 挂 `commandMenuShortcutBehavior`。
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, isAnimating, stop } from "../motion";
import { isDisabled, offsetRect, part } from "../primitives/dom";
import * as scrollFade from "../primitives/scroll-fade";
import { matchesShortcut, parseShortcut, type ParsedShortcut } from "./kbd";
import { enabledItems, menuListBehavior, menuScrollbarBehavior, type MenuSize } from "./menu";

export type CommandMenuSize = MenuSize;

export interface CommandMenuItemData<I = unknown> {
  value: string;
  label: string;
  /** 页脚显示的动作名,缺省用 `label`。 */
  action?: string | undefined;
  description?: string | undefined;
  icon?: I;
  /** 只显示,不绑定。 */
  shortcut?: string | undefined;
  keywords?: readonly string[] | undefined;
  group?: string | undefined;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
  onSelect?: (() => void) | undefined;
}

export interface CommandMenuHint {
  label: string;
  keys: string | readonly string[];
}

/** 加在 `DialogContent` 上。 */
export const COMMAND_MENU_DIALOG = "zx-command-dialog";
export const commandMenuPlaceholder = "Type a command or search…";

const ITEM = "[data-zx-item]";
/** 分隔线在这段滚动距离内加深或淡出(px)。 */
const DIVIDER_RANGE = 48;

/* ── 数据 ── */

/** 查询按空白切词,每个词都要出现在标签、说明或关键词里。 */
export function commandMenuFilter(item: CommandMenuItemData, query: string): boolean {
  const haystack = `${item.label} ${item.description ?? ""} ${item.keywords?.join(" ") ?? ""}`.toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => haystack.includes(word));
}

export interface CommandMenuSectionsOptions<T> {
  items: readonly T[];
  query: string;
  filter?: ((item: T, query: string) => boolean) | undefined;
  suggestions?: readonly string[] | undefined;
  /** 默认 `Suggestions`。 */
  suggestionsLabel?: string | undefined;
}

export interface CommandMenuSection<T> {
  heading: string | undefined;
  items: T[];
}

/** 过滤并分段:分组按首次出现排序,不重新排行;查询为空时建议项提到最前。 */
export function commandMenuSections<T extends CommandMenuItemData>(
  options: CommandMenuSectionsOptions<T>,
): CommandMenuSection<T>[] {
  const { items, filter = commandMenuFilter, suggestions, suggestionsLabel = "Suggestions" } = options;
  const query = options.query.trim();
  let rest = query ? items.filter((item) => filter(item, query)) : items;
  const sections: CommandMenuSection<T>[] = [];
  if (!query && suggestions?.length) {
    const byValue = new Map(items.map((item) => [item.value, item]));
    const picked = suggestions.map((value) => byValue.get(value)).filter((item) => item !== undefined);
    if (picked.length) {
      sections.push({ heading: suggestionsLabel, items: picked });
      rest = rest.filter((item) => !picked.includes(item));
    }
  }
  const groups = new Map<string | undefined, T[]>();
  for (const item of rest) {
    const group = groups.get(item.group);
    if (group) group.push(item);
    else groups.set(item.group, [item]);
  }
  for (const [heading, grouped] of groups) sections.push({ heading, items: grouped });
  return sections;
}

/* ── 属性 ── */

export function commandMenuAttrs({ size }: { size?: CommandMenuSize | undefined } = {}): Attrs {
  return { class: "zx-menu zx-command-menu", "data-part": "root", "data-zx-size": size };
}

export function commandMenuInputRowAttrs(): Attrs {
  return { "data-part": "input-row" };
}

export function commandMenuInputAttrs({ id, autoFocus }: { id: string; autoFocus?: boolean | undefined }): Attrs {
  return {
    role: "combobox",
    "data-part": "input",
    "data-autofocus": flag(autoFocus),
    "aria-expanded": "true",
    "aria-controls": `${id}-list`,
    "aria-autocomplete": "list",
  };
}

export function commandMenuListAttrs(id: string): Attrs {
  return { id: `${id}-list`, role: "listbox", tabindex: -1, "data-part": "list", "aria-label": "Commands" };
}

export function commandMenuGroupAttrs(id: string, index: number, heading: boolean): Attrs {
  // 按段序号生成,标题文字里可以有空格。
  return { role: "group", "data-part": "group", "aria-labelledby": heading ? `${id}-group-${index}` : undefined };
}

export function commandMenuHeadingAttrs(id: string, index: number): Attrs {
  return { id: `${id}-group-${index}`, "data-part": "group-label" };
}

export function commandMenuItemAttrs({
  id,
  value,
  label,
  disabled,
  destructive,
}: {
  id: string;
  value: string;
  label: string;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
}): Attrs {
  return {
    id,
    role: "option",
    tabindex: -1,
    "data-part": "item",
    "data-zx-item": "",
    "data-zx-label": label,
    "data-value": value,
    "data-disabled": flag(disabled),
    "data-destructive": flag(destructive),
    "data-keep-open": "",
    // 由行为按高亮改写。
    "aria-selected": "false",
    "aria-disabled": disabled ? "true" : undefined,
  };
}

export function commandMenuEmptyAttrs(): Attrs {
  return { role: "status", "aria-live": "polite", "data-part": "empty" };
}

/** 默认页脚提示,从左到右。 */
export function commandMenuHints({ tabs, dialog }: { tabs: boolean; dialog: boolean }): CommandMenuHint[] {
  const hints: CommandMenuHint[] = [{ label: "Select", keys: ["↑", "↓"] }];
  if (tabs) hints.push({ label: "Tabs", keys: ["←", "→"] });
  if (dialog) hints.push({ label: "Close", keys: ["Esc"] });
  return hints;
}

/* ── 面板 ── */

export interface CommandMenuBehaviorOptions {
  /** 在 `CommandMenuDialog` 里:`Escape` 交给对话框。 */
  inDialog?: boolean | undefined;
  /** 框内文字变了。`composing` 时只更新显示,不过滤。 */
  onInput: (text: string, composing: boolean) => void;
  /** 高亮行的 `value`(页脚的动作名用)。 */
  onActiveChange?: ((value: string | null) => void) | undefined;
}

export function commandMenuBehavior(
  root: HTMLElement,
  initial: CommandMenuBehaviorOptions,
): Behavior<CommandMenuBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const { signal } = events;
  const input = root.querySelector<HTMLInputElement>('[role="combobox"][data-part="input"]');
  const frameElement = part(root, "frame");
  const viewport = frameElement && part(frameElement, "viewport");
  const list = viewport && part(viewport, "list");
  const track = frameElement && part(frameElement, "scrollbar");

  let active: HTMLElement | null = null;
  /** 指针移出后要还回去的高亮。 */
  let last: HTMLElement | null = null;
  let signature: string | null = null;
  /** 最后一次有结果时列表的可见高度。 */
  let listHeight = 0;
  /** 面板静止时的高度;首次量到之前是 0。 */
  let height = 0;

  function report(item: HTMLElement | null): void {
    active?.setAttribute("aria-selected", "false");
    active = item;
    if (item) {
      last = item;
      item.setAttribute("aria-selected", "true");
      if (item.id) input?.setAttribute("aria-activedescendant", item.id);
    } else input?.removeAttribute("aria-activedescendant");
    options.onActiveChange?.(item?.getAttribute("data-value") ?? null);
  }

  const hover = list ? menuListBehavior(list, { onActiveChange: report }) : null;
  const fade = viewport ? scrollFade.behavior(viewport) : null;
  const scrollbar = track && viewport ? menuScrollbarBehavior(track, viewport) : null;

  /** 上下两条分隔线的深浅跟着滚动位置走。 */
  function dividers(): void {
    if (!frameElement || !viewport) return;
    const { scrollTop, scrollHeight, clientHeight } = viewport;
    const below = scrollHeight - clientHeight - scrollTop;
    frameElement.style.setProperty("--zx-command-top", String(Math.min(1, scrollTop / DIVIDER_RANGE)));
    frameElement.style.setProperty("--zx-command-bottom", String(Math.min(1, Math.max(0, below) / DIVIDER_RANGE)));
  }

  /** 面板高度弹到内容的实测高度(布局高度,不受祖先缩放影响)。 */
  function resizePanel(): void {
    const from = isAnimating(root) ? (current(root, "height") ?? height) : height;
    stop(root);
    root.style.height = "";
    height = root.offsetHeight;
    if (!from || !height || from === height) return forget(root, "height");
    animate(root, { height }, "moderate", {
      from: { height: from },
      onComplete: () => {
        forget(root, "height");
        root.style.height = "";
        dividers();
      },
    });
  }

  function sync(): void {
    if (!list || !hover || !viewport) return;
    const rows = list.querySelectorAll<HTMLElement>(ITEM);
    let next = "";
    for (const row of rows) next += `${row.getAttribute("data-value")}\n`;
    const empty = rows.length === 0;
    const minHeight = empty && listHeight ? `${listHeight}px` : "";
    if (list.style.minHeight !== minHeight) list.style.minHeight = minHeight;
    // 行集合没变就不重置,即使 `items` 是新数组。
    if (next !== signature) {
      signature = next;
      stop(viewport);
      forget(viewport, "scrollTop");
      viewport.scrollTop = 0;
      hover.setActive(null);
      last = null;
      hover.setActive(enabledItems(list)[0] ?? null);
    }
    if (!empty) listHeight = Math.min(list.offsetHeight, viewport.clientHeight);
  }

  /** 键盘移动后目标行滚到中央,和高亮用同一个弹簧;首行直接回顶。 */
  function reveal(item: HTMLElement, first: boolean): void {
    if (!viewport || !list) return;
    const rect = offsetRect(item, list);
    if (!rect) return;
    const max = viewport.scrollHeight - viewport.clientHeight;
    const center = list.offsetTop + rect.y + rect.height / 2 - viewport.clientHeight / 2;
    const top = first ? 0 : Math.min(Math.max(center, 0), max);
    const from = isAnimating(viewport) ? undefined : { scrollTop: viewport.scrollTop };
    animate(viewport, { scrollTop: top }, first ? "instant" : "fast", {
      ...(from && !first && { from }),
      onComplete: () => forget(viewport, "scrollTop"),
    });
  }

  function select(index: number, items: HTMLElement[]): void {
    const item = items[index];
    if (!item || !hover) return;
    hover.setActive(item);
    reveal(item, index === 0);
  }

  /** 页签直接从 DOM 里找:DOM 顺序就是视觉顺序。 */
  function switchTab(event: KeyboardEvent): boolean {
    const tabs = [...root.querySelectorAll<HTMLElement>('[role="tab"]')].filter((tab) => !isDisabled(tab));
    if (tabs.length === 0) return false;
    const rtl = getComputedStyle(root).direction === "rtl";
    const step = (event.key === "ArrowRight") !== rtl ? 1 : -1;
    const at = tabs.findIndex((tab) => tab.getAttribute("aria-selected") === "true");
    tabs[(at + step + tabs.length) % tabs.length]?.click();
    return true;
  }

  root.addEventListener(
    "keydown",
    (event) => {
      if (!input || event.target !== input) return;
      // 组合中的按键全部留给输入法,也不能传到对话框的 `Escape` 监听上。
      if (event.isComposing || event.keyCode === 229) {
        event.stopPropagation();
        return;
      }
      const { key } = event;
      const modified = event.shiftKey || event.altKey || event.ctrlKey || event.metaKey;
      if (key === "ArrowLeft" || key === "ArrowRight") {
        if (!modified && switchTab(event)) event.preventDefault();
        return;
      }
      if (event.altKey || event.ctrlKey || event.metaKey) return;
      if (key === "Escape") {
        if (options.inDialog || input.value === "") return;
        event.preventDefault();
        event.stopPropagation();
        options.onInput("", false);
        return;
      }
      if (!list || !hover) return;
      const items = enabledItems(list);
      const at = hover.active ? items.indexOf(hover.active) : -1;
      if (key === "ArrowDown" || key === "ArrowUp") {
        event.preventDefault();
        const step = key === "ArrowDown" ? 1 : -1;
        select(at < 0 ? (step > 0 ? 0 : items.length - 1) : (at + step + items.length) % items.length, items);
      } else if ((key === "Home" || key === "End") && input.value === "") {
        event.preventDefault();
        select(key === "Home" ? 0 : items.length - 1, items);
      } else if (key === "Enter") {
        event.preventDefault();
        hover.active?.click();
      }
    },
    { signal },
  );
  root.addEventListener(
    "input",
    (event) => {
      if (input && event.target === input) options.onInput(input.value, (event as InputEvent).isComposing);
    },
    { signal },
  );
  root.addEventListener(
    "compositionend",
    (event) => {
      if (input && event.target === input) options.onInput(input.value, false);
    },
    { signal },
  );
  // 点行和页签不让输入框失焦。
  root.addEventListener(
    "mousedown",
    (event) => {
      if ((event.target as Element).closest(`${ITEM}, [role="tab"], [data-part="list"]`)) event.preventDefault();
    },
    { signal },
  );
  // 指针移出后高亮留在原处,`Enter` 仍有目标。
  list?.addEventListener(
    "pointerleave",
    () => {
      if (last?.isConnected) hover?.setActive(last);
    },
    { signal },
  );
  viewport?.addEventListener("scroll", dividers, { passive: true, signal });
  viewport?.addEventListener(
    "wheel",
    () => {
      stop(viewport);
      forget(viewport, "scrollTop");
    },
    { passive: true, signal },
  );

  const mutations = new MutationObserver((records) => {
    // 页脚的动作名随高亮换字,高度和行都不变,不为它量布局。
    const footer = part(root, "footer");
    if (footer && records.every((record) => footer.contains(record.target))) return;
    sync();
    resizePanel();
    dividers();
  });
  mutations.observe(root, { childList: true, subtree: true, characterData: true });
  const resize = new ResizeObserver(() => {
    if (!isAnimating(root)) height = root.offsetHeight;
    dividers();
  });
  resize.observe(root);
  if (viewport) resize.observe(viewport);
  sync();

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      mutations.disconnect();
      resize.disconnect();
      stop(root);
      root.style.height = "";
      if (viewport) stop(viewport);
      scrollbar?.destroy();
      fade?.destroy();
      hover?.destroy();
    },
  };
}

/* ── 对话框快捷键 ── */

export interface CommandMenuShortcutOptions {
  /** 写法同 Kbd;`null` 不绑定。 */
  shortcut: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** 只在焦点位于该元素内时响应。 */
  scope?: Element | null | undefined;
}

interface Binding {
  /** 对话框在页面里的位置,用来和 `data-keyboard-scope` 区域比较。 */
  root: Element;
  options: CommandMenuShortcutOptions;
  parsed: ParsedShortcut | null;
}

/** 按挂载顺序。整页只有一个监听,多个对话框绑了同一组合时只有一个响应。 */
const bindings: Binding[] = [];

function reachable({ root, options }: Binding, focused: Element | null): boolean {
  if (options.scope !== undefined) return options.scope?.contains(focused) === true;
  // 焦点在内嵌预览一类的区域里而自己在区域外时让开。
  const region = focused?.closest("[data-keyboard-scope]");
  return !region || region.contains(root);
}

function onShortcut(event: KeyboardEvent): void {
  // Chrome 自动填充派发的 `keydown` 没有 `key`。
  if (!event.key || event.defaultPrevented || event.repeat || event.isComposing) return;
  const matching = bindings.filter((binding) => binding.parsed && matchesShortcut(event, binding.parsed));
  const parsed = matching[0]?.parsed;
  if (!parsed) return;
  // 裸键不打断打字。
  if (!(parsed.mod || parsed.meta || parsed.ctrl || parsed.alt)) {
    const origin = event.composedPath()[0];
    if (origin instanceof HTMLElement && (origin.isContentEditable || origin.matches("input, textarea, select"))) return;
  }
  const focused = document.activeElement;
  const target =
    matching.find((binding) => binding.options.open) ?? [...matching].reverse().find((binding) => reachable(binding, focused));
  if (!target) return;
  event.preventDefault();
  target.options.onOpenChange(!target.options.open);
}

/** `root` 是对话框原地留下的元素(不随对话框进 portal)。 */
export function commandMenuShortcutBehavior(
  root: Element,
  initial: CommandMenuShortcutOptions,
): Behavior<CommandMenuShortcutOptions> {
  const parse = (shortcut: string | null) => (shortcut ? parseShortcut(shortcut) : null);
  const binding: Binding = { root, options: initial, parsed: parse(initial.shortcut) };
  bindings.push(binding);
  if (bindings.length === 1) window.addEventListener("keydown", onShortcut);
  return {
    update(next) {
      if (next.shortcut !== binding.options.shortcut) binding.parsed = parse(next.shortcut);
      binding.options = next;
    },
    destroy() {
      bindings.splice(bindings.indexOf(binding), 1);
      if (bindings.length === 0) window.removeEventListener("keydown", onShortcut);
    },
  };
}
