/**
 * QueuedStack 的框架无关部分,InputMessage 一组:叠放的排队卡片,队首在前。
 * 样式在 `styles/queued-stack.css`,手感记录见 `components/input-message/craft.md` 的 Q9–Q18。
 *
 * ```
 * <div {...queuedStackAttrs({ size })} style="inset-block-end: {bottom}px">   ← queuedStackBehavior
 *   <div data-part="stack">
 *     <div data-part="slot">
 *       <span data-part="total" aria-hidden="true">{n}</span>
 *       <Tooltip content={queuedStackLabel(n)} side="left"><span data-part="indicator">glyphs.cornerDownLeft,线宽 2</span></Tooltip>
 *       <Tooltip content="Collapse" side="left"><button type="button" data-part="collapse-stack" aria-label="Collapse queued messages">glyphs.chevronDown</button></Tooltip>
 *     </div>
 *     逐个(含退场中的,primitives/layout 的 keepExiting;退场的带 data-exiting):
 *     <div {...queuedCardAttrs({ item, index, count })} data-exiting>
 *       [files 非空: <span data-part="card-files">前 3 个 FileThumbnail [<span data-part="more">+{k}</span>]</span>]
 *       <span data-part="card-text" dir="auto">{queuedMessageText(item)}</span>
 *       <span data-part="card-actions">
 *         <Tooltip content="Edit" side="top"><button type="button" data-part="card-edit" aria-label="Edit queued message: {文字}">glyphs.pencil</button></Tooltip>
 *         <Tooltip content="Remove" side="top"><button type="button" data-part="card-remove" aria-label="Remove queued message: {文字}">glyphs.close</button></Tooltip>
 *       </span>
 *     </div>
 *   </div>
 * </div>
 * ```
 * 整个内容外套一个 TooltipGroup。展开与否由行为决定(根上的 `data-expanded`、`data-pinned`)。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, stop, type Values } from "../motion";
import { part } from "../primitives/dom";
import * as press from "../primitives/press";
import { timings } from "../tokens";
import { offerMorph } from "./chat-message";
import { queuedMessageText, type InputMessageSize, type QueuedMessage } from "./input-message";

/** 卡高,与样式一致。 */
const CARD = { default: 44, compact: 38 } as const;
/** 收起时露出的边、展开时的间距。 */
const PEEK = 12;
const GAP = 8;
const DRAG_SLOP = 4;

/** 收起时整叠的高度,给对话区预留下内边距用。 */
export function queuedStackHeight(count: number, size: InputMessageSize = "default"): number {
  return count > 0 ? CARD[size] + Math.min(count - 1, 2) * PEEK : 0;
}

/** 第 `index` 张(0 为队首)的位置。 */
export function queuedCardLayout(index: number, expanded: boolean, height: number): Required<Pick<Values, "y" | "scale" | "opacity">> {
  if (expanded) return { y: -index * (height + GAP), scale: 1, opacity: 1 };
  const depth = Math.min(index, 2);
  return { y: -depth * PEEK, scale: 1 - depth * 0.05, opacity: index > 2 ? 0 : 1 };
}

export function queuedStackLabel(count: number): string {
  return count === 1 ? "1 queued message" : `${count} queued messages`;
}

export function queuedStackAttrs({ size }: { size?: InputMessageSize | undefined }): Attrs {
  return { class: "zx-queued-stack", "data-zx-size": size };
}

export function queuedCardAttrs({ item, index, count }: { item: QueuedMessage; index: number; count: number }): Attrs {
  return {
    "data-part": "card",
    "data-id": item.id,
    tabindex: 0,
    role: "group",
    "aria-label": `Queued message ${index + 1} of ${count}: ${queuedMessageText(item)}`,
  };
}

export interface QueuedStackBehaviorOptions {
  queue: QueuedMessage[];
  onQueueChange?: ((queue: QueuedMessage[]) => void) | undefined;
  onEdit?: ((item: QueuedMessage) => void) | undefined;
  onRemove?: ((item: QueuedMessage) => void) | undefined;
  morphToMessage?: boolean | undefined;
  /** 某张卡退场播完,框架这时卸载它。 */
  onExitComplete: (id: string) => void;
}

interface CardDrag {
  id: string;
  startY: number;
  /** 叠底的视口坐标。 */
  bottom: number;
  y: number | null;
}

export function queuedStackBehavior(
  root: HTMLElement,
  initial: QueuedStackBehaviorOptions,
): Behavior<QueuedStackBehaviorOptions> {
  let options = initial;
  let queue = initial.queue;
  let hovering = false;
  let pressing = false;
  let focused = false;
  let pinned = false;
  let expanded = false;
  let started = false;
  let touch = false;
  let cardHeight = 0;
  let count = 0;
  let head: QueuedMessage | undefined;
  let drag: CardDrag | null = null;
  let held: AbortController | null = null;
  const seen = new WeakSet<HTMLElement>();
  const leaving = new WeakSet<HTMLElement>();
  /** 使用者自己编辑或移除的,不做变气泡。 */
  const taken = new Set<string>();
  const stack = part(root, "stack") as HTMLElement;
  const feedback = press.behavior(root, {
    selector: '[data-part="card-edit"], [data-part="card-remove"], [data-part="collapse-stack"]',
  });
  const events = new AbortController();
  const listen = { signal: events.signal };

  const cards = () => [...stack.querySelectorAll<HTMLElement>(':scope > [data-part="card"]')];
  const cardOf = (id: string) =>
    stack.querySelector<HTMLElement>(`:scope > [data-part="card"][data-id="${CSS.escape(id)}"]:not([data-exiting])`);

  function leave(card: HTMLElement): void {
    const id = card.dataset.id ?? "";
    const done = () => options.onExitComplete(id);
    leaving.add(card);
    card.inert = true;
    const morph =
      options.morphToMessage && head?.id === id && head.files.length === 0 && !taken.has(id) && !pressing && !drag;
    if (morph && head) {
      // 矩形交给随后挂载的同文用户气泡,卡片本身立刻让位。
      offerMorph(head.text, card.getBoundingClientRect());
      animate(card, { opacity: 0 }, "instant", { onComplete: done });
    } else animate(card, { opacity: 0, scale: 0.9 }, { exit: "moderate" }, { onComplete: done });
    taken.delete(id);
  }

  function sync(): void {
    queue = options.queue;
    const total = queue.length;
    if (total === 0) pinned = focused = hovering = false;
    const open = total > 0 && (hovering || pressing || focused || pinned || drag?.y != null);
    expanded = open;
    root.toggleAttribute("data-expanded", open);
    root.toggleAttribute("data-pinned", pinned);
    const all = cards();
    cardHeight = all[0]?.offsetHeight || cardHeight;
    let index = 0;
    for (const card of all) {
      if (card.hasAttribute("data-exiting")) {
        if (!leaving.has(card)) leave(card);
        continue;
      }
      leaving.delete(card);
      const target = queuedCardLayout(index, open, cardHeight);
      const dragged = drag?.y != null && drag.id === card.dataset.id;
      card.style.zIndex = String(dragged ? 200 : 100 - index);
      card.toggleAttribute("data-dragging", dragged);
      // 透明的卡不可聚焦;展开后都能走到。
      card.inert = !open && index > 2;
      if (dragged) animate(card, { y: drag?.y ?? 0, scale: 1.03, opacity: 1 }, "instant");
      else if (!seen.has(card) && started) {
        if (count === 0) {
          animate(card, { y: target.y, scale: target.scale }, "instant");
          animate(card, { opacity: target.opacity }, "moderate", { from: { opacity: 0 } });
        } else animate(card, target, "moderate", { from: { opacity: 0, y: target.y + 14, scale: 0.96 } });
      } else animate(card, target, started ? "moderate" : "instant");
      seen.add(card);
      index++;
    }
    const height = open ? total * cardHeight + (total - 1) * GAP : total > 0 ? cardHeight + Math.min(total - 1, 2) * PEEK : 0;
    animate(root, { height }, started ? "moderate" : "instant");
    // 超过两张露边后新消息看不见,整叠回弹一下。
    if (started && !open && count > 0 && total > count) animate(stack, { y: 0 }, timings.recoil, { from: { y: -7 } });
    const counter = stack.querySelector<HTMLElement>(':scope > [data-part="slot"] > [data-part="total"]');
    if (counter) {
      animate(counter, total > 3 ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0.6 }, started ? "fast" : "instant");
    }
    count = total;
    head = queue[0];
    started = true;
  }

  function refresh(): void {
    if (queue === options.queue) sync();
  }

  function item(card: Element | null): QueuedMessage | undefined {
    const id = (card as HTMLElement | null)?.dataset.id;
    return queue.find((entry) => entry.id === id);
  }

  function edit(entry: QueuedMessage): void {
    taken.add(entry.id);
    focused = pinned = false;
    options.onEdit?.(entry);
  }

  function remove(entry: QueuedMessage): void {
    taken.add(entry.id);
    const index = queue.indexOf(entry);
    const next = [...queue];
    next.splice(index, 1);
    const neighbour = next[index] ?? next[index - 1];
    if (neighbour && cardOf(entry.id)?.contains(document.activeElement)) cardOf(neighbour.id)?.focus();
    options.onRemove?.(entry);
  }

  function move(entry: QueuedMessage, to: number): void {
    const index = queue.indexOf(entry);
    if (to < 0 || to >= queue.length || to === index) return;
    const next = [...queue];
    next.splice(index, 1);
    next.splice(to, 0, entry);
    options.onQueueChange?.(next);
  }

  function dragMove(event: PointerEvent): void {
    if (!drag) return;
    if (drag.y === null && Math.abs(event.clientY - drag.startY) <= DRAG_SLOP) return;
    const pitch = cardHeight + GAP;
    const last = queue.length - 1;
    drag.y = Math.min(0, Math.max(-last * pitch, event.clientY - drag.bottom + cardHeight / 2));
    const entry = queue.find((candidate) => candidate.id === drag?.id);
    if (!entry) return;
    move(entry, Math.min(last, Math.max(0, Math.floor((drag.bottom - event.clientY) / pitch))));
    sync();
  }

  function release(): void {
    held?.abort();
    held = null;
    pressing = false;
    drag = null;
    sync();
  }

  root.addEventListener(
    "pointerenter",
    (event) => {
      // 触屏点按会合成进入事件,不算悬停。
      if (event.pointerType !== "mouse" && event.pointerType !== "pen") return;
      hovering = true;
      refresh();
    },
    listen,
  );
  root.addEventListener(
    "pointerleave",
    (event) => {
      if (event.pointerType === "touch") return;
      hovering = false;
      refresh();
    },
    listen,
  );
  root.addEventListener(
    "pointerdown",
    (event) => {
      if (event.button !== 0) return;
      touch = event.pointerType === "touch";
      const target = event.target as Element;
      if (target.closest("button")) return;
      const card = target.closest<HTMLElement>('[data-part="card"]');
      if (!card) return;
      held?.abort();
      held = new AbortController();
      const signal = held.signal;
      window.addEventListener("pointerup", release, { signal });
      window.addEventListener("pointercancel", release, { signal });
      // 拖动只在展开时。
      if (expanded && options.onQueueChange) {
        drag = { id: card.dataset.id ?? "", startY: event.clientY, bottom: root.getBoundingClientRect().bottom, y: null };
        window.addEventListener("pointermove", dragMove, { signal });
      }
      pressing = true;
      refresh();
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const card = target.closest('[data-part="card"]');
      if (target.closest('[data-part="collapse-stack"]')) {
        pinned = hovering = focused = false;
      } else if (target.closest('[data-part="card-edit"]')) {
        const entry = item(card);
        if (entry) edit(entry);
      } else if (target.closest('[data-part="card-remove"]')) {
        const entry = item(card);
        if (entry) remove(entry);
      } else if (card && touch) pinned = true;
      refresh();
    },
    listen,
  );
  root.addEventListener(
    "dblclick",
    (event) => {
      const target = event.target as Element;
      if (target.closest("button")) return;
      const entry = item(target.closest('[data-part="card"]'));
      if (entry) edit(entry);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      const card = event.target as HTMLElement;
      if (card.dataset.part !== "card") return;
      const entry = item(card);
      if (!entry) return;
      const { key } = event;
      if (key === "Enter" || key === "F2") edit(entry);
      else if (key === "Delete" || key === "Backspace") remove(entry);
      else if (event.altKey && (key === "ArrowUp" || key === "ArrowDown")) {
        // 队首在下:向上就是往队尾挪。
        move(entry, queue.indexOf(entry) + (key === "ArrowUp" ? 1 : -1));
        requestAnimationFrame(() => cardOf(entry.id)?.focus());
      } else return;
      event.preventDefault();
    },
    listen,
  );
  root.addEventListener(
    "focusin",
    (event) => {
      if (!(event.target as Element).matches(":focus-visible")) return;
      focused = true;
      refresh();
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (root.contains(event.relatedTarget as Node | null)) return;
      focused = false;
      refresh();
    },
    listen,
  );

  sync();

  return {
    update(next) {
      options = next;
      sync();
    },
    destroy() {
      events.abort();
      held?.abort();
      feedback.destroy();
      stop(root);
      stop(stack);
      for (const card of cards()) stop(card);
    },
  };
}
