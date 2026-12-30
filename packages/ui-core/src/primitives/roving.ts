/**
 * 一组项里的键盘移动:方向键、Home/End、首字母查找,跳过禁用项,横向时跟随 RTL。
 * 默认移动真实焦点并维护唯一的 `tabindex="0"`;`virtual` 时焦点留在输入框,
 * 用 `aria-activedescendant` 指向当前项。
 */
import type { Behavior } from "../behavior";
import { now } from "../motion";
import { isDisabled, isSelected, queryItems } from "./dom";
import { trackModality } from "./modality";

export interface RovingOptions {
  /** 项的选择器,默认 `[data-zx-item]`。 */
  items?: string;
  /** 响应哪组方向键,默认 `vertical`。 */
  orientation?: "vertical" | "horizontal" | "both";
  /** 到头是否绕回,默认 `true`。 */
  loop?: boolean;
  /** 输入字符跳到以它开头的项(取 `data-zx-label` 或文字内容),默认关。 */
  typeahead?: boolean;
  isDisabled?: (item: HTMLElement) => boolean;
  /** 只处理事件源就是某一项、且不带 Shift 的按键:组里的输入框照常打字和移动光标。 */
  itemsOnly?: boolean;
  /** 焦点不动,由 `keyTarget` 收按键。 */
  virtual?: boolean;
  /** `virtual` 时收按键、挂 `aria-activedescendant` 的元素(通常是输入框),默认 `root`。 */
  keyTarget?: () => HTMLElement | null | undefined;
  /** 移动之后。单选组在这里选中,虚拟焦点在这里移动高亮。 */
  onMove?: (item: HTMLElement) => void;
}

export interface RovingHandle extends Behavior<RovingOptions> {
  readonly current: HTMLElement | null;
  move(item: HTMLElement): void;
  first(): void;
  last(): void;
  /** 忘掉当前项,重新按选中项定 Tab 停靠点(选中项从外部改变、焦点不在组内时用)。 */
  reset(): void;
}

const MARKER = "data-zx-roving";
const TYPEAHEAD_RESET = 0.5;

let ids = 0;

export function behavior(root: HTMLElement, initial: RovingOptions = {}): RovingHandle {
  trackModality();
  let options = initial;
  let current: HTMLElement | null = null;
  let target: HTMLElement = root;
  let typed = "";
  let typedAt = 0;
  let events = new AbortController();

  function items(): HTMLElement[] {
    const disabled = options.isDisabled ?? isDisabled;
    return queryItems(root, options.items ?? "[data-zx-item]", MARKER).filter(
      (item) => !disabled(item) && !item.closest("[hidden], [inert]"),
    );
  }

  /** 保证整组只有一个可 Tab 到的项:当前项,否则选中项,否则第一项。 */
  function tabStops(): void {
    if (options.virtual) return;
    const all = queryItems(root, options.items ?? "[data-zx-item]", MARKER);
    const enabled = items();
    if (!current || !enabled.includes(current)) current = enabled.find(isSelected) ?? enabled[0] ?? null;
    for (const item of all) item.tabIndex = item === current ? 0 : -1;
  }

  function move(item: HTMLElement): void {
    current = item;
    if (options.virtual) {
      item.id ||= `zx-item-${++ids}`;
      target.setAttribute("aria-activedescendant", item.id);
    } else {
      tabStops();
      item.focus({ preventScroll: true });
    }
    item.scrollIntoView({ block: "nearest", inline: "nearest" });
    options.onMove?.(item);
  }

  function search(list: HTMLElement[], key: string): void {
    const time = now();
    if (time - typedAt > TYPEAHEAD_RESET) typed = "";
    typedAt = time;
    typed += key.toLowerCase();
    // 连按同一个字母:在以它开头的项之间轮换。
    const repeated = [...typed].every((char) => char === typed[0]);
    const needle = repeated ? (typed[0] as string) : typed;
    const at = current ? list.indexOf(current) : -1;
    const start = repeated ? at + 1 : Math.max(at, 0);
    for (let i = 0; i < list.length; i++) {
      const item = list[(start + i) % list.length] as HTMLElement;
      const label = (item.getAttribute("data-zx-label") ?? item.textContent ?? "").trim().toLowerCase();
      if (label.startsWith(needle)) {
        move(item);
        return;
      }
    }
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;
    const from = event.target as Element;
    // 嵌套的另一组自己处理。
    if (!options.virtual && from !== root && from.closest(`[${MARKER}]`) !== root) return;
    if (options.itemsOnly && (event.shiftKey || !from.matches(options.items ?? "[data-zx-item]"))) return;
    const list = items();
    if (list.length === 0) return;
    const orientation = options.orientation ?? "vertical";
    const vertical = orientation !== "horizontal";
    const horizontal = orientation !== "vertical";
    const rtl = horizontal && getComputedStyle(root).direction === "rtl";
    const at = current ? list.indexOf(current) : -1;
    let step = 0;
    if ((vertical && event.key === "ArrowDown") || (horizontal && event.key === (rtl ? "ArrowLeft" : "ArrowRight"))) {
      step = 1;
    } else if ((vertical && event.key === "ArrowUp") || (horizontal && event.key === (rtl ? "ArrowRight" : "ArrowLeft"))) {
      step = -1;
    }
    let next: HTMLElement | undefined;
    if (step !== 0) {
      let index = at < 0 ? (step > 0 ? 0 : list.length - 1) : at + step;
      if (options.loop !== false) index = (index + list.length) % list.length;
      next = list[index] ?? (current && list.includes(current) ? current : undefined);
    } else if ((event.key === "Home" || event.key === "End") && !(options.virtual && from.matches("input, textarea"))) {
      // 虚拟焦点时 Home/End 留给输入框里的光标。
      next = event.key === "Home" ? list[0] : list[list.length - 1];
    } else {
      // 打到一半时空格算查找内容,不当作激活。
      const spacing = event.key === " " && typed !== "" && now() - typedAt <= TYPEAHEAD_RESET;
      if (options.typeahead && !options.virtual && event.key.length === 1 && (event.key !== " " || spacing)) {
        event.preventDefault();
        search(list, event.key);
      }
      return;
    }
    event.preventDefault();
    if (next) move(next);
  }

  function listen(): void {
    events.abort();
    events = new AbortController();
    target = (options.virtual ? options.keyTarget?.() : null) ?? root;
    target.addEventListener("keydown", onKeyDown, { signal: events.signal });
    root.addEventListener(
      "focusin",
      (event) => {
        if (options.virtual) return;
        const item = (event.target as Element).closest<HTMLElement>(options.items ?? "[data-zx-item]");
        if (!item || item === current || item.closest(`[${MARKER}]`) !== root) return;
        current = item;
        tabStops();
      },
      { signal: events.signal },
    );
  }

  const mutations = new MutationObserver(tabStops);
  root.setAttribute(MARKER, "");
  listen();
  tabStops();
  mutations.observe(root, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["data-selected", "data-disabled", "disabled", "aria-disabled", "hidden"],
  });

  return {
    get current() {
      return current;
    },
    move,
    first() {
      const item = items()[0];
      if (item) move(item);
    },
    last() {
      const list = items();
      const item = list[list.length - 1];
      if (item) move(item);
    },
    reset() {
      current = null;
      tabStops();
    },
    update(next) {
      options = next;
      if (((next.virtual ? next.keyTarget?.() : null) ?? root) !== target) listen();
      tabStops();
    },
    destroy() {
      events.abort();
      mutations.disconnect();
      root.removeAttribute(MARKER);
      if (options.virtual) target.removeAttribute("aria-activedescendant");
    },
  };
}
