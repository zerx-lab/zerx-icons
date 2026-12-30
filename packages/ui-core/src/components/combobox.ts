/**
 * Combobox 的框架无关部分,其中「焦点留在输入框」的控制器与弹层行为同时给 autocomplete 用。
 * 弹层、行、高亮、选中背景来自 `components/menu.ts`,样式在 `styles/combobox.css`,
 * 手感记录在 `components/combobox/craft.md`。
 *
 * 状态由框架持有:
 * - `value`(选中值,支持受控;内部一律按数组处理)与 `open`(支持受控);
 * - `draft`:用户正在改的框内文字,`null` 表示显示选中项标签;
 * - `query`:过滤用的文字,只在不处于输入法组合时跟着 `draft` 走。
 * 框内文字用 `comboboxText`,要画的行用 `comboboxRows`,点选后的下一步用 `comboboxPick`。
 *
 * ```
 * Combobox          不渲染元素;`const controller = createListController()`
 *
 * ComboboxInput / ComboboxChips
 * <div {...comboboxFieldAttrs(...)}>
 *   <div {...comboboxControlAttrs()}>                        ← comboboxFieldBehavior(这个元素)
 *     [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *     单选:<Input {...comboboxInputAttrs(...)} />          多选时它带行内样式 `inline-size: (字数 + 1)ch`
 *     多选:<div data-part="chips">                          ← comboboxChipsBehavior(这个元素)
 *             <span {...comboboxChipAttrs(value, label)}>
 *               <span data-part="chip-label">{label}</span>
 *               <button {...comboboxChipRemoveAttrs(label)}><svg>glyphs.close</svg></button>
 *             </span>…
 *             <Input {...comboboxInputAttrs(...)} />
 *           </div>
 *     [clearable:<button {...comboboxClearAttrs(可清)}><svg>glyphs.close</svg></button>]
 *     <button {...comboboxToggleAttrs()}><svg>glyphs.chevronDown,线宽 2</svg></button>
 *   </div>
 *   [给了 name 或 required:<select {...menuNativeAttrs()} name required multiple={multiple}>
 *     单选带一个空 option;选中值各一个 option]               ← menuFormBehavior
 *   [<span {...comboboxErrorAttrs(id)}>{error}</span>]
 * </div>
 *
 * ComboboxContent   挂载规则与菜单弹层相同,渲染进 portal
 * <div {...menuShieldAttrs()} />
 * <div {...menuPositionerAttrs()}>                           ← comboboxContentBehavior(controller)
 *   <div {...comboboxContentAttrs({ id, size, substrate })}>
 *     <div data-part="viewport">
 *       <div data-part="list">
 *         单选:<div data-part="indicator" aria-hidden="true" />
 *         多选:<div data-part="merge-layer" aria-hidden="true" />
 *         <div data-part="highlight" aria-hidden="true" />
 *         ComboboxList:<div {...comboboxListAttrs(id, multiple)}>行…</div>
 *         ComboboxEmpty:<div {...menuEmptyAttrs()}>{只在没有任何行时渲染内容}</div>
 *       </div>
 *     </div>
 *     <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 *   </div>
 * </div>
 *
 * ComboboxItem
 * <div {...menuOptionAttrs({ id, value, label, selected, disabled, keepOpen: true })}>   ← menuItemBehavior
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="text">{children ?? label}</span>
 *   <span data-part="check" aria-hidden="true">同 select</span>      新建行没有勾槽,图标是 glyphs.plus
 * </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, frame, isAnimating, stop } from "../motion";
import { part } from "../primitives/dom";
import {
  canCreate,
  enabledItems,
  filterByQuery,
  menuIds,
  menuPopupAttrs,
  menuPopupBehavior,
  createMenu,
  type Menu,
  type MenuPopupAttrsOptions,
  type MenuPopupHandle,
  type MenuPopupOptions,
  type MenuSize,
} from "./menu";

export type ComboboxSize = MenuSize;
export type ComboboxVariant = "bordered" | "borderless";

export interface ListItemData<I = unknown> {
  value: string;
  label: string;
  /** 多选 chip 的底色,取 Badge 的颜色名;不给用默认底色。 */
  color?: string | undefined;
  icon?: I;
  disabled?: boolean | undefined;
}

export const comboboxPlaceholder = "Search…";

const ITEM = "[data-zx-item]";

/* ── 数据 ── */

/** 字符串同时作为值和标签。 */
export function normalizeItems<I>(items: readonly (string | ListItemData<I>)[]): ListItemData<I>[] {
  return items.map((item) => (typeof item === "string" ? { value: item, label: item } : item));
}

/** 单选的空串与缺省都是「没选」。 */
export function comboboxSelection(value: string | readonly string[] | undefined): string[] {
  if (value === undefined) return [];
  return typeof value === "string" ? (value ? [value] : []) : [...value];
}

/** 框里显示的文字。`items` 里暂时没有的已选值按值显示。 */
export function comboboxText(
  items: readonly ListItemData[],
  selected: readonly string[],
  multiple: boolean,
  draft: string | null,
): string {
  if (draft !== null) return draft;
  const value = multiple ? undefined : selected[0];
  return value === undefined ? "" : (items.find((item) => item.value === value)?.label ?? value);
}

export interface ComboboxRowsOptions<I> {
  items: readonly ListItemData<I>[];
  selected: readonly string[];
  multiple: boolean;
  query: string;
  filter?: ((item: ListItemData<I>, query: string) => boolean) | undefined;
  hideSelected?: boolean | undefined;
  /** 给了 `onCreate`。 */
  creatable?: boolean | undefined;
}

export interface ComboboxRows<I> {
  rows: ListItemData<I>[];
  /** 要追加新建行时是 trim 过的查询。 */
  create: string | null;
  /** 一行都没有:显示 `ComboboxEmpty`。 */
  empty: boolean;
  /** 空是因为 `hideSelected` 把选项移光了。 */
  allSelected: boolean;
}

export function comboboxRows<I>(options: ComboboxRowsOptions<I>): ComboboxRows<I> {
  const { items, selected, multiple, query, filter, hideSelected, creatable } = options;
  const needle = query.trim();
  let rows = !needle
    ? [...items]
    : filter
      ? items.filter((item) => filter(item, needle))
      : filterByQuery(items, needle, (item) => item.label);
  const hiding = multiple && hideSelected === true;
  if (hiding) rows = rows.filter((item) => !selected.includes(item.value));
  const create = creatable && canCreate(needle, items.map((item) => item.label)) ? needle : null;
  const empty = rows.length === 0 && create === null;
  return { rows, create, empty, allSelected: empty && hiding && !needle && items.length > 0 };
}

export interface ComboboxPick {
  selected: string[];
  open: boolean;
  /** 关掉弹层并清空查询。 */
  reset: boolean;
}

/** 点选一行之后:单选换值并关闭;多选切换勾选,只有过滤状态下选才关闭。 */
export function comboboxPick(value: string, selected: readonly string[], multiple: boolean, query: string): ComboboxPick {
  if (!multiple) return { selected: [value], open: false, reset: true };
  const filtered = query.trim() !== "";
  return {
    selected: selected.includes(value) ? selected.filter((other) => other !== value) : [...selected, value],
    open: !filtered,
    reset: filtered,
  };
}

/* ── 属性 ── */

export interface ComboboxFieldAttrsOptions {
  /** 默认 `bordered`。 */
  variant?: ComboboxVariant | undefined;
  size?: ComboboxSize | undefined;
  open?: boolean | undefined;
  disabled?: boolean | undefined;
  invalid?: boolean | undefined;
  multiple?: boolean | undefined;
  icon?: boolean | undefined;
  chips?: boolean | undefined;
}

export function comboboxFieldAttrs(options: ComboboxFieldAttrsOptions): Attrs {
  const { variant = "bordered", size, open, disabled, invalid, multiple, icon, chips } = options;
  return {
    class: "zx-combobox",
    "data-part": "field",
    "data-variant": variant,
    "data-zx-size": size,
    "data-popup-open": flag(open),
    "data-disabled": flag(disabled),
    "data-invalid": flag(invalid),
    "data-multiple": flag(multiple),
    "data-has-icon": flag(icon),
    "data-has-chips": flag(chips),
  };
}

export function comboboxControlAttrs(): Attrs {
  return { "data-part": "control" };
}

export interface ComboboxInputAttrsOptions {
  id: string;
  open: boolean;
  invalid?: boolean | undefined;
  /** 调用方自己给输入框的 id(配 `<label for>`);默认由 `id` 派生。 */
  inputId?: string | undefined;
}

export function comboboxInputAttrs({ id, open, invalid, inputId }: ComboboxInputAttrsOptions): Attrs {
  const ids = menuIds(id);
  return {
    id: inputId ?? ids.trigger,
    role: "combobox",
    "aria-expanded": String(open),
    "aria-controls": open ? `${id}-list` : undefined,
    "aria-autocomplete": "list",
    "aria-invalid": invalid ? "true" : undefined,
    ...(invalid && { "aria-describedby": `${id}-error` }),
  };
}

export function comboboxChipAttrs(value: string, label: string, color?: string): Attrs {
  return { "data-part": "chip", "data-value": value, "data-color": color, role: "group", tabindex: -1, "aria-label": label };
}

export function comboboxChipRemoveAttrs(label: string): Attrs {
  return { type: "button", "data-part": "chip-remove", tabindex: -1, "aria-label": `Remove ${label}` };
}

export function comboboxClearAttrs(clearable: boolean): Attrs {
  return { type: "button", "data-part": "clear", "aria-label": "Clear", "data-empty": flag(!clearable) };
}

export function comboboxToggleAttrs(): Attrs {
  return { type: "button", "data-part": "toggle", tabindex: -1, "aria-label": "Open" };
}

export function comboboxErrorAttrs(id: string): Attrs {
  return { id: `${id}-error`, "data-part": "error" };
}

export function comboboxContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  const attrs = menuPopupAttrs(options);
  delete attrs.role;
  delete attrs["aria-labelledby"];
  delete attrs.id;
  return { ...attrs, class: "zx-menu zx-menu-popup zx-combobox-popup", "data-fit": "" };
}

export function comboboxListAttrs(id: string, multiple?: boolean): Attrs {
  return {
    id: `${id}-list`,
    role: "listbox",
    "data-part": "options",
    "aria-labelledby": menuIds(id).trigger,
    "aria-multiselectable": multiple ? "true" : undefined,
  };
}

/* ── 控制器 ── */

export interface ListHighlight {
  value: string | null;
  /** 高亮是方向键移过去的,不是指针或自动高亮。 */
  keyboard: boolean;
}

const idle: ListHighlight = { value: null, keyboard: false };

/** 焦点留在输入框的列表:字段行为和弹层行为靠它交换状态。框架只负责创建和传递。 */
export class ListController {
  readonly menu: Menu = createMenu();
  popup: MenuPopupHandle | null = null;
  list: HTMLElement | null = null;
  input: HTMLInputElement | null = null;
  /** 等行渲染出来后要高亮哪一端。 */
  pending: "first" | "last" | null = null;
  /** 最近一次打开或输入要求高亮停的那一端;`null` 表示不自动高亮。 */
  home: "first" | "last" | null = null;
  keyboard = false;
  /** 那之后指针碰过列表:高亮归指针管。 */
  pointed = false;
  /** 遮挡层只在输入框持有焦点时铺(autocomplete 的受控常开弹层)。 */
  shieldWhenFocused = false;
  /** 让弹层按当前状态重新判断(焦点变化等)。 */
  refresh: () => void = () => {};
  snapshot: ListHighlight = idle;
  private readonly listeners = new Set<() => void>();

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  report(item: HTMLElement | null): void {
    if (item?.id) this.input?.setAttribute("aria-activedescendant", item.id);
    else this.input?.removeAttribute("aria-activedescendant");
    // 字段靠它决定 autocomplete 的 ↓ 提示。
    if (this.menu.anchor instanceof Element) this.menu.anchor.toggleAttribute("data-active-row", item !== null);
    const value = item?.getAttribute("data-value") ?? null;
    if (value === this.snapshot.value && this.keyboard === this.snapshot.keyboard) return;
    this.snapshot = value === null ? idle : { value, keyboard: this.keyboard };
    for (const listener of this.listeners) listener();
  }

  get active(): HTMLElement | null {
    return this.popup?.list.active ?? null;
  }

  /** 熄灭当前高亮,等下一帧行渲染好后停到首行或末行;当帧到位,不从旧行滑过去。 */
  request(where: "first" | "last" | null): void {
    this.keyboard = false;
    this.pointed = false;
    this.popup?.list.setActive(null);
    this.pending = this.home = where;
    if (where) frame(() => this.apply());
  }

  apply(): void {
    if (!this.pending || !this.list || !this.popup) return;
    const items = enabledItems(this.list);
    const item = items[this.pending === "first" ? 0 : items.length - 1];
    if (!item) return;
    this.pending = null;
    this.popup.list.setActive(item);
    item.scrollIntoView({ block: "nearest" });
  }

  /** 方向键:两端经过输入框(清掉高亮)再绕回来。 */
  move(step: 1 | -1): void {
    if (!this.list || !this.popup) return;
    const items = enabledItems(this.list);
    const at = this.active ? items.indexOf(this.active) : -1;
    const next = at < 0 ? (step > 0 ? 0 : items.length - 1) : at + step;
    const item = items[next] ?? null;
    this.keyboard = true;
    this.popup.list.setActive(item);
    item?.scrollIntoView({ block: "nearest" });
    // 只是归属变了、行没变时也要让订阅方知道。
    this.report(item);
  }
}

export function createListController(): ListController {
  return new ListController();
}

/* ── 弹层 ── */

/** 菜单弹层加上虚拟焦点的规则。返回值交给框架当弹层行为用。 */
export function comboboxContentBehavior(controller: ListController) {
  return (positioner: HTMLElement, initial: MenuPopupOptions): MenuPopupHandle => {
    let options = initial;
    /** 最后一个方向键移过去的行。 */
    let last: HTMLElement | null = null;
    const wrap = (next: MenuPopupOptions): MenuPopupOptions => ({
      ...next,
      focus: "none",
      onActiveChange: (item) => {
        if (item && controller.keyboard) last = item;
        controller.report(item);
      },
      get shield() {
        return !controller.shieldWhenFocused || document.activeElement === controller.input;
      },
    });
    const handle = menuPopupBehavior(positioner, wrap(initial));
    const popup = part(positioner, "popup") as HTMLElement;
    const viewport = part(popup, "viewport") as HTMLElement;
    const list = part(viewport, "list") as HTMLElement;
    controller.popup = handle;
    controller.list = list;
    controller.refresh = () => handle.update(wrap(options));
    // 输入框可以带调用方的 id,列表的名称跟着它走。
    if (controller.input?.id) part(list, "options")?.setAttribute("aria-labelledby", controller.input.id);

    const events = new AbortController();
    const { signal } = events;
    /** 最后一次有结果时列表的可见高度。 */
    let height = 0;

    // 点行、点空白、点滚动条,焦点都不离开输入框。
    popup.addEventListener("mousedown", (event) => event.preventDefault(), { signal });
    list.addEventListener(
      "pointermove",
      (event) => {
        if (event.pointerType === "touch") return;
        controller.keyboard = false;
        controller.pointed = true;
      },
      { signal },
    );
    // 触屏没有悬停:点过之后同样算指针接手,不把滚下去的列表拉回去。
    list.addEventListener("pointerdown", () => (controller.pointed = true), { signal });
    // 键盘移过去的高亮在指针移出后保留(高亮原语自己会熄掉)。
    list.addEventListener(
      "pointerleave",
      () => {
        if (controller.keyboard && last?.isConnected) handle.list.setActive(last);
      },
      { signal },
    );

    const settle = () => {
      const empty = !list.querySelector(ITEM);
      const minHeight = empty && height && list.querySelector('[data-part="empty"]:not(:empty)') ? `${height}px` : "";
      if (list.style.minHeight !== minHeight) list.style.minHeight = minHeight;
      // 行换了:删掉的行不能继续亮着,自动高亮回到那一端。框架赶在哪一帧提交、
      // `items` 何时到达都不影响结果。
      const { active } = controller;
      const gone = active !== null && !active.isConnected;
      if (gone) handle.list.setActive(null);
      if (options.open && !controller.pointed && (gone || !controller.keyboard)) controller.pending = controller.home;
      frame(() => controller.apply());
    };
    const mutations = new MutationObserver(settle);
    mutations.observe(list, { childList: true, subtree: true });
    const resize = new ResizeObserver(() => {
      if (list.querySelector(ITEM)) height = Math.min(list.offsetHeight, viewport.clientHeight);
    });
    resize.observe(list);
    settle();

    return {
      list: handle.list,
      update(next) {
        options = next;
        handle.update(wrap(next));
        frame(() => controller.apply());
      },
      destroy() {
        events.abort();
        mutations.disconnect();
        resize.disconnect();
        controller.report(null);
        handle.destroy();
        if (controller.popup === handle) {
          controller.popup = null;
          controller.list = null;
          controller.refresh = () => {};
        }
      },
    };
  };
}

/* ── 字段 ── */

export interface ComboboxFieldOptions {
  controller: ListController;
  open: boolean;
  disabled?: boolean | undefined;
  multiple?: boolean | undefined;
  /** 有选中值。 */
  selected: boolean;
  onOpenChange: (open: boolean) => void;
  /** 框内文字变了。`composing` 时只更新显示,不过滤。 */
  onInput: (text: string, composing: boolean) => void;
  /** 弹层关上了:丢掉 `draft` 与 `query`。 */
  onClose: () => void;
  /** 清掉选择和文字。 */
  onClear: () => void;
  /** 单选把框内文字删光:只清选择。 */
  onClearSelection: () => void;
  onRemove: (value: string) => void;
}

/** `root` 是字段的 `[data-part="control"]`:弹层的锚点,也是遮挡层的挖空区。 */
export function comboboxFieldBehavior(root: HTMLElement, initial: ComboboxFieldOptions): Behavior<ComboboxFieldOptions> {
  let options = initial;
  const { controller } = options;
  const { menu } = controller;
  const events = new AbortController();
  const { signal } = events;
  let pressed = false;

  menu.anchor = root;
  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);

  const field = () => root.querySelector<HTMLInputElement>('[role="combobox"]') as HTMLInputElement;
  controller.input = field();
  const chips = () => [...root.querySelectorAll<HTMLElement>('[data-part="chip"]')];
  const disabled = () => !!options.disabled || field().disabled;

  function focusInput(): void {
    field().focus({ preventScroll: true });
  }

  function open(where: "first" | "last"): void {
    controller.request(where);
    if (!options.open) options.onOpenChange(true);
  }

  function toggle(): void {
    if (options.open) options.onOpenChange(false);
    else open("first");
  }

  /** 按下或轻点在字段上(清除与 chip 删除除外)。 */
  function press(target: Element): void {
    if (target.closest('[data-part="toggle"]')) toggle();
    else if (!options.open) open("first");
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      pressed = false;
      const target = event.target as Element;
      if (event.pointerType === "touch" || event.button !== 0 || disabled()) return;
      if (target.closest('[data-part="clear"], [data-part="chip-remove"]')) return;
      const chip = target.closest<HTMLElement>('[data-part="chip"]');
      if (chip) {
        event.preventDefault();
        chip.focus();
        return;
      }
      pressed = true;
      if (target !== field()) event.preventDefault();
      focusInput();
      press(target);
    },
    { signal },
  );
  root.addEventListener(
    "mousedown",
    (event) => {
      if (event.target !== field()) event.preventDefault();
    },
    { signal },
  );
  root.addEventListener(
    "click",
    (event) => {
      if (disabled()) return;
      const target = event.target as Element;
      const remove = target.closest('[data-part="chip-remove"]');
      if (remove || target.closest('[data-part="clear"]')) {
        const value = remove?.closest('[data-part="chip"]')?.getAttribute("data-value");
        if (value != null) options.onRemove(value);
        else if (!remove) options.onClear();
        focusInput();
        return;
      }
      if (pressed) {
        pressed = false;
        return;
      }
      if (target.closest('[data-part="chip"]')) return;
      focusInput();
      press(target);
    },
    { signal },
  );

  function typed(composing: boolean): void {
    const input = field();
    options.onInput(input.value, composing);
    if (composing) return;
    controller.request("first");
    if (!options.open) options.onOpenChange(true);
    if (!options.multiple && input.value === "" && options.selected) options.onClearSelection();
  }

  root.addEventListener(
    "input",
    (event) => {
      if (event.target === field()) typed((event as InputEvent).isComposing);
    },
    { signal },
  );
  root.addEventListener(
    "compositionend",
    (event) => {
      if (event.target === field()) typed(false);
    },
    { signal },
  );

  function chipKey(event: KeyboardEvent, chip: HTMLElement): void {
    const { key } = event;
    const all = chips();
    const at = all.indexOf(chip);
    const rtl = getComputedStyle(root).direction === "rtl";
    if (key === (rtl ? "ArrowRight" : "ArrowLeft")) {
      event.preventDefault();
      all[at - 1]?.focus();
    } else if (key === (rtl ? "ArrowLeft" : "ArrowRight")) {
      event.preventDefault();
      (all[at + 1] ?? field()).focus();
    } else if (key === "Backspace" || key === "Delete") {
      event.preventDefault();
      options.onRemove(chip.getAttribute("data-value") ?? "");
      // 等框架删掉节点:焦点给同位置的下一个,没有则前一个,再没有给输入框。
      frame(() => {
        const rest = chips();
        (rest[at] ?? rest[at - 1] ?? field()).focus();
      });
    } else if (key === "ArrowDown" || key === "ArrowUp") {
      event.preventDefault();
      focusInput();
      open(key === "ArrowDown" ? "first" : "last");
    } else if (key === "Enter" || key === " ") {
      event.preventDefault();
      focusInput();
    } else if (key.length === 1) {
      // 不阻止默认行为:字符落进输入框。
      focusInput();
    }
  }

  root.addEventListener(
    "keydown",
    (event) => {
      // 组合中的按键全部留给输入法,也不能传到关弹层、关对话框的监听上。
      if (event.isComposing || event.keyCode === 229) {
        event.stopPropagation();
        return;
      }
      if (event.ctrlKey || event.metaKey) return;
      const target = event.target as HTMLElement;
      if (target.getAttribute("data-part") === "chip") return chipKey(event, target);
      const input = field();
      if (target !== input || disabled()) return;
      const { key } = event;
      if (key === "ArrowDown" || key === "ArrowUp") {
        event.preventDefault();
        if (options.open) controller.move(key === "ArrowDown" ? 1 : -1);
        else open(key === "ArrowDown" ? "first" : "last");
      } else if (key === "Enter") {
        if (!options.open) return;
        event.preventDefault();
        controller.active?.click();
      } else if (key === "Escape") {
        if (options.open) {
          // 弹层在时由层栈关它;没渲染出来时自己关。
          if (controller.popup) return;
          event.preventDefault();
          options.onOpenChange(false);
        } else if (options.selected || input.value) {
          event.preventDefault();
          event.stopPropagation();
          options.onClear();
        }
      } else if (key === "Tab") {
        if (options.open) options.onOpenChange(false);
      } else if (options.multiple) {
        const rtl = getComputedStyle(root).direction === "rtl";
        const atStart = input.selectionStart === 0 && input.selectionEnd === 0;
        if (key === "Backspace" && input.value === "") {
          const value = chips().at(-1)?.getAttribute("data-value");
          if (value != null) options.onRemove(value);
        } else if (key === (rtl ? "ArrowRight" : "ArrowLeft") && atStart && !event.shiftKey) {
          const chip = chips().at(-1);
          if (!chip) return;
          event.preventDefault();
          chip.focus();
        }
      }
    },
    { signal },
  );

  return {
    update(next) {
      const was = options.open;
      options = next;
      menu.open = next.open;
      controller.input = field();
      if (was && !next.open) {
        controller.pending = controller.home = null;
        next.onClose();
      } else if (!was && next.open && !controller.pending) controller.pending = controller.home = "first";
    },
    destroy() {
      events.abort();
      if (menu.anchor === root) menu.anchor = null;
      controller.input = null;
    },
  };
}

/* ── chip 进出与换位 ── */

interface ChipRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * `root` 是 `[data-part="chips"]`,父元素是随它长高的字段。新 chip 淡入放大,删掉的在原处留一个
 * 淡出的替身(立刻脱离排版),其余滑到新位置,字段高度跟着过渡;输入框从不做动画。
 */
export function comboboxChipsBehavior(root: HTMLElement): Behavior<void> {
  const control = root.parentElement as HTMLElement;
  const rects = new Map<HTMLElement, ChipRect>();
  let height = 0;

  const chips = () => root.querySelectorAll<HTMLElement>(':scope > [data-part="chip"]');

  function record(): void {
    rects.clear();
    for (const chip of chips()) {
      rects.set(chip, { x: chip.offsetLeft, y: chip.offsetTop, width: chip.offsetWidth, height: chip.offsetHeight });
    }
    if (!isAnimating(control)) height = control.offsetHeight;
  }

  function fadeOut(chip: HTMLElement, rect: ChipRect): void {
    const ghost = chip.cloneNode(true) as HTMLElement;
    ghost.setAttribute("data-part", "chip-ghost");
    ghost.setAttribute("aria-hidden", "true");
    ghost.inert = true;
    Object.assign(ghost.style, {
      position: "absolute",
      left: `${rect.x}px`,
      top: `${rect.y}px`,
      width: `${rect.width}px`,
      height: `${rect.height}px`,
      opacity: "1",
      translate: "",
      scale: "",
    });
    root.append(ghost);
    animate(ghost, { opacity: 0, scale: 0.9 }, { exit: "fast" }, { onComplete: () => ghost.remove() });
  }

  function changed(): void {
    const present = new Set(chips());
    const removed = [...rects].filter(([chip]) => !present.has(chip));
    const added = [...present].filter((chip) => !rects.has(chip));
    // 只是框架重排了节点或替身进出时不用动。
    const moved = [...present].some((chip) => {
      const rect = rects.get(chip);
      return rect && (rect.x !== chip.offsetLeft || rect.y !== chip.offsetTop);
    });
    if (!removed.length && !added.length && !moved) return;
    for (const [chip, rect] of removed) fadeOut(chip, rect);
    for (const chip of present) {
      const rect = rects.get(chip);
      if (!rect) {
        animate(chip, { opacity: 1, scale: 1 }, "fast", { from: { opacity: 0, scale: 0.9 } });
        continue;
      }
      // 从当前画出的位置出发,中途再变也不跳。
      const x = rect.x + (current(chip, "x") ?? 0) - chip.offsetLeft;
      const y = rect.y + (current(chip, "y") ?? 0) - chip.offsetTop;
      if (x || y) animate(chip, { x: 0, y: 0 }, "fast", { from: { x, y } });
    }
    const from = isAnimating(control) ? (current(control, "height") ?? height) : height;
    stop(control);
    control.style.height = "";
    height = control.offsetHeight;
    if (from && from !== height) {
      animate(control, { height }, "fast", {
        from: { height: from },
        onComplete: () => {
          forget(control, "height");
          control.style.height = "";
        },
      });
    }
    record();
  }

  record();
  const mutations = new MutationObserver(changed);
  mutations.observe(root, { childList: true });
  const resize = new ResizeObserver(record);
  resize.observe(root);

  return {
    update() {},
    destroy() {
      mutations.disconnect();
      resize.disconnect();
      stop(control);
      control.style.height = "";
      for (const ghost of root.querySelectorAll('[data-part="chip-ghost"]')) ghost.remove();
    },
  };
}
