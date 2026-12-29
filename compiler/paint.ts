// 彩色风格的用色规则:色板、不透明度阶、线宽阶、光源方向。用法与依据见 docs/icon-design.md。
import type { SvgNode } from "./svg.ts";

/** 色阶名,从浅到深;同一阶在各色系里明度相同,换色系不改变轻重。 */
export const STEPS = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900] as const;
export const PALETTE = {
  red: ["#FEF1EF", "#FEDDD9", "#FFC1BA", "#FF9E95", "#FE726A", "#F14947", "#D62B31", "#B31420", "#891219", "#5E1314"],
  orange: ["#FFF2E8", "#FFDFCA", "#FFC49F", "#FFA268", "#F97D25", "#DF6400", "#C05101", "#9F3D00", "#7C2B00", "#5A1B01"],
  amber: ["#FFF3DD", "#FEE2B2", "#FFC970", "#F7AB22", "#DE9200", "#C37C00", "#A86601", "#8B5003", "#6D3B00", "#4F2700"],
  yellow: ["#FDF5D4", "#FBE5A3", "#FACD46", "#E8B40B", "#CF9C04", "#B58400", "#9B6E04", "#815700", "#644101", "#482C00"],
  green: ["#E8FAEF", "#CBF1DB", "#99E6BE", "#5CD79D", "#05C380", "#03A86D", "#008E5A", "#007348", "#005835", "#003E23"],
  teal: ["#E8F9F6", "#CCEFE9", "#9BE3D9", "#5FD2C6", "#08BDB1", "#0BA399", "#018A82", "#00706A", "#005551", "#003C39"],
  sky: ["#E9F7FD", "#CEECF8", "#A4DCF5", "#70C9F2", "#39B2E8", "#0899D4", "#0280B8", "#02679A", "#024D79", "#0B3555"],
  blue: ["#EDF5FE", "#D5E9FF", "#B4D6FE", "#8EBFFE", "#64A6FF", "#378AFF", "#1B6FED", "#1557C9", "#174199", "#152E68"],
  violet: ["#F4F3FE", "#E5E3FE", "#D0CCFE", "#B8B1FF", "#9F93FF", "#8874FE", "#7259EB", "#5B44C7", "#433498", "#2D2767"],
  purple: ["#F9F1FE", "#F1DEFF", "#E5C3FF", "#D6A3FF", "#C77EFF", "#B060EE", "#9848D6", "#7C35B5", "#5D298A", "#3F205F"],
  pink: ["#FFF0F6", "#FFDBE9", "#FEBDD7", "#FF96C1", "#FB6AA8", "#E64A8E", "#CC2E74", "#AB185A", "#831442", "#5B142D"],
  slate: ["#F1F5FC", "#E0E7F2", "#CAD3E4", "#B0BDD4", "#96A5C1", "#7E8EAC", "#677897", "#52607D", "#3D4961", "#293346"],
} as const;
export type Hue = keyof typeof PALETTE;

const WHITE = "#FFF";
const OPACITIES = ["0.2", "0.4", "0.6", "0.8"];
/** 1.25–1.5 装饰线,1.75 字母,2 标准,3–4 粗条。 */
const STROKES = ["1.25", "1.5", "1.75", "2", "3", "4"];
const MAX_STOPS = 3;
/** 不计白与灰(slate)。 */
const MAX_HUES = 3;
/** 判断渐变是否上浅下深时允许的明度误差。 */
const LIGHTNESS_TOLERANCE = 0.02;

const TOKENS = new Map<string, { hue: Hue; name: string }>(
  (Object.keys(PALETTE) as Hue[]).flatMap((hue) => PALETTE[hue].map((hex, index): [string, { hue: Hue; name: string }] => [hex, { hue, name: `${hue}-${STEPS[index]}` }])),
);

function oklab(hex: string): [number, number, number] {
  const full = hex.length === 4 ? hex.replace(/[0-9A-F]/gi, "$&$&") : hex;
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((at) => {
    const value = Number.parseInt(full.slice(at, at + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

function nearest(hex: string): string {
  const [l, a, b] = oklab(hex);
  let found = "";
  let least = Number.POSITIVE_INFINITY;
  for (const [token, { name }] of TOKENS) {
    const [tl, ta, tb] = oklab(token);
    const distance = Math.hypot(l - tl, a - ta, b - tb);
    if (distance < least) [least, found] = [distance, `${name} ${token}`];
  }
  return found;
}

/** 检查 `color.svg`,返回全部问题。`multicolor` 见 `meta.json`。 */
export function checkPaint(root: SvgNode, multicolor: boolean): string[] {
  const problems: string[] = [];
  const hues = new Set<Hue>();
  const visit = (node: SvgNode) => {
    for (const [name, value] of Object.entries(node.attrs)) {
      if ((name === "fill" || name === "stroke" || name === "stop-color") && value !== "none" && !value.startsWith("url(") && value !== WHITE) {
        const token = TOKENS.get(value);
        if (token) hues.add(token.hue);
        else problems.push(/^#([0-9A-F]{3}|[0-9A-F]{6})$/i.test(value) ? `颜色 ${value} 不在色板,最接近 ${nearest(value)}` : `颜色 ${value} 不在色板`);
      }
      if (name.endsWith("opacity") && !OPACITIES.includes(value)) problems.push(`${name} ${value} 不在不透明度阶 ${OPACITIES.join(" / ")}`);
      if (name === "stroke-width" && !STROKES.includes(value)) problems.push(`线宽 ${value} 不在线宽阶 ${STROKES.join(" / ")}`);
    }
    if (node.tag.endsWith("Gradient")) problems.push(...checkGradient(node));
    node.children.forEach(visit);
  };
  visit(root);
  hues.delete("slate");
  if (hues.size > MAX_HUES !== multicolor)
    problems.push(multicolor ? `只用了 ${hues.size} 个色系,meta.json 不需要 multicolor` : `用了 ${hues.size} 个色系(${[...hues].join("、")}),最多 ${MAX_HUES}`);
  return problems;
}

/** 光从上方来:渐变自上而下、由浅到深。 */
function checkGradient({ attrs, children }: SvgNode): string[] {
  const problems: string[] = [];
  const colors = children.map((stop) => stop.attrs["stop-color"] ?? "");
  if (colors.length > MAX_STOPS) problems.push(`渐变 ${attrs["id"]} 有 ${colors.length} 个色标,最多 ${MAX_STOPS}`);
  const [first, last] = [colors[0], colors.at(-1)];
  if (first && last && oklab(first)[0] < oklab(last)[0] - LIGHTNESS_TOLERANCE) problems.push(`渐变 ${attrs["id"]} 起点比终点深,应由浅到深`);
  if (Number(attrs["y2"]) < Number(attrs["y1"])) problems.push(`渐变 ${attrs["id"]} 自下而上,光应从上方来`);
  return problems;
}
