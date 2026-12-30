/**
 * 整组共用的键盘焦点环(checkbox-group、radio-group、tabs)。框架渲染
 * `<div data-part="focus-ring" aria-hidden="true">`,项匹配 `[data-zx-item]`。
 */
import * as indicator from "../primitives/indicator";
import { lastInput, trackModality } from "../primitives/modality";

const ITEM = "[data-zx-item]";

export function focusRing(root: HTMLElement): { destroy(): void } {
  trackModality();
  const element = root.querySelector<HTMLElement>(':scope > [data-part="focus-ring"]');
  let ringed: HTMLElement | null = null;
  const ring = element
    ? indicator.behavior(root, { indicator: element, tier: "fast", isSelected: (item) => item === ringed })
    : null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  function set(item: HTMLElement | null): void {
    if (item === ringed) return;
    ringed = item;
    ring?.remeasure();
  }

  root.addEventListener(
    "focusin",
    (event) => {
      const item = (event.target as Element).closest<HTMLElement>(ITEM);
      // 脚本 `focus()` 会被判成 `:focus-visible`,指针带来的焦点靠输入方式排除。
      set(item && lastInput() === "keyboard" && item.matches(":focus-visible") ? item : null);
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (!root.contains(event.relatedTarget as Node | null)) set(null);
    },
    listen,
  );

  return {
    destroy() {
      events.abort();
      ring?.destroy();
    },
  };
}

/**
 * 指针按下时由脚本把焦点放到行上:浏览器默认会聚焦点中的内部节点,方向键随之失效。
 * 行里真正可交互的子元素不拦截。
 */
export function focusRowOnPress(root: HTMLElement, signal: AbortSignal): void {
  root.addEventListener(
    "mousedown",
    (event) => {
      if (event.button !== 0) return;
      const target = event.target as Element;
      const item = target.closest<HTMLElement>(ITEM);
      if (!item || !root.contains(item) || isInnerControl(target, item)) return;
      event.preventDefault();
      item.focus({ preventScroll: true });
    },
    { signal },
  );
}

/** `target` 落在 `item` 内部另一个可交互元素上。 */
export function isInnerControl(target: Element, item: Element): boolean {
  const control = target.closest("a[href], button, input, select, textarea, [contenteditable]");
  return control !== null && control !== item && item.contains(control);
}
