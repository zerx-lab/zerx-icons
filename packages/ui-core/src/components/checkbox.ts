/**
 * Checkbox 的框架无关部分。样式在 `styles/checkbox.css`,手感记录在
 * `components/checkbox/craft.md`。
 *
 * 标记(各框架必须一致),`[...]` 是条件部件:
 *
 * ```
 * <button {...checkboxAttrs(options)}>                  ← checkboxBehavior
 *   <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
 *        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
 *     <path data-part="check" d={checkboxCheckPath} pathLength="1" />
 *     <path data-part="dash" d={checkboxDashPath} pathLength="1" />
 *   </svg>
 * </button>
 * [传了 name 或 required 时,紧跟在后面:
 *   <input type="checkbox" {...checkboxInputAttrs()} name value required disabled />]
 * ```
 *
 * - `checked`、`onCheckedChange` 由框架持有(非受控时框架自己保存);点击、Space、点关联的
 *   `label` 都走根上的原生 click,框架不要另绑。
 * - 隐藏 input 的 `checked` 由行为同步,框架不绑。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";

export type CheckboxSize = "default" | "compact";

export const checkboxCheckPath = "M6 12L10 16L18 8";
export const checkboxDashPath = "M7 12H17";

export type CheckboxState = "checked" | "unchecked" | "indeterminate";

/** `indeterminate` 优先于 `checked`。 */
export function checkboxState(checked: boolean | undefined, indeterminate?: boolean): CheckboxState {
  return indeterminate ? "indeterminate" : checked ? "checked" : "unchecked";
}

export interface CheckboxOptions {
  checked?: boolean | undefined;
  indeterminate?: boolean | undefined;
  disabled?: boolean | undefined;
  invalid?: boolean | undefined;
  /** 不传时跟随外层的 `data-zx-size`。 */
  size?: CheckboxSize | undefined;
  id?: string | undefined;
  ariaLabel?: string | undefined;
}

export function checkboxAttrs({ checked, indeterminate, disabled, invalid, size, id, ariaLabel }: CheckboxOptions): Attrs {
  return {
    class: "zx-checkbox",
    type: "button",
    role: "checkbox",
    id,
    ...(disabled && { disabled: true }),
    "aria-checked": indeterminate ? "mixed" : checked ? "true" : "false",
    "aria-invalid": invalid ? "true" : undefined,
    "aria-label": ariaLabel,
    "data-state": checkboxState(checked, indeterminate),
    "data-invalid": flag(invalid),
    "data-zx-size": size,
  };
}

export function checkboxInputAttrs(): Attrs {
  return { class: "zx-checkbox-input", "data-part": "input", "aria-hidden": "true", tabindex: -1 };
}

export interface CheckboxBehaviorOptions {
  checked: boolean;
  indeterminate?: boolean | undefined;
  disabled?: boolean | undefined;
  onCheckedChange: (checked: boolean) => void;
}

export function checkboxBehavior(
  root: HTMLButtonElement,
  initial: CheckboxBehaviorOptions,
): Behavior<CheckboxBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  let input: HTMLInputElement | null = null;
  let inputEvents: AbortController | null = null;

  function toggle(): void {
    if (!options.disabled) options.onCheckedChange(options.indeterminate ? true : !options.checked);
  }

  /** 隐藏 input 可能比根晚出现(name 后来才传),每次更新时重新找。 */
  function sync(): void {
    const next = root.nextElementSibling;
    const found = next instanceof HTMLInputElement && next.dataset.part === "input" ? next : null;
    if (found !== input) {
      inputEvents?.abort();
      input = found;
      if (input) {
        inputEvents = new AbortController();
        const signal = inputEvents.signal;
        // 表单校验会把焦点给隐藏 input,转给方框。
        input.addEventListener("focus", () => root.focus(), { signal });
        // 原生重置只改了 input,画面上的状态不变,重置完写回去。
        input.form?.addEventListener("reset", () => setTimeout(sync), { signal });
      }
    }
    if (input) input.checked = options.checked;
  }

  root.addEventListener("click", toggle, listen);
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Enter") return;
      // 按钮默认把 Enter 当点击;checkbox 的 Enter 留给表单。
      event.preventDefault();
      if (event.repeat) return;
      // 放在选择卡片里(最近的 field-label 直接包着一个 field)时,Enter 也切换。
      if (root.closest('[data-part="field-label"]')?.querySelector(':scope > [data-part="field"]')) {
        toggle();
        return;
      }
      const form = root.form;
      if (!form) return;
      // 隐式提交:有默认按钮就点它。
      const submitter = Array.from(form.elements).find(
        (element) =>
          (element instanceof HTMLButtonElement && element.type === "submit") ||
          (element instanceof HTMLInputElement && (element.type === "submit" || element.type === "image")),
      );
      if (submitter instanceof HTMLElement) submitter.click();
      else form.requestSubmit();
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
      inputEvents?.abort();
    },
  };
}
