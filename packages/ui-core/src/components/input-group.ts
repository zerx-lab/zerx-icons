/**
 * InputGroup 的框架无关部分。样式在 `styles/input-group.css`,手感记录在
 * `components/input-group/craft.md`。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * InputGroup
 * <div {...inputGroupAttrs({ size })}>                                   ← inputGroupBehavior
 *   InputField(只能放在 InputGroup 里)
 *   <div {...inputFieldAttrs({ disabled, invalid })}>                    invalid = Boolean(error)
 *     <label {...inputFieldLabelAttrs({ labelHidden })} for={id}>
 *       <span {...inputFieldLabelSizerAttrs()}>{label}</span>
 *       <span {...inputFieldLabelTextAttrs()}>{label}</span>
 *     </label>
 *     <div {...inputFieldControlAttrs()}>
 *       有 icon:<span {...inputFieldIconAttrs()}>{icon}</span>
 *       <input {...inputFieldInputAttrs({ invalid, errorId })} id={id} />
 *     </div>
 *     有 error:
 *     <div {...inputFieldErrorAttrs({ id: errorId })}>
 *       <svg>glyphs.circleAlert,线宽 2</svg>
 *       <span>{error}</span>
 *     </div>
 *   </div>
 * </div>
 * ```
 *
 * - `id` 没传时用框架生成的。受控、非受控都用原生 `value` / `defaultValue`。
 * - 悬停与聚焦的外观全在样式里;行为只处理在框内空白处按下时的聚焦。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import type { InputSize } from "./input";

export function inputGroupAttrs({ size }: { size?: InputSize } = {}): Attrs {
  return { class: "zx-input-group", "data-part": "input-group", "data-zx-size": size };
}

export function inputFieldAttrs({ disabled, invalid }: { disabled?: boolean; invalid?: boolean } = {}): Attrs {
  return { "data-part": "input-field", "data-disabled": flag(disabled), "data-invalid": flag(invalid) };
}

export function inputFieldLabelAttrs({ labelHidden }: { labelHidden?: boolean } = {}): Attrs {
  return { "data-part": "input-field-label", "data-hidden": flag(labelHidden) };
}

/** 按粗体占宽,可见标签字重不变而标签列宽等于粗体宽。 */
export function inputFieldLabelSizerAttrs(): Attrs {
  return { "data-part": "input-field-label-sizer", "aria-hidden": "true" };
}

export function inputFieldLabelTextAttrs(): Attrs {
  return { "data-part": "input-field-label-text" };
}

export function inputFieldControlAttrs(): Attrs {
  return { "data-part": "input-field-control" };
}

export function inputFieldIconAttrs(): Attrs {
  return { "data-part": "input-field-icon", "aria-hidden": "true" };
}

export function inputFieldInputAttrs({ invalid, errorId }: { invalid?: boolean; errorId: string }): Attrs {
  return {
    "data-part": "input-field-input",
    "aria-invalid": invalid ? "true" : undefined,
    "aria-describedby": invalid ? errorId : undefined,
  };
}

export function inputFieldErrorAttrs({ id }: { id: string }): Attrs {
  return { "data-part": "input-field-error", id };
}

/** 按在图标或内边距上也聚焦输入框;直接按在 input 上保持原生的光标定位。 */
export function inputGroupBehavior(root: HTMLElement): Behavior<object> {
  const events = new AbortController();
  root.addEventListener(
    "mousedown",
    (event) => {
      if (event.button !== 0) return;
      const target = event.target as Element;
      const control = target.closest('[data-part="input-field-control"]');
      if (!control || target.tagName === "INPUT") return;
      event.preventDefault();
      control.querySelector("input")?.focus();
    },
    { signal: events.signal },
  );
  return {
    update() {},
    destroy() {
      events.abort();
    },
  };
}
