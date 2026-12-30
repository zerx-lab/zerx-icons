/**
 * 展开到量出的确切高度。框架渲染
 * `<div data-part="collapse"><div data-part="collapse-content">…</div></div>`,内容始终保留。
 * 只有自己开合时播动画;展开完成后是 `height: auto`,子级高度变化直接跟上。
 */
import type { Behavior } from "../behavior";
import { animate, current, forget, frame, stop, type Tier } from "../motion";
import { part } from "./dom";

export interface CollapseOptions {
  open: boolean;
  /** 被量高度的元素,默认 `:scope > [data-part="collapse-content"]`。 */
  content?: HTMLElement | null;
  /** 默认 `fast`。 */
  tier?: Tier;
  onOpenComplete?: () => void;
  onCloseComplete?: () => void;
}

export function behavior(root: HTMLElement, initial: CollapseOptions): Behavior<CollapseOptions> {
  let options = initial;
  let open = initial.open;
  let content = options.content ?? part(root, "collapse-content");
  /** 展开途中量到的目标高度;不在展开中时是 `null`。 */
  let opening: number | null = null;

  const measured = () => content?.offsetHeight ?? 0;

  function settleOpen(): void {
    opening = null;
    forget(root, "height");
    root.style.height = "auto";
    root.style.overflow = "";
  }

  function rest(): void {
    root.inert = !open;
    root.setAttribute("data-state", open ? "open" : "closed");
    if (open) {
      settleOpen();
      if (content) animate(content, { opacity: 1 }, "instant");
    } else {
      opening = null;
      root.style.overflow = "clip";
      animate(root, { height: 0 }, "instant");
      if (content) animate(content, { opacity: 0 }, "instant");
    }
  }

  function toggle(): void {
    root.inert = !open;
    root.setAttribute("data-state", open ? "open" : "closed");
    root.style.overflow = "clip";
    // 只在这一刻读一次布局;动画中从当前值继续。
    const from = current(root, "height") ?? (root.style.height === "auto" ? measured() : 0);
    animate(root, { height: from }, "instant");
    if (open) {
      opening = measured();
      animate(root, { height: opening }, options.tier ?? "fast", {
        onComplete: () => {
          settleOpen();
          options.onOpenComplete?.();
        },
      });
      // 透明度走缓出:内容是化开的,不是被裁切边切出来的。
      if (content) animate(content, { opacity: 1 }, { exit: "fast" });
    } else {
      opening = null;
      animate(root, { height: 0 }, { exit: options.tier ?? "fast" }, {
        onComplete: () => options.onCloseComplete?.(),
      });
      if (content) animate(content, { opacity: 0 }, { exit: "fast" });
    }
  }

  // 展开途中内容自己变了高度(嵌套的折叠项开合):直接到位,不让弹簧去追子级的动画。
  // 回调里只量,下一帧才改高度:当场改会让祖先的观察落空(浏览器报 ResizeObserver loop)。
  let cancelSettle: (() => void) | null = null;
  const resize = new ResizeObserver(() => {
    if (opening === null || cancelSettle || measured() === opening) return;
    cancelSettle = frame(() => {
      cancelSettle = null;
      // 这一帧里可能已经收起或自然到位。
      if (opening === null) return;
      settleOpen();
      options.onOpenComplete?.();
    });
  });
  if (content) resize.observe(content);
  rest();

  return {
    update(next) {
      options = next;
      const nextContent = next.content ?? part(root, "collapse-content");
      if (nextContent !== content) {
        resize.disconnect();
        content = nextContent;
        if (content) resize.observe(content);
      }
      if (next.open === open) return;
      open = next.open;
      toggle();
    },
    destroy() {
      resize.disconnect();
      cancelSettle?.();
      stop(root);
      if (content) stop(content);
    },
  };
}
