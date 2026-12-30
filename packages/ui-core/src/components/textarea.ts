/**
 * Textarea 的框架无关部分。样式在 `styles/textarea.css`,手感记录在
 * `components/textarea/craft.md`。高度随内容增长全靠 CSS(`field-sizing`),没有行为。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * <textarea {...textareaAttrs(options)} />        调用方的 class / style 落在它上面
 * ```
 */
import type { Attrs } from "../attrs";
import type { InputSize } from "./input";

export interface TextareaOptions {
  /** 不传时跟随外层的 `data-zx-size`。 */
  size?: InputSize;
  invalid?: boolean;
}

export function textareaAttrs({ size, invalid }: TextareaOptions = {}): Attrs {
  return {
    class: "zx-textarea",
    "data-part": "textarea",
    "data-zx-size": size,
    "aria-invalid": invalid ? "true" : undefined,
  };
}
