/**
 * Input 的框架无关部分。样式在 `styles/input.css`,手感记录在 `components/input/craft.md`。
 *
 * 标记(各框架必须一致),`wrapper = inputWrapperAttrs(options)`,`attrs = inputAttrs(options)`:
 *
 * ```
 * 一般类型(wrapper 为 null):
 * <input {...attrs} type={type} />                       调用方的 class / style 落在 input 上
 *
 * type="file":
 * <div {...wrapper}>                                     ← inputFileBehavior(root, { onFilesChange })
 *   <svg {...inputIconAttrs()}>glyphs.file,线宽 1.5</svg>
 *   <input {...attrs} type="file" />
 * </div>
 *
 * type="number":
 * <div {...wrapper}>                                     ← inputNumberBehavior(root)
 *   <input {...attrs} type="number" />
 *   <span {...inputStepsAttrs()}>
 *     <button {...inputStepAttrs(-1)} disabled={disabled || readOnly}>glyphs.minus,线宽 1.5</button>
 *     <button {...inputStepAttrs(1)}  disabled={disabled || readOnly}>glyphs.plus,线宽 1.5</button>
 *   </span>
 * </div>
 * ```
 *
 * - 受控、非受控都用原生 `value` / `defaultValue`,框架不在输入法组字时改写内容。
 * - 步进按钮改完值会在 input 上派发 `input` 事件,`onValueChange` 按手打处理即可。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";

export type InputSize = "default" | "compact";

export interface InputOptions {
  /** 默认 `text`。 */
  type?: string;
  /** 不传时跟随外层的 `data-zx-size`。 */
  size?: InputSize;
  invalid?: boolean;
}

function wrapperPart(type: string | undefined): "input-file" | "input-number" | null {
  return type === "file" ? "input-file" : type === "number" ? "input-number" : null;
}

export function inputAttrs({ type, size, invalid }: InputOptions = {}): Attrs {
  return {
    class: "zx-input",
    "data-part": "input",
    // 有外层时尺寸写在外层上,按钮和图标一起换档。
    "data-zx-size": wrapperPart(type) ? undefined : size,
    "aria-invalid": invalid ? "true" : undefined,
  };
}

/** 只有 file 和 number 有外层,其他类型返回 `null`。 */
export function inputWrapperAttrs({ type, size }: InputOptions = {}): Attrs | null {
  const part = wrapperPart(type);
  return part && { class: "zx-input", "data-part": part, "data-zx-size": size };
}

export function inputIconAttrs(): Attrs {
  return { "data-part": "input-icon", "aria-hidden": "true" };
}

export function inputStepsAttrs(): Attrs {
  return { "data-part": "input-steps" };
}

export function inputStepAttrs(direction: 1 | -1): Attrs {
  return {
    type: "button",
    tabindex: -1,
    "data-part": "input-step",
    "data-direction": String(direction),
    "aria-label": direction > 0 ? "Increase" : "Decrease",
  };
}

/** `x` 的小数位数;`0.1 + 0.2` 这类浮点尾巴按误差处理。 */
export function decimalsOf(x: number): number {
  let places = 0;
  while (places < 15 && Math.abs(x - Number(x.toFixed(places))) > Math.abs(x) * 1e-12) places++;
  return places;
}

/**
 * 沿 `base + n * amount` 的网格朝 `direction` 走一格;不在网格上时先对齐到那个方向的下一格。
 * 结果舍入到 `amount` 与 `base` 中较多的小数位。
 */
export function stepOnGrid(from: number, direction: 1 | -1, amount: number, base: number): number {
  const k = (from - base) / amount;
  const n = direction > 0 ? Math.floor(k + 1e-9) + 1 : Math.ceil(k - 1e-9) - 1;
  return Number((base + n * amount).toFixed(Math.max(decimalsOf(amount), decimalsOf(base))));
}

export interface InputStepRange {
  min?: string;
  max?: string;
  /** 默认 1;`any` 时步长为 1 且不对齐网格。 */
  step?: string;
  /** 没有 `min` 时的步进基点:输入框的初始值。 */
  base?: string;
}

function finite(text: string | undefined): number | undefined {
  if (!text?.trim()) return undefined;
  const value = Number(text);
  return Number.isFinite(value) ? value : undefined;
}

/** 语义同原生 `stepUp()` / `stepDown()`,返回新的值;不该变时返回 `null`。 */
export function stepInputValue(value: string, { min, max, step, base }: InputStepRange, direction: 1 | -1): string | null {
  const any = step?.toLowerCase() === "any";
  const parsed = any ? undefined : finite(step);
  const amount = parsed !== undefined && parsed > 0 ? parsed : 1;
  const low = finite(min);
  const high = finite(max);
  if (low !== undefined && high !== undefined && low > high) return null;
  const origin = low ?? finite(base) ?? 0;
  const current = finite(value);
  const from = current ?? 0;
  let next = any
    ? Number((from + direction * amount).toFixed(decimalsOf(from)))
    : stepOnGrid(from, direction, amount, origin);
  if (low !== undefined && next < low) next = low;
  if (high !== undefined && next > high) {
    next = any ? high : Number((origin + Math.floor((high - origin) / amount + 1e-9) * amount).toFixed(decimalsOf(amount)));
  }
  // 与原生一致:超出范围的值不会被反方向拉回来。
  if (current !== undefined && (direction > 0 ? next < current : next > current)) return null;
  const text = String(next);
  return text === value ? null : text;
}

export interface InputFileBehaviorOptions {
  onFilesChange?: (files: File[]) => void;
}

/** 选了文件时在外层写 `data-filled`;表单重置后清掉。 */
export function inputFileBehavior(
  root: HTMLElement,
  initial: InputFileBehaviorOptions = {},
): Behavior<InputFileBehaviorOptions> {
  let options = initial;
  let filled = false;
  const input = () => root.querySelector("input");
  const events = new AbortController();
  const listen = { signal: events.signal };

  function sync(): void {
    const files = input()?.files;
    const next = Boolean(files?.length);
    root.toggleAttribute("data-filled", next);
    if (!next && !filled) return;
    filled = next;
    options.onFilesChange?.(files ? Array.from(files) : []);
  }

  root.addEventListener("change", sync, listen);
  // 重置在事件之后才清空文件。
  input()?.form?.addEventListener("reset", () => setTimeout(sync), listen);
  filled = Boolean(input()?.files?.length);
  root.toggleAttribute("data-filled", filled);

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
    },
  };
}

/** 加减按钮:点一次走一步,不抢焦点。 */
export function inputNumberBehavior(root: HTMLElement): Behavior<object> {
  const events = new AbortController();
  const listen = { signal: events.signal };
  const field = root.querySelector("input");
  const initial = field?.defaultValue;
  const STEP = '[data-part="input-step"]';

  root.addEventListener(
    "mousedown",
    (event) => {
      if ((event.target as Element).closest(STEP)) event.preventDefault();
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const button = (event.target as Element).closest<HTMLButtonElement>(STEP);
      if (!button || !field || field.matches(":disabled") || field.readOnly) return;
      const { min, max, step, value } = field;
      const next = stepInputValue(value, { min, max, step, base: initial }, button.dataset.direction === "1" ? 1 : -1);
      if (next === null) return;
      // 走原型上的 setter,框架记录的旧值不变,随后的 input 事件才会当成一次编辑。
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, next);
      field.dispatchEvent(new Event("input", { bubbles: true }));
    },
    listen,
  );

  return {
    update() {},
    destroy() {
      events.abort();
    },
  };
}
