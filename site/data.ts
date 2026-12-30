// 「全部图标」页的数据:一份只含文字的索引,加上按风格切片的 SVG。
// 索引一次取完,用来搜索;SVG 只取看得见的那几片,图标再多首屏也不变重。
import type { Icon, IconMeta } from "../compiler/ir.ts";
import { motionSvg } from "../compiler/motion-css.ts";
import { CATEGORIES } from "../compiler/ir.ts";
import { serializeSvg, STYLES, type Style } from "../compiler/svg.ts";

export type Category = IconMeta["category"];

const CHUNK_SIZE = 64;

/** 用元组而不是对象:几万行时键名占去的体积比内容还多。 */
export type Entry = [
  name: string,
  zh: string,
  en: string,
  /** `CatalogIndex.categories` 的下标。 */
  category: number,
  /** 有哪些风格,第 n 位对应 `CatalogIndex.styles[n]`。 */
  styles: number,
  /** 浅色主题与深色主题下的代表色。 */
  onLight: string,
  onDark: string,
  tags: string[],
  /** 对应的扩展名(带点)与文件名。 */
  files: string[],
  /** 能否叠状态徽标。 */
  badge: boolean,
];

export interface CatalogIndex {
  /** 内容哈希,也是切片所在目录;索引与切片因此不会错配。 */
  version: string;
  chunkSize: number;
  categories: Category[];
  styles: Style[];
  icons: Entry[];
}

/** 切片内按索引顺序排列;缺少该风格的位置是 null。 */
export type Chunk = (string | null)[];

/** 按分类排;每个分类里,代表整个大类的图标在前。 */
export function ordered(icons: readonly Icon[]): Icon[] {
  const rank = ({ meta }: Icon) => CATEGORIES.indexOf(meta.category) * 2 + (meta.match.kinds ? 0 : 1);
  return [...icons].sort((a, b) => rank(a) - rank(b));
}

export function markup(icon: Icon, style: Style): string | null {
  return icon.svg[style] ? serializeSvg(motionSvg(icon, style).moving, "zx-", true) : null;
}

/** 取自彩色版第一条渐变:浅色主题用深端,深色主题用浅端。 */
export function accents(icon: Icon): [onLight: string, onDark: string] {
  const [lighter = "#9AA3B2", darker = "#5B6472"] = [...(markup(icon, "color") ?? "").matchAll(/stop-color="(#[0-9A-F]{6})"/g)].map(([, value]) => value);
  return [darker, lighter];
}

/** 生成全部数据文件,键是相对 `data/` 的路径。 */
export function dataFiles(source: readonly Icon[]): Map<string, string> {
  const icons = ordered(source);
  const entries = icons.map((icon): Entry => {
    const { name, meta, svg } = icon;
    const styles = STYLES.reduce((mask, style, bit) => (svg[style] ? mask | (1 << bit) : mask), 0);
    const files = [...(meta.match.extensions ?? []).map((extension) => `.${extension}`), ...(meta.match.fileNames ?? [])];
    return [name, meta.title.zh, meta.title.en, CATEGORIES.indexOf(meta.category), styles, ...accents(icon), meta.tags, files, meta.badge ?? true];
  });
  const chunks = STYLES.flatMap((style) =>
    Array.from({ length: Math.ceil(icons.length / CHUNK_SIZE) }, (_, n): [string, string] => {
      const chunk: Chunk = icons.slice(n * CHUNK_SIZE, (n + 1) * CHUNK_SIZE).map((icon) => markup(icon, style));
      return [`${style}/${n}.json`, JSON.stringify(chunk)];
    }),
  );
  const version = Bun.hash(JSON.stringify([entries, chunks])).toString(36);
  const index: CatalogIndex = { version, chunkSize: CHUNK_SIZE, categories: [...CATEGORIES], styles: [...STYLES], icons: entries };
  return new Map([["index.json", JSON.stringify(index)], ...chunks.map(([path, body]): [string, string] => [`${version}/${path}`, body])]);
}
