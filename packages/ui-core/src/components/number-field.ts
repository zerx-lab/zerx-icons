/**
 * NumberField 的框架无关部分。样式在 `styles/number-field.css`,手感记录在
 * `components/number-field/craft.md`。
 *
 * 状态:框架只持有 `value`(`number | null`),经行为的 `onValueChange` 更新。输入框与隐藏
 * input 的文字归行为写:框架给输入框 `defaultValue = formatNumber(value, …)`,不绑 `value`。
 * 框架在每次 `onValueChange` 之后必须再调一次 `update`,父级没接受新值时也一样
 * (React 里是顺带改一个计数让组件重新渲染),行为才知道要退回父级的值。
 *
 * 标记(各框架必须一致),各部件离开 NumberField 使用要报错:
 *
 * ```
 * NumberField
 * <div {...numberFieldAttrs(options)}>                                   ← numberFieldBehavior
 *   children,没传时 <NumberFieldGroup />
 *   有 name:<input type="hidden" name={name} disabled={disabled} defaultValue={value ?? ""} />
 * </div>
 *
 * NumberFieldScrubArea
 * <label {...numberFieldScrubAttrs(options)} for={inputId}>
 *   <span {...numberFieldScrubSizerAttrs()}>{children}</span>
 *   <span {...numberFieldScrubTextAttrs()}>{children}</span>
 * </label>
 *
 * NumberFieldGroup
 * <div {...numberFieldGroupAttrs()}>                                     ← numberFieldGroupBehavior
 *   <div {...numberFieldHighlightAttrs()}></div>
 *   children,没传时:
 *     <NumberFieldInput />
 *     steppers 时:<span {...numberFieldSteppersAttrs()}><NumberFieldDecrement /><NumberFieldIncrement /></span>
 * </div>
 *
 * NumberFieldInput
 * <input {...numberFieldInputAttrs(options)} id={inputId} type="text" inputmode={numberFieldInputMode(options)}
 *        autocomplete="off" autocorrect="off" spellcheck="false" />
 *
 * NumberFieldDecrement / NumberFieldIncrement
 * <button {...numberFieldStepperAttrs(∓1, { controls: inputId, disabled: numberFieldStepperDisabled(options, ∓1) })}>
 *   children,没传时 glyphs.minus / glyphs.plus,线宽 1.5
 * </button>
 * ```
 *
 * - `NumberFieldInput` 的 `onKeyDown` 不绑在元素上:经行为的 `onInputKeyDown` 传入,
 *   先于内置按键处理执行。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as highlight from "../primitives/highlight";
import * as press from "../primitives/press";
import { decimalsOf, stepOnGrid, type InputSize } from "./input";

export interface NumberFieldFormat {
  style?: "decimal" | "currency" | "percent" | "unit";
  currency?: string;
  unit?: string;
  unitDisplay?: "short" | "narrow" | "long";
  minimumFractionDigits?: number;
  maximumFractionDigits?: number;
  useGrouping?: boolean;
}

export interface NumberFieldOptions {
  value: number | null;
  min?: number;
  max?: number;
  /** 默认 1;百分比格式默认 0.01。 */
  step?: number;
  /** 默认 `step * 10`。 */
  largeStep?: number;
  /** 默认 `step / 10`。 */
  smallStep?: number;
  format?: NumberFieldFormat;
  /** 默认 `en-US`,服务端与浏览器输出一致。 */
  locale?: string;
  size?: InputSize;
  /** 默认 `true`。 */
  steppers?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
  invalid?: boolean;
}

const LOCALE = "en-US";
const HOLD_DELAY = 400;
const HOLD_INTERVAL = 60;

const formatters = new Map<string, Intl.NumberFormat>();

function formatterOf(locale: string, format: NumberFieldFormat | undefined): Intl.NumberFormat {
  const key = `${locale}|${format ? JSON.stringify(format) : ""}`;
  let formatter = formatters.get(key);
  if (!formatter) {
    try {
      formatter = new Intl.NumberFormat(locale, format);
    } catch {
      // 运行环境不认识的选项:退回该 locale 的普通数字。
      formatter = new Intl.NumberFormat(locale);
    }
    formatters.set(key, formatter);
  }
  return formatter;
}

export function formatNumber(value: number | null, locale = LOCALE, format?: NumberFieldFormat): string {
  return value === null ? "" : formatterOf(locale, format).format(value);
}

/** 返回数值;空文字是 `null`;读不懂是 `undefined`。 */
export function parseNumber(text: string, locale = LOCALE, percent = false): number | null | undefined {
  let rest = text.trim();
  if (!rest) return null;
  const parts = new Intl.NumberFormat(locale, { useGrouping: true }).formatToParts(-12345678.5);
  const symbol = (type: Intl.NumberFormatPartTypes, fallback: string) =>
    parts.find((part) => part.type === type)?.value ?? fallback;
  const group = symbol("group", ",");
  rest = /^\s$/.test(group) ? rest.replace(/\s/g, "") : rest.replaceAll(group, "");
  const negative = rest.includes(symbol("minusSign", "-")) || rest.includes("-") || rest.includes("−");
  rest = rest.replaceAll(symbol("decimal", "."), ".").replace(/[^0-9.]/g, "");
  if (!rest || rest === "." || rest.indexOf(".") !== rest.lastIndexOf(".")) return undefined;
  const value = Number(rest) * (negative ? -1 : 1);
  if (!Number.isFinite(value)) return undefined;
  return percent ? value / 100 : value;
}

function clamp(value: number, min: number | undefined, max: number | undefined): number {
  if (max !== undefined && value > max) value = max;
  if (min !== undefined && value < min) value = min;
  return value;
}

/** 走一步:落到以 `min`(没有则 0)为原点的步长网格上,再限制到范围内。空值按 0 起步。 */
export function stepNumber(
  value: number | null,
  direction: 1 | -1,
  amount: number,
  min?: number,
  max?: number,
): number {
  return clamp(stepOnGrid(value ?? 0, direction, amount, min ?? 0), min, max);
}

/** 本次步长:Shift(或 `large`)用大步,Alt 用小步,同时按取大步。 */
export function numberFieldAmount(
  { step, largeStep, smallStep, format }: Pick<NumberFieldOptions, "step" | "largeStep" | "smallStep" | "format">,
  { shiftKey, altKey }: { shiftKey?: boolean; altKey?: boolean } = {},
): number {
  const base = step ?? (format?.style === "percent" ? 0.01 : 1);
  if (shiftKey) return largeStep ?? Number((base * 10).toFixed(decimalsOf(base)));
  if (altKey) return smallStep ?? Number((base / 10).toFixed(decimalsOf(base) + 1));
  return base;
}

/** 按钮禁用:整个字段禁用、只读,或这个方向已到边界。 */
export function numberFieldStepperDisabled(
  { value, min, max, disabled, readOnly }: NumberFieldOptions,
  direction: 1 | -1,
): boolean {
  if (disabled || readOnly) return true;
  if (value === null) return false;
  return direction > 0 ? max !== undefined && value >= max : min !== undefined && value <= min;
}

export function numberFieldAttrs({ size, steppers = true, disabled, readOnly }: NumberFieldOptions): Attrs {
  return {
    class: "zx-number-field",
    "data-part": "number-field",
    "data-zx-size": size,
    "data-steppers": flag(steppers),
    "data-disabled": flag(disabled),
    "data-readonly": flag(readOnly),
  };
}

export function numberFieldGroupAttrs(): Attrs {
  return { "data-part": "number-field-group" };
}

export function numberFieldHighlightAttrs(): Attrs {
  return { "data-part": "highlight", "aria-hidden": "true" };
}

export function numberFieldSteppersAttrs(): Attrs {
  return { "data-part": "number-field-steppers" };
}

export function numberFieldInputAttrs({ value, min, max, format, locale, invalid }: NumberFieldOptions): Attrs {
  return {
    "data-part": "number-field-input",
    role: "spinbutton",
    "aria-valuenow": value === null ? undefined : String(value),
    "aria-valuemin": min === undefined ? undefined : String(min),
    "aria-valuemax": max === undefined ? undefined : String(max),
    "aria-valuetext": value === null ? undefined : formatNumber(value, locale, format),
    "aria-invalid": invalid ? "true" : undefined,
  };
}

/** 移动键盘:不会输负号的场景给数字键盘。 */
export function numberFieldInputMode({ min, step, format }: NumberFieldOptions): "numeric" | "decimal" | "text" {
  if (min === undefined || min < 0) return "text";
  const integer =
    Number.isInteger(step ?? 1) &&
    format?.style !== "percent" &&
    format?.minimumFractionDigits === undefined &&
    format?.maximumFractionDigits === undefined;
  return integer ? "numeric" : "decimal";
}

export function numberFieldStepperAttrs(
  direction: 1 | -1,
  { controls, disabled }: { controls: string; disabled: boolean },
): Attrs {
  return {
    type: "button",
    tabindex: -1,
    disabled,
    "data-part": direction > 0 ? "number-field-increment" : "number-field-decrement",
    "data-zx-item": "",
    "aria-label": direction > 0 ? "Increase" : "Decrease",
    "aria-controls": controls,
  };
}

export function numberFieldScrubAttrs({
  pixelsPerStep = 4,
  disabled,
  readOnly,
}: {
  pixelsPerStep?: number;
  disabled?: boolean;
  readOnly?: boolean;
}): Attrs {
  return {
    "data-part": "number-field-scrub",
    "data-pixels-per-step": String(pixelsPerStep),
    "data-disabled": flag(disabled || readOnly),
  };
}

export function numberFieldScrubSizerAttrs(): Attrs {
  return { "data-part": "number-field-scrub-sizer", "aria-hidden": "true" };
}

export function numberFieldScrubTextAttrs(): Attrs {
  return { "data-part": "number-field-scrub-text" };
}

/** 两个步进按钮共用的滑动高亮;挂在 group 上。 */
export function numberFieldGroupBehavior(root: HTMLElement): Behavior<object> {
  const hover = highlight.behavior(root, { axis: "x", gapClick: false });
  return { update() {}, destroy: hover.destroy };
}

export interface NumberFieldBehaviorOptions extends NumberFieldOptions {
  onValueChange: (value: number | null) => void;
  /** `NumberFieldInput` 使用者的 `onKeyDown`。 */
  onInputKeyDown?: (event: KeyboardEvent) => void;
}

const INPUT = '[data-part="number-field-input"]';
const STEPPER = '[data-part="number-field-decrement"], [data-part="number-field-increment"]';
const SCRUB = '[data-part="number-field-scrub"]';

type Modifiers = Pick<KeyboardEvent, "shiftKey" | "altKey">;

export function numberFieldBehavior(
  root: HTMLElement,
  initial: NumberFieldBehaviorOptions,
): Behavior<NumberFieldBehaviorOptions> {
  let options = initial;
  /** 输入框里有还没提交的文字。 */
  let dirty = false;
  let composing = false;
  /** 已经发给框架、还没传回来的值;同一帧里连续步进以它为基准。 */
  let pending: number | null | undefined;
  let hold: AbortController | null = null;
  let focus: AbortController | null = null;
  let scrub: { area: HTMLElement; pointer: number; x: number; rest: number; stepped: boolean } | null = null;
  let swallowClick = false;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const pressing = press.behavior(root, { selector: STEPPER });

  const input = () => root.querySelector<HTMLInputElement>(INPUT);
  const value = () => (pending === undefined ? options.value : pending);
  const locked = () => Boolean(options.disabled || options.readOnly || input()?.matches(":disabled"));

  /** 把当前值写进输入框(有草稿或正在组字时不动)和隐藏 input。 */
  function sync(): void {
    const current = value();
    const field = input();
    if (field && !dirty && !composing) {
      const text = formatNumber(current, options.locale, options.format);
      if (field.value !== text) field.value = text;
    }
    const mirror = root.querySelector<HTMLInputElement>(':scope > input[type="hidden"]');
    if (mirror) mirror.value = current === null ? "" : String(current);
  }

  function emit(next: number | null): void {
    dirty = false;
    if (next !== value()) {
      pending = next;
      // 随后的 `update` 带回父级认定的值。
      options.onValueChange(next);
    }
    // 表单的隐式提交紧跟在 Enter 之后,值要当场写进去。
    sync();
  }

  /** 草稿的值;没有草稿或读不懂时是 `undefined`。 */
  function draft(): number | null | undefined {
    const field = input();
    return dirty && field
      ? parseNumber(field.value, options.locale, options.format?.style === "percent")
      : undefined;
  }

  function commit(): void {
    if (!dirty) return;
    let next = draft();
    if (next === undefined) {
      dirty = false;
      sync();
      return;
    }
    if (next !== null) {
      const percent = options.format?.style === "percent";
      const places = formatterOf(options.locale ?? LOCALE, options.format).resolvedOptions().maximumFractionDigits ?? 3;
      next = clamp(Number(next.toFixed(places + (percent ? 2 : 0))), options.min, options.max);
    }
    emit(next);
  }

  function step(direction: 1 | -1, modifiers: Modifiers, times = 1): void {
    if (locked() || composing) return;
    const typed = draft();
    let next = typed === undefined ? value() : typed;
    const amount = numberFieldAmount(options, modifiers);
    for (let i = 0; i < times; i++) next = stepNumber(next, direction, amount, options.min, options.max);
    emit(next);
  }

  /* ── 输入与键盘 ── */
  function onEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.target !== input()) return;
    options.onInputKeyDown?.(event);
    // 没有草稿时放行,例如关闭对话框。
    if (event.defaultPrevented || event.isComposing || !dirty) return;
    event.preventDefault();
    dirty = false;
    sync();
  }

  root.addEventListener(
    "keydown",
    (event) => {
      if (event.target !== input() || event.key === "Escape") return;
      options.onInputKeyDown?.(event);
      if (event.defaultPrevented || event.isComposing || event.keyCode === 229) return;
      if (event.key === "Enter") return commit();
      if (locked() || event.ctrlKey || event.metaKey) return;
      const direction = event.key === "ArrowUp" || event.key === "PageUp" ? 1 : -1;
      if (event.key === "ArrowUp" || event.key === "ArrowDown") {
        event.preventDefault();
        step(direction, event);
      } else if (event.key === "PageUp" || event.key === "PageDown") {
        event.preventDefault();
        step(direction, { shiftKey: true, altKey: false });
      } else if (event.key === "Home" || event.key === "End") {
        const bound = event.key === "Home" ? options.min : options.max;
        if (bound === undefined) return;
        event.preventDefault();
        emit(bound);
      }
    },
    listen,
  );
  root.addEventListener(
    "input",
    (event) => {
      if (event.target === input()) dirty = true;
    },
    listen,
  );
  root.addEventListener("compositionstart", () => (composing = true), listen);
  root.addEventListener("compositionend", () => (composing = false), listen);
  function watchEscape(): void {
    if (focus) return;
    focus = new AbortController();
    // 模态层在 document 捕获阶段处理 Escape,要赶在它前面。
    window.addEventListener("keydown", onEscape, { capture: true, signal: focus.signal });
  }
  root.addEventListener(
    "focusin",
    (event) => {
      if (event.target === input()) watchEscape();
    },
    listen,
  );
  // `autoFocus` 在行为挂上之前就聚焦了。
  if (input() && document.activeElement === input()) watchEscape();
  root.addEventListener(
    "focusout",
    (event) => {
      if (event.target !== input()) return;
      focus?.abort();
      focus = null;
      composing = false;
      commit();
    },
    listen,
  );

  /* ── 步进按钮 ── */
  const directionOf = (button: Element) => (button.getAttribute("data-part") === "number-field-increment" ? 1 : -1);

  function release(): void {
    hold?.abort();
    hold = null;
  }

  function repeat(direction: 1 | -1, modifiers: Modifiers): void {
    release();
    hold = new AbortController();
    const { signal } = hold;
    let timer = window.setTimeout(function next() {
      step(direction, modifiers);
      timer = window.setTimeout(next, HOLD_INTERVAL);
    }, HOLD_DELAY);
    signal.addEventListener("abort", () => clearTimeout(timer));
    // 指针移出按钮不停。
    window.addEventListener("pointerup", release, { signal });
    window.addEventListener("pointercancel", release, { signal });
    window.addEventListener("blur", release, { signal });
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      swallowClick = false;
      const target = event.target as Element;
      const button = target.closest<HTMLButtonElement>(STEPPER);
      if (button) {
        event.preventDefault();
        if (event.button !== 0 || button.disabled) return;
        const modifiers = { shiftKey: event.shiftKey, altKey: event.altKey };
        const direction = directionOf(button);
        step(direction, modifiers);
        repeat(direction, modifiers);
        return;
      }
      const area = target.closest<HTMLElement>(SCRUB);
      if (!area || event.button !== 0 || locked()) return;
      commit();
      scrub = { area, pointer: event.pointerId, x: event.clientX, rest: 0, stepped: false };
      area.setPointerCapture(event.pointerId);
    },
    listen,
  );
  root.addEventListener(
    "mousedown",
    (event) => {
      if ((event.target as Element).closest(STEPPER)) event.preventDefault();
    },
    listen,
  );
  // 触屏长按不弹系统菜单。
  root.addEventListener(
    "contextmenu",
    (event) => {
      if ((event.target as Element).closest(STEPPER)) event.preventDefault();
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const button = (event.target as Element).closest<HTMLButtonElement>(STEPPER);
      // 鼠标点击已经在按下时走过一步;这里只接辅助技术与键盘的触发。
      if (button && event.detail === 0 && !button.disabled) step(directionOf(button), event);
    },
    listen,
  );

  /* ── 拖动标签 ── */
  root.addEventListener(
    "pointermove",
    (event) => {
      if (!scrub || event.pointerId !== scrub.pointer) return;
      scrub.rest += event.clientX - scrub.x;
      scrub.x = event.clientX;
      const pixels = Number(scrub.area.dataset.pixelsPerStep) || 4;
      const count = Math.trunc(scrub.rest / pixels);
      if (!count) return;
      scrub.rest -= count * pixels;
      scrub.stepped = true;
      scrub.area.setAttribute("data-scrubbing", "");
      step(count > 0 ? 1 : -1, event, Math.abs(count));
    },
    listen,
  );
  function endScrub(event: PointerEvent): void {
    if (!scrub || event.pointerId !== scrub.pointer) return;
    scrub.area.removeAttribute("data-scrubbing");
    swallowClick = scrub.stepped && event.type === "pointerup";
    scrub = null;
  }
  root.addEventListener("pointerup", endScrub, listen);
  root.addEventListener("pointercancel", endScrub, listen);
  root.addEventListener("lostpointercapture", endScrub, listen);
  root.addEventListener(
    "click",
    (event) => {
      // 拖过的这一下不算点击,不聚焦输入框。
      if (!swallowClick || !(event.target as Element).closest(SCRUB)) return;
      swallowClick = false;
      event.preventDefault();
      event.stopPropagation();
    },
    { signal: events.signal, capture: true },
  );

  sync();

  return {
    update(next) {
      const changed =
        next.value !== options.value || next.locale !== options.locale || next.format?.style !== options.format?.style;
      options = next;
      pending = undefined;
      // 外面改了值:草稿作废。
      if (changed) dirty = false;
      if (next.disabled || next.readOnly) release();
      sync();
    },
    destroy() {
      release();
      focus?.abort();
      events.abort();
      pressing.destroy();
    },
  };
}
