// 首页用到的少量图标,由 Bun 宏在打包时内联;体积不随图标总数增长。
import { loadEffects } from "../compiler/effects.ts";
import { CATEGORIES, type Icon, type IconMeta, loadIcons } from "../compiler/ir.ts";
import { STYLES, type Style } from "../compiler/svg.ts";
import { loadComponents } from "./components/meta.ts";
import { accents, type Category, markup, ordered } from "./data.ts";

/** 图标一节的大格:轮廓各不相同,相邻的色系错开。5 列减去 2 × 2 的大格,正好四行。 */
const TILES = [
  "file-image", "file-html", "file-lock",
  "folder", "file-audio", "file-key",
  "file-package", "file-calendar", "file-game", "file-database", "file-layers",
  "laptop", "file-raw", "file-video", "file-email", "file-chart",
];
/** 四种关键线各一个,次序与 drawing.ts 的 `KEYLINES` 相同。 */
const KEYLINE_ICONS = ["file-disc", "file-audio", "file-email", "file"];
const SAMPLES = 5;

export interface HomeIcon {
  name: string;
  title: IconMeta["title"];
  accent: string;
  svg: Record<Style, string>;
}
export interface HomeCategory {
  category: Category;
  count: number;
  samples: string[];
}

export async function home() {
  const icons = ordered(await loadIcons());
  const find = (name: string): Icon => {
    const icon = icons.find((candidate) => candidate.name === name);
    if (!icon) throw new Error(`首页:没有图标 ${name}`);
    return icon;
  };
  const drawn = (icon: Icon, style: Style): string => {
    const svg = markup(icon, style);
    if (!svg) throw new Error(`首页:${icon.name} 没有 ${style} 风格`);
    return svg;
  };
  return {
    count: icons.length,
    effectTitles: Object.fromEntries((await loadEffects()).map(({ name, meta }) => [name, meta.title])),
    components: (await loadComponents()).map(({ name, title }) => ({ name, title })),
    tiles: TILES.map(find).map((icon): HomeIcon => {
      const [onLight, onDark] = accents(icon);
      const svg = Object.fromEntries(STYLES.map((style) => [style, drawn(icon, style)])) as Record<Style, string>;
      return { name: icon.name, title: icon.meta.title, accent: `light-dark(${onLight}, ${onDark})`, svg };
    }),
    keylines: KEYLINE_ICONS.map((name) => drawn(find(name), "line")),
    categories: CATEGORIES.map((category): HomeCategory => {
      const members = icons.filter(({ meta }) => meta.category === category);
      return { category, count: members.length, samples: members.slice(0, SAMPLES).map((icon) => drawn(icon, "color")) };
    }).filter(({ count }) => count > 0),
  };
}
