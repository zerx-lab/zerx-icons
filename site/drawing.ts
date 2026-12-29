// 把 SVG 文本放进页面。
import type { BADGES } from "../compiler/badges.ts";
import type { Style } from "../compiler/svg.ts";
import { type BadgeOptions, toSvg } from "../packages/core/index.js";

export type Badge = (typeof BADGES)[number];

/** 叠上状态徽标;合成走发布的 `core`,页面所见与使用者得到的一致。 */
export function withBadge(markup: string, style: Style, badge: Badge | undefined, badgeTone: BadgeOptions["badgeTone"]): string {
  const [, paint = "", content = ""] = /^<svg([^>]*)>(.*)<\/svg>$/s.exec(markup) ?? [];
  if (!badge) return markup;
  const strokeWidth = / stroke-width="([^"]+)"/.exec(paint)?.[1];
  const group = paint.replace(/ (?:xmlns|viewBox|stroke-width)="[^"]*"/g, "");
  const icon = { name: "badged", style, body: group ? `<g${group}>${content}</g>` : content, ...(strokeWidth && { strokeWidth: Number(strokeWidth) }) };
  return toSvg(icon, { badge, badgeTone }).replace(/ (?:width|height)="24"/g, "").replace(/(<\/g>)((?:<path[^>]*\/>)+<\/svg>)$/, (_, end: string, mark: string) => `${end}<g data-part="badge">${mark.replace("</svg>", "</g></svg>")}`);
}

let instances = 0;
/** 每次内联都换一组 id:同一渐变若引用到被隐藏的副本会画不出来。 */
export function drawing(markup: string): SVGSVGElement {
  const holder = document.createElement("template");
  // 只换 id 与引用;动画的数值也以 zx- 开头,不能动。
  holder.innerHTML = markup.replace(/(id="|url\(#)zx-/g, `$1i${instances++}-`);
  const svg = holder.content.querySelector("svg");
  if (!svg) throw new Error("SVG 无法解析");
  svg.setAttribute("aria-hidden", "true");
  return svg;
}

/** 供下载与复制的干净 SVG:只留静止图形,去掉动画标记。 */
export function exported(markup: string): string {
  const svg = new DOMParser().parseFromString(markup, "image/svg+xml").documentElement;
  svg.querySelectorAll('[data-zx-layer^="parts"]').forEach((layer) => layer.remove());
  svg.querySelectorAll("[data-zx-layer]").forEach((layer) => layer.replaceWith(...layer.childNodes));
  return new XMLSerializer().serializeToString(svg).replace(/ (?:data-(?:part|move|zx)="[\w-]+"|style="--zx[^"]*"|pathLength="1"|aria-hidden="true")/g, "");
}

/** 四种关键线:圆 Ø20、方 18、横 20×16、竖 16×20,见 docs/icon-design.md。 */
export const KEYLINES =
  '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><rect x="3" y="3" width="18" height="18" rx="4"/><rect x="2" y="4" width="20" height="16" rx="4"/><rect x="4" y="2" width="16" height="20" rx="4"/></svg>';

/** 把图标按部件拆成叠放的层,由 CSS 的 `--spread` 决定拉开多少。 */
export function fillStack(stack: HTMLElement, markup: string) {
  const count = drawing(markup).querySelectorAll("[data-part]").length;
  const plate = document.createElement("div");
  plate.className = "plate";
  plate.style.setProperty("--layer", "0");
  plate.append(drawing(KEYLINES));
  const layers = Array.from({ length: count }, (_, index) => {
    // 复制整张图后只留一个部件,渐变与裁切定义随层保留。
    const svg = drawing(markup);
    svg.querySelectorAll("[data-part]").forEach((part, position) => {
      if (position !== index) part.remove();
    });
    const layer = document.createElement("div");
    layer.className = "layer";
    layer.style.setProperty("--layer", String(index + 1));
    layer.append(svg);
    return layer;
  });
  stack.style.setProperty("--middle", String(count / 2));
  stack.replaceChildren(plate, ...layers);
}
