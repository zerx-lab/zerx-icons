// 把 24 网格的图形与动作换算到别的网格。线宽由使用方样式决定的框架,只能真正改坐标,不能套一层缩放。
import { scalePath } from "./geometry.ts";
import type { Icon } from "./ir.ts";
import type { Motion } from "./motion.ts";
import type { SvgNode } from "./svg.ts";

const LENGTHS = new Set(["cx", "cy", "r", "rx", "ry", "x", "y", "width", "height", "x1", "y1", "x2", "y2", "fx", "fy", "stroke-width"]);
const GRADIENTS = new Set(["linearGradient", "radialGradient"]);

const round = (value: number) => Math.round(value * 1000) / 1000;

/** `width` 表示上级已写过线宽;没写时默认是 1,也要换算。 */
function scaleNode(node: SvgNode, factor: number, width: boolean): SvgNode {
  // 按外框比例写的渐变与网格无关。
  const relative = GRADIENTS.has(node.tag) && node.attrs.gradientUnits !== "userSpaceOnUse";
  const attrs: Record<string, string> = {};
  for (const [name, value] of Object.entries(node.attrs)) {
    if (name === "viewBox") attrs[name] = value.split(" ").map((part) => round(Number(part) * factor)).join(" ");
    else if (name === "d") attrs[name] = scalePath(value, factor);
    else if (name === "points") attrs[name] = value.trim().split(/[\s,]+/).map((part) => round(Number(part) * factor)).join(" ");
    else if (name === "gradientTransform" && !relative) attrs[name] = `scale(${factor}) ${value} scale(${1 / factor})`;
    else attrs[name] = LENGTHS.has(name) && !relative ? String(round(Number(value) * factor)) : value;
  }
  const known = width || attrs["stroke-width"] !== undefined;
  if (!known && (attrs.stroke ?? "none") !== "none") attrs["stroke-width"] = String(round(factor));
  return { ...node, attrs, children: node.children.map((child) => scaleNode(child, factor, known || attrs["stroke-width"] !== undefined)) };
}

function scaleMotion(motion: Motion, factor: number): Motion {
  const parts = Object.entries(motion.parts).map(([name, part]) => {
    const scaled: Record<string, unknown> = { ...part };
    for (const key of ["translate", "origin"]) {
      const pair = scaled[key];
      if (Array.isArray(pair)) scaled[key] = pair.map((value: number) => round(value * factor));
    }
    return [name, scaled];
  });
  return { ...motion, parts: Object.fromEntries(parts) };
}

/** 坐标乘以 `factor` 的同一个图标。 */
export function scaleIcon(icon: Icon, factor: number): Icon {
  return {
    ...icon,
    svg: Object.fromEntries(Object.entries(icon.svg).map(([style, root]) => [style, scaleNode(root, factor, false)])),
    rest: icon.rest && scaleNode(icon.rest, factor, false),
    motion: icon.motion && scaleMotion(icon.motion, factor),
  };
}
