/**
 * RadioGroup 的框架无关部分。样式在 `styles/radio-group.css`,手感记录在
 * `components/radio-group/craft.md`。
 *
 * 标记(各框架必须一致),`[...]` 是条件部件:
 *
 * ```
 * <div {...radioGroupAttrs(options)}>                       ← radioGroupBehavior
 *   <div data-part="indicator" aria-hidden="true" />        整组一个选中底色
 *   <div data-part="highlight" aria-hidden="true" />
 *   行(RadioItem)
 *   <div data-part="focus-ring" aria-hidden="true" />
 * </div>
 *
 * 行
 * <div {...radioItemAttrs({ value, label, checked, tabStop })}>
 *   <span data-part="circle" aria-hidden="true"><span data-part="dot" /></span>
 *   <span data-part="text">
 *     <span aria-hidden="true">{label}</span>               按 semibold 占宽
 *     <span>{label}</span>
 *   </span>
 * </div>
 * [组传了 name 或 required 时,紧跟在行后面:
 *   <input type="radio" {...radioInputAttrs()} name value required />]
 * ```
 *
 * - `tabStop`:服务端渲染用的停靠点(选中项);挂载后由行为维护 `tabindex`,没有选中项时落在第一项。
 * - 只传了 `required` 时框架用生成的 id 作 `name`,同组的原生 radio 才算一组。
 * - 隐藏 input 的 `checked` 由行为同步,框架不绑。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { queryItems } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as indicator from "../primitives/indicator";
import * as roving from "../primitives/roving";
import type { CheckboxSize } from "./checkbox";
import { focusRing, focusRowOnPress, isInnerControl } from "./focus-ring";

export type RadioGroupSize = CheckboxSize;

export interface RadioGroupOptions {
  size?: RadioGroupSize | undefined;
  ariaLabel?: string | undefined;
}

export function radioGroupAttrs({ size, ariaLabel }: RadioGroupOptions): Attrs {
  return { class: "zx-radio-group", role: "radiogroup", "aria-label": ariaLabel, "data-zx-size": size };
}

export interface RadioItemOptions {
  value: string;
  label: string;
  checked: boolean;
  /** 服务端渲染时的 Tab 停靠点。 */
  tabStop?: boolean | undefined;
}

export function radioItemAttrs({ value, label, checked, tabStop }: RadioItemOptions): Attrs {
  return {
    role: "radio",
    tabindex: tabStop ? 0 : -1,
    "data-part": "item",
    "data-zx-item": "",
    "data-value": value,
    "data-selected": flag(checked),
    "aria-checked": checked ? "true" : "false",
    "aria-label": label,
  };
}

export function radioInputAttrs(): Attrs {
  return { class: "zx-radio-group-input", "data-part": "input", "aria-hidden": "true", tabindex: -1 };
}

export interface RadioGroupBehaviorOptions {
  value: string | undefined;
  onValueChange: (value: string) => void;
}

export function radioGroupBehavior(
  root: HTMLElement,
  initial: RadioGroupBehaviorOptions,
): Behavior<RadioGroupBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  // 选中行照常参与悬停,高亮叠在选中底色上。
  const hover = highlight.behavior(root, { isSelected: () => false });
  // 首次出现与无匹配项都当帧切换,只有换选项时滑动。
  const fill = indicator.behavior(root, { fade: false });
  const ring = focusRing(root);
  focusRowOnPress(root, events.signal);
  const keys = roving.behavior(root, { orientation: "both", onMove: select });

  function select(row: HTMLElement): void {
    const value = row.dataset.value;
    if (value !== undefined && value !== options.value) options.onValueChange(value);
  }

  /** 隐藏的原生 radio 跟着状态走。 */
  function sync(): void {
    for (const input of root.querySelectorAll<HTMLInputElement>(':scope > [data-part="input"]')) {
      input.checked = input.value === options.value;
    }
  }

  const rowOf = (event: Event): HTMLElement | null => {
    const target = event.target as Element;
    const row = target.closest<HTMLElement>("[data-zx-item]");
    return row && root.contains(row) && !isInnerControl(target, row) ? row : null;
  };

  root.addEventListener(
    "click",
    (event) => {
      const row = rowOf(event);
      if (row) select(row);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if ((event.key !== " " && event.key !== "Enter") || event.ctrlKey || event.metaKey || event.altKey) return;
      const row = rowOf(event);
      if (!row) return;
      event.preventDefault();
      select(row);
    },
    listen,
  );
  // 表单校验把焦点给隐藏 input 时转给对应的行。
  root.addEventListener(
    "focusin",
    (event) => {
      const target = event.target;
      if (!(target instanceof HTMLInputElement) || target.dataset.part !== "input") return;
      const rows = queryItems(root, "[data-zx-item]", "data-zx-list");
      rows.find((row) => row.dataset.value === target.value)?.focus();
    },
    listen,
  );
  // 原生重置只改了 input,画面上的状态不变,重置完写回去。
  root.closest("form")?.addEventListener("reset", () => setTimeout(sync), listen);
  sync();

  return {
    update(next) {
      const changed = next.value !== options.value;
      options = next;
      sync();
      // 值从外部改了且焦点不在组内:停靠点回到选中项。
      if (changed && !root.contains(document.activeElement)) keys.reset();
    },
    destroy() {
      events.abort();
      keys.destroy();
      ring.destroy();
      fill.destroy();
      hover.destroy();
    },
  };
}
