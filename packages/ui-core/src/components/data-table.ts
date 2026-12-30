/**
 * DataTable 的框架无关部分:纯数据在 `data-table-model.ts`(这里原样导出),拖动排序在
 * `data-table-reorder.ts`,表身是 Table,样式在 `styles/data-table.css`,
 * 手感记录在 `components/data-table/craft.md`。
 *
 * ```
 * <div class="zx-data-table" data-zx-size data-align data-fill>          ← dataTableBehavior
 *   <div data-part="viewport">
 *     Table(marker:<span data-part="marker-grip"/> <span data-part="marker-box"/>)
 *       <table role="grid|treegrid?" aria-label>
 *         <colgroup><col data-column …></colgroup>
 *         <thead> <th data-column data-helper? data-movable? data-reorder-id? data-sorted?>
 *                   <button data-part="head-content">…</button> [<div data-part="resizer" data-column>]
 *         <tbody> <tr data-row-id data-index data-depth data-parent-id? data-selectable? data-expandable? data-expanded?>
 *                   <td data-column data-helper? data-editable?> …
 *   <div data-part="pin-overlay" data-side="start|end" aria-hidden="true"><div data-part="pin-inner"></div></div>
 *   <div data-part="fade" data-side="start|end|bottom" aria-hidden="true"></div>
 *   <div data-part="drop-line" aria-hidden="true"></div>
 *   <div data-part="row-line" aria-hidden="true"></div>
 * </div>
 * ```
 */
import { autoUpdate } from "@floating-ui/dom";
import type { Behavior } from "../behavior";
import { animate, frame, reducedMotion, type Transition } from "../motion";
import { offsetRect } from "../primitives/dom";
import { isMacPlatform } from "./kbd";
import { TABLE_HIGHLIGHT_EVENT } from "./table";
import { fitColumnWidths, slackColumn, type ColumnMeasure, type DataTableHelper } from "./data-table-model";
import { edgeDelta, edgeScroll, reorderBehavior, swallowClick } from "./data-table-reorder";

export * from "./data-table-model";
export { reorderBehavior, type ReorderOptions } from "./data-table-reorder";

export interface DataTableLayoutColumn {
  id: string;
  helper?: DataTableHelper | undefined;
  pinned?: "left" | "right" | undefined;
  width?: number | undefined;
  minWidth?: number | undefined;
  grow?: boolean | undefined;
  resizable: boolean;
}

export interface DataTableBehaviorOptions {
  /** 可见列,按显示顺序。 */
  columns: readonly DataTableLayoutColumn[];
  resizeColumns: boolean;
  reorderColumns: boolean;
  /** 用户调过的列宽。 */
  sizing: Readonly<Record<string, number>>;
  onSizingChange: (sizing: Record<string, number>) => void;
  /** 变化时重新量列宽。 */
  measureKey: string;
  /** 有子行时给出:首个数据列在全部行(含折叠着的子行)里的文字,参与量宽。 */
  treeTexts?: (() => readonly string[]) | undefined;
  /** 变化时做一次布局过渡。 */
  flipKey: string;
  fill: boolean;
  /** 行能拿焦点(可选、可打开、可移动或可展开)。 */
  focusable: boolean;
  selected: ReadonlySet<string>;
  openable: boolean;
  movableRows: boolean;
  /** 打开行菜单用:有操作列。 */
  rowMenu: boolean;
  /** 把这些行(连同子行)设成 `value`;给了 `base` 就在它上面改,不看当前选择(拖选与撤回)。 */
  onSelect: (ids: string[], value: boolean, base?: ReadonlySet<string>) => void;
  /** 整体替换选择(Shift + 方向键、清除)。 */
  onSelectionReplace: (ids: Set<string>) => void;
  onSelectAll: () => void;
  onDragSelect: (dragging: boolean) => void;
  onOpen: (id: string) => void;
  onExpand: (id: string, open: boolean) => void;
  onMoveRows: (ids: string[], targetId: string, place: "before" | "after") => void;
  onMoveRowsBy: (id: string, delta: 1 | -1) => void;
  onMoveColumn: (id: string, beforeId: string | null) => void;
  onColumnDrag: (dragging: boolean) => void;
  onUndo?: (() => void) | undefined;
  onRedo?: (() => void) | undefined;
}

export function dataTableAttrs({
  size,
  fill,
  align,
}: {
  size?: "default" | "compact" | undefined;
  fill?: boolean | undefined;
  align: "center" | "top";
}): Record<string, string | undefined> {
  return { class: "zx-data-table", "data-zx-size": size, "data-align": align, "data-fill": fill ? "" : undefined };
}

/**
 * 筛选 chip(`.zx-data-table-chip > [data-part="content"]`)的宽度随内容弹簧过渡,首次直接到位。
 */
export function chipWidthBehavior(root: HTMLElement): Behavior<undefined> {
  const content = root.querySelector<HTMLElement>(':scope > [data-part="content"]') as HTMLElement;
  let width = 0;
  const resize = new ResizeObserver(() => {
    const next = content.offsetWidth;
    if (!next || next === width) return;
    const style = getComputedStyle(root);
    // 内容之外还有两侧的边框与内边距。
    const edge = 2 * (parseFloat(style.borderInlineStartWidth) + parseFloat(style.paddingInlineStart));
    animate(root, { width: next + edge }, width ? "moderate" : "instant");
    width = next;
  });
  resize.observe(content);
  return { update: () => {}, destroy: () => resize.disconnect() };
}

export function dataTableSkeletonWidth(row: number, column: number): number {
  return [72, 56, 88, 64, 48, 80, 60][(row * 3 + column) % 7] as number;
}

const ROWS = "tbody > tr[data-row-id]";
const CONTROLS =
  "a, button, input, textarea, select, label, [role='menuitem'], [role='checkbox'], [data-helper='select'], td[data-editable]";
const TYPING = "input:not([type='checkbox']), textarea, [contenteditable='true']";

/** 最后用过的表:焦点回到页面本体时它仍响应撤销。 */
let lastUsed: HTMLElement | null = null;

export function dataTableBehavior(root: HTMLElement, initial: DataTableBehaviorOptions): Behavior<DataTableBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const viewport = root.querySelector<HTMLElement>(':scope > [data-part="viewport"]') as HTMLElement;
  const rtl = () => getComputedStyle(root).direction === "rtl";

  const tableRoot = () => viewport.querySelector<HTMLElement>(":scope > .zx-table") as HTMLElement;
  const table = () => tableRoot().querySelector<HTMLTableElement>(':scope > [data-part="table"]') as HTMLTableElement;
  const rows = () => [...table().querySelectorAll<HTMLElement>(ROWS)];
  const heads = () => [...table().querySelectorAll<HTMLElement>(":scope > thead > tr > th[data-column]")];
  const cols = () => [...table().querySelectorAll<HTMLTableColElement>(":scope > colgroup > col")];
  const rowOf = (target: EventTarget | null) => {
    const row = (target as Element | null)?.closest?.<HTMLElement>("tr[data-row-id]");
    return row && root.contains(row) ? row : null;
  };
  const idOf = (row: HTMLElement) => row.dataset.rowId as string;

  /* ── 列宽 ── */

  let measures: ColumnMeasure[] = [];
  /** 开了调宽时第一次算出的宽度,之后不再随容器变。 */
  let initialWidths: Record<string, number> = {};

  function measure(): void {
    if (!viewport.clientWidth) return;
    const { columns } = options;
    const headers = heads();
    for (const col of cols()) col.style.width = "";
    table().style.width = "";
    table().style.minWidth = "";
    // `offsetWidth`、`scrollWidth` 取整会少掉零点几像素,内容恰好放不下;量精确值,弹层缩放进场时除掉缩放。
    const scale = (root.offsetWidth && root.getBoundingClientRect().width / root.offsetWidth) || 1;
    const exact = (element: HTMLElement) => Math.round((element.getBoundingClientRect().width / scale) * 100) / 100;
    // 同步量完就撤掉,中间状态不会被画出来。
    root.setAttribute("data-measuring", "");
    const tree = options.treeTexts?.();
    const first = columns.findIndex((column) => column.helper === undefined);
    measures = columns.map((column, index) => {
      const th = headers[index];
      const label = th?.querySelector<HTMLElement>(':scope > [data-part="head-content"]');
      let head = 0;
      if (th && label) {
        const style = getComputedStyle(th);
        head = exact(label) + parseFloat(style.paddingInlineStart) + parseFloat(style.paddingInlineEnd);
      }
      let content = th ? exact(th) : 0;
      let floor = 0;
      // 日期控件不能截断,不让它缩。
      if (table().querySelector(`td[data-column="${CSS.escape(column.id)}"][data-editor="date"]`)) floor = content;
      if (tree && index === first) {
        const widest = textWidths(column.id, tree);
        content = Math.max(content, widest.text);
        floor = Math.max(floor, widest.word);
      }
      return {
        head,
        content,
        floor,
        width: column.width,
        minWidth: column.minWidth,
        resizable: column.resizable,
        pinned: column.pinned !== undefined,
      };
    });
    root.removeAttribute("data-measuring");
    initialWidths = {};
    apply();
  }

  /** 折叠着的子行不在 DOM 里,按单元格的字体量:整段与最长单词各加上内边距和 chevron。 */
  function textWidths(column: string, texts: readonly string[]): { text: number; word: number } {
    const cell = table().querySelector<HTMLElement>(`td[data-column="${CSS.escape(column)}"]`);
    const context = document.createElement("canvas").getContext("2d");
    if (!cell || !context) return { text: 0, word: 0 };
    const style = getComputedStyle(cell);
    context.font = style.font;
    // 24px 的 chevron 与 4px 间距。
    const chrome = parseFloat(style.paddingInlineStart) + parseFloat(style.paddingInlineEnd) + 28;
    let text = 0;
    let word = 0;
    for (const value of texts) {
      text = Math.max(text, context.measureText(value).width);
      for (const part of value.split(/\s+/)) word = Math.max(word, context.measureText(part).width);
    }
    return { text: Math.ceil(text + chrome), word: Math.ceil(word + chrome) };
  }

  function widths(): number[] {
    const { columns, resizeColumns, sizing } = options;
    const fitted = fitColumnWidths(measures, viewport.clientWidth);
    return columns.map((column, index) => {
      if (!resizeColumns) return fitted[index] as number;
      initialWidths[column.id] ??= fitted[index] as number;
      return sizing[column.id] ?? (initialWidths[column.id] as number);
    });
  }

  function apply(): void {
    const { columns, resizeColumns, sizing } = options;
    if (measures.length !== columns.length) return;
    const next = widths();
    const slack = slackColumn(columns, resizeColumns);
    const slackSized = resizeColumns && sizing[columns[slack]?.id ?? ""] !== undefined;
    const elements = cols();
    next.forEach((width, index) => {
      const col = elements[index];
      if (col) col.style.width = index === slack && !slackSized ? "" : `${width}px`;
    });
    const total = next.reduce((sum, width) => sum + width, 0);
    table().style.minWidth = `${total}px`;
    // 余量列也定了宽:表就是各列之和,浏览器不再把富余分给别人。
    table().style.width = slackSized ? `${total}px` : "";
    pin();
    scrolled();
  }

  /** 固定列的偏移按实际渲染宽度累加,写成根上的变量,单元格用变量引用。 */
  function pin(): void {
    const headers = heads();
    const { columns } = options;
    let start = 0;
    columns.forEach((column, index) => {
      if (column.pinned !== "left") return;
      root.style.setProperty(`--zx-pin-${index}`, `${start}px`);
      start += headers[index]?.offsetWidth ?? 0;
    });
    let end = 0;
    for (let index = columns.length - 1; index >= 0; index--) {
      if (columns[index]?.pinned !== "right") continue;
      root.style.setProperty(`--zx-pin-${index}`, `${end}px`);
      end += headers[index]?.offsetWidth ?? 0;
    }
    root.style.setProperty("--zx-pin-start", `${start}px`);
    root.style.setProperty("--zx-pin-end", `${end}px`);
    root.style.setProperty("--zx-head-height", `${table().tHead?.offsetHeight ?? 0}px`);
  }

  /* ── 滚动:渐隐、固定边线、固定区上的底色 ── */

  function scrolled(): void {
    const max = viewport.scrollWidth - viewport.clientWidth;
    const left = Math.abs(viewport.scrollLeft);
    const bottom = viewport.scrollHeight - viewport.clientHeight - viewport.scrollTop;
    root.toggleAttribute("data-fade-start", left > 0.5);
    root.toggleAttribute("data-fade-end", left < max - 0.5);
    root.toggleAttribute("data-scrolled-top", options.fill && viewport.scrollTop > 0.5);
    root.toggleAttribute("data-fade-bottom", options.fill && bottom > 0.5);
    root.style.setProperty("--zx-edge-start", String(Math.min(1, Math.max(0, left / 2))));
    root.style.setProperty("--zx-edge-end", String(Math.min(1, Math.max(0, (max - left) / 2))));
    tint();
  }

  /** 把高亮与合并背景照抄一份进 `inner`,形状与滚动区一致。 */
  function copyTint(inner: HTMLElement, sources: NodeListOf<HTMLElement>): void {
    while (inner.childElementCount > sources.length) inner.lastElementChild?.remove();
    sources.forEach((source, index) => {
      let copy = inner.children[index] as HTMLElement | undefined;
      if (!copy) inner.append((copy = document.createElement("div")));
      copy.className = source.classList.contains("zx-merge-block") ? "zx-merge-block" : "zx-data-table-pin-highlight";
      copy.style.cssText = source.style.cssText;
    });
  }

  /** 固定区和两侧的渐隐带都盖在内容上,各补一份底色,悬停与选中不会被洗淡。 */
  function tint(): void {
    const owner = tableRoot();
    const sources = owner.querySelectorAll<HTMLElement>(
      ':scope > [data-part="highlight"], :scope > [data-part="merge-layer"] > .zx-merge-block',
    );
    for (const overlay of root.querySelectorAll<HTMLElement>(':scope > [data-part="pin-overlay"]')) {
      const inner = overlay.firstElementChild as HTMLElement;
      const end = overlay.dataset.side === "end";
      const width = parseFloat(root.style.getPropertyValue(end ? "--zx-pin-end" : "--zx-pin-start")) || 0;
      overlay.hidden = width === 0;
      if (overlay.hidden) continue;
      copyTint(inner, sources);
      const shift = end ? width - table().offsetWidth : 0;
      inner.style.translate = `${rtl() ? -shift : shift}px ${-viewport.scrollTop}px`;
    }
    for (const fade of root.querySelectorAll<HTMLElement>(':scope > [data-part="fade"]')) {
      let mask = fade.firstElementChild as HTMLElement | null;
      if (!mask) {
        mask = document.createElement("div");
        mask.dataset.part = "tint";
        mask.append(document.createElement("div"));
        fade.append(mask);
      }
      const inner = mask.firstElementChild as HTMLElement;
      copyTint(inner, sources);
      const box = fade.getBoundingClientRect();
      const base = owner.getBoundingClientRect();
      inner.style.width = `${base.width}px`;
      inner.style.translate = `${base.left - box.left}px ${base.top - box.top}px`;
    }
  }

  const tinted = new MutationObserver(tint);
  for (const name of ["highlight", "merge-layer"]) {
    const node = tableRoot().querySelector(`:scope > [data-part="${name}"]`);
    if (node) tinted.observe(node, { attributes: true, subtree: true, childList: true, attributeFilter: ["style"] });
  }
  viewport.addEventListener("scroll", scrolled, { passive: true, signal: events.signal });

  let width = 0;
  const resized = new ResizeObserver(() => {
    if (viewport.clientWidth === width) {
      pin();
      scrolled();
      return;
    }
    width = viewport.clientWidth;
    if (measures.length === options.columns.length) apply();
    else measure();
  });
  resized.observe(viewport);
  resized.observe(table());

  /* ── 布局过渡(FLIP) ── */

  interface Placed {
    element: HTMLElement;
    top: number;
    height: number;
  }
  let snapshot: { columns: Map<string, number>; rows: Map<string, Placed>; height: number } | null = null;
  let running = false;

  function remember(): void {
    snapshot = {
      columns: new Map(heads().map((th) => [th.dataset.column as string, th.offsetLeft])),
      rows: new Map(rows().map((row) => [idOf(row), { element: row, top: row.offsetTop, height: row.offsetHeight }])),
      // 内层表格的高度:容器高度过渡进行中它仍是最终值。
      height: table().offsetHeight,
    };
  }

  const isSubRow = (row: HTMLElement) => row.dataset.depth !== "0";

  /** 新出现的子行自上而下依次揭开:各行的起点与时长按它在新块里的位置分。 */
  function unfold(revealed: readonly HTMLElement[]): void {
    const block = revealed.reduce((sum, row) => sum + row.offsetHeight, 0);
    let passed = 0;
    for (const row of revealed) {
      row.style.setProperty("--zx-dt-reveal-from", String(passed / block));
      row.style.setProperty("--zx-dt-reveal-share", String(row.offsetHeight / block));
      row.setAttribute("data-reveal", "");
      row.addEventListener("animationend", () => row.removeAttribute("data-reveal"), { once: true });
      passed += row.offsetHeight;
    }
  }

  /** 收起的子行已经从 DOM 里移除:在原位放一份静态副本裁掉并淡出;上一份直接丢掉。 */
  function fold(gone: readonly Placed[]): void {
    const owner = tableRoot();
    owner.querySelector(':scope > [data-part="collapse"]')?.remove();
    const first = gone[0];
    if (!first) return;
    const copy = document.createElement("div");
    copy.dataset.part = "collapse";
    copy.setAttribute("aria-hidden", "true");
    copy.inert = true;
    copy.style.top = `${table().offsetTop + first.top}px`;
    const sheet = document.createElement("table");
    sheet.dataset.part = "table";
    sheet.style.width = `${table().offsetWidth}px`;
    const body = sheet.createTBody();
    const widths = heads().map((th) => th.offsetWidth);
    for (const { element } of gone) {
      const clone = element.cloneNode(true) as HTMLElement;
      clone.removeAttribute("data-row-id");
      clone.querySelectorAll<HTMLElement>(":scope > td").forEach((cell, index) => {
        cell.style.width = cell.style.minWidth = `${widths[index]}px`;
      });
      body.append(clone);
    }
    copy.append(sheet);
    copy.addEventListener("animationend", (event) => event.target === copy && copy.remove());
    owner.append(copy);
  }

  function flip(): void {
    const before = snapshot;
    if (!before || reducedMotion()) return;
    const cells = [...table().querySelectorAll<HTMLElement>("th[data-column], td[data-column]")];
    const moved = new Map<string, number | null>();
    for (const th of heads()) {
      const id = th.dataset.column as string;
      const old = before.columns.get(id);
      if (old === undefined) moved.set(id, null);
      else if (old !== th.offsetLeft) moved.set(id, old - th.offsetLeft);
    }
    for (const cell of cells) {
      const delta = moved.get(cell.dataset.column as string);
      if (delta === null) animate(cell, { opacity: 1 }, "moderate", { from: { opacity: 0 } });
      else if (delta !== undefined) animate(cell, { x: 0 }, "moderate", { from: { x: delta } });
    }
    const current = rows();
    const present = new Set(current.map(idOf));
    const gone = [...before.rows].filter(([id, row]) => !present.has(id) && isSubRow(row.element)).map(([, row]) => row);
    const revealed = current.filter((row) => !before.rows.has(idOf(row)) && isSubRow(row));
    // 子行开合用 120ms 缓出,其余布局变化用弹簧。
    const transition: Transition = gone.length || revealed.length ? { exit: "moderate" } : "moderate";
    fold(gone);
    unfold(revealed);
    for (const row of current) {
      const old = before.rows.get(idOf(row));
      if (old === undefined) {
        if (!isSubRow(row)) animate(row, { opacity: 1 }, "moderate", { from: { opacity: 0 } });
      } else if (old.top !== row.offsetTop) animate(row, { y: 0 }, transition, { from: { y: old.top - row.offsetTop } });
    }
    const owner = tableRoot();
    const height = table().offsetHeight;
    if (!options.fill && height !== before.height) {
      // 过渡中再次变高:从当前高度接着走向新值。
      const from = running ? undefined : { height: before.height };
      running = true;
      owner.style.overflow = "clip";
      animate(owner, { height }, transition, {
        ...(from && { from }),
        onComplete: () => {
          running = false;
          owner.style.height = "";
          owner.style.overflow = "";
        },
      });
    }
  }

  /* ── 行的单一 tab stop 与键盘 ── */

  let stop: string | null = null;
  let anchor: string | null = null;
  let hovered: HTMLElement | null = null;
  let pointerMoved = false;
  let point = { x: NaN, y: NaN };
  let cancelStep: (() => void) | null = null;

  function rove(): void {
    const all = rows();
    const current = all.find((row) => idOf(row) === stop) ?? all[0];
    for (const row of all) {
      if (options.focusable) row.tabIndex = row === current ? 0 : -1;
      else row.removeAttribute("tabindex");
    }
  }

  function scroller(): HTMLElement | null {
    if (options.fill) return viewport;
    for (let node = root.parentElement; node && node !== document.body; node = node.parentElement) {
      const overflow = getComputedStyle(node).overflowY;
      if ((overflow === "auto" || overflow === "scroll") && node.scrollHeight > node.clientHeight) return node;
    }
    return null;
  }

  /** 多露出前方一行;只动纵向,滚最少的量。 */
  function reveal(row: HTMLElement): void {
    const rect = row.getBoundingClientRect();
    const view = scroller();
    const box = view?.getBoundingClientRect();
    const top = (box?.top ?? 0) + (options.fill ? (table().tHead?.offsetHeight ?? 0) : 0);
    const bottom = box?.bottom ?? window.innerHeight;
    const over = rect.bottom + rect.height - bottom;
    const under = top - (rect.top - rect.height);
    const delta = under > 0 ? -under : over > 0 ? over : 0;
    if (!delta) return;
    if (view) view.scrollTop += delta;
    else window.scrollBy(0, delta);
  }

  function focusRow(row: HTMLElement, control?: string): void {
    stop = idOf(row);
    rove();
    const target = control ? row.querySelector<HTMLElement>(control) : null;
    (target ?? row).focus({ preventScroll: true, focusVisible: true } as FocusOptions);
    reveal(row);
  }

  const selectable = (row: HTMLElement) => row.hasAttribute("data-selectable");

  function toggle(row: HTMLElement): void {
    if (!selectable(row)) return;
    anchor = idOf(row);
    options.onSelect([idOf(row)], !options.selected.has(idOf(row)));
  }

  function between(from: string, to: string): string[] {
    const all = rows();
    const a = all.findIndex((row) => idOf(row) === from);
    const b = all.findIndex((row) => idOf(row) === to);
    if (a < 0 || b < 0) return [];
    return all.slice(Math.min(a, b), Math.max(a, b) + 1).filter(selectable).map(idOf);
  }

  /** Shift + 方向键:以锚点为一端扩缩,离开范围的取消。 */
  function extend(from: HTMLElement, to: HTMLElement): void {
    // 翻页或筛选后锚点可能已不在表里,以当前行重新起。
    if (anchor === null || !rows().some((row) => idOf(row) === anchor)) anchor = idOf(from);
    const next = new Set(options.selected);
    for (const id of between(anchor, idOf(from))) next.delete(id);
    for (const id of between(anchor, idOf(to))) next.add(id);
    options.onSelectionReplace(next);
    focusRow(to);
  }

  /** `⌘A` 全选、`Esc` 清除选择:整张表都认,不只在行上。处理了返回 `true`。 */
  function selectionKey(event: KeyboardEvent): boolean {
    if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key.toLowerCase() === "a") {
      if (!rows().some(selectable)) return false;
      event.preventDefault();
      options.onSelectAll();
      return true;
    }
    if (event.key !== "Escape" || options.selected.size === 0) return false;
    // 开着弹层的触发器,第一下 Escape 归弹层。
    if ((event.target as Element).closest("[aria-haspopup][aria-expanded='true']")) return false;
    event.preventDefault();
    event.stopPropagation();
    options.onSelectionReplace(new Set());
    return true;
  }

  function rowKey(event: KeyboardEvent, row: HTMLElement, target: HTMLElement): void {
    if (selectionKey(event)) return;
    const all = rows();
    const index = all.indexOf(row);
    if (index < 0) return;
    const { key } = event;
    const command = event.metaKey || event.ctrlKey;
    const onRow = target === row || !row.contains(target);
    const column = onRow ? undefined : target.closest<HTMLElement>("td[data-column]")?.dataset.column;
    const control = column ? `td[data-column="${CSS.escape(column)}"] :is(a, button)` : undefined;
    const done = () => event.preventDefault();

    if (event.altKey && (key === "ArrowUp" || key === "ArrowDown")) {
      if (!options.movableRows) return;
      done();
      const delta = key === "ArrowUp" ? -1 : 1;
      // 长按时每帧最多一步。
      if (cancelStep) return;
      cancelStep = frame(() => (cancelStep = null));
      options.onMoveRowsBy(idOf(row), delta);
      return;
    }
    if (command || event.altKey) return;
    if (key === "ArrowUp" || key === "ArrowDown" || key === "Home" || key === "End") {
      done();
      const next =
        key === "Home" ? all[0] : key === "End" ? all.at(-1) : all[index + (key === "ArrowUp" ? -1 : 1)];
      if (!next) return;
      if (event.shiftKey && key.startsWith("Arrow") && selectable(row)) extend(row, next);
      else focusRow(next, control);
    } else if (key === "x" || key === "X") {
      done();
      if (!event.repeat) toggle(row);
    } else if (key === "Enter" || key === " ") {
      // 格内别的控件自己处理;复选框的 Enter 由这里接手,空格走它自己的 click。
      if (!onRow && !(key === "Enter" && target.closest("[data-helper='select']"))) return;
      done();
      if (event.repeat) return;
      if (key === " " && options.openable) options.onOpen(idOf(row));
      else if (selectable(row)) toggle(row);
      else if (options.openable) options.onOpen(idOf(row));
      else if (row.hasAttribute("data-expandable")) options.onExpand(idOf(row), !row.hasAttribute("data-expanded"));
    } else if (key === "ArrowLeft" || key === "ArrowRight") {
      const forward = (key === "ArrowRight") !== rtl();
      const open = row.hasAttribute("data-expanded");
      if (forward && row.hasAttribute("data-expandable")) {
        done();
        const child = all[index + 1];
        if (!open) options.onExpand(idOf(row), true);
        else if (child) focusRow(child);
      } else if (!forward) {
        if (open) {
          done();
          options.onExpand(idOf(row), false);
        } else {
          const parent = all.find((each) => idOf(each) === row.dataset.parentId);
          if (parent) {
            done();
            focusRow(parent);
          }
        }
      }
    } else if (options.rowMenu && (key === "ContextMenu" || (key === "F10" && event.shiftKey))) {
      done();
      const rect = row.getBoundingClientRect();
      row.dispatchEvent(
        new MouseEvent("contextmenu", {
          bubbles: true,
          cancelable: true,
          clientX: rect.left + 24,
          clientY: rect.top + rect.height / 2,
        }),
      );
    }
  }

  const ROW_KEYS = ["ArrowUp", "ArrowDown", "Home", "End", "x", "X", "Enter", " ", "Escape"];

  root.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented) return;
      const target = event.target as HTMLElement;
      const command = event.metaKey || event.ctrlKey;
      const key = event.key.toLowerCase();
      if (target.closest(TYPING)) return;
      if (command && (key === "z" || key === "y")) {
        const redo = key === "y" || event.shiftKey;
        const run = redo ? options.onRedo : options.onUndo;
        if (!run) return;
        event.preventDefault();
        run();
        return;
      }
      if (target.closest("thead") && event.key === "ArrowDown" && !event.altKey) {
        const first = rows()[0];
        if (first && options.focusable) {
          event.preventDefault();
          focusRow(first);
        }
        return;
      }
      let row = rowOf(target);
      if (!row || !options.focusable) {
        selectionKey(event);
        return;
      }
      // 上次按键后指针确实动过:以指针下的行为准。
      if (pointerMoved && hovered && hovered !== row && target === row && (ROW_KEYS.includes(event.key) || event.altKey)) {
        row = hovered;
        focusRow(row);
      }
      pointerMoved = false;
      rowKey(event, row, row.contains(target) ? target : row);
    },
    listen,
  );

  /* 悬停即聚焦:焦点在页面本体上时,指针所在行响应行按键。 */
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented) return;
      const active = document.activeElement;
      const command = event.metaKey || event.ctrlKey;
      const key = event.key.toLowerCase();
      const all = command && key === "a" && root.matches(":hover");
      if (active && active !== document.body) {
        // `⌘A` 在指针位于表上时也生效,焦点在行、输入框、对话框、菜单里除外。
        if (all && !active.closest(`tr[data-row-id], ${TYPING}, select, [role='dialog'], [role='menu'], [role='listbox']`)) {
          selectionKey(event);
        }
        return;
      }
      if (command && (key === "z" || key === "y")) {
        if (lastUsed !== root) return;
        const run = key === "y" || event.shiftKey ? options.onRedo : options.onUndo;
        if (!run) return;
        event.preventDefault();
        run();
        return;
      }
      if (!hovered || !hovered.isConnected || !options.focusable) {
        if (all) selectionKey(event);
        return;
      }
      if (!ROW_KEYS.includes(event.key) && !(command && key === "a") && !(event.altKey && key.startsWith("arrow"))) return;
      const row = hovered;
      focusRow(row);
      pointerMoved = false;
      rowKey(event, row, row);
    },
    listen,
  );

  root.addEventListener(
    "focusin",
    (event) => {
      lastUsed = root;
      const row = rowOf(event.target);
      if (!row || idOf(row) === stop) return;
      stop = idOf(row);
      rove();
    },
    listen,
  );
  root.addEventListener(
    "pointermove",
    (event) => {
      if (event.pointerType === "touch") return;
      hovered = rowOf(event.target);
      if (event.clientX === point.x && event.clientY === point.y) return;
      point = { x: event.clientX, y: event.clientY };
      pointerMoved = true;
    },
    listen,
  );
  root.addEventListener("pointerleave", () => (hovered = null), listen);

  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const row = rowOf(target);
      if (!row) return;
      const box = target.closest("td[data-helper='select']");
      if (box) {
        // 指针点选在按下时已经处理过;键盘激活的 click(detail 0)在这里切换。
        event.preventDefault();
        event.stopPropagation();
        if (event.detail === 0) toggle(row);
        return;
      }
      if (options.openable && !target.closest(CONTROLS)) options.onOpen(idOf(row));
    },
    { capture: true, signal: events.signal },
  );

  /* ── 按下:选择格的点选与拖选、手柄拖行、列宽 ── */

  let abortDrag: (() => void) | null = null;

  function pressBox(event: PointerEvent, row: HTMLElement): void {
    // mac 上 Ctrl + 点按是右键菜单。
    if (!selectable(row) || (event.ctrlKey && isMacPlatform())) return;
    event.preventDefault();
    const id = idOf(row);
    const value = !options.selected.has(id);
    focusRowSilently(row);
    if (event.shiftKey && anchor && anchor !== id && rows().some((each) => idOf(each) === anchor)) {
      options.onSelect(between(anchor, id), value);
      anchor = id;
      return;
    }
    const snapshotSelection = new Set(options.selected);
    anchor = id;
    options.onSelect([id], value);
    // 带修饰键只切换,不进入拖选。
    if (event.metaKey || event.ctrlKey || event.altKey) return;

    const drag = new AbortController();
    const threshold = event.pointerType === "touch" ? 10 : 2;
    const startY = event.clientY;
    let pointer = { x: event.clientX, y: event.clientY };
    let dragging = false;
    let over = id;
    let applied = id;
    let cancelApply: (() => void) | null = null;
    let stopScroll: (() => void) | null = null;

    function hit(): void {
      const all = rows();
      const found =
        all.find((each) => {
          const rect = each.getBoundingClientRect();
          return pointer.y < rect.bottom;
        }) ?? all.at(-1);
      if (found) over = idOf(found);
    }
    function sync(): void {
      cancelApply ??= frame(() => {
        cancelApply = null;
        if (over === applied) return;
        applied = over;
        options.onSelect(between(id, over), value, snapshotSelection);
      });
    }
    function finish(commit: boolean): void {
      drag.abort();
      stopScroll?.();
      cancelApply?.();
      abortDrag = null;
      if (dragging) {
        options.onDragSelect(false);
        swallowClick();
      }
      if (!commit) options.onSelect([], value, snapshotSelection);
      else if (dragging) {
        options.onSelect(between(id, over), value, snapshotSelection);
        anchor = over;
      }
    }
    abortDrag = () => finish(false);
    const signal = { signal: drag.signal };
    document.addEventListener(
      "pointermove",
      (move) => {
        if (move.pointerId !== event.pointerId) return;
        pointer = { x: move.clientX, y: move.clientY };
        hit();
        if (!dragging) {
          if (over === id || Math.abs(move.clientY - startY) < threshold) return;
          dragging = true;
          getSelection()?.removeAllRanges();
          options.onDragSelect(true);
          const view = scroller();
          stopScroll = edgeScroll((seconds) => {
            const box = view?.getBoundingClientRect();
            const top = (box?.top ?? 0) + (table().tHead?.offsetHeight ?? 0);
            const delta = edgeDelta(pointer.y, top, box?.bottom ?? window.innerHeight, seconds);
            // 只朝离开起点的方向滚。
            if (!delta || Math.sign(delta) !== Math.sign(pointer.y - startY)) return;
            if (view) view.scrollTop += delta;
            else window.scrollBy(0, delta);
            hit();
            sync();
          });
        }
        sync();
      },
      signal,
    );
    document.addEventListener("pointerup", () => finish(true), signal);
    document.addEventListener("pointercancel", () => finish(false), signal);
    window.addEventListener("blur", () => finish(false), signal);
    document.addEventListener(
      "keydown",
      (key) => {
        if (key.key !== "Escape") return;
        key.preventDefault();
        key.stopPropagation();
        finish(false);
      },
      { capture: true, signal: drag.signal },
    );
  }

  function focusRowSilently(row: HTMLElement): void {
    stop = idOf(row);
    rove();
  }

  function pressHandle(event: PointerEvent, row: HTMLElement): void {
    event.preventDefault();
    const origin = { x: event.clientX, y: event.clientY };
    const drag = new AbortController();
    let ghost: HTMLElement | null = null;
    let cover: HTMLElement | null = null;
    let stopScroll: (() => void) | null = null;
    let pointer = origin;
    let startScroll = 0;
    let view: HTMLElement | null = null;
    let moving: HTMLElement[] = [];
    let top = 0;
    let height = 0;
    let drop: { target: string; place: "before" | "after" } | null = null;
    const line = root.querySelector<HTMLElement>(':scope > [data-part="row-line"]');
    const scrollTop = () => (view ? view.scrollTop : window.scrollY);

    /** 顶层行各自带上子行。 */
    const groups = () => {
      const result: HTMLElement[][] = [];
      for (const each of rows()) {
        if (each.dataset.depth === "0" || result.length === 0) result.push([each]);
        else result.at(-1)?.push(each);
      }
      return result;
    };

    function begin(): void {
      view = scroller();
      startScroll = scrollTop();
      const all = groups();
      const id = idOf(row);
      const picked = options.selected.has(id)
        ? all.filter((group) => options.selected.has(idOf(group[0] as HTMLElement)))
        : all.filter((group) => group[0] === row);
      moving = picked.flat();
      const first = row.getBoundingClientRect();
      height = first.height;
      const total = moving.reduce((sum, each) => sum + each.offsetHeight, 0);
      const limit = Math.max(first.height, window.innerHeight * 0.6);
      const stacked = total > limit;
      // 副本与可见区同宽同横向滚动位置,固定列在里面照样固定。
      const frameBox = viewport.getBoundingClientRect();
      const box = (moving[0] as HTMLElement).getBoundingClientRect();
      top = stacked ? first.top : box.top;

      ghost = document.createElement("div");
      ghost.className = "zx-data-table-ghost zx-data-table-row-ghost";
      ghost.setAttribute("aria-hidden", "true");
      ghost.inert = true;
      const copy = document.createElement("table");
      // 被按住的行排在最上,超高时裁掉后面的。
      const ordered = stacked ? [row, ...moving.filter((each) => each !== row)] : moving;
      let previous = box.top;
      for (const each of ordered) {
        const clone = each.cloneNode(true) as HTMLElement;
        clone.removeAttribute("data-row-id");
        each.querySelectorAll<HTMLElement>(":scope > td").forEach((cell, index) => {
          const cloned = clone.children[index] as HTMLElement | undefined;
          if (cloned) cloned.style.width = cloned.style.minWidth = `${cell.offsetWidth}px`;
        });
        const rect = each.getBoundingClientRect();
        if (!stacked && rect.top - previous > 1) {
          const gap = document.createElement("tr");
          gap.style.height = `${rect.top - previous}px`;
          copy.append(gap);
        }
        previous = rect.bottom;
        copy.append(clone);
      }
      copy.style.width = `${box.width}px`;
      ghost.append(copy);
      ghost.style.cssText = `left:${frameBox.left}px;top:${top}px;width:${frameBox.width}px;max-height:${limit}px;font:${getComputedStyle(table()).font}`;
      if (stacked) {
        const count = document.createElement("span");
        count.dataset.part = "ghost-count";
        count.textContent = `${moving.length} rows`;
        ghost.append(count);
      }
      cover = document.createElement("div");
      cover.className = "zx-data-table-cover";
      root.append(ghost, cover);
      ghost.scrollLeft = viewport.scrollLeft;
      for (const each of moving) each.setAttribute("data-dragging", "");
      root.setAttribute("data-row-dragging", "");
      stopScroll = edgeScroll((seconds) => {
        const bounds = view?.getBoundingClientRect();
        const delta = edgeDelta(pointer.y, bounds?.top ?? 0, bounds?.bottom ?? window.innerHeight, seconds);
        if (!delta) return;
        if (view) view.scrollTop += delta;
        else window.scrollBy(0, delta);
        move();
      });
    }

    function move(): void {
      if (!ghost) return;
      const all = groups();
      const body = table().tBodies[0] as HTMLElement;
      const bounds = body.getBoundingClientRect();
      const scrollDelta = scrollTop() - startScroll;
      const raw = pointer.y - origin.y;
      const clamped = Math.min(Math.max(top + raw, bounds.top), bounds.bottom - ghost.offsetHeight);
      ghost.style.translate = `0 ${clamped - top}px`;

      // 落点不看被夹住的副本。
      const y = row.getBoundingClientRect().top + scrollDelta + raw + height / 2;
      const index = all.findIndex((group) => {
        const start = (group[0] as HTMLElement).getBoundingClientRect().top;
        const end = (group.at(-1) as HTMLElement).getBoundingClientRect().bottom;
        return (start + end) / 2 > y;
      });
      const at = index < 0 ? all.length : index;
      const ids = all.map((group) => idOf(group[0] as HTMLElement));
      const movingIds = new Set(moving.map(idOf));
      const rest = ids.filter((id) => !movingIds.has(id));
      const before = ids.slice(0, at).filter((id) => !movingIds.has(id)).length;
      const next = [...rest.slice(0, before), ...ids.filter((id) => movingIds.has(id)), ...rest.slice(before)];
      const changed = next.some((id, position) => id !== ids[position]);
      const target = rest[before] ?? rest.at(-1);
      drop = changed && target ? { target, place: rest[before] ? "before" : "after" } : null;

      if (!line) return;
      if (!drop) {
        line.removeAttribute("data-shown");
        return;
      }
      const seam = all[at]?.[0]?.getBoundingClientRect().top ?? (all.at(-1)?.at(-1) as HTMLElement).getBoundingClientRect().bottom;
      const base = root.getBoundingClientRect();
      line.style.top = `${seam - base.top - 1}px`;
      line.setAttribute("data-shown", "");
    }

    function finish(commit: boolean): void {
      drag.abort();
      stopScroll?.();
      abortDrag = null;
      if (!ghost) return;
      ghost.remove();
      cover?.remove();
      line?.removeAttribute("data-shown");
      root.removeAttribute("data-row-dragging");
      for (const each of moving) each.removeAttribute("data-dragging");
      swallowClick();
      if (commit && drop) {
        remember();
        const topLevel = moving.filter((each) => each.dataset.depth === "0").map(idOf);
        options.onMoveRows(topLevel, drop.target, drop.place);
      }
    }

    abortDrag = () => finish(false);
    const signal = { signal: drag.signal };
    document.addEventListener(
      "pointermove",
      (next) => {
        if (next.pointerId !== event.pointerId) return;
        pointer = { x: next.clientX, y: next.clientY };
        if (!ghost) {
          if (Math.hypot(pointer.x - origin.x, pointer.y - origin.y) < 4) return;
          begin();
        }
        move();
      },
      signal,
    );
    document.addEventListener("pointerup", () => finish(true), signal);
    document.addEventListener("pointercancel", () => finish(false), signal);
    document.addEventListener(
      "keydown",
      (key) => {
        if (key.key !== "Escape" || !ghost) return;
        key.preventDefault();
        key.stopPropagation();
        finish(false);
      },
      { capture: true, signal: drag.signal },
    );
  }

  function resizeTo(id: string, width: number): void {
    // 只记拖过的列:别的列沿用量出的宽,余量列继续吸收剩余空间。
    const sizing = { ...options.sizing, [id]: Math.round(width) };
    options = { ...options, sizing };
    apply();
    options.onSizingChange(sizing);
    // 拖着的列缘超出可视区时跟着滚。
    const th = heads().find((each) => each.dataset.column === id);
    if (!th) return;
    const rect = th.getBoundingClientRect();
    const view = viewport.getBoundingClientRect();
    if (!rtl() && rect.right > view.right) viewport.scrollLeft += rect.right - view.right;
    if (rtl() && rect.left < view.left) viewport.scrollLeft -= view.left - rect.left;
  }

  function pressResizer(event: PointerEvent, handle: HTMLElement): void {
    event.preventDefault();
    event.stopPropagation();
    const id = handle.dataset.column as string;
    const th = handle.closest("th") as HTMLElement;
    const start = th.offsetWidth;
    const floor = Math.min(64, start);
    const direction = rtl() ? -1 : 1;
    const drag = new AbortController();
    handle.setAttribute("data-resizing", "");
    const finish = () => {
      drag.abort();
      abortDrag = null;
      handle.removeAttribute("data-resizing");
      swallowClick();
    };
    abortDrag = finish;
    const signal = { signal: drag.signal };
    document.addEventListener(
      "pointermove",
      (move) => {
        if (move.pointerId === event.pointerId) resizeTo(id, Math.max(floor, start + (move.clientX - event.clientX) * direction));
      },
      signal,
    );
    document.addEventListener("pointerup", finish, signal);
    document.addEventListener("pointercancel", finish, signal);
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      lastUsed = root;
      if (event.button !== 0) return;
      const target = event.target as HTMLElement;
      const resizer = target.closest<HTMLElement>("[data-part='resizer']");
      if (resizer) {
        pressResizer(event, resizer);
        return;
      }
      const row = rowOf(target);
      if (!row) return;
      if (target.closest("td[data-helper='select']")) pressBox(event, row);
      // 子行没有手柄,跟父行一起动。
      else if (options.movableRows && row.dataset.depth === "0" && target.closest("td[data-helper='handle']")) {
        pressHandle(event, row);
      }
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      const handle = (event.target as Element).closest<HTMLElement>("[data-part='resizer']");
      if (!handle || event.altKey || event.metaKey || event.ctrlKey || event.shiftKey) return;
      if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
      event.preventDefault();
      event.stopPropagation();
      const id = handle.dataset.column as string;
      const width = (handle.closest("th") as HTMLElement).offsetWidth;
      const delta = (event.key === "ArrowRight") !== rtl() ? 16 : -16;
      resizeTo(id, Math.max(Math.min(64, width), width + delta));
    },
    { capture: true, signal: events.signal },
  );
  root.addEventListener(
    "dblclick",
    (event) => {
      const handle = (event.target as Element).closest<HTMLElement>("[data-part='resizer']");
      if (!handle) return;
      const { [handle.dataset.column as string]: removed, ...sizing } = options.sizing;
      if (removed !== undefined) options.onSizingChange(sizing);
    },
    listen,
  );

  /* ── 表头:拖动移动列 ── */

  const columnLine = () => root.querySelector<HTMLElement>(':scope > [data-part="drop-line"]');
  const reorderOptions = (): Parameters<typeof reorderBehavior>[1] => ({
    items: "th[data-movable]",
    axis: "x",
    ignore: "[data-part='resizer']",
    disabled: !options.reorderColumns,
    line: columnLine,
    scroller: () => viewport,
    onStart: (id) => {
      for (const cell of table().querySelectorAll(`[data-column="${CSS.escape(id)}"]`)) {
        cell.setAttribute("data-column-dragging", "");
      }
      options.onColumnDrag(true);
    },
    onEnd: () => {
      for (const cell of table().querySelectorAll("[data-column-dragging]")) cell.removeAttribute("data-column-dragging");
      options.onColumnDrag(false);
    },
    onMove: (id, beforeId, offset) => {
      remember();
      // 被拖的列从副本所在处滑向新位置。
      const left = snapshot?.columns.get(id);
      if (left !== undefined) snapshot?.columns.set(id, left + offset);
      options.onMoveColumn(id, beforeId);
    },
  });
  const columnsReorder = reorderBehavior(root, reorderOptions());

  root.addEventListener(
    "keydown",
    (event) => {
      if (!event.altKey || (event.key !== "ArrowLeft" && event.key !== "ArrowRight") || !options.reorderColumns) return;
      const th = (event.target as Element).closest<HTMLElement>("th[data-movable]");
      if (!th) return;
      event.preventDefault();
      const movable = [...table().querySelectorAll<HTMLElement>("th[data-movable]")];
      const index = movable.indexOf(th);
      const step = (event.key === "ArrowRight") !== rtl() ? 1 : -1;
      if (!movable[index + step]) return;
      const before = step < 0 ? movable[index - 1] : movable[index + 2];
      options.onMoveColumn(th.dataset.column as string, before?.dataset.column ?? null);
    },
    listen,
  );

  /* ── 可编辑单元格 ── */

  let measurer: CanvasRenderingContext2D | null = null;

  function textWidth(field: HTMLTextAreaElement): number {
    measurer ??= document.createElement("canvas").getContext("2d");
    if (!measurer) return 0;
    measurer.font = getComputedStyle(field).font;
    return measurer.measureText(field.value).width;
  }

  /* 浮起的编辑框长出表格时在视口底部垫出同样的高度,否则末尾几行的文字被裁掉。 */
  function reserve(editor: Element): void {
    if (options.fill || !editor.hasAttribute("data-raised")) return;
    const padded = parseFloat(viewport.style.paddingBlockEnd) || 0;
    const over = editor.getBoundingClientRect().bottom - (viewport.getBoundingClientRect().bottom - padded);
    viewport.style.paddingBlockEnd = over > 0 ? `${Math.ceil(over)}px` : "";
  }
  let cancelReserve: (() => void) | null = null;
  const grown = new ResizeObserver(([entry]) => {
    cancelReserve?.();
    // 下一帧再改:当场改视口尺寸会让祖先的尺寸观察落空。
    cancelReserve = frame(() => reserve((entry as ResizeObserverEntry).target));
  });

  /** 超出单元格的单行文本浮起:相对文字左移 9px,最宽 400,不越过右固定列。 */
  function raise(field: HTMLTextAreaElement): void {
    const editor = field.closest<HTMLElement>("[data-part='editor']");
    const cell = field.closest<HTMLElement>("td");
    if (!editor || !cell || field.rows !== 1) return;
    const style = getComputedStyle(cell);
    // 树的首列文字前面还有 chevron 槽和间距。
    const slot = cell.querySelector<HTMLElement>(':scope > [data-part="tree"] > [data-part="expander-slot"]');
    const lead = slot ? slot.offsetWidth + (parseFloat(getComputedStyle(slot.parentElement as Element).columnGap) || 0) : 0;
    const start = parseFloat(style.paddingInlineStart) + lead;
    const inner = cell.clientWidth - start - parseFloat(style.paddingInlineEnd);
    const width = textWidth(field);
    if (width <= inner) {
      lower(field);
      return;
    }
    editor.setAttribute("data-raised", "");
    root.setAttribute("data-editing-raised", "");
    const view = viewport.getBoundingClientRect();
    const box = cell.getBoundingClientRect();
    const pinned = parseFloat(root.style.getPropertyValue("--zx-pin-end")) || 0;
    // 8px 内边距加 1px 边线,第一行文字留在原处。
    const offset = start - 9;
    editor.style.insetInlineStart = `${offset}px`;
    const room = rtl() ? box.right - offset - view.left - pinned : view.right - pinned - box.left - offset;
    const limit = Math.min(400, room - 4);
    editor.style.width = `${Math.max(inner + 18, Math.min(limit, Math.ceil(width) + 22))}px`;
    editor.style.minHeight = `${cell.offsetHeight}px`;
    grown.observe(editor);
  }

  function lower(field: Element): void {
    const editor = field.closest<HTMLElement>("[data-part='editor']");
    if (!editor?.hasAttribute("data-raised")) return;
    grown.disconnect();
    cancelReserve?.();
    editor.removeAttribute("data-raised");
    editor.style.width = editor.style.minHeight = editor.style.insetInlineStart = "";
    root.removeAttribute("data-editing-raised");
    viewport.style.paddingBlockEnd = "";
    // 浏览器为了露出光标滚过的话放回去,不竖向滚的视口自己滚不回来。
    if (!options.fill) viewport.scrollTop = 0;
  }

  /** 编辑前把整格横向滚进可视区,避开还能滚一侧的渐隐带。 */
  function revealCell(cell: HTMLElement): void {
    if (cell.hasAttribute("data-pinned")) return;
    const view = viewport.getBoundingClientRect();
    const box = cell.getBoundingClientRect();
    const variable = (name: string) => parseFloat(root.style.getPropertyValue(name)) || 0;
    const reversed = rtl();
    const fadeLeft = root.hasAttribute(reversed ? "data-fade-end" : "data-fade-start") ? 48 : 0;
    const fadeRight = root.hasAttribute(reversed ? "data-fade-start" : "data-fade-end") ? 48 : 0;
    const left = view.left + variable(reversed ? "--zx-pin-end" : "--zx-pin-start") + fadeLeft;
    const right = view.right - variable(reversed ? "--zx-pin-start" : "--zx-pin-end") - fadeRight;
    if (box.left < left) viewport.scrollLeft += box.left - left;
    else if (box.right > right) viewport.scrollLeft += Math.min(box.right - right, box.left - left);
  }

  const editorOf = (target: EventTarget | null) => (target as Element | null)?.closest?.<HTMLElement>("[data-part='editor']");

  root.addEventListener(
    "focusin",
    (event) => {
      const editor = editorOf(event.target);
      const cell = editor?.closest("td");
      if (!cell) return;
      revealCell(cell);
      if (event.target instanceof HTMLTextAreaElement) raise(event.target);
    },
    listen,
  );
  root.addEventListener(
    "input",
    (event) => {
      if (event.target instanceof HTMLTextAreaElement && editorOf(event.target)) raise(event.target);
    },
    listen,
  );
  root.addEventListener("focusout", (event) => lower(event.target as Element), listen);
  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as HTMLElement;
      const cell = target.closest<HTMLElement>("td[data-editable]");
      if (!cell || target.closest("a, button, input, textarea")) return;
      // 先找输入框:标签单元格里,第一个按钮是标签的删除按钮。
      const control =
        cell.querySelector<HTMLElement>("[data-part='editor'] :is(textarea, input)") ??
        cell.querySelector<HTMLElement>("[data-part='editor'] button");
      if (!control) return;
      control.focus();
      if (control instanceof HTMLTextAreaElement) control.setSelectionRange(control.value.length, control.value.length);
      else control.click();
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      const target = event.target as HTMLElement;
      const editor = editorOf(target);
      if (!editor) return;
      // 链接单元格:F2 从链接进入编辑。
      if (event.key === "F2") {
        const field = target.closest("[data-part='link']") && editor.querySelector("textarea");
        if (field) {
          event.preventDefault();
          field.focus();
        }
        return;
      }
      // 弹层开着时第一下 Escape 归弹层。
      if (target.getAttribute("aria-expanded") === "true") return;
      const finish = event.key === "Escape" || (event.key === "Enter" && target instanceof HTMLTextAreaElement && !event.shiftKey);
      if (!finish) return;
      event.preventDefault();
      event.stopPropagation();
      const row = rowOf(target);
      if (row && options.focusable) focusRow(row);
      else target.blur();
    },
    { capture: true, signal: events.signal },
  );

  /* ── 骨架换成数据 ── */

  /** 骨架出现的时刻,不在加载时是 0。 */
  let skeletonSince = 0;

  const duration = (name: string) => parseFloat(getComputedStyle(root).getPropertyValue(name)) || 0;

  /** 新单元格上盖一份立即可见的骨架再淡出,内容在下面淡入,交接时没有空白格。 */
  function uncover(opacity: number): void {
    const owner = tableRoot();
    owner.querySelector(':scope > [data-part="uncover"]')?.remove();
    const layer = document.createElement("div");
    layer.dataset.part = "uncover";
    layer.setAttribute("aria-hidden", "true");
    layer.style.opacity = String(opacity);
    rows().forEach((row, line) => {
      [...row.children].forEach((child, index) => {
        const cell = child as HTMLElement;
        const helper = cell.dataset.helper;
        const rect = helper && helper !== "select" ? null : offsetRect(cell, owner);
        if (!rect) return;
        const style = getComputedStyle(cell);
        const left = parseFloat(style.paddingLeft);
        const box = document.createElement("span");
        box.style.left = `${rect.x + left}px`;
        box.style.top = `${rect.y + parseFloat(style.paddingTop)}px`;
        box.style.width = `${rect.width - left - parseFloat(style.paddingRight)}px`;
        const bar = document.createElement("span");
        bar.dataset.part = "skeleton";
        if (helper) bar.setAttribute("data-box", "");
        else bar.style.inlineSize = `${dataTableSkeletonWidth(line, index)}%`;
        box.append(bar);
        layer.append(box);
      });
    });
    layer.addEventListener("animationend", (event) => event.target === layer && layer.remove());
    owner.append(layer);
  }

  function handOver(): void {
    if (table().querySelector('tbody [data-part="skeleton"]')) {
      skeletonSince ||= performance.now();
      return;
    }
    if (!skeletonSince) return;
    // 骨架先等一个进场延迟才淡入:还没露面就加载完的不盖。
    const shown = performance.now() - skeletonSince - duration("--zx-exit-slow");
    skeletonSince = 0;
    if (shown > 0) uncover(Math.min(1, shown / (duration("--zx-enter-slow") || 1)));
  }

  // 行换了或列换了:重设 tab stop 与固定偏移。
  const changed = new MutationObserver(() => {
    rove();
    handOver();
  });
  changed.observe(table(), { childList: true, subtree: true });
  handOver();

  let measureKey = options.measureKey;
  let flipKey = options.flipKey;
  rove();
  measure();
  remember();
  void document.fonts?.ready.then(() => {
    if (!events.signal.aborted) measure();
  });

  return {
    update(next) {
      const previous = options;
      options = next;
      columnsReorder.update(reorderOptions());
      rove();
      const flipping = next.flipKey !== flipKey;
      flipKey = next.flipKey;
      if (next.measureKey !== measureKey) {
        measureKey = next.measureKey;
        measure();
      } else if (next.sizing !== previous.sizing) {
        apply();
      } else {
        pin();
        scrolled();
      }
      if (flipping) flip();
      // 动画进行中记的仍是布局位置:offset 不受 transform 影响。
      remember();
    },
    destroy() {
      events.abort();
      abortDrag?.();
      cancelStep?.();
      resized.disconnect();
      tinted.disconnect();
      changed.disconnect();
      grown.disconnect();
      cancelReserve?.();
      columnsReorder.destroy();
      if (lastUsed === root) lastUsed = null;
    },
  };
}

/** 请求表格把高亮和键盘位置移到某一行(键盘移动行之后)。 */
export function followRow(root: HTMLElement, rowId: string): void {
  const row = root.querySelector<HTMLElement>(`tr[data-row-id="${CSS.escape(rowId)}"]`);
  row?.focus({ preventScroll: true, focusVisible: true } as FocusOptions);
  row?.dispatchEvent(new Event(TABLE_HIGHLIGHT_EVENT, { bubbles: true }));
}

/* ── 选择栏 ── */

export interface SelectionBarOptions {
  anchor: () => HTMLElement | null;
  /** 表格进出视口。 */
  onVisibleChange: (visible: boolean) => void;
  count: number;
}

/**
 * 固定定位的选择栏:水平居中于表格可见框,底边距窗口底 20px;表格底边进入视口后贴着它。
 * 滚动、尺寸变化和上方内容推动表格时直接改节点。数量变化时只有变了的位滚动。
 */
export function selectionBarBehavior(bar: HTMLElement, initial: SelectionBarOptions): Behavior<SelectionBarOptions> {
  let options = initial;
  let visible: boolean | null = null;
  let digits = "";

  function place(): void {
    const anchor = options.anchor();
    if (!anchor) return;
    const rect = anchor.getBoundingClientRect();
    const next = rect.bottom > 0 && rect.top < window.innerHeight - 64;
    if (next !== visible) {
      visible = next;
      options.onVisibleChange(next);
    }
    if (!next) return;
    const left = Math.max(0, rect.left);
    const right = Math.min(window.innerWidth, rect.right);
    bar.style.left = `${(left + right) / 2}px`;
    bar.style.bottom = `${window.innerHeight - Math.min(window.innerHeight - 20, rect.bottom - 20)}px`;
    let z = 0;
    for (let node: HTMLElement | null = anchor; node; node = node.parentElement) {
      z = Math.max(z, Number(getComputedStyle(node).zIndex) || 0);
    }
    bar.style.zIndex = z > 30 ? String(z + 1) : "";
  }

  function roll(): void {
    const next = String(options.count);
    if (next === digits) return;
    const elements = bar.querySelectorAll<HTMLElement>('[data-part="digit"]');
    const up = Number(next) > Number(digits);
    if (digits && !reducedMotion()) {
      elements.forEach((element, index) => {
        // 按从个位起的位置对应。
        const power = elements.length - 1 - index;
        if (next[next.length - 1 - power] === digits[digits.length - 1 - power]) return;
        animate(element, { y: 0, opacity: 1, blur: 0 }, "moderate", {
          from: { y: (up ? 1 : -1) * element.offsetHeight * 0.5, opacity: 0, blur: 2 },
        });
      });
    }
    digits = next;
  }

  const anchor = options.anchor();
  const stop = anchor ? autoUpdate(anchor, bar, place) : undefined;
  roll();

  return {
    update(next) {
      options = next;
      place();
      roll();
    },
    destroy() {
      stop?.();
    },
  };
}

/* ── 搜索框的横向展开 ── */

export interface SearchFieldOptions {
  open: boolean;
  /** 展开宽度(px)。 */
  width: number;
  /** `Esc`:清空并收起。 */
  onDismiss: () => void;
  /** `↓` 要进入的第一行。 */
  firstRow: () => HTMLElement | null | undefined;
}

export function searchFieldBehavior(field: HTMLElement, initial: SearchFieldOptions): Behavior<SearchFieldOptions> {
  let options = initial;
  const closed = () => parseFloat(getComputedStyle(field).blockSize) || 36;
  // 父级随内容收缩,量它只会量到收起时的自己;放不下由样式的 `max-inline-size` 压住。
  const target = () => (options.open ? options.width : closed());
  const events = new AbortController();
  field.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        options.onDismiss();
        return;
      }
      if (event.key !== "ArrowDown" || event.altKey || event.metaKey || event.ctrlKey || event.shiftKey) return;
      const row = options.firstRow();
      if (!row) return;
      event.preventDefault();
      row.focus({ focusVisible: true } as FocusOptions);
    },
    { signal: events.signal },
  );
  animate(field, { width: target() }, "instant");
  return {
    update(next) {
      const toggled = next.open !== options.open;
      options = next;
      animate(field, { width: target() }, toggled ? "moderate" : "instant");
    },
    destroy() {
      events.abort();
    },
  };
}

/* ── 视图标签改名 ── */

export interface ViewRenameOptions {
  /** 正在改名的视图。 */
  id: string | null;
}

/**
 * 改名框(`data-part="rename"`)与删除按钮叠在标签文字上:量出文字的位置写进
 * `--zx-dt-rename-*`。标签随草稿变宽,所以每次 `update` 重新量。
 */
export function viewRenameBehavior(root: HTMLElement, initial: ViewRenameOptions): Behavior<ViewRenameOptions> {
  function place({ id }: ViewRenameOptions): void {
    if (id === null) return;
    const label = root.querySelector(`[data-reorder-id="${CSS.escape(id)}"] [data-part="label"]`);
    if (!label) return;
    const rect = label.getBoundingClientRect();
    const base = root.getBoundingClientRect();
    root.style.setProperty("--zx-dt-rename-x", `${rect.left - base.left + root.scrollLeft}px`);
    root.style.setProperty("--zx-dt-rename-y", `${rect.top - base.top}px`);
    root.style.setProperty("--zx-dt-rename-w", `${rect.width}px`);
    root.style.setProperty("--zx-dt-rename-h", `${rect.height}px`);
  }
  place(initial);
  return { update: place, destroy() {} };
}
