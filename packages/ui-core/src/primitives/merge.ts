/**
 * 相邻选中行合并成一整块底色。框架在容器里渲染一个空的
 * `<div data-part="merge-layer" aria-hidden="true">`(放在高亮与项之前),
 * 色块由本行为在里面创建和删除;选中项带 `data-selected`。
 *
 * 中间一行选中后两段合并:上下两半向该行中线靠拢、内角拉直,到位后换成一整块。
 * 取消中间一行则反过来从中线分开。新出现的块淡入(首次除外);
 * 行集合变了(过滤)则所有块当帧到位,不做任何动画。
 */
import type { Behavior } from "../behavior";
import { spring } from "../tokens";
import { animate, current, frame, stop, type Tier } from "../motion";
import { isSelected, layoutAttributes, offsetRect, part, queryItems, sameRect, type Rect } from "./dom";

export interface MergeOptions {
  /** 项的选择器,默认 `[data-zx-item]`。 */
  items?: string;
  /** 色块容器,默认 `:scope > [data-part="merge-layer"]`。 */
  layer?: HTMLElement | null;
  /** 默认:带 `data-selected`。 */
  isSelected?: (item: HTMLElement) => boolean;
  /** 拖选时用:边缘走 `fast`,并且内角不延后,免得落后指针一行。 */
  fast?: boolean;
  /** `false` 时新出现的独立色块直接显示,不淡入。默认淡入。 */
  fadeIn?: boolean;
}

export interface MergeHandle extends Behavior<MergeOptions> {
  remeasure(): void;
}

interface Run {
  id: number;
  /** 在项列表里的首末下标。 */
  start: number;
  end: number;
  items: HTMLElement[];
}

interface Block {
  node: HTMLElement;
  target: Rect | undefined;
}

/** 进行中的合并:`ghost` 是被吸收那段的下半块,`gap` 是让两段接上的行。 */
interface Merge {
  ghost: Block;
  gap: HTMLElement;
}

const MARKER = "data-zx-merge";
// 合并时内角比边缘晚一拍拉直。
const cornerDelay = spring.fast.duration;

export function behavior(root: HTMLElement, initial: MergeOptions = {}): MergeHandle {
  let options = initial;
  let layer = options.layer ?? part(root, "merge-layer");
  let runs: Run[] = [];
  let rows: HTMLElement[] = [];
  let measured = false;
  let nextId = 0;
  let retries = 3;
  let cancelFrame: (() => void) | null = null;
  const ids = new WeakMap<HTMLElement, number>();
  const blocks = new Map<number, Block>();
  const merges = new Map<number, Merge>();
  /** 取消选中后还在淡出的块。 */
  const fading = new Set<Block>();
  const observed = new Set<HTMLElement>();

  function schedule(): void {
    cancelFrame ??= frame(run);
  }

  function invalidate(): void {
    retries = 3;
    schedule();
  }

  const resize = new ResizeObserver(invalidate);
  const mutations = new MutationObserver(invalidate);

  function createBlock(): Block {
    const node = document.createElement("div");
    node.className = "zx-merge-block";
    layer?.append(node);
    return { node, target: undefined };
  }

  function removeBlock(block: Block): void {
    stop(block.node);
    block.node.remove();
  }

  function place(block: Block, rect: Rect, top: number, bottom: number): void {
    block.target = rect;
    animate(block.node, { x: rect.x, y: rect.y, width: rect.width, height: rect.height, cornerTop: top, cornerBottom: bottom }, "instant");
  }

  /** `onComplete` 挂在内角上:它最后到位。 */
  function move(block: Block, rect: Rect, top: number, bottom: number, delay: number, onComplete?: () => void): void {
    const tier: Tier = options.fast ? "fast" : "moderate";
    block.target = rect;
    animate(block.node, { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, tier);
    animate(
      block.node,
      { cornerTop: top, cornerBottom: bottom },
      tier,
      { delay: options.fast ? 0 : delay, ...(onComplete && { onComplete }) },
    );
  }

  function group(items: HTMLElement[]): Run[] {
    const selected = options.isSelected ?? isSelected;
    const next: Run[] = [];
    let open: Run | undefined;
    items.forEach((item, index) => {
      if (!selected(item)) {
        open = undefined;
        return;
      }
      if (!open) next.push((open = { id: 0, start: index, end: index, items: [] }));
      open.end = index;
      open.items.push(item);
    });
    // 一段沿用它第一个旧行的 id;被靠前的段占用了就换新的(分开后上段保留)。
    const used = new Set<number>();
    for (const span of next) {
      for (const item of span.items) {
        const id = ids.get(item);
        if (id !== undefined && !used.has(id)) {
          span.id = id;
          break;
        }
      }
      if (!span.id) span.id = ++nextId;
      used.add(span.id);
      for (const item of span.items) ids.set(item, span.id);
    }
    return next;
  }

  /** `outer` 里恰好含两段且只隔一行时返回它们与中间那行的下标。 */
  function bridge(outer: { start: number; end: number }, inner: Run[]) {
    const inside = inner.filter((span) => span.start >= outer.start && span.end <= outer.end);
    const [upper, lower] = inside;
    if (inside.length !== 2 || !upper || !lower || lower.start !== upper.end + 2) return null;
    return { upper, lower, gap: upper.end + 1 };
  }

  function run(): void {
    cancelFrame = null;
    if (!layer) return;
    const all = queryItems(root, options.items ?? "[data-zx-item]", MARKER);
    // 被过滤掉(没有盒子)的行不参与分段。
    const items: HTMLElement[] = [];
    const rects: Rect[] = [];
    for (const item of all) {
      const rect = offsetRect(item, root);
      if (!rect) continue;
      items.push(item);
      rects.push(rect);
      if (observed.has(item)) continue;
      observed.add(item);
      resize.observe(item);
    }
    if (all.length > 0 && items.length === 0) {
      if (retries-- > 1) schedule();
      return;
    }

    const spanRect = (start: number, end: number): Rect => {
      const first = rects[start] as Rect;
      const last = rects[end] as Rect;
      return {
        x: Math.min(first.x, last.x),
        y: first.y,
        width: Math.max(first.width, last.width),
        height: last.y + last.height - first.y,
      };
    };

    const first = !measured;
    const refiltered = !first && (items.length !== rows.length || items.some((item, index) => item !== rows[index]));
    measured = true;
    rows = items;
    if (refiltered) {
      for (const merge of merges.values()) removeBlock(merge.ghost);
      merges.clear();
      for (const block of fading) removeBlock(block);
      fading.clear();
    }

    // 上一轮的段换算到当前下标,用来认出合并与分开;过滤时不认。
    const previous = (refiltered ? [] : runs)
      .map((old) => {
        const present = old.items.map((item) => items.indexOf(item)).filter((index) => index >= 0);
        return { ...old, start: present[0] ?? -1, end: present[present.length - 1] ?? -1 };
      })
      .filter((old) => old.start >= 0);
    const next = group(items);
    runs = next;

    // 失效的合并:中间行又被取消时,留下的下半块正好给分出来的下段接着用。
    const spare = new Map<HTMLElement, Block>();
    for (const [survivor, merge] of merges) {
      const index = items.indexOf(merge.gap);
      if (next.some((span) => span.id === survivor && index > span.start && index < span.end)) continue;
      merges.delete(survivor);
      spare.set(merge.gap, merge.ghost);
    }

    // 合并:两段旧的落进一段新的。
    for (const span of next) {
      const found = bridge(span, previous);
      if (!found || (span.id !== found.upper.id && span.id !== found.lower.id)) continue;
      const otherId = span.id === found.upper.id ? found.lower.id : found.upper.id;
      const ghost = blocks.get(otherId);
      const gap = items[found.gap];
      if (!ghost || !gap) continue;
      blocks.delete(otherId);
      merges.set(span.id, { ghost, gap });
    }

    // 分开:一段旧的裂成两段新的,先在接缝处摆成两半,再各自走向自己的位置。
    for (const old of previous) {
      const found = bridge(old, next);
      if (!found) continue;
      const gap = items[found.gap] as HTMLElement;
      const upper = blocks.get(found.upper.id);
      if (!upper || blocks.has(found.lower.id)) continue;
      const adopted = spare.get(gap);
      if (adopted) {
        spare.delete(gap);
        blocks.set(found.lower.id, adopted);
        continue;
      }
      const whole = spanRect(found.upper.start, found.lower.end);
      const gapRect = rects[found.gap] as Rect;
      const middle = gapRect.y + gapRect.height / 2;
      const lower = createBlock();
      blocks.set(found.lower.id, lower);
      place(upper, { ...whole, height: middle - whole.y }, 1, 0);
      place(lower, { ...whole, y: middle, height: whole.y + whole.height - middle }, 0, 1);
    }
    for (const block of spare.values()) removeBlock(block);

    for (const span of next) {
      const rect = spanRect(span.start, span.end);
      let block = blocks.get(span.id);
      const merge = merges.get(span.id);
      if (!block) {
        block = createBlock();
        blocks.set(span.id, block);
        place(block, rect, 1, 1);
        if (!first && !refiltered && options.fadeIn !== false) {
          animate(block.node, { opacity: 1 }, "fast", { from: { opacity: 0 } });
        }
        continue;
      }
      if (refiltered) {
        place(block, rect, 1, 1);
        animate(block.node, { opacity: 1 }, "instant");
        continue;
      }
      if (merge) {
        const gapRect = rects[items.indexOf(merge.gap)] as Rect;
        const middle = gapRect.y + gapRect.height / 2;
        const bottom = rect.y + rect.height;
        const survivor = block;
        move(survivor, { ...rect, height: middle - rect.y }, 1, 0, cornerDelay, () => {
          merges.delete(span.id);
          removeBlock(merge.ghost);
          // 两半已经拼出整块,换成一块时画面不动。
          place(survivor, rect, 1, 1);
        });
        move(merge.ghost, { ...rect, y: middle, height: bottom - middle }, 0, 1, cornerDelay);
        continue;
      }
      // 停着不动时的布局变化直接到位;选中范围变了或仍在动画中走弹簧。
      if (sameRect(block.target, rect) && current(block.node, "cornerBottom") === 1) continue;
      const old = previous.find((candidate) => candidate.id === span.id);
      const reshaped = !old || old.items.length !== span.items.length || old.items[0] !== span.items[0];
      const moving = current(block.node, "height") !== block.target?.height || current(block.node, "y") !== block.target?.y;
      if (reshaped || moving) move(block, rect, 1, 1, 0);
      else place(block, rect, 1, 1);
    }

    const live = new Set(next.map((span) => span.id));
    for (const [id, block] of blocks) {
      if (live.has(id)) continue;
      blocks.delete(id);
      if (refiltered) {
        removeBlock(block);
        continue;
      }
      fading.add(block);
      animate(block.node, { opacity: 0 }, { exit: "moderate" }, {
        onComplete: () => {
          fading.delete(block);
          block.node.remove();
        },
      });
    }
  }

  root.setAttribute(MARKER, "");
  resize.observe(root);
  mutations.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: layoutAttributes });
  schedule();

  return {
    remeasure: invalidate,
    update(next) {
      options = next;
      const nextLayer = next.layer ?? part(root, "merge-layer");
      if (nextLayer !== layer) {
        layer = nextLayer;
        for (const block of blocks.values()) layer?.append(block.node);
      }
      invalidate();
    },
    destroy() {
      resize.disconnect();
      mutations.disconnect();
      cancelFrame?.();
      for (const block of blocks.values()) removeBlock(block);
      for (const merge of merges.values()) removeBlock(merge.ghost);
      for (const block of fading) removeBlock(block);
      blocks.clear();
      merges.clear();
      fading.clear();
      root.removeAttribute(MARKER);
    },
  };
}
