/**
 * ChatMessage 的框架无关部分。样式在 `styles/chat-message.css`,手感记录在
 * `components/chat-message/craft.md`。
 *
 * ```
 * <div {...chatMessageAttrs({ from, size })}>                   ← chatMessageBehavior
 *   [files 非空: <div data-part="attachments">逐个 FileThumbnail(size=thumbnailSize,默认 64)</div>]
 *   [正文非空:  <div data-part="body" dir="auto">{children}</div>]
 *   [chatMessageHasMeta:
 *     <div data-part="meta">
 *       [from="user" && time: <span data-part="time">{time}</span>]
 *       [actions: <div data-part="actions">{actions}</div>]
 *     </div>]
 * </div>
 * ```
 * 在 `MessageScrollerContent`(带 `data-zx-scroller-content`)里首次挂载时就有的行不播进场。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, frame, stop } from "../motion";
import { part } from "../primitives/dom";
import * as layout from "../primitives/layout";

export type ChatMessageFrom = "user" | "assistant";
export type ChatMessageSize = "default" | "compact";

export interface ChatMessageOptions {
  from: ChatMessageFrom;
  /** 默认 `true`。 */
  animateEntrance?: boolean | undefined;
  /** 默认 64。 */
  thumbnailSize?: number | undefined;
  size?: ChatMessageSize | undefined;
}

export function chatMessageAttrs({ from, size }: Pick<ChatMessageOptions, "from" | "size">): Attrs {
  return { class: "zx-chat-message", "data-from": from, "data-zx-size": size };
}

/** 元信息行:只要有内容就占高,悬停前后间距不变;助手回复忽略时间。 */
export function chatMessageHasMeta({ from, time, actions }: { from: ChatMessageFrom; time: boolean; actions: boolean }): boolean {
  return actions || (from === "user" && time);
}

/* ── 排队卡片变气泡:卡片在出队时交出矩形,随后挂载的同文用户消息接手 ── */
const MORPH_WINDOW = 450;
let offered: { text: string; rect: DOMRect; at: number } | null = null;

export function offerMorph(text: string, rect: DOMRect): void {
  offered = { text, rect, at: performance.now() };
}

function takeMorph(text: string): DOMRect | null {
  if (!offered || offered.text !== text || performance.now() - offered.at > MORPH_WINDOW) return null;
  const { rect } = offered;
  offered = null;
  return rect;
}

/* ── 同一容器里的消息共用一个补位监听 ── */
const lists = new WeakMap<Element, { count: number; destroy(): void }>();

function joinList(list: HTMLElement): () => void {
  let shared = lists.get(list);
  if (!shared) {
    const handle = layout.behavior(list, { items: ".zx-chat-message", tier: "moderate" });
    lists.set(list, (shared = { count: 0, destroy: handle.destroy }));
  }
  shared.count++;
  return () => {
    if (--shared.count > 0) return;
    shared.destroy();
    lists.delete(list);
  };
}

export type ChatMessageBehaviorOptions = Pick<ChatMessageOptions, "animateEntrance">;

export function chatMessageBehavior(
  root: HTMLElement,
  initial: ChatMessageBehaviorOptions = {},
): Behavior<ChatMessageBehaviorOptions> {
  const content = root.closest("[data-zx-scroller-content]");
  const history = content !== null && !content.hasAttribute("data-ready");
  const entrance = (initial.animateEntrance ?? true) && !history;
  let cancel: (() => void) | null = null;
  const hidden = { opacity: 0, y: 8, scale: 0.96 };

  function settled(): void {
    root.removeAttribute("data-entering");
  }

  function enter(): void {
    animate(root, { opacity: 1, y: 0, scale: 1 }, "moderate", { onComplete: settled });
  }

  if (entrance) {
    root.setAttribute("data-entering", "");
    animate(root, hidden, "instant");
    if (root.getAttribute("data-from") === "user") {
      // 晚一帧:排队卡片要先在这次提交里交出矩形。
      cancel = frame(() => {
        const body = part(root, "body");
        const from = body && takeMorph(body.textContent ?? "");
        if (!body || !from) return enter();
        animate(root, { opacity: 1, y: 0, scale: 1 }, "instant");
        const to = body.getBoundingClientRect();
        // 用户气泡靠右:宽度不同,左边缘就不同。按起始尺寸量位置,起点才和卡片重合。
        body.style.width = `${from.width}px`;
        body.style.height = `${from.height}px`;
        const start = body.getBoundingClientRect();
        animate(body, { x: 0, y: 0, width: to.width, height: to.height }, "moderate", {
          from: { x: from.left - start.left, y: from.top - start.top, width: from.width, height: from.height },
          onComplete: () => {
            body.style.width = "";
            body.style.height = "";
            settled();
          },
        });
      });
    } else enter();
  }
  const leave = root.parentElement && joinList(root.parentElement);

  return {
    update() {},
    destroy() {
      cancel?.();
      stop(root);
      settled();
      leave?.();
    },
  };
}
