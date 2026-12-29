// Web:core 是图标数据,一个图标一个模块;svg 是静态文件;各框架包是对 core 的具名封装。
// 运行时(toSvg、createIcon 等)手写在各包的 index 里,这里只生成随图标变化的文件。
import type { BADGES } from "../badges.ts";
import { type Icon, stillSvg } from "../ir.ts";
import { type Motion, type PartMotion, strokeOrder } from "../motion.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES, type Style, type SvgNode } from "../svg.ts";

/** 每个图标包成一个组件的框架;Svelte 用 `<Icon icon={…}>`,直接转出 core 的数据。 */
const COMPONENT_PACKAGES = ["react", "vue", "solid"];
const HEADER = "// 由 compiler/emit/web.ts 生成,不要手改。\n";

const TRIGGERS = ["svg", "a", "button", "summary", "label", '[role="button"]', '[role="menuitem"]', '[role="option"]', '[role="tab"]', "[data-zx-trigger]"];
const ACTIVE = `:is(${TRIGGERS.map((trigger) => `${trigger}:hover`).join(", ")}, ${TRIGGERS.map((trigger) => `${trigger}:focus-visible`).join(", ")}, [data-zx-play])`;
const EASE = "cubic-bezier(0.2, 0.8, 0.2, 1)";
const DURATION: Record<Motion["action"], number> = { hold: 460, nudge: 400, spin: 800, swing: 600, draw: 600, pop: 250, blink: 600 };
/** 图标内容只带 `data-zx` 标记与数值,动作全在这份样式里;不引入它,图标就是静态的。 */
export const MOTION_CSS = `/* 由 compiler/emit/web.ts 生成,不要手改。 */
@media (prefers-reduced-motion: no-preference) {
  [data-zx] { transform-origin: var(--zx-o, 12px 12px); animation-delay: var(--zx-d, 0ms); }
  [data-zx="hold"] { transition: transform ${DURATION.hold}ms ${EASE} var(--zx-d, 0ms); }
  ${ACTIVE} [data-zx="hold"] { transform: var(--zx-t); }
  ${ACTIVE} [data-zx="nudge"] { animation-name: zx-visit; animation-duration: ${DURATION.nudge}ms; animation-timing-function: ${EASE}; }
  ${ACTIVE} [data-zx="pop"] { animation-name: zx-visit; animation-duration: ${DURATION.pop}ms; animation-timing-function: ${EASE}; }
  ${ACTIVE} [data-zx="spin"] { animation-name: zx-spin; animation-duration: ${DURATION.spin}ms; animation-timing-function: ${EASE}; }
  ${ACTIVE} [data-zx="swing"] { animation-name: zx-swing; animation-duration: ${DURATION.swing}ms; animation-timing-function: ease-in-out; }
  ${ACTIVE} [data-zx="blink"] { animation-name: zx-blink; animation-duration: ${DURATION.blink}ms; animation-timing-function: ease-in-out; }
  ${ACTIVE} [data-zx="draw"] { stroke-dasharray: 1 2; animation-name: zx-draw; animation-duration: ${DURATION.draw}ms; animation-timing-function: ease-in-out; animation-fill-mode: backwards; }
  [data-zx-layer] { transition: visibility 0s var(--zx-l); }
  ${ACTIVE} [data-zx-layer="rest-hold"] { visibility: hidden; transition-delay: 0s; }
  ${ACTIVE} [data-zx-layer="parts-hold"] { visibility: visible; transition-delay: 0s; }
  ${ACTIVE} [data-zx-layer="rest"] { animation: zx-hide var(--zx-l); }
  ${ACTIVE} [data-zx-layer="parts"] { animation: zx-show var(--zx-l); }
}
@keyframes zx-visit { 50% { transform: var(--zx-t); } }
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

/** 根元素的颜色与描边移到内层 `<g>`;线宽留给外层 `<svg>`,使用者才能覆盖。 */
function split(root: SvgNode, idPrefix: string): { body: string; strokeWidth?: number } {
  const { xmlns, viewBox, "stroke-width": strokeWidth, ...paint } = root.attrs;
  const inner = Object.keys(paint).length > 0 ? serializeSvg({ tag: "g", attrs: paint, children: root.children }, idPrefix) : root.children.map((child) => serializeSvg(child, idPrefix)).join("");
  return strokeWidth === undefined ? { body: inner } : { body: inner, strokeWidth: Number(strokeWidth) };
}

/** `still` 是静态文件,`moving` 是组件与官网用的、带动画标记的图形。 */
export function webSvg(icon: Icon, style: Style): { still: SvgNode; moving: SvgNode } {
  const node = icon.svg[style];
  const still = stillSvg(icon, style);
  if (!node || !still) throw new Error(`web: ${icon.name} 缺少 ${style} 风格`);
  if (!icon.motion || icon.motion.still?.includes(style)) return { still, moving: still };
  const { parts, duration } = animated(node, icon.motion);
  return { still, moving: still === node ? parts : layered(parts, still, icon.motion, duration) };
}

export function emitWeb(icons: readonly Icon[], badges: typeof BADGES): Map<string, string> {
  const files = new Map<string, string>();
  const names = icons.map(({ name }) => ({ name, component: pascalCase(name) }));
  for (const target of ["core", "svelte", ...COMPONENT_PACKAGES]) files.set(`packages/${target}/motion.css`, MOTION_CSS);
  files.set("packages/core/badges.js", HEADER + badges.map(({ name, d, color }) => `export const ${pascalCase(name)} = ${JSON.stringify({ name, d, color })};\n`).join(""));
  files.set("packages/core/badges.d.ts", `${HEADER}import type { Badge } from "./index.js";\n\n${badges.map(({ name }) => `export declare const ${pascalCase(name)}: Badge;\n`).join("")}`);
  for (const target of ["svelte", ...COMPONENT_PACKAGES]) for (const extension of ["js", "d.ts"]) files.set(`packages/${target}/badges.${extension}`, `${HEADER}export * from "@zerx-icons/core/badges";\n`);
  for (const style of STYLES) {
    for (const icon of icons) {
      const { still, moving } = webSvg(icon, style);
      const idPrefix = `zx-${icon.name}-`;
      files.set(`packages/core/icons/${style}/${icon.name}.js`, `export default ${JSON.stringify({ name: icon.name, style, ...split(moving, idPrefix) })};\n`);
      files.set(`packages/svg/icons/${style}/${icon.name}.svg`, `${serializeSvg(still, idPrefix)}\n`);
    }
    files.set(`packages/core/icons/${style}/index.js`, HEADER + names.map(({ name, component }) => `export { default as ${component} } from "./${name}.js";\n`).join(""));
    files.set(
      `packages/core/icons/${style}/index.d.ts`,
      `${HEADER}import type { Icon } from "../../index.js";\n\n${names.map(({ component }) => `export declare const ${component}: Icon;\n`).join("")}`,
    );
    for (const target of COMPONENT_PACKAGES) {
      files.set(
        `packages/${target}/${style}.js`,
        `${HEADER}import { createIcon } from "./index.js";\n${names.map(({ name, component }) => `import ${component}Icon from "@zerx-icons/core/${style}/${name}";\n`).join("")}\n${names.map(({ component }) => `export const ${component} = /* @__PURE__ */ createIcon("${component}", ${component}Icon);\n`).join("")}`,
      );
      files.set(
        `packages/${target}/${style}.d.ts`,
        `${HEADER}import type { IconComponent } from "./index.js";\n\n${names.map(({ component }) => `export declare const ${component}: IconComponent;\n`).join("")}`,
      );
    }
    files.set(`packages/svelte/${style}.js`, `${HEADER}export * from "@zerx-icons/core/${style}";\n`);
    files.set(`packages/svelte/${style}.d.ts`, `${HEADER}export * from "@zerx-icons/core/${style}";\n`);
  }
  return files;
}
