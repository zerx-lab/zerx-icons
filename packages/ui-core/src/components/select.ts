/**
 * Select 的框架无关部分。弹层、行、高亮、选中背景来自 `components/menu.ts`,
 * 样式在 `styles/select.css`,手感记录在 `components/select/craft.md`。
 *
 * 状态由框架持有:`value`(空串表示没选)、`open`,都支持受控与非受控。`id` 是框架生成的稳定 id。
 * trigger 行为需要全部选项(弹层没打开过也要能显示标签、打字换值):框架从
 * `SelectItem` 的属性收集出 `items`。
 *
 * ```
 * Select            不渲染元素;`const menu = createMenu()`,向后代提供 value、open、size 等
 *
 * SelectTrigger
 * <div {...selectFieldAttrs({ size })}>
 *   <button {...selectTriggerAttrs(...)}>                    ← selectTriggerBehavior
 *     [<span data-part="icon" aria-hidden="true">{所选项图标,否则自己的 icon}</span>]
 *     <span data-part="value">{所选项标签,否则占位文字}</span>
 *     <span data-part="chevron" aria-hidden="true"><svg>glyphs.chevronDown,线宽 2</svg></span>
 *   </button>
 *   [给了 name 或 required:
 *     <select {...menuNativeAttrs()} name required disabled value={value}>   ← menuFormBehavior
 *       <option value="" />[<option value={value} />]
 *     </select>]
 *   [<span {...selectErrorAttrs(id)}>{error}</span>]
 * </div>
 *
 * SelectContent     挂载规则与菜单弹层相同(关闭后留到 `onExitComplete`),渲染进 portal
 * <div {...menuShieldAttrs()} />
 * <div {...menuPositionerAttrs()}>                           ← selectContentBehavior(这个元素)
 *   <div {...selectContentAttrs({ id, size, substrate })}>
 *     <div data-part="viewport">
 *       <div data-part="list">
 *         <div data-part="indicator" aria-hidden="true" />
 *         <div data-part="highlight" aria-hidden="true" />
 *         <div data-part="focus-ring" aria-hidden="true" />
 *         SelectItem、SelectGroup、SelectSeparator
 *       </div>
 *     </div>
 *     <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 *   </div>
 * </div>
 *
 * SelectItem
 * <div {...menuOptionAttrs({ value, label, selected, disabled })}>   ← menuItemBehavior(行, { onSelect })
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="text">{label}</span>
 *   <span data-part="check" aria-hidden="true">
 *     <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
 *          stroke-linecap="round" stroke-linejoin="round"><path d={menuCheckPath} pathLength="1" /></svg>
 *   </span>
 * </div>
 *
 * SelectGroup       <div {...selectGroupAttrs(labelId)}>
 * SelectLabel       <div {...menuLabelAttrs()} id={labelId}>
 * SelectSeparator   <div {...menuSeparatorAttrs()} />
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { isDisabled, part } from "../primitives/dom";
import * as indicator from "../primitives/indicator";
import { trackModality } from "../primitives/modality";
import {
  createTypeahead,
  menuIds,
  menuPopupAttrs,
  menuPopupBehavior,
  type Menu,
  type MenuPopupAttrsOptions,
  type MenuPopupHandle,
  type MenuPopupOptions,
  type MenuSize,
} from "./menu";

export type SelectSize = MenuSize;
export type SelectVariant = "bordered" | "borderless";

export interface SelectItemData<I = unknown> {
  value: string;
  label: string;
  disabled?: boolean | undefined;
  icon?: I;
}

export const selectPlaceholder = "Select…";

/** 选中后弹层再停多久才关:让勾画完、背景滑到新行。 */
const CLOSE_DELAY = 300;
/** 拖选:未选行要纵向移动过这么远,或打开超过 `DRAG_GUARD`;已选行只认后者。 */
const DRAG_DISTANCE = 8;
const DRAG_GUARD = 400;
const ITEM = "[data-zx-item]";
/** 按过这些键之后才画焦点环。 */
const RING_KEYS = /^(Arrow(Up|Down)|Home|End|Page(Up|Down)|Tab)$/;

/* ── 属性 ── */

export function selectFieldAttrs({ size }: { size?: SelectSize | undefined } = {}): Attrs {
  return { class: "zx-select", "data-part": "field", "data-zx-size": size };
}

export interface SelectTriggerAttrsOptions {
  id: string;
  open: boolean;
  disabled?: boolean | undefined;
  required?: boolean | undefined;
  /** 默认 `bordered`。 */
  variant?: SelectVariant | undefined;
  invalid?: boolean | undefined;
  /** 还没有选中项,显示的是占位文字。 */
  empty?: boolean | undefined;
  /** 调用方自己给 trigger 的 id(配 `<label for>`);默认由 `id` 派生。 */
  triggerId?: string | undefined;
}

export function selectTriggerAttrs(options: SelectTriggerAttrsOptions): Attrs {
  const { id, open, disabled, required, variant = "bordered", invalid, empty, triggerId } = options;
  const ids = menuIds(id);
  return {
    id: triggerId ?? ids.trigger,
    type: "button",
    role: "combobox",
    "data-part": "trigger",
    "data-variant": variant,
    "data-popup-open": flag(open),
    "data-invalid": flag(invalid),
    "data-placeholder": flag(empty),
    "aria-haspopup": "listbox",
    "aria-expanded": String(open),
    "aria-controls": open ? ids.content : undefined,
    "aria-invalid": invalid ? "true" : undefined,
    "aria-required": required ? "true" : undefined,
    ...(invalid && { "aria-describedby": `${id}-error` }),
    ...(disabled && { disabled: true }),
  };
}

export function selectErrorAttrs(id: string): Attrs {
  return { id: `${id}-error`, "data-part": "error" };
}

export function selectContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  return { ...menuPopupAttrs(options), class: "zx-menu zx-menu-popup zx-select-popup", role: "listbox", "data-fit": "" };
}

export function selectGroupAttrs(labelId: string): Attrs {
  return { role: "group", "aria-labelledby": labelId, "data-part": "group" };
}

/* ── trigger ── */

export interface SelectTriggerBehaviorOptions {
  /** `createMenu()`,与弹层共用。 */
  menu: Menu;
  open: boolean;
  disabled?: boolean | undefined;
  value: string;
  items: readonly SelectItemData[];
  onOpenChange: (open: boolean) => void;
  /** 关闭态打字命中时直接换值。 */
  onValueChange: (value: string) => void;
}

export function selectTriggerBehavior(
  trigger: HTMLElement,
  initial: SelectTriggerBehaviorOptions,
): Behavior<SelectTriggerBehaviorOptions> {
  trackModality();
  let options = initial;
  const { menu } = options;
  const events = new AbortController();
  const { signal } = events;
  const typeahead = createTypeahead();
  /** 鼠标按下已经处理过开合,随后的 `click` 忽略。 */
  let pressed = false;
  let drag: AbortController | null = null;

  menu.anchor = trigger;
  menu.open = options.open;
  menu.setOpen = (open) => options.onOpenChange(open);

  const disabled = () => !!options.disabled || isDisabled(trigger);

  function open(): void {
    menu.openedAt = performance.now();
    menu.requestOpen("first");
  }

  /** 按住拖到某一行松开即选中;阈值防止按下时弹到指针下的行被误选。 */
  function trackRelease(down: PointerEvent): void {
    drag?.abort();
    drag = new AbortController();
    const release = drag;
    let moved = 0;
    let lastY = down.clientY;
    document.addEventListener(
      "pointermove",
      (event) => {
        moved += Math.abs(event.clientY - lastY);
        lastY = event.clientY;
      },
      { capture: true, signal: release.signal },
    );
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
        const row = hit.closest<HTMLElement>(ITEM);
        if (!row || isDisabled(row)) return;
        const late = event.timeStamp - down.timeStamp > DRAG_GUARD;
        if (late || (moved >= DRAG_DISTANCE && !row.hasAttribute("data-selected"))) row.click();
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
      if (options.open) return menu.requestClose();
      open();
      trackRelease(event);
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
      if (options.open) menu.requestClose();
      else open();
    },
    { signal },
  );
  trigger.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented || event.isComposing || event.keyCode === 229 || disabled()) return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const { key } = event;
      if (key === "Enter" || (key === " " && !typeahead.pending) || key === "ArrowDown" || key === "ArrowUp") {
        event.preventDefault();
        pressed = false;
        if (event.repeat) return;
        if (!options.open) open();
        else if (key === "Enter" || key === " ") menu.requestClose();
        return;
      }
      if (options.open || key.length !== 1) return;
      event.preventDefault();
      const enabled = options.items.filter((item) => !item.disabled);
      const index = typeahead.search(
        key,
        enabled.map((item) => item.label),
        enabled.findIndex((item) => item.value === options.value),
      );
      const match = enabled[index];
      if (match && match.value !== options.value) options.onValueChange(match.value);
    },
    { signal },
  );

  return {
    update(next) {
      options = next;
      menu.open = next.open;
    },
    destroy() {
      events.abort();
      drag?.abort();
      if (menu.anchor === trigger) menu.anchor = null;
    },
  };
}

/* ── 弹层 ── */

function contentOptions(options: MenuPopupOptions): MenuPopupOptions {
  return {
    ...options,
    side: "bottom",
    align: "start",
    sideOffset: 6,
    loop: false,
    selectCloseDelay: CLOSE_DELAY,
    initialItem: (items) => items.find((item) => item.hasAttribute("data-selected")),
  };
}

/** 菜单弹层加上 select 的焦点规则:打开时停在已选行,焦点环只给键盘。 */
export function selectContentBehavior(positioner: HTMLElement, initial: MenuPopupOptions): MenuPopupHandle {
  let options = initial;
  let open = initial.open;
  const handle = menuPopupBehavior(positioner, contentOptions(initial));
  const popup = part(positioner, "popup") as HTMLElement;
  const list = popup.querySelector<HTMLElement>('[data-part="list"]') as HTMLElement;
  const events = new AbortController();
  const { signal } = events;

  /** trigger 可以带调用方的 id,列表的名称跟着它走。 */
  function label(): void {
    const triggerId = options.menu.anchor?.id;
    if (triggerId) popup.setAttribute("aria-labelledby", triggerId);
  }
  label();

  let keyboard = false;
  let ringed: HTMLElement | null = null;
  const element = part(list, "focus-ring");
  const ring = element
    ? indicator.behavior(list, { indicator: element, tier: "fast", isSelected: (item) => item === ringed })
    : null;

  function paint(): void {
    const focused = document.activeElement;
    const next = keyboard && focused instanceof HTMLElement && focused.matches(ITEM) && list.contains(focused) ? focused : null;
    if (next === ringed) return;
    ringed = next;
    ring?.remeasure();
  }

  /** 打开瞬间看 trigger:键盘聚焦着它,环从第一帧就画。 */
  function begin(): void {
    keyboard = options.menu.anchor?.matches(":focus-visible") === true;
  }

  popup.addEventListener(
    "keydown",
    (event) => {
      if (!RING_KEYS.test(event.key)) return;
      keyboard = true;
      // 首末行再按方向键焦点不动,也要把环补上。
      queueMicrotask(paint);
    },
    { signal },
  );
  popup.addEventListener("focusin", paint, { signal });
  popup.addEventListener(
    "pointermove",
    (event) => {
      if (event.pointerType === "touch" || !keyboard) return;
      keyboard = false;
      paint();
    },
    { signal },
  );
  if (open) begin();

  return {
    list: handle.list,
    update(next) {
      options = next;
      if (next.open && !open) begin();
      open = next.open;
      handle.update(contentOptions(next));
      label();
    },
    destroy() {
      events.abort();
      ring?.destroy();
      handle.destroy();
    },
  };
}
