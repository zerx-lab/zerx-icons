// 图标源 → IR。emitter 只读这里的结果,不读 SVG 文件。
import { readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { z } from "zod";
import { mergeOverlaps } from "./merge.ts";
import { Motion } from "./motion.ts";
import { parseSvg, STYLES, type Style, type SvgNode, validateSvg } from "./svg.ts";

export const ROOT = resolve(import.meta.dir, "..");

/** 展示顺序即分类顺序。 */
export const CATEGORIES = ["basic", "media", "image", "document", "install", "system", "device", "code"] as const;
export const FILE_KINDS = [
  "directory", "application", "diskImage", "mobile", "video", "audio", "document", "image", "archive", "other",
] as const;

const lowercase = z.string().regex(/^[^\s/A-Z]+$/, "必须是非空的小写名称");
const Meta = z.strictObject({
  title: z.strictObject({ zh: z.string().min(1), en: z.string().min(1) }),
  category: z.enum(CATEGORIES),
  /** 题材本身多彩(调色板、光谱),彩色版可超过 3 个色系。 */
  multicolor: z.literal(true).optional(),
  /** 含义全在右下部的图形上,叠状态徽标后认不出。 */
  badge: z.literal(false).optional(),
  tags: z.array(z.string().min(1)),
  aliases: z.array(z.string()).optional(),
  /** 该图标对应哪些文件;`default` 是全部落空时的图标。 */
  match: z.strictObject({
    extensions: z.array(lowercase).optional(),
    fileNames: z.array(lowercase).optional(),
    kinds: z.array(z.enum(FILE_KINDS)).optional(),
    default: z.literal(true).optional(),
  }),
});
export type IconMeta = z.infer<typeof Meta>;

export interface Icon {
  name: string;
  meta: IconMeta;
  svg: Partial<Record<Style, SvgNode>>;
  /** `solid` 的部件互相重叠时,合并成一条路径的静止图形。 */
  rest: SvgNode | undefined;
  /** 没有 `motion.json` 的图标是静态的。 */
  motion: Motion | undefined;
}

export interface MatchTables {
  fileNames: Record<string, string>;
  fileExtensions: Record<string, string>;
  kinds: Record<string, string>;
  default: string;
}

/** 不需要动的地方用的图形。 */
export const stillSvg = ({ svg, rest }: Icon, style: Style): SvgNode | undefined => (style === "solid" && rest) || svg[style];

/** 读取并校验全部图标,按名称排序;有任何问题时一次性列出。 */
export async function loadIcons(directory = join(ROOT, "icons")): Promise<Icon[]> {
  const problems: string[] = [];
  const names = (await readdir(directory, { withFileTypes: true })).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
  const icons = await Promise.all(
    names.map(async (name): Promise<Icon | undefined> => {
      if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(name)) problems.push(`${name}: 名称必须是 kebab-case 且不以数字开头`);
      const meta = Meta.safeParse(await Bun.file(join(directory, name, "meta.json")).json());
      if (!meta.success) {
        problems.push(`${name}/meta.json: ${z.prettifyError(meta.error)}`);
        return undefined;
      }
      const svg: Icon["svg"] = {};
      let rest: SvgNode | undefined;
      for (const style of STYLES) {
        const file = Bun.file(join(directory, name, `${style}.svg`));
        if (!(await file.exists())) continue;
        try {
          const root = parseSvg(await file.text());
          problems.push(...validateSvg(root, style).map((problem) => `${name}/${style}.svg: ${problem}`));
          svg[style] = root;
          if (style === "solid") rest = mergeOverlaps(root);
        } catch (error) {
          problems.push(`${name}/${style}.svg: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
      if (Object.keys(svg).length === 0) problems.push(`${name}: 没有任何风格的 SVG`);
      const source = Bun.file(join(directory, name, "motion.json"));
      const motion = (await source.exists()) ? Motion.safeParse(await source.json()) : undefined;
      if (motion?.error) problems.push(`${name}/motion.json: ${z.prettifyError(motion.error)}`);
      return { name, meta: meta.data, svg, rest, motion: motion?.data };
    }),
  );
  if (problems.length > 0) throw new Error(`图标源有 ${problems.length} 个问题:\n${problems.join("\n")}`);
  return icons.filter((icon) => icon !== undefined);
}

/** 汇总各图标的 `match`;同一个扩展名、文件名或大类只能属于一个图标。 */
export function matchTables(icons: readonly Icon[]): MatchTables {
  const claimed = new Map<string, string>();
  const collect = (section: "fileNames" | "extensions" | "kinds") => {
    const entries = icons.flatMap(({ name, meta }) => (meta.match[section] ?? []).map((key): [string, string] => [key, name]));
    for (const [key, name] of entries) {
      const owner = claimed.get(`${section}:${key}`);
      if (owner) throw new Error(`${section} "${key}" 同时属于 ${owner} 与 ${name}`);
      claimed.set(`${section}:${key}`, name);
    }
    return Object.fromEntries(entries.sort(([a], [b]) => (a < b ? -1 : 1)));
  };
  const [fallback, ...others] = icons.filter(({ meta }) => meta.match.default);
  if (!fallback || others.length > 0) throw new Error("必须恰好有一个图标的 match.default 为 true");
  return { fileNames: collect("fileNames"), fileExtensions: collect("extensions"), kinds: collect("kinds"), default: fallback.name };
}
