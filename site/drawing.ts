// 把 SVG 文本放进页面。

let instances = 0;
/** 每次内联都换一组 id:同一渐变若引用到被隐藏的副本会画不出来。 */
export function drawing(markup: string): SVGSVGElement {
  const holder = document.createElement("template");
  holder.innerHTML = markup.replaceAll("zx-", `i${instances++}-`);
  const svg = holder.content.querySelector("svg");
  if (!svg) throw new Error("SVG 无法解析");
  svg.setAttribute("aria-hidden", "true");
  return svg;
}

/** 供下载与复制的干净 SVG。 */
export function exported(markup: string): string {
  return markup.replace(/ data-part="\w+"/g, "");
}

/** 四种关键线:圆 Ø20、方 18、横 20×16、竖 16×20,见 docs/icon-design.md。 */
export const KEYLINES =
  '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><rect x="3" y="3" width="18" height="18" rx="4"/><rect x="2" y="4" width="20" height="16" rx="4"/><rect x="4" y="2" width="16" height="20" rx="4"/></svg>';

/** 把图标按部件拆成叠放的层,由 CSS 的 `--spread` 决定拉开多少。 */
export function fillStack(stack: HTMLElement, markup: string) {
  const count = drawing(markup).querySelectorAll(":scope > [data-part]").length;
  const plate = document.createElement("div");
  plate.className = "plate";
  plate.style.setProperty("--layer", "0");
  plate.append(drawing(KEYLINES));
  const layers = Array.from({ length: count }, (_, index) => {
    // 复制整张图后只留一个部件,渐变与裁切定义随层保留。
    const svg = drawing(markup);
    svg.querySelectorAll(":scope > [data-part]").forEach((part, position) => {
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
