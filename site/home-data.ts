// 首页用到的少量图标,由 Bun 宏在打包时内联;体积不随图标总数增长。
import { type Icon, type IconMeta, loadIcons } from "../compiler/ir.ts";
import { STYLES, type Style } from "../compiler/svg.ts";
import { accents, markup, ordered } from "./data.ts";

/** 四种风格各用一个轮廓差异大的图标。 */
const REEL: [Style, string][] = [
  ["color", "file-raw"],
  ["line", "file-html"],
  ["duotone", "file-package"],
  ["solid", "file-torrent"],
];
const CHART = ["folder", "file-image", "file-audio", "file-email", "file-html", "file-package", "file-raw", "file-layers", "file-database", "file-library"];
/** 图标墙的列数是 12、6 或 4,取 12 的倍数才不会缺角。 */
const WALL_COLUMNS = 12;
const WALL_LIMIT = 72;

export interface HomeIcon {
  name: string;
  title: IconMeta["title"];
  accent: string;
  svg: string;
}

export async function home() {
  const icons = ordered(await loadIcons());
  const pick = (icon: Icon | undefined, style: Style, wanted = icon?.name): HomeIcon => {
    const svg = icon && markup(icon, style);
    if (!icon || !svg) throw new Error(`首页:没有 ${wanted} 的 ${style} 风格`);
    const [onLight, onDark] = accents(icon);
    return { name: icon.name, title: icon.meta.title, accent: `light-dark(${onLight}, ${onDark})`, svg };
  };
  const named = (name: string, style: Style) => pick(icons.find((icon) => icon.name === name), style, name);
  const colored = icons.filter((icon) => icon.svg.color);
  const shown = Math.min(WALL_LIMIT, Math.floor(colored.length / WALL_COLUMNS) * WALL_COLUMNS);
  return {
    count: icons.length,
    reel: REEL.map(([style, name]) => ({ style, ...named(name, style) })),
    wall: Array.from({ length: shown }, (_, n) => pick(colored[Math.floor((n * colored.length) / shown)], "color")),
    chart: STYLES.map((style) => CHART.map((name) => named(name, style).svg)),
  };
}
