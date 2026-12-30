/**
 * Breadcrumb 的框架无关部分。样式在 `styles/breadcrumb.css`,手感记录在 `components/breadcrumb/craft.md`。
 *
 * ```
 * <nav {...breadcrumbAttrs({ label, size, separator })}>            ← breadcrumbBehavior
 *   <div data-part="highlight" aria-hidden="true" />
 *   <ol {...breadcrumbListAttrs()}>                                  ← breadcrumbListBehavior(这个元素, { count, onHiddenChange })
 *     <li {...breadcrumbItemAttrs()}>
 *       一个 crumb,三选一,带文字时各挂 breadcrumbCrumbBehavior(这个元素, { onCutChange }):
 *       <a {...breadcrumbLinkAttrs()}>
 *       <button {...breadcrumbButtonAttrs({ label, ellipsisOnly, disabled })}>
 *       <span {...breadcrumbPageAttrs()}>
 *         图标原样;文字合并进 <span data-part="label">
 *         分隔符不为 null 时最后一个子节点:
 *         <span {...breadcrumbSeparatorAttrs({ chevron })}>默认 <svg>glyphs.chevronRight</svg></span>
 *     </li>
 *   </ol>
 * </nav>
 *
 * BreadcrumbEllipsis
 * <span {...breadcrumbEllipsisAttrs()}><svg>glyphs.dots</svg><span data-part="sr">More</span></span>
 * ```
 *
 * - 带文字的 crumb 外面包 `Tooltip`(`side="bottom"`),只在被截断且自己的菜单没开时放行,否则 `open={false}`。
 * - 开菜单的步骤给弹层加类 `BREADCRUMB_MENU`,宽度随内容。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { frame } from "../motion";
import * as highlight from "../primitives/highlight";

export type BreadcrumbSize = "default" | "compact";
export type BreadcrumbSeparatorKind = "chevron" | "custom" | "none";

/** 加在步骤菜单的弹层上:按内容定宽,至少与触发器同宽。 */
export const BREADCRUMB_MENU = "zx-breadcrumb-menu";

export interface BreadcrumbOptions {
  /** 默认 `Breadcrumb`。 */
  label?: string;
  size?: BreadcrumbSize;
}

export interface BreadcrumbListOptions {
  /** 完整路径步数(含当前页);给了即启用溢出折叠。 */
  count?: number;
  /** `resized`:由尺寸或内容变化触发,不在框架渲染过程中(要在绘制前应用)。 */
  onHiddenChange?: (hidden: number, resized: boolean) => void;
}

export function breadcrumbAttrs({
  label = "Breadcrumb",
  size,
  separator = "chevron",
}: BreadcrumbOptions & { separator?: BreadcrumbSeparatorKind } = {}): Attrs {
  return {
    class: "zx-breadcrumb",
    "data-part": "root",
    "aria-label": label,
    "data-separator": separator,
    "data-zx-size": size,
  };
}

// 去掉 `type`:`<ol>` 的 `type` 是编号样式,和按钮的取值不相容。
export function breadcrumbListAttrs(): Omit<Attrs, "type"> {
  return { "data-part": "list" };
}

export function breadcrumbItemAttrs(): Attrs {
  return { "data-part": "item" };
}

export function breadcrumbLinkAttrs(): Attrs {
  return { "data-part": "link", "data-zx-item": "" };
}

export function breadcrumbButtonAttrs({
  label,
  ellipsisOnly,
  disabled,
}: { label?: string; ellipsisOnly?: boolean; disabled?: boolean } = {}): Attrs {
  return {
    type: "button",
    "data-part": "button",
    "data-zx-item": "",
    "aria-label": label ?? (ellipsisOnly ? "Show hidden steps" : undefined),
    ...(disabled && { disabled: true }),
  };
}

export function breadcrumbPageAttrs(): Attrs {
  return {
    "data-part": "page",
    "data-zx-item": "",
    role: "link",
    "aria-disabled": "true",
    "aria-current": "page",
  };
}

export function breadcrumbSeparatorAttrs({ chevron }: { chevron?: boolean } = {}): Attrs {
  return { "data-part": "separator", "data-chevron": flag(chevron), "aria-hidden": "true" };
}

export function breadcrumbEllipsisAttrs(): Attrs {
  return { "data-part": "ellipsis" };
}

/** 整条一个高亮。当前页也亮(它只是不可点);缝里不转发点击。 */
export function breadcrumbBehavior(root: HTMLElement): Behavior<void> {
  const hover = highlight.behavior(root, {
    axis: "xy",
    gapClick: false,
    isDisabled: (item) => item.hasAttribute("disabled"),
  });
  return { update: () => hover.remeasure(), destroy: hover.destroy };
}

export interface BreadcrumbCrumbOptions {
  onCutChange: (cut: boolean) => void;
}

/** 指针进入或聚焦的那一刻读一次:文字是否被截断。 */
export function breadcrumbCrumbBehavior(
  root: HTMLElement,
  initial: BreadcrumbCrumbOptions,
): Behavior<BreadcrumbCrumbOptions> {
  let options = initial;
  const events = new AbortController();
  const read = () => {
    const label = root.querySelector<HTMLElement>(':scope > [data-part="label"]');
    options.onCutChange(label !== null && label.scrollWidth > label.clientWidth + 0.5);
  };
  root.addEventListener("pointerenter", read, { signal: events.signal });
  root.addEventListener("focus", read, { signal: events.signal });
  return {
    update(next) {
      options = next;
    },
    destroy: () => events.abort(),
  };
}

/** 还没画过省略号时按它估宽。 */
const ELLIPSIS_WIDTH = 44;

/**
 * 量出放得下需要藏几步:从第二步起藏,第一步、最后一个链接与当前页保留。
 * 每步的宽度按下标记着,藏起来的步骤用上次显示时的值,所以一放得下就回来。
 * 列表内容(步骤增删、文字变化)自己盯着;`update()` 只在选项变化时需要。
 */
export function breadcrumbListBehavior(
  list: HTMLElement,
  initial: BreadcrumbListOptions = {},
): Behavior<BreadcrumbListOptions> {
  let options = initial;
  let reported = -1;
  let count: number | undefined;
  let widths: number[] = [];
  let ellipsis = ELLIPSIS_WIDTH;
  let alive = true;
  const root = list.closest<HTMLElement>('[data-part="root"]') ?? list;

  function report(hidden: number, resized: boolean): void {
    if (hidden === reported) return;
    reported = hidden;
    options.onHiddenChange?.(hidden, resized);
  }

  function measure(resized: boolean): void {
    const total = options.count;
    if (total === undefined) {
      // 从没启用过就什么都不做。
      if (count !== undefined) report(0, resized);
      return;
    }
    if (total !== count) {
      widths = [];
      count = total;
    }
    const available = root.clientWidth;
    if (available === 0) return;
    const items = [...list.children] as HTMLElement[];
    const at = items.findIndex((item) => item.querySelector('[data-part="ellipsis"]'));
    items.forEach((item, index) => {
      if (index === at) {
        ellipsis = item.offsetWidth;
        return;
      }
      // 省略号之后的项从末尾倒数出它是第几步。
      const step = at >= 0 && index > at ? total - (items.length - index) : index;
      // 当前页是唯一会被挤扁的,把截掉的部分加回去。
      const label = item.querySelector<HTMLElement>(':scope > [data-part="page"] > [data-part="label"]');
      widths[step] = item.offsetWidth + (label ? label.scrollWidth - label.clientWidth : 0);
    });
    let sum = 0;
    for (let i = 0; i < total; i++) sum += widths[i] ?? 0;
    let hidden = 0;
    if (sum > available) {
      sum += ellipsis;
      for (let i = 1; i <= total - 3 && sum > available; i++) {
        sum -= widths[i] ?? 0;
        hidden++;
      }
    }
    report(hidden, resized);
  }

  const resize = new ResizeObserver(() => measure(true));
  resize.observe(root);
  // 只读 DOM;结果变了才回调,框架据此改列表后再量一次即收敛。
  let cancel: (() => void) | null = null;
  const content = new MutationObserver(() => {
    cancel ??= frame(() => {
      cancel = null;
      measure(true);
    });
  });
  content.observe(list, { childList: true, characterData: true, subtree: true });
  // 网页字体载入后文字宽度会变。
  void document.fonts.ready.then(() => {
    if (alive) measure(true);
  });
  measure(false);

  return {
    update(next) {
      options = next;
      measure(false);
    },
    destroy() {
      alive = false;
      resize.disconnect();
      content.disconnect();
      cancel?.();
    },
  };
}
