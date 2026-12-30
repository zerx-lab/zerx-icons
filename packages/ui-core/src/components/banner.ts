/**
 * Banner 与 Confirmation 的框架无关部分。样式在 `styles/banner.css`,手感记录在
 * `components/banner/craft.md`。
 *
 * 状态:框架持有 `shown = open ?? inner`(`defaultOpen` 默认 `true`)。关闭后节点保留到
 * `onExitComplete`:`mounted = shown || held`(`shown` 为真时置 `held`,`onExitComplete` 里清掉)。
 * `appear`:本组件出现过 `shown === false` 就置真,之后挂上的节点播进场;首次渲染就打开的不播。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * 仅 mounted 时渲染
 * <div {...bannerAttrs(options)}>                                   ← bannerBehavior
 *   <div data-part="track">
 *     <div data-part="motion">
 *       <div {...bannerSurfaceAttrs({ status, role, described })}>
 *         <span data-part="icon" aria-hidden="true">图标</span>
 *         {children}
 *         dismissible:
 *           <button {...bannerDismissAttrs(dismissLabel)}>glyphs.close</button>
 *             onClick → onDismiss,再把 shown 置 false
 *       </div>
 *     </div>
 *   </div>
 * </div>
 *
 * 图标:传了 `icon` 用它;否则 status 为 default 时画 glyphs.info,其余画
 *   <svg viewBox="0 0 24 24" aria-hidden="true">
 *     <path data-part="shape" data-stroked={bannerGlyphs[status].stroked ? "" : 不写} d={shape}>
 *     逐条:<path data-part="mark" d>
 *   </svg>
 *
 * BannerTitle        <div data-part="title">
 * BannerDescription  <div data-part="description">      它挂着时 described = true
 * BannerActions      <div data-part="actions">
 * BannerAction       Button,size="compact",variant 默认 secondary
 *
 * Confirmation 是一个没有 `dismissible` 的 Banner,surface 用 confirmationAttrs(ids, described) 覆盖:
 *   图标
 *   <div data-part="title" id={ids.title}>{title}</div>
 *   description:  <div data-part="description" id={ids.description}>{description}</div>
 *   <div data-part="actions">
 *     state 为 requested:  BannerAction primary(approveLabel)、BannerAction ghost(denyLabel)
 *     否则:<div {...confirmationResultAttrs()}>                 ← confirmationResultBehavior
 *             glyphs.check 或 glyphs.close,<span>{结果文字}</span>
 *           </div>
 *   </div>
 *   <span {...confirmationAnnounceAttrs()}>{requested ? "" : 结果文字}</span>   始终渲染
 * ```
 *
 * 使用者传的类名和原生属性写在根(`zx-banner`)上,`role` 写在 surface 上。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, frame, isAnimating, reducedMotion, stop, type Timing } from "../motion";
import { spring, timings } from "../tokens";

export type BannerStatus = "default" | "info" | "success" | "warning" | "error";
export type BannerContrast = "low" | "high";
export type BannerVariant = "inline" | "fixed";
export type ConfirmationState = "requested" | "approved" | "denied";

export interface BannerMotion {
  appear: {
    /** 占位高度。 */
    row: Timing;
    /** 横幅本体(只用于 inline),`delay` 单位秒。 */
    banner: Timing & { delay?: number };
    fromScale: number;
  };
  dismiss: {
    row: Timing;
    /** 行收到这个比例时横幅已经看不见,最大按 0.99 处理。 */
    shrinkTo: number;
  };
}

export const bannerMotion: BannerMotion = {
  appear: {
    row: timings.bannerOpen,
    banner: { duration: spring.slow.duration, bounce: spring.slow.bounce, delay: spring.fast.duration },
    fromScale: 0.4,
  },
  dismiss: { row: timings.bannerClose, shrinkTo: 0.6 },
};

export interface BannerGlyph {
  shape: string;
  marks: readonly string[];
  /** 形状另用同色描 1.5 的圆角边(三角形)。 */
  stroked?: boolean;
}

const DISC = "M22.5 12a10.5 10.5 0 1 1-21 0 10.5 10.5 0 0 1 21 0z";

/** 四种状态自带的实心图形,不随图标库变化。 */
export const bannerGlyphs: Record<Exclude<BannerStatus, "default">, BannerGlyph> = {
  info: { shape: DISC, marks: ["M12 16.5v-5", "M12 7.5h.01"] },
  success: { shape: DISC, marks: ["M8.5 12.25L11 14.75l4.5-5"] },
  error: { shape: DISC, marks: ["M12 7.5v5", "M12 16.5h.01"] },
  warning: {
    shape: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z",
    marks: ["M12 9.5V13", "M12 17h.01"],
    stroked: true,
  },
};

export interface BannerOptions {
  /** 默认 `default`。 */
  status?: BannerStatus;
  /** 默认 `low`。 */
  contrast?: BannerContrast;
  /** 默认 `inline`。 */
  variant?: BannerVariant;
  /** 不传时跟随外层的 `data-zx-size`。 */
  size?: "default" | "compact";
}

export function bannerAttrs({ status = "default", contrast = "low", variant = "inline", size }: BannerOptions): Attrs {
  return {
    class: "zx-banner",
    "data-status": status,
    "data-contrast": contrast,
    "data-variant": variant,
    "data-zx-size": size,
  };
}

export function bannerSurfaceAttrs({
  status,
  role,
  described,
}: {
  status?: BannerStatus;
  role?: string;
  described?: boolean;
}): Attrs {
  return {
    "data-part": "surface",
    role: role ?? (status === "error" || status === "warning" ? "alert" : "status"),
    "data-described": flag(described),
  };
}

export function bannerDismissAttrs(label = "Dismiss"): Attrs {
  return { type: "button", "data-part": "dismiss", "aria-label": label };
}

/** Confirmation 是一个问题,不是要播报的状态。 */
export function confirmationAttrs(ids: { title: string; description: string }, described: boolean): Attrs {
  return {
    "data-part": "surface",
    role: "group",
    "aria-labelledby": ids.title,
    "aria-describedby": described ? ids.description : undefined,
    "data-described": flag(described),
  };
}

export function confirmationResultAttrs(): Attrs {
  return { "data-part": "result", "aria-hidden": "true" };
}

export function confirmationAnnounceAttrs(): Attrs {
  return { "data-part": "announce", role: "status" };
}

export interface BannerBehaviorOptions {
  open: boolean;
  /** 默认 `inline`。 */
  variant?: BannerVariant;
  /** 节点是在横幅关着之后才挂上的:播进场。 */
  appear?: boolean;
  /** 整体替换默认时序;动画开始时读取,中途改不重启。 */
  motion?: BannerMotion;
  onExitComplete?: () => void;
}

const FOCUSABLE = "a[href], button, input, select, textarea, summary, [tabindex], [contenteditable]";

/** 焦点在将要关闭的横幅里:交给文档中其后第一个可聚焦元素,没有则之前最后一个。 */
function moveFocusOut(root: HTMLElement): void {
  if (!root.contains(document.activeElement)) return;
  let before: HTMLElement | null = null;
  for (const element of document.querySelectorAll<HTMLElement>(FOCUSABLE)) {
    if (
      root.contains(element) ||
      element.tabIndex < 0 ||
      element.matches(":disabled") ||
      element.closest("[inert]") ||
      !element.checkVisibility({ visibilityProperty: true })
    )
      continue;
    if (root.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING) {
      element.focus({ preventScroll: true });
      return;
    }
    before = element;
  }
  before?.focus({ preventScroll: true });
}

/**
 * 两个进度驱动全部样式:行打开比例(根的 `rows`)与横幅显示度(motion 层的 `opacity`/`scale`)。
 * 依赖行的样式在同一帧里算出,不靠事件监听补写。
 */
export function bannerBehavior(
  root: HTMLElement,
  initial: BannerBehaviorOptions,
): Behavior<BannerBehaviorOptions> {
  let options = initial;
  let open = initial.open;
  const layer = root.querySelector<HTMLElement>(':scope > [data-part="track"] > [data-part="motion"]')!;
  /** 父级纵向 flex 的 `row-gap`,行收起时一起收掉。 */
  let gap = 0;
  let cancelFrame: (() => void) | null = null;
  /** inline 收起途中横幅跟着行走:起点与行到哪里时完全看不见。 */
  let leaving: { row: number; floor: number; opacity: number; scale: number } | null = null;

  function measureGap(): number {
    const parent = root.parentElement;
    if (!parent || parent.children.length < 2) return 0;
    const style = getComputedStyle(parent);
    if (!style.display.endsWith("flex") || !style.flexDirection.startsWith("column")) return 0;
    return parseFloat(style.rowGap) || 0;
  }

  function derive(): void {
    const row = current(root, "rows") ?? 1;
    if (leaving) {
      const span = leaving.row - leaving.floor;
      const shown = span > 0 ? Math.min(1, Math.max(0, (row - leaving.floor) / span)) : 0;
      // 缩放不超过正在收的行:可见高度等于行高,不会被裁。
      const scale = Math.min(leaving.scale, Math.max(row, leaving.floor));
      animate(layer, { opacity: leaving.opacity * shown, scale }, "instant");
    } else if (options.variant === "fixed" && !reducedMotion()) {
      // 通栏不缩放(两端会离开窗口边),随行滑下并淡入。
      animate(layer, { opacity: row }, "instant");
      layer.style.translate = row < 1 ? `0 ${(row - 1) * 100}%` : "";
    }
    root.style.marginBottom = gap && row < 1 ? `${(row - 1) * gap}px` : "";
    // 出现中的不抢下面内容的点击,消失中的不会被点第二次。
    layer.style.pointerEvents = (current(layer, "opacity") ?? 1) <= 0.5 ? "none" : "";
  }

  function follow(): void {
    cancelFrame = null;
    derive();
    if (isAnimating(root) || isAnimating(layer)) cancelFrame = frame(follow);
  }

  function run(): void {
    cancelFrame?.();
    follow();
  }

  function enter(): void {
    const { row, banner, fromScale } = (options.motion ?? bannerMotion).appear;
    leaving = null;
    layer.inert = false;
    // inline 进场不裁剪,回弹的过冲要露出来;通栏由样式一直裁剪。
    root.style.overflow = "";
    if (reducedMotion()) {
      layer.style.translate = "";
      animate(root, { rows: 1 }, "instant");
      animate(layer, { scale: 1 }, "instant");
      animate(layer, { opacity: 1 }, "fast");
    } else {
      animate(root, { rows: 1 }, row);
      if (options.variant !== "fixed") {
        const hidden = (current(layer, "opacity") ?? 1) <= 0;
        if (hidden) animate(layer, { scale: fromScale }, "instant");
        // 关到一半重新打开时从当前值继续,不再等。
        animate(layer, { opacity: 1, scale: 1 }, banner, hidden ? { delay: banner.delay } : undefined);
      }
    }
    run();
  }

  function leave(): void {
    const { row, shrinkTo } = (options.motion ?? bannerMotion).dismiss;
    moveFocusOut(root);
    layer.inert = true;
    root.style.overflow = "hidden";
    const done = () => options.onExitComplete?.();
    leaving = null;
    if (reducedMotion()) {
      animate(layer, { opacity: 0 }, { exit: "fast" }, {
        onComplete: () => {
          animate(root, { rows: 0 }, "instant");
          derive();
          done();
        },
      });
    } else {
      if (options.variant !== "fixed") {
        const from = current(root, "rows") ?? 1;
        const floor = Math.min(shrinkTo, 0.99);
        leaving = {
          row: from,
          floor: from > floor ? floor : 0,
          opacity: current(layer, "opacity") ?? 1,
          scale: current(layer, "scale") ?? 1,
        };
      }
      animate(root, { rows: 0 }, row, { onComplete: done });
    }
    run();
  }

  gap = measureGap();
  if (!open || options.appear) {
    animate(root, { rows: 0 }, "instant");
    animate(layer, { opacity: 0 }, "instant");
    // 在首帧之前写好,父级的 gap 才不跳。
    derive();
    if (open) enter();
    else layer.inert = true;
  }

  return {
    update(next) {
      options = next;
      if (next.open === open) return;
      open = next.open;
      gap = measureGap();
      if (open) enter();
      else leave();
    },
    destroy() {
      cancelFrame?.();
      stop(root);
      stop(layer);
    },
  };
}

/** 回答之后按钮当帧换成结果,结果淡入并从 0.96 放大。`appear` 为假时(挂载就已回答)直接显示。 */
export function confirmationResultBehavior(
  root: HTMLElement,
  { appear }: { appear: boolean },
): Behavior<{ appear: boolean }> {
  if (appear) animate(root, { opacity: 1, scale: 1 }, "fast", { from: { opacity: 0, scale: 0.96 } });
  return {
    update() {},
    destroy: () => stop(root),
  };
}
