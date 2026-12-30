/**
 * 浮层定位(`@floating-ui/dom`)。`root` 是定位用的外层元素,进退场动画放在它里面的元素上。
 * 写到 `root` 上:`data-side`、`data-align`(翻转后的实际值),
 * `--zx-anchor-width`、`--zx-anchor-height`、`--zx-available-width`、`--zx-available-height`、
 * `--zx-transform-origin`。第一次放好之前 `visibility: hidden`。
 */
import {
  autoUpdate,
  computePosition,
  flip,
  offset,
  shift,
  size,
  type Placement,
  type VirtualElement,
} from "@floating-ui/dom";
import type { Behavior } from "../behavior";
import type { Side } from "./presence";

export type { VirtualElement } from "@floating-ui/dom";

export type Align = "start" | "center" | "end";

export interface PositionOptions {
  /** 参照元素,右键菜单可以给一个只有 `getBoundingClientRect` 的虚拟元素。 */
  anchor: () => Element | VirtualElement | null | undefined;
  /** 默认 `bottom`;放不下时翻到对面。 */
  side?: Side;
  /** 默认 `center`。 */
  align?: Align;
  /** 与参照元素的间距,默认 4。 */
  offset?: number;
  /** 沿对齐边的偏移。 */
  alignOffset?: number;
  /** 离视口边缘至少多远,默认 8。 */
  padding?: number;
  /** 翻转、平移和可用尺寸以它为界;默认是裁剪祖先。 */
  boundary?: () => Element | null;
  /** `true`:与参照元素同宽;`"min"`:至少同宽。 */
  matchWidth?: boolean | "min";
  /** 放不下时翻转、平移,默认 `true`。 */
  avoidCollisions?: boolean | undefined;
  /** 默认 `fixed`。 */
  strategy?: "fixed" | "absolute";
  onPlace?: (side: Side, align: Align) => void;
}

const opposite: Record<Side, Side> = { top: "bottom", right: "left", bottom: "top", left: "right" };

export function behavior(root: HTMLElement, initial: PositionOptions): Behavior<PositionOptions> {
  let options = initial;
  let anchor: Element | VirtualElement | null = null;
  let stopAuto: (() => void) | null = null;
  let generation = 0;

  async function place(): Promise<void> {
    if (!anchor) return;
    const run = ++generation;
    const side = options.side ?? "bottom";
    const align = options.align ?? "center";
    const padding = options.padding ?? 8;
    const boundary = options.boundary?.();
    const detect = { padding, ...(boundary && { boundary }) };
    const matchWidth = options.matchWidth;
    const placement = (align === "center" ? side : `${side}-${align}`) as Placement;
    const result = await computePosition(anchor, root, {
      placement,
      strategy: options.strategy ?? "fixed",
      middleware: [
        offset({
          mainAxis: options.offset ?? 4,
          ...(align === "center"
            ? { crossAxis: options.alignOffset ?? 0 }
            : { alignmentAxis: options.alignOffset ?? 0 }),
        }),
        ...(options.avoidCollisions === false ? [] : [flip(detect), shift(detect)]),
        size({
          ...detect,
          apply({ rects, availableWidth, availableHeight }) {
            const { style } = root;
            style.setProperty("--zx-anchor-width", `${rects.reference.width}px`);
            style.setProperty("--zx-anchor-height", `${rects.reference.height}px`);
            style.setProperty("--zx-available-width", `${Math.floor(availableWidth)}px`);
            style.setProperty("--zx-available-height", `${Math.floor(availableHeight)}px`);
            if (matchWidth === "min") style.minWidth = `${rects.reference.width}px`;
            else if (matchWidth) style.width = `${rects.reference.width}px`;
          },
        }),
      ],
    });
    // 期间又触发了一次,或已经销毁。
    if (run !== generation) return;
    const [placedSide, placedAlign = "center"] = result.placement.split("-") as [Side, Align?];
    const ratio = window.devicePixelRatio || 1;
    const { style } = root;
    style.left = `${Math.round(result.x * ratio) / ratio}px`;
    style.top = `${Math.round(result.y * ratio) / ratio}px`;
    style.visibility = "";
    style.setProperty("--zx-transform-origin", opposite[placedSide]);
    root.setAttribute("data-side", placedSide);
    root.setAttribute("data-align", placedAlign);
    options.onPlace?.(placedSide, placedAlign);
  }

  function connect(): void {
    stopAuto?.();
    stopAuto = null;
    generation++;
    anchor = options.anchor() ?? null;
    if (anchor) stopAuto = autoUpdate(anchor, root, () => void place());
  }

  root.style.position = options.strategy ?? "fixed";
  root.style.top = "0";
  root.style.left = "0";
  root.style.visibility = "hidden";
  root.setAttribute("data-side", options.side ?? "bottom");
  root.setAttribute("data-align", options.align ?? "center");
  connect();

  return {
    update(next) {
      options = next;
      root.style.position = next.strategy ?? "fixed";
      if ((next.anchor() ?? null) !== anchor) connect();
      else void place();
    },
    destroy() {
      generation++;
      stopAuto?.();
    },
  };
}
