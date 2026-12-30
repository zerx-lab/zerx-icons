/**
 * 滚动容器朝还能滚的方向渐隐。渐隐本身是 `base.css` 里的滚动驱动动画,跟随滚动不经过 JS;
 * 不支持的浏览器(Firefox)不做渐隐,静态遮罩会盖住已经到头的边。
 * 只在固定属性时可以不用本行为,直接写 `data-zx-scroll-fade`。
 */
import type { Behavior } from "../behavior";

export interface ScrollFadeOptions {
  /** 默认 `y`。 */
  axis?: "x" | "y";
  /** 有固定内容贴着的那一边保持实色。默认两边都渐隐。 */
  edges?: "both" | "start" | "end";
}

export function behavior(root: HTMLElement, initial: ScrollFadeOptions = {}): Behavior<ScrollFadeOptions> {
  function apply(options: ScrollFadeOptions): void {
    root.setAttribute("data-zx-scroll-fade", options.axis ?? "y");
    root.setAttribute("data-zx-scroll-fade-edges", options.edges ?? "both");
  }

  apply(initial);

  return {
    update: apply,
    destroy() {
      root.removeAttribute("data-zx-scroll-fade");
      root.removeAttribute("data-zx-scroll-fade-edges");
    },
  };
}
