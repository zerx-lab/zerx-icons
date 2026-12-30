/**
 * 图标或文字切换,新旧同时进行。框架把几份内容都渲染出来叠在同一格
 * (`.zx-swap > [data-part="swap-item"]`),当前那份带 `data-active`;
 * 容器按最大的一份定尺寸,切换时不跳。
 */
import type { Behavior } from "../behavior";
import { animate, stop, type Values } from "../motion";

export interface SwapOptions {
  /** `icon`(默认):淡入淡出加缩放与模糊;`fade`:只淡入淡出,给文字用。 */
  effect?: "icon" | "fade";
}

export function behavior(root: HTMLElement, initial: SwapOptions = {}): Behavior<SwapOptions> {
  let options = initial;
  const states = new WeakMap<HTMLElement, boolean>();

  function sync(): void {
    const icon = (options.effect ?? "icon") === "icon";
    const shown: Values = icon ? { opacity: 1, scale: 1, blur: 0 } : { opacity: 1 };
    const hidden: Values = icon ? { opacity: 0, scale: 0.6, blur: 4 } : { opacity: 0 };
    for (const item of root.querySelectorAll<HTMLElement>(':scope > [data-part="swap-item"]')) {
      const active = item.hasAttribute("data-active");
      const before = states.get(item);
      if (before === active) continue;
      states.set(item, active);
      if (active) item.removeAttribute("aria-hidden");
      else item.setAttribute("aria-hidden", "true");
      if (before === undefined) animate(item, active ? shown : hidden, "instant");
      else if (active) animate(item, shown, "fast");
      else animate(item, hidden, { exit: "fast" });
    }
  }

  const mutations = new MutationObserver(sync);
  mutations.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-active"] });
  sync();

  return {
    update(next) {
      options = next;
      sync();
    },
    destroy() {
      mutations.disconnect();
      for (const item of root.querySelectorAll<HTMLElement>(':scope > [data-part="swap-item"]')) stop(item);
    },
  };
}
