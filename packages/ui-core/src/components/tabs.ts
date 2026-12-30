/**
 * Tabs 的框架无关部分。样式在 `styles/tabs.css`,手感记录在 `components/tabs/craft.md`。
 *
 * `Tabs` 不渲染元素:保存 `value`(非受控时初值为 `defaultValue`),用框架生成的 `baseId`
 * 向后代提供 `{ value, setValue, setFallback, baseId, activeLabel, size }`。
 *
 * 标记(各框架必须一致),`[...]` 是条件部件:
 *
 * ```
 * TabsList
 * <div {...tabsListAttrs(options)}>                         ← tabsListBehavior
 *   <div data-part="indicator" aria-hidden="true" />        选中药丸
 *   <div data-part="highlight" aria-hidden="true" />        悬停药丸
 *   <div data-part="highlight-ghost" aria-hidden="true" />  越过选中项时两个悬停药丸轮换
 *   TabsItem
 *   <div data-part="focus-ring" aria-hidden="true" />
 * </div>
 *
 * TabsItem
 * <button {...tabAttrs({ value, label, selected, baseId, collapsed })}>
 *   [<span data-part="icon" aria-hidden="true">{icon}</span>]
 *   <span data-part="label">
 *     <span data-part="text">
 *       <span aria-hidden="true">{label}</span>             按 semibold 占宽
 *       <span>{label}</span>
 *     </span>
 *   </span>
 * </button>
 *
 * TabsPanel
 * <div {...tabPanelAttrs({ value, baseId })} hidden={!selected}>{selected && children}</div>
 * ```
 *
 * - `collapsed` = `activeLabel` 且有图标且未选中;文字节点保留,由行为把宽度收到 0。
 * - 非受控且没给 `defaultValue` 时,行为用 `onFallbackValue` 报出第一个 tab,
 *   框架把它记为内部值,不触发使用者的 `onValueChange`。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, stop } from "../motion";
import { isSelected, queryItems } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as indicator from "../primitives/indicator";
import * as roving from "../primitives/roving";
import { focusRing } from "./focus-ring";

export type TabsSize = "default" | "compact";

export interface TabsListOptions {
  ariaLabel?: string | undefined;
  size?: TabsSize | undefined;
  activeLabel?: boolean | undefined;
}

export function tabsListAttrs({ ariaLabel, size, activeLabel }: TabsListOptions): Attrs {
  return {
    class: "zx-tabs-list",
    role: "tablist",
    "aria-label": ariaLabel,
    "data-zx-size": size,
    "data-active-label": flag(activeLabel),
    "data-zx-scroll-fade": "x",
  };
}

export function tabsIds(baseId: string, value: string): { tab: string; panel: string } {
  // `aria-controls` 按空格分隔多个 id,值里的空白要换掉。
  const key = value.replace(/\s+/g, "-");
  return { tab: `${baseId}-tab-${key}`, panel: `${baseId}-panel-${key}` };
}

export function tabAttrs({
  value,
  label,
  selected,
  baseId,
  collapsed,
}: {
  value: string;
  label: string;
  selected: boolean;
  baseId: string;
  collapsed?: boolean | undefined;
}): Attrs {
  const ids = tabsIds(baseId, value);
  return {
    type: "button",
    role: "tab",
    id: ids.tab,
    tabindex: selected ? 0 : -1,
    "data-part": "tab",
    "data-zx-item": "",
    "data-value": value,
    "data-selected": flag(selected),
    "aria-selected": selected ? "true" : "false",
    "aria-controls": ids.panel,
    "aria-label": collapsed ? label : undefined,
  };
}

export function tabPanelAttrs({ value, baseId }: { value: string; baseId: string }): Attrs {
  const ids = tabsIds(baseId, value);
  return { class: "zx-tabs-panel", role: "tabpanel", id: ids.panel, tabindex: -1, "aria-labelledby": ids.tab };
}

export interface TabsListBehaviorOptions {
  /** `undefined` 表示非受控且还没有选中项。 */
  value: string | undefined;
  activeLabel?: boolean | undefined;
  onValueChange: (value: string) => void;
  onFallbackValue: (value: string) => void;
}

export function tabsListBehavior(
  root: HTMLElement,
  initial: TabsListBehaviorOptions,
): Behavior<TabsListBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const tabs = () => queryItems(root, "[data-zx-item]", "data-zx-list");
  const hover = highlight.behavior(root, {
    // 悬停药丸不横穿选中项。
    crosses(from, to) {
      const list = tabs();
      const selected = list.findIndex(isSelected);
      return selected >= 0 && (list.indexOf(from) - selected) * (list.indexOf(to) - selected) < 0;
    },
  });
  const pill = indicator.behavior(root);
  const ring = focusRing(root);
  const keys = roving.behavior(root, { orientation: "horizontal" });
  /** 每个文字层当前是否展开。 */
  const expanded = new WeakMap<HTMLElement, boolean>();

  /** `activeLabel` 的文字收展:只有带图标的 tab 参与。 */
  function syncLabels(): void {
    for (const tab of tabs()) {
      const label = tab.querySelector<HTMLElement>(':scope > [data-part="label"]');
      if (!label) continue;
      const open = !options.activeLabel || isSelected(tab) || !tab.querySelector(':scope > [data-part="icon"]');
      const before = expanded.get(label);
      if (before === open) continue;
      expanded.set(label, open);
      if (before === undefined) {
        // 挂载时直接到位;展开的宽度留给 CSS。
        if (!open) animate(label, { width: 0, opacity: 0 }, "instant");
        continue;
      }
      const from = current(label, "width") ?? label.offsetWidth;
      animate(label, { width: from }, "instant");
      if (open) {
        // 目标必须是实测的布局宽,在缩放的祖先下才不会过冲。
        const width = (label.firstElementChild as HTMLElement | null)?.offsetWidth ?? 0;
        animate(label, { width }, "fast", {
          onComplete: () => {
            forget(label, "width");
            label.style.width = "";
          },
        });
      } else {
        animate(label, { width: 0 }, "fast");
      }
      animate(label, { opacity: open ? 1 : 0 }, { exit: "fast" });
    }
  }

  root.addEventListener(
    "click",
    (event) => {
      const tab = (event.target as Element).closest<HTMLElement>("[data-zx-item]");
      const value = tab && root.contains(tab) ? tab.dataset.value : undefined;
      if (value !== undefined && value !== options.value) options.onValueChange(value);
    },
    { signal: events.signal },
  );

  function fallback(): void {
    const value = tabs()[0]?.dataset.value;
    if (options.value === undefined && value !== undefined) options.onFallbackValue(value);
  }

  syncLabels();
  fallback();

  return {
    update(next) {
      const changed = next.value !== options.value;
      options = next;
      syncLabels();
      fallback();
      if (changed && !root.contains(document.activeElement)) keys.reset();
    },
    destroy() {
      events.abort();
      keys.destroy();
      ring.destroy();
      pill.destroy();
      hover.destroy();
      for (const label of root.querySelectorAll<HTMLElement>('[data-part="label"]')) stop(label);
    },
  };
}
