/**
 * Table 的框架无关部分。样式在 `styles/table.css`,手感记录在 `components/table/craft.md`。
 *
 * ```
 * <div {...tableAttrs(...)}>                              ← tableBehavior
 *   <div data-part="merge-layer" aria-hidden="true" />    选中背景
 *   <div data-part="highlight" aria-hidden="true">        行高亮;DataTable 把随行标记放在里面
 *   <div data-part="head-highlight" aria-hidden="true" /> 表头格高亮
 *   <table data-part="table">
 *     <thead data-part="header"><tr {...tableRowAttrs()}><th {...tableHeadAttrs(...)}>
 *     <tbody data-part="body">
 *       <tr {...tableRowAttrs({ index, selected })}><td {...tableCellAttrs(...)}>
 *       空表:<tr data-part="empty-row"><td data-part="empty" colspan style={tableEmptyStyle(rows)}>
 *              <div data-part="empty-content">
 *                [<p data-part="empty-title">] [<p data-part="empty-description">]
 *                [<div data-part="empty-action">] …
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { current, frame } from "../motion";
import { offsetRect, part } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import * as merge from "../primitives/merge";

export type TableSize = "default" | "compact";
export type TableAlign = "start" | "center" | "end";

export function tableAttrs({ size }: { size?: TableSize | undefined } = {}): Attrs {
  return { class: "zx-table", "data-zx-size": size };
}

export function tableRowAttrs({
  index,
  selected,
  keepRule,
}: { index?: number | undefined; selected?: boolean | undefined; keepRule?: boolean | undefined } = {}): Attrs {
  return {
    "data-part": "row",
    "data-index": index === undefined ? undefined : String(index),
    "data-selected": flag(selected),
    "data-keep-rule": flag(keepRule),
  };
}

export function tableHeadAttrs({
  hoverIndex,
  align,
}: { hoverIndex?: number | undefined; align?: TableAlign | undefined } = {}): Attrs & { scope: "col" } {
  return {
    "data-part": "head",
    scope: "col",
    "data-hover-index": hoverIndex === undefined ? undefined : String(hoverIndex),
    "data-align": align === "start" ? undefined : align,
  };
}

export function tableCellAttrs({ align }: { align?: TableAlign | undefined } = {}): Attrs {
  return { "data-part": "cell", "data-align": align === "start" ? undefined : align };
}

/** 空状态占 `rows` 行的高度。 */
export function tableEmptyStyle(rows = 3): Record<string, string> {
  return { "--zx-table-empty-rows": String(rows) };
}

export interface TableHighlightFrame {
  y: number;
  height: number;
  opacity: number;
}

export interface TableBehaviorOptions {
  /** 变化时选中背景和高亮当帧跳到行的新位置(上方插入或移除了行)。 */
  snapKey?: string | number | undefined;
  /** 拖选跟手:选中背景走 `fast`。 */
  fastSelection?: boolean | undefined;
  /** 这一格打开着弹层:表头高亮停在它上面。 */
  openHead?: number | undefined;
  /** 拖动表头期间藏起整套表头高亮。 */
  hideHeadHighlight?: boolean | undefined;
  /** 行高亮每帧的位置。只写 DOM,不改状态。 */
  onHighlightFrame?: ((frame: TableHighlightFrame) => void) | undefined;
}

/** 派发在行上,要求高亮移过去(键盘移动行之后)。 */
export const TABLE_HIGHLIGHT_EVENT = "zx-table-highlight";

const ROWS = "tr[data-index]";
const HEADS = "th[data-hover-index]";

export function tableBehavior(root: HTMLElement, initial: TableBehaviorOptions = {}): Behavior<TableBehaviorOptions> {
  let options = initial;
  let repeating = false;
  let pressed: HTMLElement | null = null;
  const fill = part(root, "highlight") as HTMLElement;
  const headFill = part(root, "head-highlight") as HTMLElement;
  const layer = part(root, "merge-layer") as HTMLElement;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const rowHighlight = highlight.behavior(root, {
    items: ROWS,
    highlight: fill,
    followScroll: true,
    isSelected: () => false,
    gapClick: { maxDistance: 4 },
    instant: () => repeating,
  });
  const headHighlight = highlight.behavior(root, {
    items: HEADS,
    highlight: headFill,
    axis: "x",
    gapClick: false,
    isSelected: () => false,
    frozen: () => options.openHead !== undefined,
    onActiveChange: (item) => headFill.toggleAttribute("data-pressed", item !== null && item === pressed),
  });
  const createMerge = (fadeIn: boolean) =>
    merge.behavior(root, { items: ROWS, layer, fast: options.fastSelection === true, fadeIn });
  let merged = createMerge(true);

  /* 分隔线随高亮隐藏:按高亮这一帧的实际位置判断,不是目标行。 */
  let lines: { row: HTMLElement; bottom: number }[] | null = null;
  const hidden = new Set<HTMLElement>();

  function measureLines(): { row: HTMLElement; bottom: number }[] {
    const next: { row: HTMLElement; bottom: number }[] = [];
    for (const row of root.querySelectorAll<HTMLElement>("tr")) {
      if (row.closest(".zx-table") !== root) continue;
      const rect = offsetRect(row, root);
      if (rect) next.push({ row, bottom: rect.y + rect.height });
    }
    return next;
  }

  function paintLines(): void {
    const top = current(fill, "y") ?? 0;
    const height = current(fill, "height") ?? 0;
    const opacity = current(fill, "opacity") ?? 0;
    options.onHighlightFrame?.({ y: top, height, opacity });
    const shown = opacity >= 0.5;
    if (!shown && hidden.size === 0) return;
    lines ??= measureLines();
    for (const { row, bottom } of lines) {
      const covered = shown && bottom >= top - 1.5 && bottom <= top + height + 1.5;
      if (covered === hidden.has(row)) continue;
      row.toggleAttribute("data-rule-hidden", covered);
      if (covered) hidden.add(row);
      else hidden.delete(row);
    }
  }

  // 动画每写一帧样式回调一次,不需要自己开帧循环。
  const painted = new MutationObserver(paintLines);
  painted.observe(fill, { attributes: true, attributeFilter: ["style"] });

  const invalidate = () => {
    lines = null;
  };
  /* 定宽列:自动表格布局里只有单元格自己的 `max-inline-size` 压得住长内容,把表头格给的值抄到同列的表体格上。 */
  let clamped = false;
  function fitColumns(): void {
    const element = root.querySelector<HTMLTableElement>(':scope > [data-part="table"]');
    const head = element?.tHead?.rows[element.tHead.rows.length - 1];
    if (!element || !head) return;
    const widths = [...head.cells].map((cell) => cell.style.maxInlineSize);
    const wanted = widths.some(Boolean);
    if (!wanted && !clamped) return;
    clamped = wanted;
    for (const body of element.tBodies) {
      for (const row of body.rows) {
        for (const cell of row.cells) {
          const width = cell.colSpan === 1 ? widths[cell.cellIndex] : "";
          if (width) {
            cell.style.maxInlineSize = width;
            cell.setAttribute("data-clamped", "");
          } else if (cell.hasAttribute("data-clamped")) {
            cell.style.maxInlineSize = "";
            cell.removeAttribute("data-clamped");
          }
        }
      }
    }
  }

  /** 表格比可见区宽时,空状态的内容盒留在视野里。 */
  const fitEmpty = () => {
    const content = root.querySelector<HTMLElement>(':scope > table [data-part="empty-content"]');
    if (content && root.parentElement) content.style.maxInlineSize = `${root.parentElement.clientWidth}px`;
  };
  const size = new ResizeObserver(() => {
    invalidate();
    fitEmpty();
  });
  size.observe(root);
  // 表有最小宽度时自己不会变窄,可见宽度要看外层。
  if (root.parentElement) size.observe(root.parentElement);
  const table = root.querySelector(':scope > [data-part="table"]');
  if (table) size.observe(table);

  // 表头的定宽改了:列宽不一定跟着变(表体内容撑着),尺寸观察看不到。
  const resized = new MutationObserver((records) => {
    if (records.some((record) => record.target.nodeName === "TH")) fitColumns();
  });
  if (table) resized.observe(table, { subtree: true, attributes: true, attributeFilter: ["style"] });
  fitColumns();

  let settle: (() => void) | null = null;
  const changes = new MutationObserver((records) => {
    // 只改选中时行的位置不变,缓存的分隔线位置照用。
    if (records.some((record) => record.attributeName !== "data-selected")) invalidate();
    if (records.some((record) => record.type === "childList")) {
      fitColumns();
      fitEmpty();
      // 高亮停着不动时新换上来的行也要隐藏分隔线。
      paintLines();
    }
    if (!records.some((record) => record.attributeName === "data-selected")) return;
    // 全选几十行时不要同时启动几十个颜色过渡。
    settle?.();
    root.setAttribute("data-rules-instant", "");
    settle = frame(() => {
      settle = frame(() => root.removeAttribute("data-rules-instant"));
    });
  });
  changes.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-selected", "hidden"] });

  root.addEventListener(
    "keydown",
    (event) => {
      repeating = event.repeat;
    },
    { capture: true, signal: events.signal },
  );
  // 按住方向键时焦点可能离开表格或窗口,松手事件要在外面接。
  const settled = () => (repeating = false);
  document.addEventListener("keyup", settled, { capture: true, signal: events.signal });
  window.addEventListener("blur", settled, listen);
  root.addEventListener(
    TABLE_HIGHLIGHT_EVENT,
    (event) => {
      const row = (event.target as Element).closest<HTMLElement>(ROWS);
      if (row && row.closest(".zx-table") === root) rowHighlight.setActive(row);
    },
    listen,
  );
  // 触屏点过的格会一直匹配 `:hover`;弹层开在根外面,按下要在 document 上记。
  let touched = false;
  document.addEventListener("pointerdown", (event) => (touched = event.pointerType === "touch"), {
    capture: true,
    signal: events.signal,
  });
  root.addEventListener(
    "pointerdown",
    (event) => {
      if (event.button !== 0) return;
      pressed = (event.target as Element).closest<HTMLElement>(HEADS);
      headFill.toggleAttribute("data-pressed", pressed !== null && pressed === headHighlight.active);
    },
    listen,
  );
  const release = () => {
    pressed = null;
    headFill.removeAttribute("data-pressed");
  };
  document.addEventListener("pointerup", release, listen);
  document.addEventListener("pointercancel", release, listen);

  function syncHead(previous: number | undefined): void {
    headFill.toggleAttribute("data-open", options.openHead !== undefined);
    root.toggleAttribute("data-head-hidden", options.hideHeadHighlight === true);
    if (options.openHead !== undefined) {
      headHighlight.setActive(root.querySelector<HTMLElement>(`th[data-hover-index="${options.openHead}"]`));
    } else if (previous !== undefined) {
      headHighlight.setActive(touched ? null : root.querySelector<HTMLElement>("th[data-hover-index]:hover"));
    }
  }
  syncHead(undefined);

  return {
    update(next) {
      const previous = options;
      options = next;
      if (next.snapKey !== previous.snapKey) {
        // 色块按行重建就当帧到位;下一次变化起照常走弹簧。
        merged.destroy();
        merged = createMerge(false);
        rowHighlight.remeasure();
        invalidate();
      } else if (next.fastSelection !== previous.fastSelection) {
        merged.update({ items: ROWS, layer, fast: next.fastSelection === true });
      }
      if (next.openHead !== previous.openHead || next.hideHeadHighlight !== previous.hideHeadHighlight) {
        syncHead(previous.openHead);
      }
    },
    destroy() {
      events.abort();
      painted.disconnect();
      changes.disconnect();
      resized.disconnect();
      size.disconnect();
      settle?.();
      merged.destroy();
      rowHighlight.destroy();
      headHighlight.destroy();
      for (const row of hidden) row.removeAttribute("data-rule-hidden");
    },
  };
}
