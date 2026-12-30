/**
 * Field 的框架无关部分。样式在 `styles/field.css`,手感记录在 `components/field/craft.md`。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * FieldSet          <fieldset {...fieldSetAttrs()}>
 * FieldLegend       <legend {...fieldLegendAttrs({ variant })}>
 * FieldGroup        <div {...fieldGroupAttrs()}>
 * Field             <div {...fieldAttrs(options)}>                        ← fieldBehavior
 * FieldContent      <div {...fieldContentAttrs()}>
 * FieldLabel        <label {...fieldLabelAttrs()} for={htmlFor}>
 * FieldTitle        <div {...fieldTitleAttrs()}>
 * FieldDescription  <p {...fieldDescriptionAttrs({ id })}>
 * FieldSeparator    <div {...fieldSeparatorAttrs()}>
 *                     <span {...fieldSeparatorLineAttrs()}></span>
 *                     有内容:<span {...fieldSeparatorContentAttrs()}>{children}</span>
 *                   </div>
 * FieldError        children 不是 null / undefined / false / "" 时用它,否则 fieldErrorMessages(errors);
 *                   都没有内容时什么都不渲染。
 *                   <div {...fieldErrorAttrs({ id })}>
 *                     <svg {...fieldErrorIconAttrs()}>glyphs.circleAlert,线宽 2</svg>
 *                     <div {...fieldErrorTextAttrs()}>
 *                       children 或唯一一条消息;多条时:
 *                       <ul {...fieldErrorListAttrs()}><li>…</li></ul>
 *                     </div>
 *                   </div>
 * ```
 *
 * - `id` 用调用方传的,没传用框架生成的;`fieldBehavior` 把它们追加到控件的 `aria-describedby`。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";

export type FieldOrientation = "vertical" | "horizontal" | "responsive";
export type FieldLegendVariant = "legend" | "label";

export interface FieldOptions {
  orientation?: FieldOrientation;
  invalid?: boolean;
  ariaLabel?: string;
  ariaLabelledby?: string;
}

export interface FieldErrorItem {
  message?: string;
}

function partAttrs(part: string): Attrs {
  return { class: "zx-field", "data-part": part };
}

export function fieldAttrs({ orientation = "vertical", invalid, ariaLabel, ariaLabelledby }: FieldOptions = {}): Attrs {
  return {
    class: "zx-field",
    "data-part": "field",
    "data-orientation": orientation,
    "data-invalid": invalid ? "true" : undefined,
    // 没名字的 group 只会让读屏每个字段多念一次“分组”。
    role: ariaLabel || ariaLabelledby ? "group" : undefined,
    "aria-label": ariaLabel,
    "aria-labelledby": ariaLabelledby,
  };
}

export function fieldSetAttrs(): Attrs {
  return partAttrs("field-set");
}

export function fieldLegendAttrs({ variant = "legend" }: { variant?: FieldLegendVariant } = {}): Attrs {
  return { class: "zx-field", "data-part": "field-legend", "data-variant": variant };
}

export function fieldGroupAttrs(): Attrs {
  return partAttrs("field-group");
}

export function fieldContentAttrs(): Attrs {
  return partAttrs("field-content");
}

export function fieldLabelAttrs(): Attrs {
  return partAttrs("field-label");
}

export function fieldTitleAttrs(): Attrs {
  return partAttrs("field-title");
}

export function fieldDescriptionAttrs({ id }: { id?: string } = {}): Attrs {
  return { class: "zx-field", "data-part": "field-description", id };
}

export function fieldSeparatorAttrs({ content }: { content?: boolean } = {}): Attrs {
  return { class: "zx-field", "data-part": "field-separator", "data-content": flag(content) };
}

export function fieldSeparatorLineAttrs(): Attrs {
  return { "data-part": "field-separator-line", "aria-hidden": "true" };
}

export function fieldSeparatorContentAttrs(): Attrs {
  return { "data-part": "field-separator-content" };
}

export function fieldErrorAttrs({ id }: { id?: string } = {}): Attrs {
  return { class: "zx-field", "data-part": "field-error", role: "alert", id };
}

export function fieldErrorIconAttrs(): Attrs {
  return { "data-part": "field-error-icon", "aria-hidden": "true" };
}

export function fieldErrorTextAttrs(): Attrs {
  return { "data-part": "field-error-text" };
}

export function fieldErrorListAttrs(): Attrs {
  return { "data-part": "field-error-list" };
}

/** 去掉空消息,相同文字只留一条。 */
export function fieldErrorMessages(errors: readonly (FieldErrorItem | undefined)[] | undefined): string[] {
  const messages = new Set<string>();
  for (const error of errors ?? []) {
    if (error?.message) messages.add(error.message);
  }
  return [...messages];
}

const FIELD = '.zx-field[data-part="field"]';
const DESCRIPTIONS = '[data-part="field-description"], [data-part="field-error"]';
/** 按优先级找控件:先库控件,再原生控件。 */
const CONTROLS = [
  '.zx-input[data-part="input"], .zx-textarea, [role="checkbox"], [role="switch"], [role="slider"], [role="combobox"], [role="spinbutton"]',
  'input:not([type="hidden"])',
  "textarea",
  "select",
];

/** 把本字段的说明与错误 id 追加到控件的 `aria-describedby`;嵌套字段各管各的。 */
export function fieldBehavior(root: HTMLElement): Behavior<object> {
  let control: Element | null = null;
  /** 上次写进 `control` 的 id。 */
  let written: string[] = [];

  const own = (element: Element) => element.closest(FIELD) === root;

  function findControl(): Element | null {
    for (const selector of CONTROLS) {
      for (const element of root.querySelectorAll(selector)) {
        // 表单用的隐藏镜像 input 不算。
        if (own(element) && !element.matches('[aria-hidden="true"], [hidden]')) return element;
      }
    }
    return null;
  }

  /** 换掉上次写的 id,保留别人写的;返回这次写进去的。 */
  function describe(element: Element, previous: readonly string[], ids: readonly string[]): string[] {
    const before = element.getAttribute("aria-describedby") ?? "";
    const kept = before.split(/\s+/).filter((id) => id && !previous.includes(id));
    const added = ids.filter((id) => !kept.includes(id));
    const value = [...kept, ...added].join(" ");
    if (value !== before) {
      if (value) element.setAttribute("aria-describedby", value);
      else element.removeAttribute("aria-describedby");
    }
    return added;
  }

  function sync(): void {
    const ids: string[] = [];
    for (const element of root.querySelectorAll(DESCRIPTIONS)) {
      if (element.id && own(element)) ids.push(element.id);
    }
    const next = findControl();
    if (control && next !== control) describe(control, written, []);
    written = next ? describe(next, next === control ? written : [], ids) : [];
    control = next;
  }

  const mutations = new MutationObserver(sync);
  mutations.observe(root, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["id", "aria-describedby", "type", "role", "aria-hidden", "hidden"],
  });
  sync();

  return {
    update: sync,
    destroy() {
      mutations.disconnect();
      if (control) describe(control, written, []);
    },
  };
}
