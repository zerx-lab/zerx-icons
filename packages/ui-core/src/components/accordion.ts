/**
 * Accordion 的框架无关部分。样式在 `styles/accordion.css`,手感记录在 `components/accordion/craft.md`。
 *
 * 状态:框架持有展开项数组 `open = accordionValues(value ?? defaultValue)`;点触发行时
 * `next = accordionToggle(open, value, { type, collapsible })`,`null` 表示不变;
 * 对外用 `accordionEmit(next, type)` 回报(single 传字符串,multiple 传数组)。
 * `AccordionGroup` 与 `Accordion` 只差 `group`;组内的 `highlight` 以组为准。
 * `ids = accordionIds(框架生成的 id)`,每个 `AccordionItem` 一组。
 *
 * ```
 * <div {...accordionAttrs({ group, size })}>                      ← accordionBehavior(这个元素, { group })
 *   group:
 *     <div data-part="highlight" aria-hidden="true" />
 *     <div data-part="focus-ring" aria-hidden="true" />
 *   AccordionItem:
 *   <div {...accordionItemAttrs({ value, open, disabled, highlight })}>
 *     <div data-part="tint" aria-hidden="true" />
 *     AccordionTrigger:
 *     <h3 data-part="header">
 *       <button {...accordionTriggerAttrs({ ids, open, disabled })}>   点击 → 切换
 *         <span data-part="label">
 *           <span aria-hidden="true">{children}</span>   按 semibold 占宽
 *           <span>{children}</span>
 *         </span>
 *         <span data-part="chevron" aria-hidden="true"><svg>glyphs.chevronRight</svg></span>
 *       </button>
 *     </h3>
 *     AccordionContent(始终渲染,`hidden` 由行为维护):
 *     <div {...accordionPanelAttrs({ ids })}>                     ← accordionPanelBehavior(这个元素, { open })
 *       <div data-part="collapse-content"><div data-part="body">{children}</div></div>
 *     </div>
 *   </div>
 * </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as collapse from "../primitives/collapse";
import { isDisabled, part, queryItems } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as indicator from "../primitives/indicator";
import { trackModality } from "../primitives/modality";

export type AccordionType = "single" | "multiple";
export type AccordionHighlight = "item" | "trigger";
export type AccordionSize = "default" | "compact";

export interface AccordionOptions {
  /** 默认 `single`。 */
  type?: AccordionType;
  /** 默认 `true`。single 模式下能否收起已展开的项。 */
  collapsible?: boolean;
  value?: string | readonly string[];
  defaultValue?: string | readonly string[];
  onValueChange?: (value: string | string[]) => void;
  size?: AccordionSize;
}

export interface AccordionGroupOptions extends AccordionOptions {
  /** 默认 `item`。 */
  highlight?: AccordionHighlight;
}

export interface AccordionItemOptions {
  value: string;
  disabled?: boolean;
  /** 默认 `item`;只在独立使用时生效。 */
  highlight?: AccordionHighlight;
}

export interface AccordionIds {
  trigger: string;
  panel: string;
}

export function accordionIds(base: string): AccordionIds {
  return { trigger: `${base}-trigger`, panel: `${base}-panel` };
}

/** 受控值统一成数组;空串是「没有展开项」。 */
export function accordionValues(value: string | readonly string[] | undefined): readonly string[] {
  if (value === undefined || value === "") return [];
  return typeof value === "string" ? [value] : value;
}

export function accordionToggle(
  open: readonly string[],
  value: string,
  { type = "single", collapsible = true }: Pick<AccordionOptions, "type" | "collapsible">,
): string[] | null {
  const opened = open.includes(value);
  if (type === "multiple") return opened ? open.filter((other) => other !== value) : [...open, value];
  if (!opened) return [value];
  return collapsible ? [] : null;
}

export function accordionEmit(open: readonly string[], type: AccordionType = "single"): string | string[] {
  return type === "single" ? (open[0] ?? "") : [...open];
}

export function accordionAttrs({ group, size }: { group?: boolean; size?: AccordionSize } = {}): Attrs {
  return { class: "zx-accordion", "data-group": flag(group), "data-zx-size": size };
}

export function accordionItemAttrs({
  value,
  open,
  disabled,
  highlight: mode = "item",
}: AccordionItemOptions & { open: boolean }): Attrs {
  return {
    "data-part": "item",
    "data-value": value,
    "data-state": open ? "open" : "closed",
    "data-disabled": flag(disabled),
    "data-highlight": mode,
  };
}

export function accordionTriggerAttrs({
  ids,
  open,
  disabled,
}: {
  ids: AccordionIds;
  open: boolean;
  disabled?: boolean;
}): Attrs {
  return {
    type: "button",
    id: ids.trigger,
    "data-part": "trigger",
    "data-zx-item": "",
    "aria-expanded": String(open),
    "aria-controls": ids.panel,
    // 不用原生 `disabled`:行仍要能读出来。
    "aria-disabled": disabled ? "true" : undefined,
    tabindex: disabled ? -1 : undefined,
  };
}

export function accordionPanelAttrs({ ids }: { ids: AccordionIds }): Attrs {
  return { id: ids.panel, role: "region", "data-part": "panel", "aria-labelledby": ids.trigger };
}

/** 内容区:展开走 `Collapse`;收起播完后加 `hidden`,从读屏与 Tab 顺序里拿掉。 */
export function accordionPanelBehavior(panel: HTMLElement, initial: { open: boolean }): Behavior<{ open: boolean }> {
  let open = initial.open;
  const options = (): collapse.CollapseOptions => ({
    open,
    onCloseComplete: () => {
      if (!open) panel.hidden = true;
    },
  });
  const folding = collapse.behavior(panel, options());
  panel.hidden = !open;
  panel.setAttribute("data-zx-ready", "");

  return {
    update(next) {
      if (next.open === open) return;
      open = next.open;
      // 先去掉 `hidden`,`Collapse` 才量得到高度。
      if (open) panel.hidden = false;
      folding.update(options());
    },
    destroy: folding.destroy,
  };
}

const TRIGGERS = ':scope > [data-part="item"] > [data-part="header"] > [data-part="trigger"]';

export interface AccordionBehaviorOptions {
  /** 整组共用一个高亮和焦点环。 */
  group?: boolean;
}

/** 方向键在触发行间移动;分组时另有共用的高亮与焦点环。 */
export function accordionBehavior(
  root: HTMLElement,
  initial: AccordionBehaviorOptions = {},
): Behavior<AccordionBehaviorOptions> {
  trackModality();
  const events = new AbortController();
  const { signal } = events;
  const triggers = () => root.querySelectorAll<HTMLElement>(TRIGGERS);
  const owns = (node: Element) => Array.prototype.includes.call(triggers(), node);

  const hover = initial.group ? highlight.behavior(root, { items: TRIGGERS }) : null;
  let ringed: Element | null = null;
  const ringElement = initial.group ? part(root, "focus-ring") : null;
  const ring = ringElement
    ? indicator.behavior(root, {
        indicator: ringElement,
        items: TRIGGERS,
        tier: "fast",
        isSelected: (item) => item === ringed,
      })
    : null;

  function setRing(item: Element | null): void {
    if (item === ringed) return;
    ringed = item;
    ring?.remeasure();
  }

  if (ring) {
    root.addEventListener(
      "focusin",
      (event) => {
        const target = event.target as Element;
        setRing(owns(target) && target.matches(":focus-visible") ? target : null);
      },
      { signal },
    );
    root.addEventListener(
      "focusout",
      (event) => {
        if (!root.contains(event.relatedTarget as Node | null)) setRing(null);
      },
      { signal },
    );
    root.addEventListener("pointerdown", () => setRing(null), { signal });
  }

  root.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      const target = event.target as HTMLElement;
      if (!owns(target)) return;
      const list = queryItems(root, TRIGGERS, hover ? "data-zx-list" : "data-zx-accordion").filter(
        (item) => !isDisabled(item),
      );
      const at = list.indexOf(target);
      let next: HTMLElement | undefined;
      if (event.key === "ArrowDown") next = list[(at + 1) % list.length];
      else if (event.key === "ArrowUp") next = list[(at + list.length - 1) % list.length];
      else if (event.key === "Home") next = list[0];
      else if (event.key === "End") next = list[list.length - 1];
      else return;
      event.preventDefault();
      next?.focus({ focusVisible: true } as FocusOptions);
    },
    { signal },
  );
  // 独立使用时没有 `Highlight` 打标记,自己打一个。
  if (!hover) root.setAttribute("data-zx-accordion", "");

  return {
    update() {},
    destroy() {
      events.abort();
      ring?.destroy();
      hover?.destroy();
      root.removeAttribute("data-zx-accordion");
    },
  };
}
