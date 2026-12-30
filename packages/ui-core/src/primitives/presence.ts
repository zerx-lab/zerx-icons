/**
 * 弹层、对话框的进退场。框架在 `open` 变为 `false` 后继续保留节点,
 * 等 `onExitComplete` 再卸载;退场途中重新打开会从当前状态接着走。
 * 根元素带 `data-state="open|closed"`,退场期间是 `inert`(不挡住下面的点击)。
 */
import type { Behavior } from "../behavior";
import { animate, frame, now, reducedMotion, stop, type Tier, type Values } from "../motion";

export type Side = "top" | "right" | "bottom" | "left";

/**
 * - `popup`:菜单、下拉、气泡。`fast`;上下方向滑 4px 并从 `scaleY` 0.96 展开。
 * - `tooltip`:`fast`;从触发点方向滑 4px。
 * - `dialog`:`slow`;从 0.97 放大。
 * - `fade`:只淡入淡出(遮罩等),`fast`。
 */
export type PresenceKind = "popup" | "tooltip" | "dialog" | "fade";

export interface PresenceOptions {
  open: boolean;
  /** 默认 `fade`。 */
  kind?: PresenceKind;
  /** 覆盖 `kind` 的档位。 */
  tier?: Tier;
  /** 默认读最近祖先(或自身)的 `data-side`,即 `position` 实际放置的方向。 */
  side?: Side;
  /** `popup`/`tooltip` 的位移,默认 4。 */
  distance?: 4 | 8 | 16;
  /** 挂载时已经打开是否播进场,默认 `true`。 */
  appear?: boolean;
  onEnterComplete?: () => void;
  onExitComplete?: () => void;
}

const tiers: Record<PresenceKind, Tier> = { popup: "fast", tooltip: "fast", dialog: "slow", fade: "fast" };
const identity: Values = { opacity: 1, x: 0, y: 0, scale: 1, scaleY: 1 };

export function behavior(root: HTMLElement, initial: PresenceOptions): Behavior<PresenceOptions> {
  let options = initial;
  let open = initial.open;
  let cancelFrame: (() => void) | null = null;

  /** 关闭状态的样子:进场的起点,退场的终点。 */
  function hidden(): Values {
    const kind = options.kind ?? "fade";
    const values: Values = { opacity: 0 };
    if (reducedMotion()) return values;
    if (kind === "dialog") values.scale = 0.97;
    if (kind !== "popup" && kind !== "tooltip") return values;
    const side = options.side ?? root.closest("[data-side]")?.getAttribute("data-side");
    const distance = options.distance ?? 4;
    if (side === "bottom") values.y = -distance;
    else if (side === "top") values.y = distance;
    // 左右弹出的菜单只做纵向缩放,横向位移只给 tooltip。
    else if (side === "right" && kind === "tooltip") values.x = -distance;
    else if (side === "left" && kind === "tooltip") values.x = distance;
    if (kind === "popup") values.scaleY = 0.96;
    return values;
  }

  /** `elapsed`:等测量时已经过去的秒数,算进动画里。 */
  function enter(elapsed = 0): void {
    const { onEnterComplete } = options;
    animate(root, identity, options.tier ?? tiers[options.kind ?? "fade"], {
      delay: -elapsed,
      ...(onEnterComplete && { onComplete: () => options.onEnterComplete?.() }),
    });
  }

  function exit(): void {
    animate(root, hidden(), { exit: options.tier ?? tiers[options.kind ?? "fade"] }, {
      onComplete: () => options.onExitComplete?.(),
    });
  }

  function mark(): void {
    root.setAttribute("data-state", open ? "open" : "closed");
    root.inert = !open;
  }

  if (options.kind === "popup" || options.kind === "tooltip") {
    root.style.transformOrigin = "var(--zx-transform-origin, center)";
  }
  mark();
  if (!open) {
    animate(root, hidden(), "instant");
    cancelFrame = frame(() => options.onExitComplete?.());
  } else if (options.appear === false) {
    animate(root, identity, "instant");
  } else {
    animate(root, hidden(), "instant");
    // 等一帧再动:`position` 的实际方向(翻转后)这时才写到 `data-side` 上。
    // `dialog`、`fade` 不用定位,时间从挂载算起;最多补一帧,挂载卡顿时不跳过进场。
    const positioned = options.kind === "popup" || options.kind === "tooltip";
    const mounted = now();
    cancelFrame = frame(() => {
      animate(root, hidden(), "instant");
      enter(positioned ? 0 : Math.min(now() - mounted, 1 / 60));
    });
  }

  return {
    update(next) {
      options = next;
      if (next.open === open) return;
      open = next.open;
      cancelFrame?.();
      cancelFrame = null;
      mark();
      if (open) enter();
      else exit();
    },
    destroy() {
      cancelFrame?.();
      stop(root);
    },
  };
}
