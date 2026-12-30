/**
 * Autocomplete 的框架无关部分。控制器与弹层行为来自 `components/combobox.ts`,
 * 样式在 `styles/autocomplete.css`,手感记录在 `components/autocomplete/craft.md`。
 *
 * 状态由框架持有:`value`(框里的文字,支持受控)、`draft`(输入法组合中的文字,否则 `null`)
 * 与 `open`(支持受控)。弹层实际是否渲染另由 `autocompletePopup` 决定(加载中不打开空框)。
 *
 * ```
 * Autocomplete      不渲染元素;`const controller = createAutocompleteController()`
 *
 * AutocompleteInput
 * <div {...autocompleteFieldAttrs(...)}>
 *   <div {...autocompleteControlAttrs()}>                    ← autocompleteFieldBehavior(这个元素)
 *     [有图标:<span data-part="leading">
 *                <span data-part="icon" aria-hidden="true">{icon}</span>
 *                <span data-part="spinner" aria-hidden="true"><svg>glyphs.spinner</svg></span>
 *              </span>]
 *     <span data-part="area">
 *       <Input {...autocompleteInputAttrs(...)} />
 *       [有补全:<span {...autocompleteGhostAttrs()}>
 *                  <span data-part="ghost-typed">{已输文字}</span><span data-part="ghost-rest">{剩余部分}</span>
 *                  <Kbd>Tab</Kbd>
 *                </span>]
 *     </span>
 *     <span data-part="hint" aria-hidden="true"><svg>glyphs.arrowDown</svg></span>
 *     [没有图标:<span data-part="spinner" aria-hidden="true"><svg>glyphs.spinner</svg></span>]
 *     [clearable:<button {...autocompleteClearAttrs(可清)}><svg>glyphs.close</svg></button>]
 *   </div>
 * </div>
 *
 * AutocompleteContent   结构同 ComboboxContent,属性用 autocompleteContentAttrs,行为用
 * `comboboxContentBehavior(controller)`;列表里是:
 *   AutocompleteList:<div {...comboboxListAttrs(id)}>行…</div>
 *   AutocompleteEmpty:<div {...menuEmptyAttrs()}>{按 autocompletePopup 的 empty 决定内容}</div>
 *   AutocompleteStatus:<div {...autocompleteStatusAttrs()}>
 *     [loading 且给了 loadingLabel:<span data-part="spinner"><svg>glyphs.spinner</svg></span>]{文字}
 *   </div>
 *
 * AutocompleteItem
 * <div {...menuOptionAttrs({ id, value, label, disabled, keepOpen: true })}>   ← menuItemBehavior
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="text">{children ?? label}</span>
 *   <span data-part="enter" aria-hidden="true"><svg>glyphs.cornerDownLeft</svg></span>
 * </div>
 *
 * AutocompleteMatch  按 `autocompleteMatch` 拆成三段,中间一段是 <span data-part="match">
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { createListController, type ListController, type ListItemData } from "./combobox";
import { menuIds, menuPopupAttrs, type MenuPopupAttrsOptions, type MenuSize } from "./menu";

export type AutocompleteSize = MenuSize;
export type AutocompleteItemData<I = unknown> = ListItemData<I>;

/** 加载超过这么久才显示转圈,快的响应不闪。 */
const SPINNER_DELAY = 150;

/* ── 数据 ── */

export interface AutocompleteRowsOptions<I> {
  items: readonly AutocompleteItemData<I>[];
  /** 框里的文字。 */
  query: string;
  /** `null` 原样显示(异步搜索自己过滤)。 */
  filter?: ((item: AutocompleteItemData<I>, query: string) => boolean) | null | undefined;
  limit?: number | undefined;
}

export interface AutocompleteRows<I> {
  rows: AutocompleteItemData<I>[];
  /** 被 `limit` 截掉的行数。 */
  hidden: number;
}

export function autocompleteRows<I>({ items, query, filter, limit }: AutocompleteRowsOptions<I>): AutocompleteRows<I> {
  const needle = query.trim().toLowerCase();
  let rows: AutocompleteItemData<I>[];
  if (filter === null || !needle) rows = [...items];
  else if (filter) rows = items.filter((item) => filter(item, query.trim()));
  else {
    // 以查询开头的排最前,组内保持原顺序:首行总是行内补全正在补的那一项。
    const starts: AutocompleteItemData<I>[] = [];
    const contains: AutocompleteItemData<I>[] = [];
    for (const item of items) {
      const at = item.label.toLowerCase().indexOf(needle);
      if (at === 0) starts.push(item);
      else if (at > 0) contains.push(item);
    }
    rows = starts.concat(contains);
  }
  const hidden = limit !== undefined && rows.length > limit ? rows.length - limit : 0;
  if (hidden) rows.length = limit as number;
  return { rows, hidden };
}

/** 行内补全能补成的整个标签:键盘高亮行,否则首行;不以所输文字开头就没有。 */
export function autocompleteCompletion(
  text: string,
  rows: readonly AutocompleteItemData[],
  highlight: { value: string | null; keyboard: boolean },
): string | null {
  if (!text) return null;
  const target = highlight.keyboard ? rows.find((item) => item.value === highlight.value) : rows[0];
  if (!target || target.disabled || target.label.length <= text.length) return null;
  return target.label.toLowerCase().startsWith(text.toLowerCase()) ? target.label : null;
}

/** 标签里命中查询的第一段:`[前, 命中, 后]`;没命中时命中段是空串。 */
export function autocompleteMatch(text: string, query: string): [string, string, string] {
  const needle = query.trim().toLowerCase();
  const at = needle ? text.toLowerCase().indexOf(needle) : -1;
  if (at < 0) return [text, "", ""];
  return [text.slice(0, at), text.slice(at, at + needle.length), text.slice(at + needle.length)];
}

export interface AutocompletePopupOptions {
  open: boolean;
  query: string;
  rows: number;
  loading: boolean;
  /** 上一次渲染时弹层在不在。 */
  wasShown: boolean;
  /** 上一次不在加载时是不是空结果。 */
  wasEmpty: boolean;
}

export interface AutocompletePopup {
  /** 弹层要不要渲染。 */
  shown: boolean;
  /** `AutocompleteEmpty` 显示内容。 */
  empty: boolean;
  /** 下次传进来的 `wasEmpty`。 */
  wasEmpty: boolean;
}

export function autocompletePopup(options: AutocompletePopupOptions): AutocompletePopup {
  const { open, query, rows, loading, wasShown } = options;
  const none = rows === 0 && query.trim() !== "";
  const empty = none && (!loading || options.wasEmpty);
  return {
    // 还没有任何行且在加载中:不打开一个空框;已经显示出来的保持不动。
    shown: open && (rows > 0 || empty || (loading && wasShown)),
    empty,
    wasEmpty: loading ? options.wasEmpty : none,
  };
}

/* ── 属性 ── */

export interface AutocompleteFieldAttrsOptions {
  size?: AutocompleteSize | undefined;
  open?: boolean | undefined;
  disabled?: boolean | undefined;
  invalid?: boolean | undefined;
  loading?: boolean | undefined;
}

export function autocompleteFieldAttrs({ size, open, disabled, invalid, loading }: AutocompleteFieldAttrsOptions): Attrs {
  return {
    class: "zx-autocomplete",
    "data-part": "field",
    "data-zx-size": size,
    "data-popup-open": flag(open),
    "data-disabled": flag(disabled),
    "data-invalid": flag(invalid),
    "data-loading": flag(loading),
  };
}

export function autocompleteControlAttrs(): Attrs {
  return { "data-part": "control" };
}

export interface AutocompleteInputAttrsOptions {
  id: string;
  /** 弹层在不在。 */
  open: boolean;
  invalid?: boolean | undefined;
  loading?: boolean | undefined;
  /** 调用方自己给输入框的 id(配 `<label for>`);默认由 `id` 派生。 */
  inputId?: string | undefined;
}

export function autocompleteInputAttrs(options: AutocompleteInputAttrsOptions): Attrs {
  const { id, open, invalid, loading, inputId } = options;
  return {
    id: inputId ?? menuIds(id).trigger,
    role: "combobox",
    "aria-expanded": String(open),
    "aria-controls": open ? `${id}-list` : undefined,
    "aria-autocomplete": "list",
    "aria-busy": loading ? "true" : undefined,
    "aria-invalid": invalid ? "true" : undefined,
  };
}

export function autocompleteGhostAttrs(): Attrs {
  return { "data-part": "ghost", "aria-hidden": "true" };
}

export function autocompleteClearAttrs(clearable: boolean): Attrs {
  return { type: "button", "data-part": "clear", "aria-label": "Clear", "data-empty": flag(!clearable) };
}

export function autocompleteContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  const attrs = menuPopupAttrs(options);
  delete attrs.role;
  delete attrs["aria-labelledby"];
  delete attrs.id;
  return { ...attrs, class: "zx-menu zx-menu-popup zx-autocomplete-popup", "data-fit": "" };
}

export function autocompleteStatusAttrs(): Attrs {
  return { role: "status", "aria-live": "polite", "data-part": "status" };
}

export function createAutocompleteController(): ListController {
  const controller = createListController();
  controller.shieldWhenFocused = true;
  return controller;
}

/* ── 字段 ── */

export interface AutocompleteFieldOptions {
  controller: ListController;
  /** 打开状态。 */
  open: boolean;
  /** 弹层实际渲染着。 */
  shown: boolean;
  disabled?: boolean | undefined;
  loading?: boolean | undefined;
  /** `autocompleteCompletion` 的结果,弹层不在或关掉了行内补全时是 `null`。 */
  completion: string | null;
  onOpenChange: (open: boolean) => void;
  /** 框内文字变了。`composing` 时只更新显示,不改值。 */
  onInput: (text: string, composing: boolean) => void;
  /** 采纳行内补全。点行由行的 `onSelect` 处理。 */
  onPick: (label: string) => void;
  onClear: () => void;
}

/** `root` 是字段的 `[data-part="control"]`:弹层的锚点,也是遮挡层的挖空区。 */
export function autocompleteFieldBehavior(
  root: HTMLElement,
  initial: AutocompleteFieldOptions,
): Behavior<AutocompleteFieldOptions> {
  let options = initial;
  const { controller } = options;
  const { menu } = controller;
  const events = new AbortController();
  const { signal } = events;
  let spinnerTimer: number | undefined;

  menu.anchor = root;
  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);

  const field = () => root.querySelector<HTMLInputElement>('[role="combobox"]') as HTMLInputElement;
  controller.input = field();

  function loading(on: boolean): void {
    clearTimeout(spinnerTimer);
    if (on) spinnerTimer = window.setTimeout(() => root.setAttribute("data-spinner", ""), SPINNER_DELAY);
    else root.removeAttribute("data-spinner");
  }

  /** 文字超出框宽(输入框已横向滚动)时整个隐藏补全。 */
  function fit(): void {
    const input = field();
    root.querySelector('[data-part="ghost"]')?.toggleAttribute("data-overflow", input.scrollWidth > input.clientWidth);
  }

  function open(): void {
    if (!options.open) options.onOpenChange(true);
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      const target = event.target as Element;
      if (event.pointerType === "touch" || event.button !== 0 || options.disabled) return;
      // 清除按钮按下不抢焦点。
      if (target.closest('[data-part="clear"]')) return event.preventDefault();
      if (target !== field()) event.preventDefault();
      field().focus({ preventScroll: true });
      open();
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
      if (options.disabled) return;
      const clear = (event.target as Element).closest('[data-part="clear"]');
      field().focus({ preventScroll: true });
      if (clear) options.onClear();
      else open();
    },
    { signal },
  );

  function typed(composing: boolean): void {
    options.onInput(field().value, composing);
    if (composing) return;
    controller.request(null);
    open();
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
  // 遮挡层只在输入框持有焦点时铺。
  root.addEventListener("focusin", () => controller.refresh(), { signal });
  root.addEventListener("focusout", () => queueMicrotask(() => controller.refresh()), { signal });
  root.addEventListener("scroll", fit, { capture: true, signal });

  root.addEventListener(
    "keydown",
    (event) => {
      if (event.isComposing || event.keyCode === 229) {
        event.stopPropagation();
        return;
      }
      const input = field();
      if (event.target !== input || options.disabled) return;
      const { key } = event;
      const plain = !event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey;
      if (plain && options.completion !== null && (key === "Tab" || key === "ArrowRight" || key === "ArrowLeft")) {
        const forward = getComputedStyle(root).direction === "rtl" ? "ArrowLeft" : "ArrowRight";
        const atEnd = input.selectionStart === input.value.length && input.selectionEnd === input.value.length;
        if (key === "Tab" || (key === forward && atEnd)) {
          event.preventDefault();
          options.onPick(options.completion);
          return;
        }
      }
      if (event.ctrlKey || event.metaKey) return;
      if (key === "ArrowDown" || key === "ArrowUp") {
        event.preventDefault();
        if (options.shown) controller.move(key === "ArrowDown" ? 1 : -1);
        else {
          controller.request(key === "ArrowDown" ? "first" : "last");
          controller.keyboard = true;
          open();
        }
      } else if (key === "Enter") {
        if (!options.shown) return;
        const active = controller.active;
        // 没有高亮:保留所输文字,关闭,表单照常提交。
        if (!active) return options.onOpenChange(false);
        event.preventDefault();
        active.click();
      } else if (key === "Escape") {
        // 弹层在时由层栈关它。
        if (options.shown) return;
        if (!options.open && !input.value) return;
        event.preventDefault();
        event.stopPropagation();
        if (options.open) options.onOpenChange(false);
        else options.onClear();
      } else if (key === "Tab" && options.open) options.onOpenChange(false);
    },
    { signal },
  );

  if (options.loading) loading(true);
  fit();

  return {
    update(next) {
      const was = options;
      options = next;
      menu.open = next.open;
      controller.input = field();
      if (!was.loading !== !next.loading) loading(!!next.loading);
      if (was.shown && !next.shown) controller.pending = controller.home = null;
      fit();
    },
    destroy() {
      events.abort();
      loading(false);
      if (menu.anchor === root) menu.anchor = null;
      controller.input = null;
    },
  };
}
