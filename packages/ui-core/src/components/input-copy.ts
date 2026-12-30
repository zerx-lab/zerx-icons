/**
 * InputCopy 的框架无关部分。样式在 `styles/input-copy.css`,手感记录在
 * `components/input-copy/craft.md`。
 *
 * 状态:复制状态机在行为里。框架只保存 `state`(初值 `inputCopyIdle`,由 `onStateChange` 更新),
 * icon 变体另存 tooltip 自己想要的开合 `wanted`(Tooltip 的 `onOpenChange`),
 * `tooltipShown = state.tooltip ?? wanted` 传回行为。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * <div {...inputCopyAttrs(options)}>                                     ← inputCopyBehavior
 *   有 label:<span {...inputCopyLabelAttrs({ id: labelId })}>{label}</span>
 *   icon 变体时按钮外套 Tooltip:content={state.hint} open={state.tooltip}
 *     delayDuration={500} sideOffset={2} side="top"
 *   <button {...inputCopyButtonAttrs({ id, labelId, disabled, status })}>
 *     value 与 action 两块;align="right" 时 value 在前,"left" 时 action 在前
 *     <span {...inputCopyValueAttrs()}><mark {...inputCopyMarkAttrs()}>{value}</mark></span>
 *     <span {...inputCopyActionAttrs()}>
 *       <span {...inputCopySwapAttrs()}>
 *         逐个 status of inputCopyStatuses:
 *         <span {...inputCopyItemAttrs(status)}>
 *           idle:glyphs.copy,线宽 1.5;其余:inputCopyMarks[status],pathLength="1",
 *           线宽 icon 变体 1.5、button 变体 2
 *           button 变体在图标后:
 *           <span {...inputCopyTextAttrs()}>
 *             <span {...inputCopySizerAttrs()}>Copied</span>
 *             <span>{inputCopyText[status]}</span>
 *           </span>
 *         </span>
 *       </span>
 *     </span>
 *   </button>
 * </div>
 * ```
 *
 * - `swap-item` 的显隐与描绘都由行为写,框架不写 `data-active`。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, reducedMotion, stop } from "../motion";
import type { InputSize } from "./input";

export type InputCopyVariant = "icon" | "button";
export type InputCopyAlign = "right" | "left";
export type InputCopyStatus = "idle" | "copied" | "error";

export interface InputCopyOptions {
  variant?: InputCopyVariant;
  align?: InputCopyAlign;
  size?: InputSize;
  disabled?: boolean;
}

export interface InputCopyState {
  status: InputCopyStatus;
  /** 传给 Tooltip 的 `open`;`undefined` 时照常悬停。 */
  tooltip: boolean | undefined;
  /** tooltip 的文字。只在气泡将要可见时更新,退场途中不换字。 */
  hint: string;
}

const HINTS: Record<InputCopyStatus, string> = {
  idle: "Copy to clipboard",
  copied: "Copied",
  error: "Copy failed",
};

export const inputCopyIdle: InputCopyState = { status: "idle", tooltip: undefined, hint: HINTS.idle };

export const inputCopyStatuses: readonly InputCopyStatus[] = ["idle", "copied", "error"];

/** button 变体里的可见文字。 */
export const inputCopyText: Record<InputCopyStatus, string> = { idle: "Copy", copied: "Copied", error: "Failed" };

/** check 与 ×,画布比例同参照,尺寸 14×14。 */
export const inputCopyMarks = {
  copied: { viewBox: "2 4 20 16", path: "M6 12L10 16L18 8" },
  error: { viewBox: "2 4 20 16", path: "M9 9L15 15M15 9L9 15" },
} as const;

export function inputCopyAttrs({ variant = "icon", align = "right", size, disabled }: InputCopyOptions = {}): Attrs {
  return {
    class: "zx-input-copy",
    "data-part": "input-copy",
    "data-variant": variant,
    "data-align": align,
    "data-zx-size": size,
    "data-disabled": flag(disabled),
  };
}

export function inputCopyLabelAttrs({ id }: { id: string }): Attrs {
  return { "data-part": "input-copy-label", id };
}

export function inputCopyButtonAttrs({
  id,
  labelId,
  disabled,
  status,
}: {
  id: string;
  /** 有标签时传标签的 id。 */
  labelId?: string;
  disabled?: boolean;
  status: InputCopyStatus;
}): Attrs {
  return {
    type: "button",
    id,
    disabled: Boolean(disabled),
    "data-part": "input-copy-button",
    "data-status": status,
    "aria-label": status === "idle" && labelId ? "Copy" : HINTS[status],
    "aria-labelledby": labelId && `${id} ${labelId}`,
  };
}

export function inputCopyValueAttrs(): Attrs {
  return { "data-part": "input-copy-value" };
}

export function inputCopyMarkAttrs(): Attrs {
  return { "data-part": "input-copy-mark" };
}

export function inputCopyActionAttrs(): Attrs {
  return { "data-part": "input-copy-action", "aria-hidden": "true" };
}

export function inputCopySwapAttrs(): Attrs {
  return { class: "zx-swap", "data-part": "input-copy-swap" };
}

export function inputCopyItemAttrs(status: InputCopyStatus): Attrs {
  return { "data-part": "swap-item", "data-item": status };
}

export function inputCopyTextAttrs(): Attrs {
  return { "data-part": "input-copy-text" };
}

export function inputCopySizerAttrs(): Attrs {
  return { "data-part": "input-copy-sizer" };
}

/** 写剪贴板;异步接口不可用或被拒时回退到 `execCommand`。`host` 用来临时放选区用的 textarea。 */
export async function copyText(text: string, host: HTMLElement = document.body): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const focused = document.activeElement as HTMLElement | null;
    const area = document.createElement("textarea");
    area.value = text;
    area.readOnly = true;
    // 字号 16px:iOS 聚焦时不缩放页面。
    area.style.cssText = "position:fixed;top:0;left:0;opacity:0;font-size:16px";
    // 放在 `host` 里:模态层里的焦点限制不会挡住选区。
    host.append(area);
    area.select();
    // iOS 上 `select()` 只移动光标。
    area.setSelectionRange(0, text.length);
    let copied = false;
    try {
      copied = document.execCommand("copy");
    } catch {}
    area.remove();
    focused?.focus({ preventScroll: true });
    return copied;
  }
}

const RESET_AFTER = 2000;

export interface InputCopyBehaviorOptions {
  value: string;
  disabled?: boolean;
  /** tooltip 此刻是否可见(`state.tooltip ?? wanted`)。 */
  tooltipShown?: boolean;
  onCopy?: () => void;
  onStateChange: (state: InputCopyState) => void;
}

export function inputCopyBehavior(
  root: HTMLElement,
  initial: InputCopyBehaviorOptions,
): Behavior<InputCopyBehaviorOptions> {
  let options = initial;
  let state = inputCopyIdle;
  let sequence = 0;
  let timer: number | undefined;
  let shownOnPress = false;
  let inside = false;
  let painted: InputCopyStatus = "idle";
  let escape: AbortController | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const ITEMS = '[data-part="input-copy-swap"] > [data-part="swap-item"]';

  function onEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    // 只关气泡,不连带关掉外面的对话框。
    event.preventDefault();
    emit({ tooltip: false });
  }

  function emit(patch: Partial<InputCopyState>): void {
    const next = { ...state, ...patch };
    if (next.status === state.status && next.tooltip === state.tooltip && next.hint === state.hint) return;
    state = next;
    if (state.tooltip && !escape) {
      escape = new AbortController();
      window.addEventListener("keydown", onEscape, { capture: true, signal: escape.signal });
    } else if (!state.tooltip) {
      escape?.abort();
      escape = null;
    }
    options.onStateChange(state);
  }

  /** 描绘靠 CSS 动画;重新加属性让它重播。减少动态效果时笔画直接是完整的。 */
  function draw(item: HTMLElement): void {
    const mark = item.querySelector("svg");
    if (!mark) return;
    mark.removeAttribute("data-draw");
    if (reducedMotion()) return;
    mark.getBoundingClientRect();
    mark.setAttribute("data-draw", "");
  }

  /** 新旧同时进行。重复复制时对号重新进场并重画。 */
  function paint(status: InputCopyStatus): void {
    for (const item of root.querySelectorAll<HTMLElement>(ITEMS)) {
      const name = item.dataset.item;
      if (name === status) {
        if (status === "idle") {
          animate(item, { opacity: 1, scale: 1 }, "fast");
        } else {
          animate(item, { opacity: 1, scale: 1 }, "fast", { from: { opacity: 0, scale: 0.6 } });
          draw(item);
        }
      } else if (name === painted) {
        animate(item, { opacity: 0, scale: reducedMotion() ? 1 : 0.8 }, { exit: "fast" });
      }
    }
    painted = status;
  }

  function reset(): void {
    paint("idle");
    // 指针还停在上面(或焦点还在)时保持关闭,离开再回来才恢复。
    emit({ status: "idle", tooltip: inside || root.contains(document.activeElement) ? false : undefined });
  }

  async function copy(): Promise<void> {
    const ticket = ++sequence;
    clearTimeout(timer);
    const copied = await copyText(options.value, root);
    if (ticket !== sequence) return;
    const status = copied ? "copied" : "error";
    paint(status);
    emit({ status, hint: HINTS[status] });
    timer = window.setTimeout(reset, RESET_AFTER);
    if (copied) options.onCopy?.();
  }

  // 捕获阶段:要赶在 tooltip 因按下而关闭之前读。
  root.addEventListener(
    "pointerdown",
    () => {
      shownOnPress = Boolean(options.tooltipShown);
    },
    { signal: events.signal, capture: true },
  );
  root.addEventListener(
    "pointerenter",
    () => {
      inside = true;
      emit({ tooltip: undefined, hint: HINTS[state.status] });
    },
    listen,
  );
  root.addEventListener(
    "pointerleave",
    () => {
      inside = false;
      emit({ tooltip: undefined });
    },
    listen,
  );
  root.addEventListener("focusin", () => emit({ hint: HINTS[state.status] }), listen);
  root.addEventListener(
    "focusout",
    (event) => {
      if (!root.contains(event.relatedTarget as Node | null)) emit({ tooltip: undefined });
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const button = (event.target as Element).closest<HTMLButtonElement>('[data-part="input-copy-button"]');
      if (!button || button.disabled || options.disabled) return;
      // 键盘激活(detail 为 0)视为气泡不可见:点击从不凭空弹出提示。
      emit({ tooltip: event.detail > 0 && shownOnPress });
      shownOnPress = false;
      void copy();
    },
    listen,
  );

  return {
    update(next) {
      options = next;
    },
    destroy() {
      sequence++;
      clearTimeout(timer);
      escape?.abort();
      events.abort();
      for (const item of root.querySelectorAll<HTMLElement>(ITEMS)) stop(item);
    },
  };
}
