/**
 * MessageScroller 的框架无关部分,InputMessage 一组。只管滚动位置,不存消息。
 * 样式在 `styles/message-scroller.css`,手感记录见 `components/input-message/craft.md` 的 M1–M7。
 *
 * ```
 * <div {...messageScrollerAttrs()}>                              ← messageScrollerBehavior
 *   <div {...messageScrollerViewportAttrs({ label })}>
 *     {children}
 *     <div data-part="spacer" aria-hidden="true"></div>
 *   </div>
 * </div>
 *
 * children:
 * <div {...messageScrollerContentAttrs({ busy })}>               ← messageScrollerContentBehavior
 *   <div {...messageScrollerItemAttrs({ anchor })}>…</div>
 * </div>
 * [不在末尾或退场中:
 *   <button {...messageScrollerButtonAttrs({ label })}>glyphs.arrowDown</button>
 *     ← primitives/layout 的 itemBehavior(messageScrollerButtonEnter, exiting = atEnd)]
 * ```
 * `atEnd` 由行为经 `onAtEndChange` 报告(初值 `true`)。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { frame } from "../motion";
import { offsetRect, part } from "../primitives/dom";
import type { ItemOptions } from "../primitives/layout";
import * as press from "../primitives/press";
import { scrollGlide } from "../primitives/scroll-glide";

export interface MessageScrollerOptions {
  /** 默认 `true`。 */
  autoScroll?: boolean | undefined;
  /** 锚点行上方露出的上一条消息,默认 16。 */
  peek?: number | undefined;
  onAtEndChange?: ((atEnd: boolean) => void) | undefined;
}

export interface MessageScrollerBehavior extends Behavior<MessageScrollerOptions> {
  scrollToEnd(): void;
}

/** 距末尾不超过这么多视为在末尾。 */
const AT_END = 24;
const INTERRUPT_KEYS: Record<string, true> = {
  ArrowUp: true,
  ArrowDown: true,
  PageUp: true,
  PageDown: true,
  Home: true,
  End: true,
  " ": true,
};

export const messageScrollerButtonEnter: ItemOptions = {
  hidden: { opacity: 0, scale: 0.9, y: 4 },
  tier: "moderate",
  appear: true,
};

export function messageScrollerAttrs(): Attrs {
  return { class: "zx-message-scroller" };
}

export function messageScrollerViewportAttrs({ label = "Conversation" }: { label?: string | undefined }): Attrs {
  return { "data-part": "viewport", "data-zx-scroll": "", role: "region", "aria-label": label, tabindex: 0 };
}

export function messageScrollerContentAttrs({ busy }: { busy?: boolean | undefined }): Attrs {
  return {
    "data-part": "content",
    "data-zx-scroller-content": "",
    role: "log",
    "aria-busy": busy ? "true" : undefined,
  };
}

export function messageScrollerItemAttrs({ anchor }: { anchor?: boolean | undefined }): Attrs {
  return { "data-part": "item", "data-anchor": anchor ? "" : undefined };
}

export function messageScrollerButtonAttrs({ label = "Scroll to latest" }: { label?: string | undefined }): Attrs {
  return { type: "button", "data-part": "to-end", "aria-label": label };
}

/** 晚一帧打 `data-ready`:首次挂载就在里面的行据此认定自己是历史。 */
export function messageScrollerContentBehavior(root: HTMLElement): Behavior<object> {
  const cancel = frame(() => root.setAttribute("data-ready", ""));
  return { update() {}, destroy: cancel };
}

export function messageScrollerBehavior(
  root: HTMLElement,
  initial: MessageScrollerOptions = {},
): MessageScrollerBehavior {
  let options = initial;
  const viewport = part(root, "viewport") as HTMLElement;
  const spacer = part(viewport, "spacer");
  const glide = scrollGlide(viewport);
  const pressing = press.behavior(root, { selector: '[data-part="to-end"]' });
  let following = true;
  let atEnd = true;
  let anchor: HTMLElement | null = null;
  /** 自己最后一次写的滚动位置;对得上的滚动事件不改跟随状态。 */
  let written = -1;
  let content: HTMLElement | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const end = () => viewport.scrollHeight - viewport.clientHeight;
  const near = () => end() - viewport.scrollTop <= AT_END;

  function report(): void {
    const next = (glide.active && following) || near();
    if (next === atEnd) return;
    atEnd = next;
    options.onAtEndChange?.(next);
  }

  function write(): void {
    viewport.scrollTop = end();
    written = viewport.scrollTop;
  }

  /** 锚点行下方垫高,让它能滑到顶部;回复长高时垫高缩小,归零后回到普通跟随。 */
  function fit(): void {
    if (!anchor || !spacer || !content) return;
    let height = 0;
    const rect = anchor.isConnected ? offsetRect(anchor, content) : null;
    if (rect) {
      const style = getComputedStyle(viewport);
      // 全用布局偏移量:进场动画中的变换不影响结果。
      const bottom = content.offsetHeight + Number.parseFloat(style.paddingBottom);
      height = Math.max(0, rect.y - (options.peek ?? 16) + viewport.clientHeight - Number.parseFloat(style.paddingTop) - bottom);
    }
    spacer.style.height = height ? `${height}px` : "";
    if (!height) anchor = null;
  }

  function settle(): void {
    fit();
    if (!glide.active && following && (options.autoScroll ?? true)) write();
    report();
  }

  const resize = new ResizeObserver(settle);

  function attach(): void {
    const next = part(viewport, "content");
    if (next === content) return;
    if (content) resize.unobserve(content);
    content = next;
    if (content) resize.observe(content);
  }

  function scrollToEnd(): void {
    following = true;
    glide.to(end, () => {
      written = viewport.scrollTop;
      report();
    });
    report();
  }

  const mutations = new MutationObserver((records) => {
    attach();
    let added: HTMLElement | null = null;
    for (const record of records) {
      if (record.target !== content) continue;
      for (const node of record.addedNodes) {
        if (node instanceof HTMLElement && node.hasAttribute("data-anchor")) added = node;
      }
    }
    // 整个内容列刚换上时里面的行是历史,不滑。
    if (added && content?.hasAttribute("data-ready")) {
      anchor = added;
      fit();
      scrollToEnd();
    } else if (anchor && !anchor.isConnected) fit();
  });

  function interrupt(): void {
    if (!glide.active) return;
    glide.cancel();
    following = near();
    report();
  }

  viewport.addEventListener(
    "scroll",
    () => {
      if (!glide.active && Math.abs(viewport.scrollTop - written) >= 1) following = near();
      report();
    },
    { signal: events.signal, passive: true },
  );
  viewport.addEventListener("wheel", interrupt, { signal: events.signal, passive: true });
  viewport.addEventListener("touchstart", interrupt, { signal: events.signal, passive: true });
  viewport.addEventListener("pointerdown", interrupt, listen);
  viewport.addEventListener(
    "keydown",
    (event) => {
      if (INTERRUPT_KEYS[event.key]) interrupt();
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const button = (event.target as Element).closest('[data-part="to-end"]');
      if (!button) return;
      // 按钮到末尾后会消失,键盘焦点留在滚动区。
      if (button.matches(":focus-visible")) viewport.focus({ preventScroll: true });
      scrollToEnd();
    },
    listen,
  );

  attach();
  resize.observe(viewport);
  mutations.observe(viewport, { childList: true, subtree: true });
  write();

  return {
    scrollToEnd,
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      resize.disconnect();
      mutations.disconnect();
      glide.cancel();
      pressing.destroy();
    },
  };
}
