/**
 * CheckboxGroup 的框架无关部分。样式在 `styles/checkbox-group.css`,手感记录在
 * `components/checkbox-group/craft.md`。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * <div {...checkboxGroupAttrs(options)}>                    ← checkboxGroupBehavior
 *   <div data-part="merge-layer" aria-hidden="true" />
 *   <div data-part="highlight" aria-hidden="true" />
 *   行(CheckboxItem)
 *   <div data-part="focus-ring" aria-hidden="true" />
 * </div>
 *
 * 行
 * <div {...checkboxItemAttrs({ value, label, checked })}>
 *   <span {...checkboxBoxAttrs(checked)}>                   内部与 Checkbox 相同的 svg(见 checkbox.ts)
 *   <span data-part="text">
 *     <span aria-hidden="true">{label}</span>               按 semibold 占宽
 *     <span>{label}</span>
 *   </span>
 * </div>
 * ```
 *
 * 点击、Space、Enter 都由组上的行为处理,框架不要给行另绑事件。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { queryItems } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as merge from "../primitives/merge";
import { checkboxState, type CheckboxSize } from "./checkbox";
import { focusRing, focusRowOnPress, isInnerControl } from "./focus-ring";

export interface CheckboxGroupOptions {
  size?: CheckboxSize | undefined;
  ariaLabel?: string | undefined;
}

export function checkboxGroupAttrs({ size, ariaLabel }: CheckboxGroupOptions): Attrs {
  return { class: "zx-checkbox-group", role: "group", "aria-label": ariaLabel, "data-zx-size": size };
}

export function checkboxItemAttrs({ value, label, checked }: { value: string; label: string; checked: boolean }): Attrs {
  return {
    role: "checkbox",
    tabindex: 0,
    "data-part": "item",
    "data-zx-item": "",
    "data-value": value,
    "data-selected": flag(checked),
    "aria-checked": checked ? "true" : "false",
    "aria-label": label,
  };
}

export function checkboxBoxAttrs(checked: boolean): Attrs {
  return { class: "zx-checkbox", "data-part": "box", "aria-hidden": "true", "data-state": checkboxState(checked) };
}

export interface CheckboxGroupBehaviorOptions {
  value: readonly string[];
  onValueChange: (value: string[]) => void;
}

export function checkboxGroupBehavior(
  root: HTMLElement,
  initial: CheckboxGroupBehaviorOptions,
): Behavior<CheckboxGroupBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  // 选中行照常参与悬停,高亮叠在选中底色上。
  const hover = highlight.behavior(root, { isSelected: () => false });
  // 独立的新色块直接出现。
  const merging = merge.behavior(root, { fadeIn: false });
  const ring = focusRing(root);
  focusRowOnPress(root, events.signal);

  const rows = () => queryItems(root, "[data-zx-item]", "data-zx-list");

  function toggle(row: HTMLElement): void {
    const next = new Set(options.value);
    const value = row.dataset.value ?? "";
    if (!next.delete(value)) next.add(value);
    // 按行顺序排列;不在行里的旧值留在末尾。
    const ordered: string[] = [];
    for (const item of rows()) {
      const candidate = item.dataset.value ?? "";
      if (next.delete(candidate)) ordered.push(candidate);
    }
    options.onValueChange([...ordered, ...next]);
  }

  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const row = target.closest<HTMLElement>("[data-zx-item]");
      if (row && root.contains(row) && !isInnerControl(target, row)) toggle(row);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const list = rows();
      const at = list.indexOf(event.target as HTMLElement);
      if (at < 0) return;
      let next: number;
      if (event.key === " " || event.key === "Enter") {
        event.preventDefault();
        if (!event.repeat) toggle(event.target as HTMLElement);
        return;
      } else if (event.key === "ArrowDown") next = (at + 1) % list.length;
      else if (event.key === "ArrowUp") next = (at - 1 + list.length) % list.length;
      else if (event.key === "Home") next = 0;
      else if (event.key === "End") next = list.length - 1;
      else return;
      event.preventDefault();
      list[next]?.focus();
    },
    listen,
  );

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      ring.destroy();
      merging.destroy();
      hover.destroy();
    },
  };
}
