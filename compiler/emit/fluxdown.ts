// FluxDown 文件图标包(`fluxdown.icon-pack` v2),每种风格一份。
// 格式定义:FluxDown 仓库 web/src/lib/icon-pack/pack.ts 与 crates/icon_pack。
import { type Icon, matchTables, stillSvg } from "../ir.ts";
import { serializeSvg, STYLES } from "../svg.ts";

/** FluxDown 会把与内置 Lucide 同名的单色图标(`file`、`folder` 等)换成自己的图形,前缀用来避开。 */
const PREFIX = "zx-";
const NAMES = { line: "Zerx Line", solid: "Zerx Solid", duotone: "Zerx Duotone", color: "Zerx Color" };

export function emitFluxdown(icons: readonly Icon[], version: string): Map<string, string> {
  const tables = matchTables(icons);
  const prefixed = (table: Record<string, string>) => Object.fromEntries(Object.entries(table).map(([key, name]) => [key, PREFIX + name]));
  // 包按文件取图标,没有对应文件的(设备、下载状态等)永远用不到。
  const matched = icons.filter(({ meta }) => Object.keys(meta.match).length > 0);
  const files = new Map<string, string>();
  for (const style of STYLES) {
    const entries = matched.map((icon) => {
      const { name } = icon;
      const node = stillSvg(icon, style);
      if (!node) throw new Error(`fluxdown: ${name} 缺少 ${style} 风格`);
      return [PREFIX + name, { mode: style === "color" ? "color" : "mask", svg: serializeSvg(node, `${PREFIX}${name}-`) }] as const;
    });
    const pack = {
      format: "fluxdown.icon-pack",
      schemaVersion: 2,
      meta: { id: `zerx-${style}`, name: NAMES[style], author: "zerx-lab", version },
      icons: Object.fromEntries(entries),
      fileNames: prefixed(tables.fileNames),
      fileExtensions: prefixed(tables.fileExtensions),
      kinds: prefixed(tables.kinds),
      default: PREFIX + tables.default,
    };
    files.set(`packages/fluxdown/zerx-${style}.json`, `${JSON.stringify(pack, null, 1)}\n`);
  }
  return files;
}
