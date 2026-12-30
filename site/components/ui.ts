// 官网自身控件的交互:滑动高亮与选中指示器取自 packages/ui-core 的原语,与组件库手感一致;
// 下拉选择与标签页在此之上组合。
import { behavior as highlightBehavior, type HighlightHandle, type HighlightOptions } from "../../packages/ui-core/src/primitives/highlight.ts";
import { behavior as indicatorBehavior } from "../../packages/ui-core/src/primitives/indicator.ts";
import { type Language, MESSAGES, type MessageKey } from "../i18n.ts";
import { create } from "../shared.ts";

/** 中英各一份,由根元素的 lang 决定显示哪一份,切换语言时无需重画。 */
export function both(key: MessageKey, values: Record<string, string> = {}): DocumentFragment {
  const fragment = document.createDocumentFragment();
  for (const [language, tag] of [["en", "en"], ["zh", "zh-CN"]] as const satisfies [Language, string][]) {
    const node = create("span", `l-${language}`, MESSAGES[language][key].replace(/\{(\w+)\}/g, (_, name: string) => values[name] ?? ""));
    node.lang = tag;
    fragment.append(node);
  }
  return fragment;
}

/** 原语要求指示块是容器的直接子元素、排在所有项之前;列表里只能放 li。 */
function part(list: HTMLElement, name: "highlight" | "indicator") {
  const node = create(list instanceof HTMLUListElement ? "li" : "span", name === "highlight" ? "glide" : "indicator");
  node.dataset["part"] = name;
  node.setAttribute("aria-hidden", "true");
  list.prepend(node);
}

/** 一组选项共用一个悬停高亮。当前页与选中项不参与悬停。 */
export function glide(list: HTMLElement, items: string, options: HighlightOptions = {}): HighlightHandle {
  part(list, "highlight");
  return highlightBehavior(list, { items, isSelected: (item) => item.matches('[aria-current], [aria-selected="true"]'), ...options });
}

/** 方向键、Home、End 在一组元素间移动时的目标下标。 */
export function step(key: string, at: number, length: number, horizontal = false): number | undefined {
  if (key === (horizontal ? "ArrowRight" : "ArrowDown")) return (at + 1) % length;
  if (key === (horizontal ? "ArrowLeft" : "ArrowUp")) return (at - 1 + length) % length;
  if (key === "Home") return 0;
  if (key === "End") return length - 1;
  return undefined;
}

/** 返回的函数只改选中标记,供外部状态变化时同步。 */
export function tabs(list: HTMLElement, select: (tab: HTMLElement) => void): (tab: HTMLElement | undefined) => void {
  const items = [...list.querySelectorAll<HTMLElement>('[role="tab"]')];
  // 原语按 data-selected 认选中项。
  const mark = (tab: HTMLElement | undefined) => {
    for (const item of items) {
      item.ariaSelected = String(item === tab);
      item.toggleAttribute("data-selected", item === tab);
      item.tabIndex = item === tab ? 0 : -1;
    }
  };
  mark(items.find((item) => item.ariaSelected === "true"));
  glide(list, '[role="tab"]');
  part(list, "indicator");
  indicatorBehavior(list, { items: '[role="tab"]' });
  const choose = (tab: HTMLElement) => {
    mark(tab);
    select(tab);
  };
  for (const item of items) item.addEventListener("click", () => choose(item));
  list.addEventListener("keydown", (event) => {
    const next = step(event.key, items.indexOf(event.target as HTMLElement), items.length, true);
    const tab = next === undefined ? undefined : items[next];
    if (!tab) return;
    event.preventDefault();
    tab.focus();
    choose(tab);
  });
  return mark;
}

export interface Choice {
  value: string;
  label: Node | string;
}

let menus = 0;
/** 按钮加弹出列表。弹层用原生 popover:点外面与按 Esc 关闭、焦点归还都由浏览器处理。 */
export function picker(trigger: HTMLButtonElement, name: () => string, choices: () => Choice[], current: () => string, pick: (value: string) => void) {
  const menu = create("ul", "menu");
  menu.popover = "auto";
  menu.id = `menu-${menus++}`;
  menu.role = "listbox";
  trigger.popoverTargetElement = menu;
  trigger.setAttribute("aria-controls", menu.id);
  document.body.append(menu);
  glide(menu, '[role="option"]', { focusOnHover: true });
  const options = () => [...menu.querySelectorAll<HTMLElement>('[role="option"]')];
  const choose = (option: HTMLElement) => {
    menu.hidePopover();
    pick(option.dataset["value"] ?? "");
  };

  menu.addEventListener("beforetoggle", (event) => {
    if ((event as ToggleEvent).newState !== "open") return;
    // 显示前先放到按钮下方,尺寸已知后再收进视口。
    const anchor = trigger.getBoundingClientRect();
    menu.style.left = `${anchor.left}px`;
    menu.style.top = `${anchor.bottom + 4}px`;
    const selected = current();
    for (const option of options()) option.remove();
    menu.ariaLabel = name();
    menu.append(
      ...choices().map(({ value, label }) => {
        const option = create("li", "", label);
        option.role = "option";
        option.tabIndex = -1;
        option.dataset["value"] = value;
        option.ariaSelected = String(value === selected);
        option.toggleAttribute("data-selected", value === selected);
        return option;
      }),
    );
  });
  menu.addEventListener("toggle", (event) => {
    const open = (event as ToggleEvent).newState === "open";
    trigger.ariaExpanded = String(open);
    if (!open) return;
    const anchor = trigger.getBoundingClientRect();
    const { offsetWidth: width, offsetHeight: height } = menu;
    const below = anchor.bottom + 4 + height <= window.innerHeight;
    menu.style.left = `${Math.max(8, Math.min(anchor.left, document.documentElement.clientWidth - width - 8))}px`;
    menu.style.top = `${below ? anchor.bottom + 4 : Math.max(8, anchor.top - 4 - height)}px`;
    (menu.querySelector<HTMLElement>('[aria-selected="true"]') ?? options()[0])?.focus();
  });
  trigger.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    menu.showPopover();
  });
  menu.addEventListener("click", (event) => {
    const option = (event.target as Element).closest<HTMLElement>('[role="option"]');
    if (option) choose(option);
  });
  menu.addEventListener("keydown", (event) => {
    const list = options();
    const at = list.indexOf(event.target as HTMLElement);
    const next = step(event.key, at, list.length);
    if (next !== undefined) {
      event.preventDefault();
      list[next]?.focus();
    } else if ((event.key === "Enter" || event.key === " ") && list[at]) {
      event.preventDefault();
      choose(list[at]);
    } else if (event.key === "Tab") menu.hidePopover();
  });
  // 弹层固定定位,页面一滚就对不齐了。
  window.addEventListener(
    "scroll",
    (event) => {
      if (event.target !== menu && menu.matches(":popover-open")) menu.hidePopover();
    },
    { capture: true, passive: true },
  );
}

/** 不支持 `closedby="any"` 的浏览器里,补上点背景关闭。 */
export function lightDismiss(dialog: HTMLDialogElement) {
  if ("closedBy" in HTMLDialogElement.prototype) return;
  dialog.addEventListener("click", (event) => {
    if (event.target !== dialog) return;
    const box = dialog.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) dialog.close();
  });
}
