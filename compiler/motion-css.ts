// 用 CSS 播放动画:图形里只有 `data-zx` 标记与数值,动作全在一份样式里。Web 与 Brayer 共用,触发条件由各 emitter 给出。
import { type Icon, stillSvg } from "./ir.ts";
import { type Motion, type PartMotion, strokeOrder } from "./motion.ts";
import type { Style, SvgNode } from "./svg.ts";

const EASE = "cubic-bezier(0.2, 0.8, 0.2, 1)";
const DURATION: Record<Motion["action"], number> = { hold: 460, nudge: 400, spin: 800, swing: 600, draw: 600, pop: 250, blink: 600 };

/** `active` 给出触发时选中 `target` 的选择器,`center` 是画布中心。减少动态效果时由 emitter 停用这些规则:各引擎支持的媒体查询不同。 */
export const motionRules = (active: (target: string) => string, center: number) => `  [data-zx] { transform-origin: var(--zx-o, ${center}px ${center}px); animation-delay: var(--zx-d, 0ms); }
  [data-zx="hold"] { transition: transform ${DURATION.hold}ms ${EASE} var(--zx-d, 0ms); }
  ${active('[data-zx="hold"]')} { transform: var(--zx-t); }
  ${active('[data-zx="nudge"]')} { animation-name: zx-visit; animation-duration: ${DURATION.nudge}ms; animation-timing-function: ${EASE}; }
  ${active('[data-zx="pop"]')} { animation-name: zx-visit; animation-duration: ${DURATION.pop}ms; animation-timing-function: ${EASE}; }
  ${active('[data-zx="spin"]')} { animation-name: zx-spin; animation-duration: ${DURATION.spin}ms; animation-timing-function: ${EASE}; }
  ${active('[data-zx="swing"]')} { animation-name: zx-swing; animation-duration: ${DURATION.swing}ms; animation-timing-function: ease-in-out; }
  ${active('[data-zx="blink"]')} { animation-name: zx-blink; animation-duration: ${DURATION.blink}ms; animation-timing-function: ease-in-out; }
  ${active('[data-zx="draw"]')} { stroke-dasharray: 1 2; animation-name: zx-draw; animation-duration: ${DURATION.draw}ms; animation-timing-function: ease-in-out; animation-fill-mode: backwards; }
  [data-zx-layer] { transition: visibility 0s var(--zx-l); }
  ${active('[data-zx-layer="rest-hold"]')} { visibility: hidden; transition-delay: 0s; }
  ${active('[data-zx-layer="parts-hold"]')} { visibility: visible; transition-delay: 0s; }
  ${active('[data-zx-layer="rest"]')} { animation: zx-hide var(--zx-l); }
  ${active('[data-zx-layer="parts"]')} { animation: zx-show var(--zx-l); }
`;

export const MOTION_KEYFRAMES = `@keyframes zx-visit { 50% { transform: var(--zx-t); } }
@keyframes zx-spin { to { transform: rotate(var(--zx-r)); } }
@keyframes zx-swing { 20% { transform: rotate(var(--zx-r)); } 45% { transform: rotate(calc(var(--zx-r) * -0.7)); } 70% { transform: rotate(calc(var(--zx-r) * 0.4)); } 88% { transform: rotate(calc(var(--zx-r) * -0.15)); } }
@keyframes zx-blink { 50% { opacity: var(--zx-a); } }
/* 起点略大于 1:等待错开的描边,两端的圆头都不露出来。 */
@keyframes zx-draw { from { stroke-dashoffset: 1.01; } to { stroke-dashoffset: 0; } }
@keyframes zx-hide { from, to { visibility: hidden; } }
@keyframes zx-show { from, to { visibility: visible; } }
`;

/** 把 `data-move` 换成样式表认识的标记与数值;`duration` 是整个动作的时长,含错开。 */
function animated(node: SvgNode, motion: Motion): { parts: SvgNode; duration: number } {
  const names = Object.keys(motion.parts);
  const nextStroke = strokeOrder(motion);
  let last = motion.action === "draw" ? 0 : names.length - 1;
  const visit = (current: SvgNode, part: string | undefined): SvgNode => {
    const { "data-move": move, ...attrs } = current.attrs;
    const inside = part ?? move;
    // 描边进度按整条路径归一,每个图形各自从头画起。
    if (motion.action === "draw" && inside !== undefined && current.tag !== "g") {
      attrs.pathLength = "1";
      attrs["data-zx"] = "draw";
      last = nextStroke(inside);
      if (last > 0) attrs.style = `--zx-d:${last * 60}ms`;
    }
    if (move !== undefined && motion.action !== "draw") {
      const { translate = [0, 0], rotate = 0, scale = 1, origin, opacity }: PartMotion = motion.parts[move] ?? {};
      const delay = names.indexOf(move) * 60;
      attrs["data-zx"] = motion.action;
      attrs.style = [
        origin && `--zx-o:${origin[0]}px ${origin[1]}px`,
        (motion.action === "hold" || motion.action === "nudge" || motion.action === "pop") &&
          `--zx-t:translate(${translate[0]}px,${translate[1]}px) rotate(${rotate}deg) scale(${scale})`,
        (motion.action === "spin" || motion.action === "swing") && `--zx-r:${rotate}deg`,
        opacity !== undefined && `--zx-a:${opacity}`,
        delay > 0 && `--zx-d:${delay}ms`,
      ]
        .filter(Boolean)
        .join(";");
    }
    return { ...current, attrs, children: current.children.map((child) => visit(child, inside)) };
  };
  const parts = visit(node, undefined);
  return { parts, duration: DURATION[motion.action] + last * 60 };
}

/** 静止时画合并好的 `rest`,播放时换成会动的部件;没有引入样式时部件一直隐藏。 */
function layered(parts: SvgNode, rest: SvgNode, motion: Motion, duration: number): SvgNode {
  const suffix = motion.action === "hold" ? "-hold" : "";
  const style = `--zx-l:${duration}ms`;
  return {
    ...parts,
    children: [
      { tag: "g", attrs: { "data-zx-layer": `rest${suffix}`, style }, children: rest.children },
      { tag: "g", attrs: { "data-zx-layer": `parts${suffix}`, visibility: "hidden", style }, children: parts.children },
    ],
  };
}

/** `still` 是静止图形,`moving` 是带动画标记的图形;不会动的图标两者是同一个对象。 */
export function motionSvg(icon: Icon, style: Style): { still: SvgNode; moving: SvgNode } {
  const node = icon.svg[style];
  const still = stillSvg(icon, style);
  if (!node || !still) throw new Error(`${icon.name} 缺少 ${style} 风格`);
  if (!icon.motion || icon.motion.still?.includes(style)) return { still, moving: still };
  const { parts, duration } = animated(node, icon.motion);
  return { still, moving: still === node ? parts : layered(parts, still, icon.motion, duration) };
}
