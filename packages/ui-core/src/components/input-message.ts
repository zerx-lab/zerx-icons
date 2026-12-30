/**
 * InputMessage 的框架无关部分。样式在 `styles/input-message.css`,手感记录在
 * `components/input-message/craft.md`。同组的 QueuedStack 与 MessageScroller 在
 * `queued-stack.ts`、`message-scroller.ts`,缩略图在 `file-thumbnail.ts`。
 *
 * 状态:框架持有草稿 `value`、附件 `files`、队列 `queue` 和“正在拖入文件” `dragging`,
 * 改动都由行为经回调发起。启用附件时才传 `onFilesChange`;`status` 有值且启用队列时才传
 * `onQueueChange`。列表项删除后用 `primitives/layout` 的 `keepExiting` 留到退场播完。
 *
 * ```
 * <div {...inputMessageAttrs({ size, disabled, clickToFocus })}>        ← inputMessageBehavior
 *   [启用队列且 showQueue:
 *     <div data-part="queue">                                           ← layout 的 regionBehavior({ open: queue.length > 0 })
 *       <div data-part="region-content">
 *         <div data-part="queue-list" data-zx-layout="">                ← layout 的 behavior({ items: '[data-part="queue-row"]' })
 *           <div {...queuedRowAttrs({ id, index, count, text, files })}>  ← itemBehavior(queuedRowEnter)
 *             [files 非空: <span data-part="queue-files">glyphs.image [有文字时 {n}]</span>]
 *             <span data-part="queue-text" dir="auto">{queuedMessageText(item)}</span>
 *             <button type="button" data-part="queue-remove" aria-label="Remove queued message: {文字}">glyphs.close,线宽 2</button>
 *           </div>
 *         </div>
 *       </div>
 *     </div>]
 *   [启用附件:
 *     <div data-part="attachments">                                     ← regionBehavior({ open: files.length > 0 })
 *       <div data-part="region-content">
 *         <TooltipGroup><div data-part="file-list" data-zx-layout="">   ← layout 的 behavior({ items: '[data-part="file"]' })
 *           <div data-part="file" data-key={inputMessageFileKey(file)}> ← itemBehavior(inputMessageFileEnter)
 *             <FileThumbnail file={file} size={filePreviewSize} />
 *             <Tooltip content="Remove" side="top"><button type="button" data-part="file-remove" aria-label="Remove {name}">glyphs.close,线宽 2</button></Tooltip>
 *           </div>
 *         </div></TooltipGroup>
 *       </div>
 *     </div>]
 *   <div data-part="field">
 *     <textarea data-part="textarea" dir="auto" rows={minRows} aria-label={label} aria-describedby
 *       placeholder={inputMessagePlaceholder(...)} value disabled />
 *     [ghost:
 *       <div data-part="ghost" aria-hidden="true"><div data-part="ghost-line">
 *         <span data-part="ghost-text">{placeholderSuggestion}</span><kbd data-part="ghost-key">Tab</kbd>
 *       </div></div>
 *       <span data-part="sr" id={ghostId}>Suggested prompt: {…}. Press Tab to fill it in.</span>]
 *   </div>
 *   <div data-part="footer">
 *     <div data-part="left">{leftSlot}</div>
 *     <div data-part="right">
 *       {rightSlot}
 *       <button type="button" data-part="send" data-mode={send.mode} aria-label={send.label} disabled={send.disabled}>
 *         <span class="zx-swap" data-part="send-icon">                  ← primitives/swap
 *           <span data-part="swap-item" data-active={mode !== "stop"}>glyphs.arrowUp</span>
 *           <span data-part="swap-item" data-active={mode === "stop"}><span data-part="stop" /></span>
 *         </span>
 *       </button>
 *     </div>
 *   </div>
 *   [suggestions 非空:
 *     <div data-part="suggestions">                                     ← regionBehavior({ open: value === "", fade: false })
 *       <div data-part="region-content">
 *         <div data-part="listbox" role="listbox" aria-label="Suggested prompts">
 *           <div data-part="highlight" aria-hidden="true"></div>
 *           <div data-part="option" role="option" id aria-selected="false" data-zx-item="">
 *             <span data-part="option-text">{text}</span>
 *             <span data-part="hint" aria-hidden="true">
 *               <svg data-part="hint-enter">glyphs.cornerDownLeft</svg><svg data-part="hint-down">glyphs.arrowDown</svg>
 *             </span>
 *           </div>
 *         </div>
 *       </div>
 *     </div>]
 *   [启用附件: <input type="file" data-part="file-input" hidden tabindex="-1" />]
 *   <span data-part="sr" role="status" aria-live="polite"></span>       永远不渲染子节点,归行为用
 * </div>
 *
 * InputMessageAttach:Tooltip 包一个 ghost 图标 Button,带 `data-part="attach"` 和可选的 `data-accept`。
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, frame } from "../motion";
import { part } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import type { ItemOptions } from "../primitives/layout";
import * as press from "../primitives/press";

export type InputMessageSize = "default" | "compact";
export type InputMessageStatus = "idle" | "streaming" | "submitted" | "ready" | "error";

export interface QueuedMessage {
  id: string;
  text: string;
  files: File[];
}

export const INPUT_MESSAGE_ACCEPT = "image/png,image/jpeg,application/pdf";
export const INPUT_MESSAGE_PLACEHOLDER = "Ask anything…";
const DROP_PLACEHOLDER = "Drop files to attach them";
const DRAG_SLOP = 4;
/** 队列行间距,与样式一致。 */
const ROW_GAP = 4;
const CONTROLS =
  'button, a[href], input, textarea, select, label, [contenteditable], [role="button"], [role="listbox"], [data-part="queue"]';

export const queuedRowEnter: ItemOptions = { hidden: { opacity: 0, scale: 0.97 }, tier: "fast" };
export const inputMessageFileEnter: ItemOptions = { hidden: { opacity: 0, scale: 0.9 }, tier: "fast" };

export function inputMessageAttrs({
  size,
  disabled,
  clickToFocus = true,
}: {
  size?: InputMessageSize | undefined;
  disabled?: boolean | undefined;
  clickToFocus?: boolean | undefined;
}): Attrs {
  return {
    class: "zx-input-message",
    "data-zx-size": size,
    "data-disabled": flag(disabled),
    "data-click-to-focus": flag(clickToFocus && !disabled),
  };
}

/** 只用文件身份,不含下标。 */
export function inputMessageFileKey(file: File): string {
  return `${file.name}:${file.size}:${file.lastModified}`;
}

/** `accept` 为空或含 `*\/*` 收任意;`type/*` 按前缀;`.ext` 按扩展名;其余按 MIME 全等。 */
export function inputMessageAccepts(file: { name: string; type: string }, accept: string): boolean {
  if (!accept.trim()) return true;
  const type = file.type.toLowerCase();
  const name = file.name.toLowerCase();
  return accept.split(",").some((entry) => {
    const rule = entry.trim().toLowerCase();
    if (!rule) return false;
    if (rule === "*/*") return true;
    if (rule.endsWith("/*")) return type.startsWith(rule.slice(0, -1));
    return rule.startsWith(".") ? name.endsWith(rule) : type === rule;
  });
}

export function inputMessageBusy(status: InputMessageStatus | undefined): boolean {
  return status === "streaming" || status === "submitted";
}

export interface InputMessageSend {
  mode: "send" | "queue" | "stop";
  disabled: boolean;
  label: string;
}

export function inputMessageSend({
  status,
  value,
  fileCount,
  disabled,
  queueable,
  stoppable,
  sendLabel = "Send",
}: {
  status?: InputMessageStatus | undefined;
  value: string;
  fileCount: number;
  disabled?: boolean | undefined;
  queueable: boolean;
  stoppable: boolean;
  sendLabel?: string | undefined;
}): InputMessageSend {
  const busy = inputMessageBusy(status);
  const ready = !disabled && (value.trim() !== "" || fileCount > 0);
  if (busy && ready && queueable) return { mode: "queue", disabled: false, label: "Queue message" };
  if (busy && stoppable) return { mode: "stop", disabled: Boolean(disabled), label: "Stop" };
  return { mode: "send", disabled: !ready, label: sendLabel };
}

export function inputMessagePlaceholder({
  dragging,
  ghost,
  placeholder = INPUT_MESSAGE_PLACEHOLDER,
}: {
  dragging: boolean;
  /** 幽灵层在显示。 */
  ghost: boolean;
  placeholder?: string | undefined;
}): string {
  return dragging ? DROP_PLACEHOLDER : ghost ? "" : placeholder;
}

function attachmentCount(files: readonly File[]): string {
  return files.length === 1 ? "1 attachment" : `${files.length} attachments`;
}

/** 队列行、卡片与无障碍名称里用的文字。 */
export function queuedMessageText({ text, files }: QueuedMessage): string {
  return text || attachmentCount(files);
}

export function queuedRowAttrs({ item, index, count }: { item: QueuedMessage; index: number; count: number }): Attrs {
  return {
    "data-part": "queue-row",
    "data-id": item.id,
    tabindex: 0,
    role: "group",
    "aria-label": `Queued message ${index + 1} of ${count}: ${queuedMessageText(item)}`,
  };
}

let queued = 0;

export interface InputMessageBehaviorOptions {
  value: string;
  onValueChange: (value: string) => void;
  files: File[];
  /** 启用附件时才传。 */
  onFilesChange?: ((files: File[]) => void) | undefined;
  queue: QueuedMessage[];
  /** 启用队列时才传。 */
  onQueueChange?: ((queue: QueuedMessage[]) => void) | undefined;
  status?: InputMessageStatus | undefined;
  onSend?: ((value: string, files: File[], meta?: { queuedId?: string }) => void) | undefined;
  onStop?: (() => void) | undefined;
  onDraggingChange?: ((dragging: boolean) => void) | undefined;
  disabled?: boolean | undefined;
  minRows?: number | undefined;
  maxRows?: number | undefined;
  clickToFocus?: boolean | undefined;
  accept?: string | undefined;
  maxFiles?: number | undefined;
  history?: readonly string[] | undefined;
  suggestions?: readonly string[] | undefined;
  placeholderSuggestion?: string | undefined;
}

interface RowDrag {
  id: string;
  startY: number;
  /** 超过死区后才有:开始拖时行的 `offsetTop`。 */
  top: number | null;
  y: number;
}

export function inputMessageBehavior(
  root: HTMLElement,
  initial: InputMessageBehaviorOptions,
): Behavior<InputMessageBehaviorOptions> {
  let options = initial;
  let files = initial.files;
  let queue = initial.queue;
  let status = initial.status;
  let dragging = false;
  let historyIndex: number | null = null;
  let stash = "";
  let pickAccept: string | undefined;
  let focusRow: string | null = null;
  let drag: RowDrag | null = null;
  let dragEvents: AbortController | null = null;
  let listbox: HTMLElement | null = null;
  let highlighter: highlight.HighlightHandle | null = null;
  let listOpen = false;
  let lineHeight = 0;
  let padding = 0;
  let width = -1;
  let sized = "";
  const textarea = root.querySelector(':scope > [data-part="field"] > [data-part="textarea"]') as HTMLTextAreaElement;
  const pressing = press.behavior(root, {
    selector: '[data-part="send"], [data-part="queue-remove"], [data-part="file-remove"]',
  });
  const events = new AbortController();
  const listen = { signal: events.signal };

  /* ── 文本框 ── */
  function resize(): void {
    if (!lineHeight) {
      const style = getComputedStyle(textarea);
      lineHeight = Number.parseFloat(style.lineHeight);
      padding = Number.parseFloat(style.paddingTop) + Number.parseFloat(style.paddingBottom);
    }
    textarea.style.height = "auto";
    const content = textarea.scrollHeight;
    const max = (options.maxRows ?? 8) * lineHeight;
    // 下限是 `rows` 给出的高度。
    const min = (options.minRows ?? 1) * lineHeight + padding;
    textarea.style.height = `${Math.min(max, Math.max(min, content))}px`;
    textarea.style.overflowY = content > max ? "auto" : "hidden";
  }

  let cancelResize: (() => void) | null = null;
  const observer = new ResizeObserver(() => {
    // 只比宽度:自己写高度不能引起循环。
    if (textarea.offsetWidth === width) return;
    width = textarea.offsetWidth;
    // 下一帧才写高度:在观察回调里改被观察元素的尺寸,浏览器会报 ResizeObserver loop。
    cancelResize?.();
    cancelResize = frame(() => {
      lineHeight = 0;
      resize();
    });
  });

  /** 程序改草稿:直接写节点,光标停在末尾。 */
  function setDraft(value: string, focus = true): void {
    textarea.value = value;
    options.onValueChange(value);
    if (focus) {
      textarea.focus();
      textarea.setSelectionRange(value.length, value.length);
    }
    resize();
  }

  /* ── 附件 ── */
  function setFiles(next: File[]): void {
    files = next;
    options.onFilesChange?.(next);
  }

  function addFiles(list: Iterable<File>, narrowed?: string): void {
    if (!options.onFilesChange || options.disabled) return;
    const accept = options.accept ?? INPUT_MESSAGE_ACCEPT;
    const seen = new Set(files.map(inputMessageFileKey));
    const next = [...files];
    for (const file of list) {
      const key = inputMessageFileKey(file);
      if (seen.has(key) || !inputMessageAccepts(file, accept)) continue;
      if (narrowed !== undefined && !inputMessageAccepts(file, narrowed)) continue;
      seen.add(key);
      next.push(file);
    }
    const limit = options.maxFiles ?? next.length;
    const added = Math.min(limit, next.length);
    if (added !== files.length) setFiles(next.slice(0, added));
  }

  function removeFile(item: HTMLElement): void {
    const index = files.findIndex((file) => inputMessageFileKey(file) === item.dataset.key);
    if (index < 0) return;
    const next = [...files];
    next.splice(index, 1);
    const neighbour = next[index] ?? next[index - 1];
    let target: HTMLElement | null = null;
    if (neighbour) {
      const key = CSS.escape(inputMessageFileKey(neighbour));
      target = root.querySelector(`[data-part="file"][data-key="${key}"] [data-part="file-remove"]`);
    }
    (target ?? textarea).focus();
    setFiles(next);
  }

  /* ── 队列 ── */
  const rowOf = (id: string) =>
    root.querySelector<HTMLElement>(`[data-part="queue-row"][data-id="${CSS.escape(id)}"]:not([data-exiting])`);

  function setQueue(next: QueuedMessage[]): void {
    queue = next;
    options.onQueueChange?.(next);
  }

  function announce(text: string): void {
    const region = root.querySelector(':scope > [data-part="sr"][role="status"]');
    if (region) region.textContent = text;
  }

  function submit(): void {
    const text = textarea.value.trim();
    if (options.disabled || (!text && files.length === 0)) return;
    historyIndex = null;
    if (options.onQueueChange && inputMessageBusy(options.status)) {
      setQueue([...queue, { id: `zx-queued-${++queued}`, text, files: [...files] }]);
      if (files.length > 0) setFiles([]);
      setDraft("");
    } else options.onSend?.(text, files);
  }

  /** 一次只发一条;使用者在 `onSend` 里把状态置回忙,下一轮结束再发下一条。 */
  function dispatch(): void {
    const [head, ...rest] = queue;
    if (!head) return;
    setQueue(rest);
    announce(`Queued message sent.${rest.length > 0 ? ` ${rest.length} left in queue.` : ""}`);
    options.onSend?.(head.text, head.files, { queuedId: head.id });
  }

  function edit(id: string): void {
    const item = queue.find((entry) => entry.id === id);
    if (!item) return;
    historyIndex = null;
    setQueue(queue.filter((entry) => entry !== item));
    if (options.onFilesChange) setFiles(item.files.slice(0, options.maxFiles ?? item.files.length));
    setDraft(item.text);
  }

  function remove(id: string): void {
    const index = queue.findIndex((entry) => entry.id === id);
    if (index < 0) return;
    const next = [...queue];
    next.splice(index, 1);
    const neighbour = next[index] ?? next[index - 1];
    ((neighbour && rowOf(neighbour.id)) ?? textarea).focus();
    setQueue(next);
  }

  function move(id: string, to: number): void {
    const index = queue.findIndex((entry) => entry.id === id);
    const item = queue[index];
    if (!item || to < 0 || to >= queue.length || to === index) return;
    const next = [...queue];
    next.splice(index, 1);
    next.splice(to, 0, item);
    setQueue(next);
  }

  /* 队列行拖动:1:1 跟手,越过相邻行就实时重排。 */
  function place(): void {
    if (!drag || drag.top === null) return;
    const row = rowOf(drag.id);
    if (row) animate(row, { y: drag.y - row.offsetTop }, "instant");
  }

  function dragMove(event: PointerEvent): void {
    if (!drag) return;
    const row = rowOf(drag.id);
    if (!row) return endDrag();
    const delta = event.clientY - drag.startY;
    if (drag.top === null) {
      if (Math.abs(delta) <= DRAG_SLOP) return;
      drag.top = row.offsetTop;
      row.setAttribute("data-dragging", "");
    }
    drag.y = drag.top + delta;
    const index = Math.round(drag.y / (row.offsetHeight + ROW_GAP));
    move(drag.id, Math.min(queue.length - 1, Math.max(0, index)));
    place();
  }

  function endDrag(): void {
    dragEvents?.abort();
    dragEvents = null;
    const row = drag && rowOf(drag.id);
    drag = null;
    if (!row?.hasAttribute("data-dragging")) return;
    animate(row, { y: 0 }, "fast");
    row.removeAttribute("data-dragging");
  }

  /* ── 建议列表 ── */
  function activate(item: HTMLElement | null, previous: HTMLElement | null): void {
    previous?.setAttribute("aria-selected", "false");
    item?.setAttribute("aria-selected", "true");
    if (item) textarea.setAttribute("aria-activedescendant", item.id);
    else textarea.removeAttribute("aria-activedescendant");
  }

  function syncList(): void {
    const next = root.querySelector<HTMLElement>('[data-part="suggestions"] [data-part="listbox"]');
    if (next !== listbox) {
      highlighter?.destroy();
      activate(null, null);
      listbox = next;
      highlighter = next && highlight.behavior(next, { onActiveChange: activate });
      listOpen = false;
    }
    const open = listbox !== null && options.value === "";
    if (open === listOpen) return;
    listOpen = open;
    if (open) highlighter?.remeasure();
    else highlighter?.setActive(null);
  }

  function fill(index: number): void {
    const text = options.suggestions?.[index];
    if (text !== undefined) setDraft(text);
  }

  /** 按键优先级:输入法组合 → 建议列表 → Tab 填建议 → 历史 → Enter 发送。 */
  function onKey(event: KeyboardEvent): void {
    if (event.isComposing || event.keyCode === 229) return;
    const { key } = event;
    const modified = event.shiftKey || event.altKey || event.ctrlKey || event.metaKey;

    if (!modified && listOpen && listbox && highlighter) {
      const items = [...listbox.querySelectorAll<HTMLElement>('[role="option"]')];
      const index = highlighter.active ? items.indexOf(highlighter.active) : -1;
      if (key === "ArrowDown") {
        event.preventDefault();
        highlighter.setActive(items[index < 0 ? 0 : Math.min(index + 1, items.length - 1)] ?? null);
        return;
      }
      if (index >= 0 && (key === "ArrowUp" || key === "Enter" || key === "Escape")) {
        event.preventDefault();
        event.stopPropagation();
        if (key === "Enter") fill(index);
        else highlighter.setActive(key === "Escape" ? null : (items[index - 1] ?? null));
        return;
      }
    }

    if (!modified && key === "Tab" && options.placeholderSuggestion && textarea.value === "") {
      event.preventDefault();
      setDraft(options.placeholderSuggestion);
      return;
    }

    const history = options.history;
    if (!modified && history && history.length > 0) {
      if (key === "ArrowUp" && !textarea.value.slice(0, textarea.selectionStart).includes("\n")) {
        // 已在最旧一条时放行原生行为。
        if (historyIndex === 0) return;
        if (historyIndex === null) stash = textarea.value;
        historyIndex = historyIndex === null ? history.length - 1 : historyIndex - 1;
        event.preventDefault();
        setDraft(history[historyIndex] ?? "");
        return;
      }
      if (key === "ArrowDown" && historyIndex !== null && !textarea.value.slice(textarea.selectionEnd).includes("\n")) {
        event.preventDefault();
        historyIndex = historyIndex + 1 < history.length ? historyIndex + 1 : null;
        setDraft(historyIndex === null ? stash : (history[historyIndex] ?? ""));
        return;
      }
    }

    if (key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      submit();
    }
  }

  textarea.addEventListener("keydown", onKey, listen);
  textarea.addEventListener(
    "input",
    () => {
      historyIndex = null;
      highlighter?.setActive(null);
      resize();
    },
    listen,
  );
  textarea.addEventListener("blur", () => highlighter?.setActive(null), listen);

  root.addEventListener(
    "mousedown",
    (event) => {
      if (options.clickToFocus === false || options.disabled || event.button !== 0) return;
      if ((event.target as Element).closest(CONTROLS)) return;
      event.preventDefault();
      textarea.focus();
    },
    listen,
  );
  // 点建议行时焦点留在文本框。
  root.addEventListener(
    "pointerdown",
    (event) => {
      const target = event.target as Element;
      if (target.closest('[data-part="listbox"]')) {
        event.preventDefault();
        return;
      }
      const row = target.closest<HTMLElement>('[data-part="queue-row"]');
      if (!row || event.button !== 0 || target.closest("button")) return;
      endDrag();
      drag = { id: row.dataset.id ?? "", startY: event.clientY, top: null, y: 0 };
      dragEvents = new AbortController();
      const signal = dragEvents.signal;
      window.addEventListener("pointermove", dragMove, { signal });
      window.addEventListener("pointerup", endDrag, { signal });
      window.addEventListener("pointercancel", endDrag, { signal });
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const option = target.closest('[data-part="option"]');
      if (option && listbox) {
        fill([...listbox.querySelectorAll('[role="option"]')].indexOf(option));
        return;
      }
      if (target.closest('[data-part="send"]')) {
        const { mode } = inputMessageSend({
          status: options.status,
          value: textarea.value,
          fileCount: files.length,
          disabled: options.disabled,
          queueable: options.onQueueChange !== undefined,
          stoppable: options.onStop !== undefined,
        });
        if (mode === "stop") options.onStop?.();
        else {
          submit();
          textarea.focus();
        }
        return;
      }
      const attach = target.closest<HTMLElement>('[data-part="attach"]');
      if (attach) {
        const input = part(root, "file-input") as HTMLInputElement | null;
        if (!input || options.disabled) return;
        pickAccept = attach.dataset.accept;
        input.accept = pickAccept ?? options.accept ?? INPUT_MESSAGE_ACCEPT;
        input.multiple = options.maxFiles !== 1;
        input.click();
        return;
      }
      const file = target.closest('[data-part="file-remove"]')?.closest<HTMLElement>('[data-part="file"]');
      if (file) return removeFile(file);
      const id = target.closest('[data-part="queue-remove"]')?.closest<HTMLElement>('[data-part="queue-row"]')?.dataset.id;
      if (id) remove(id);
    },
    listen,
  );
  root.addEventListener(
    "change",
    (event) => {
      const input = event.target as HTMLInputElement;
      if (input.dataset.part !== "file-input" || !input.files) return;
      addFiles([...input.files], pickAccept);
      input.value = "";
    },
    listen,
  );
  root.addEventListener(
    "dblclick",
    (event) => {
      const target = event.target as Element;
      const id = target.closest<HTMLElement>('[data-part="queue-row"]')?.dataset.id;
      if (id && !target.closest("button")) edit(id);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      const row = event.target as HTMLElement;
      const id = row.dataset.part === "queue-row" ? row.dataset.id : undefined;
      if (!id) return;
      const { key } = event;
      if (key === "Enter" || key === "F2") edit(id);
      else if (key === "Delete" || key === "Backspace") remove(id);
      else if (event.altKey && (key === "ArrowUp" || key === "ArrowDown")) {
        focusRow = id;
        move(id, queue.findIndex((entry) => entry.id === id) + (key === "ArrowUp" ? -1 : 1));
      } else return;
      event.preventDefault();
    },
    listen,
  );

  /* ── 拖入文件:只响应带 `Files` 的拖动 ── */
  function setDragging(next: boolean): void {
    if (next === dragging) return;
    dragging = next;
    root.toggleAttribute("data-drag-files", next);
    options.onDraggingChange?.(next);
  }

  const droppable = (event: DragEvent) =>
    !options.disabled && options.onFilesChange !== undefined && Boolean(event.dataTransfer?.types.includes("Files"));

  function onDragOver(event: DragEvent): void {
    if (!droppable(event)) return;
    event.preventDefault();
    (event.dataTransfer as DataTransfer).dropEffect = "copy";
    setDragging(true);
  }

  root.addEventListener("dragenter", onDragOver, listen);
  root.addEventListener("dragover", onDragOver, listen);
  root.addEventListener(
    "dragleave",
    (event) => {
      if (!root.contains(event.relatedTarget as Node | null)) setDragging(false);
    },
    listen,
  );
  root.addEventListener(
    "drop",
    (event) => {
      if (!droppable(event)) return;
      event.preventDefault();
      setDragging(false);
      addFiles([...(event.dataTransfer as DataTransfer).files]);
    },
    listen,
  );

  observer.observe(textarea);

  function sync(): void {
    const size = `${options.minRows}/${options.maxRows}/${options.value}`;
    if (size !== sized) {
      sized = size;
      resize();
    }
    syncList();
  }
  sync();

  return {
    update(next) {
      options = next;
      files = next.files;
      queue = next.queue;
      const previous = status;
      status = next.status;
      sync();
      if (focusRow) {
        rowOf(focusRow)?.focus();
        focusRow = null;
      }
      place();
      // 回复结束(出错不算)或从出错状态恢复时发队首。
      const released = inputMessageBusy(previous)
        ? !inputMessageBusy(status) && status !== "error"
        : previous === "error" && (status === "idle" || status === "ready");
      if (released && next.onQueueChange) dispatch();
    },
    destroy() {
      events.abort();
      endDrag();
      cancelResize?.();
      observer.disconnect();
      highlighter?.destroy();
      pressing.destroy();
    },
  };
}
