/**
 * ThinkingSteps 的框架无关部分。样式在 `styles/thinking-steps.css`,手感记录在
 * `components/thinking-steps/craft.md`。
 *
 * 状态:框架持有读者手动开合的结果 `manual`(初值无),
 * `open = thinkingStepsOpen({ open, manual, running, defaultOpen })` 每次渲染重新求值。
 * 点标题:`manual = !open`,并回调 `onOpenChange`。
 *
 * ```
 * ThinkingSteps
 * <div {...thinkingStepsAttrs({ size })}>
 *
 * ThinkingStepsHeader(点击走原生 `onClick`)
 * <button {...thinkingStepsHeaderAttrs({ open, panelId })}>
 *   <span data-part="label">
 *     <span data-part="sizer" aria-hidden="true">{children}</span>     按 semibold 占宽
 *     <span data-part="title" [running: data-zx-shimmer=""]>{children}</span>
 *   </span>
 *   [<span data-part="meta">{meta}</span>]
 *   <svg data-part="chevron">glyphs.chevronRight</svg>
 * </button>
 *
 * ThinkingStepsContent / 二级面板(内容常驻挂载)
 * <div {...thinkingStepsPanelAttrs({ id })}>                ← thinkingStepsPanelBehavior
 *   <div data-part="collapse-content">
 *     <div data-part="content">{children}</div>
 *   </div>
 * </div>
 *
 * ThinkingStep(`status="pending"` 整个不渲染)
 * <div {...thinkingStepAttrs()}>                            ← thinkingStepBehavior
 *   <div data-part="collapse-content">
 *     <div {...thinkingStepBodyAttrs({ status })}>
 *       <span data-part="rail" aria-hidden="true">
 *         showIcon && icon:<span data-part="icon">{icon}</span> 否则 <span data-part="dot" />
 *         [!isLast: <span data-part="connector" />]
 *       </span>
 *       <div data-part="column">
 *         <div data-part="line">
 *           <span data-part="step-label" [active: data-zx-shimmer=""]>
 *             {label}
 *             或 <a data-part="link" href target="_blank" rel="noreferrer">{label}<span data-part="sr"> (opens in a new tab)</span></a>
 *             [active: "…"]
 *           </span>
 *           [<span data-part="meta">{meta}</span>]
 *         </div>
 *         [<div data-part="description">{description}</div>]
 *         {children}
 *       </div>
 *     </div>
 *   </div>
 * </div>
 *
 * ThinkingStepDetails(状态独立于根,默认收起)
 * <div data-part="details">
 *   <button {...thinkingStepsHeaderAttrs({ open, panelId })}>   标记同标题行,文字是 summary
 *   面板(同上),content 内:逐行 <div data-part="detail">,之后 {children}
 * </div>
 *
 * ThinkingStepSources:<div data-part="sources">
 * ThinkingStepSource:<span data-part="source">  ← primitives/layout 的 itemBehavior(thinkingStepSourceEnter(delay))
 *                       <Badge size="compact" color={color}>{children}</Badge>
 * ThinkingStepImage:<figure data-part="figure">  ← itemBehavior(thinkingStepImageEnter(delay))
 *                      <span data-part="frame"><img src={src} alt={alt} /></span>
 *                      [<figcaption data-part="caption">{caption}</figcaption>]
 * ```
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, frame, stop } from "../motion";
import * as collapse from "../primitives/collapse";
import { part } from "../primitives/dom";
import type { ItemOptions } from "../primitives/layout";

export type ThinkingStepsSize = "default" | "compact";

export type ThinkingStepStatus = "complete" | "active" | "pending" | "upcoming" | "error";

export interface ThinkingStepsOptions {
  open?: boolean | undefined;
  /** 默认 `true`。 */
  defaultOpen?: boolean | undefined;
  onOpenChange?: ((open: boolean) => void) | undefined;
  running?: boolean | undefined;
  size?: ThinkingStepsSize | undefined;
}

/** 受控 `open` > 读者最后一次手动开合 > `running` > `defaultOpen`。 */
export function thinkingStepsOpen({
  open,
  manual,
  running,
  defaultOpen = true,
}: Pick<ThinkingStepsOptions, "open" | "running" | "defaultOpen"> & { manual?: boolean | undefined }): boolean {
  return open ?? manual ?? running ?? defaultOpen;
}

const SAFE_HREF = /^(?:https?:\/\/|\/(?![/\\]))[^\t\n\r]*$/i;

/** 地址常来自模型:只放行 http(s) 与站内路径,其余返回 `undefined`(当纯文本)。 */
export function thinkingStepsHref(href: string | undefined): string | undefined {
  return href && SAFE_HREF.test(href) ? href : undefined;
}

export function thinkingStepsAttrs({ size }: { size?: ThinkingStepsSize | undefined } = {}): Attrs {
  return { class: "zx-thinking-steps", "data-zx-size": size };
}

export function thinkingStepsHeaderAttrs({ open, panelId }: { open: boolean; panelId: string }): Attrs {
  return { type: "button", "data-part": "header", "aria-expanded": String(open), "aria-controls": panelId };
}

export function thinkingStepsPanelAttrs({ id }: { id: string }): Attrs {
  return { id, "data-part": "panel" };
}

export function thinkingStepAttrs(): Attrs {
  return { "data-part": "step" };
}

export function thinkingStepBodyAttrs({ status = "complete" }: { status?: ThinkingStepStatus | undefined }): Attrs {
  return { "data-part": "body", "data-status": status };
}

/** 收起动画播完才加 `hidden`,展开前先去掉;`aria-controls` 指向的元素一直存在。 */
export function thinkingStepsPanelBehavior(
  root: HTMLElement,
  initial: { open: boolean },
): Behavior<{ open: boolean }> {
  let open = initial.open;
  const hide = () => {
    if (!open) root.hidden = true;
  };
  const panel = collapse.behavior(root, { open, tier: "moderate", onCloseComplete: hide });
  hide();
  return {
    update(next) {
      if (next.open === open) return;
      open = next.open;
      if (open) root.hidden = false;
      panel.update({ open, tier: "moderate", onCloseComplete: hide });
    },
    destroy: panel.destroy,
  };
}

/**
 * 第一次可见时撑开高度(只一次);内容从创建起延后 `delay` 秒淡入。
 * 可见与否到下一帧才判定:各框架建父子行为的先后不同,创建当下面板可能还没收起。
 */
export function thinkingStepBehavior(
  root: HTMLElement,
  { delay = 0.08 }: { delay?: number | undefined } = {},
): Behavior<{ delay?: number | undefined }> {
  const content = part(root, "collapse-content") as HTMLElement;
  const body = part(content, "body") as HTMLElement;
  const region = collapse.behavior(root, { open: false, tier: "slow" });
  animate(body, { opacity: 1 }, "slow", { from: { opacity: 0 }, delay });
  let pending: (() => void) | null = null;

  function reveal(): void {
    pending = null;
    // 面板收着(`hidden`)时量到 0,等尺寸回来。
    if (content.offsetHeight === 0) return;
    visible.disconnect();
    region.update({ open: true, tier: "slow" });
  }

  const check = () => {
    pending ??= frame(reveal);
  };
  const visible = new ResizeObserver(check);
  visible.observe(content);
  check();

  return {
    update() {},
    destroy() {
      pending?.();
      visible.disconnect();
      region.destroy();
      stop(body);
    },
  };
}

export function thinkingStepSourceEnter(delay = 0): ItemOptions {
  return { hidden: { opacity: 0, scale: 0.85, blur: 4 }, tier: "moderate", delay, appear: true };
}

export function thinkingStepImageEnter(delay = 0): ItemOptions {
  return { hidden: { opacity: 0, blur: 4 }, tier: "moderate", delay, appear: true };
}
