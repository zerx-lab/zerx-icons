// 从图标源生成 README 的配图,写到 docs/assets,浅色与深色各一份;同时更新 README 里的图标数量。
import { join } from "node:path";
import { type Icon, loadIcons, stillSvg } from "../compiler/ir.ts";
import { PALETTE } from "../compiler/paint.ts";
import { STYLES, type Style, serializeSvg } from "../compiler/svg.ts";

const THEMES = {
  light: { ink: PALETTE.slate[9], quiet: PALETTE.slate[6], panel: "#FFFFFF", tile: PALETTE.slate[0], rule: PALETTE.slate[1] },
  dark: { ink: PALETTE.slate[0], quiet: PALETTE.slate[4], panel: "#0F141D", tile: "#1A212E", rule: "#293346" },
} as const;
type Theme = (typeof THEMES)[keyof typeof THEMES];

const FONT = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', sans-serif";
const WIDTH = 1200;

const icons = await loadIcons();
const byName = new Map(icons.map((icon) => [icon.name, icon]));
function named(name: string): Icon {
  const icon = byName.get(name);
  if (!icon) throw new Error(`没有图标 ${name}`);
  return icon;
}

function place(icon: Icon, style: Style, x: number, y: number, size: number): string {
  const node = stillSvg(icon, style);
  if (!node) throw new Error(`${icon.name} 没有 ${style} 风格`);
  // 同一张图里会出现多个渐变,id 按图标与风格区分。
  return serializeSvg({ ...node, attrs: { ...node.attrs, x: String(x), y: String(y), width: String(size), height: String(size) } }, `${icon.name}-${style}-`);
}
const label = (content: string, x: number, y: number, size: number, weight: number, fill: string) =>
  `<text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" fill="${fill}">${content}</text>`;
const frame = (height: number, title: string, theme: Theme, body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH}" height="${height}" viewBox="0 0 ${WIDTH} ${height}" role="img" aria-label="${title}" color="${theme.ink}" font-family="${FONT}">` +
  `<rect x="0.5" y="0.5" width="${WIDTH - 1}" height="${height - 1}" rx="24" fill="${theme.panel}" stroke="${theme.rule}"/>${body}</svg>\n`;

/** 左侧名称,右侧一面彩色图标墙。 */
function hero(theme: Theme): string {
  const [columns, rows, tile, gap] = [7, 4, 76, 12];
  const left = WIDTH - 44 - columns * tile - (columns - 1) * gap;
  const step = icons.length / (columns * rows);
  let body = label("Zerx Icons", 56, 186, 72, 700, theme.ink);
  body += label(`${icons.length} icons · ${STYLES.length} styles · 24 × 24 grid`, 60, 232, 22, 400, theme.quiet);
  STYLES.forEach((style, index) => {
    body += place(named("file-image"), style, 60 + index * 60, 264, 40);
  });
  for (let index = 0; index < columns * rows; index++) {
    const icon = icons[Math.floor(index * step)] as Icon;
    const x = left + (index % columns) * (tile + gap);
    const y = 44 + Math.floor(index / columns) * (tile + gap);
    body += `<rect x="${x}" y="${y}" width="${tile}" height="${tile}" rx="18" fill="${theme.tile}"/>${place(icon, "color", x + 16, y + 16, 44)}`;
  }
  return frame(88 + rows * tile + (rows - 1) * gap, "Zerx Icons", theme, body);
}

/** 同一组图标的四种风格,每行一种。 */
function styles(theme: Theme): string {
  const names = ["desktop", "file-code", "file-image", "file-audio", "file-archive", "file-calendar", "file-database", "file-email", "file-palette", "file-lock"];
  const [rowHeight, start] = [84, 230];
  const body = STYLES.map((style, row) => {
    const y = 24 + row * rowHeight;
    const rule = row === 0 ? "" : `<path d="M44 ${y}H${WIDTH - 44}" stroke="${theme.rule}"/>`;
    const cells = names.map((name, column) => place(named(name), style, start + column * 94, y + 20, 44)).join("");
    return rule + label(style, 56, y + 50, 22, 600, theme.ink) + cells;
  }).join("");
  return frame(48 + STYLES.length * rowHeight, `The same icons in ${STYLES.join(", ")}`, theme, body);
}

/** 全部图标的彩色风格。 */
function gallery(theme: Theme): string {
  const [columns, cell, size] = [16, 70, 40];
  const inset = (WIDTH - columns * cell) / 2;
  const body = icons
    .map((icon, index) => place(icon, "color", inset + (index % columns) * cell + (cell - size) / 2, 24 + Math.floor(index / columns) * cell + (cell - size) / 2, size))
    .join("");
  return frame(48 + Math.ceil(icons.length / columns) * cell, `All ${icons.length} icons`, theme, body);
}

const assets = join(import.meta.dir, "../docs/assets");
for (const [name, theme] of Object.entries(THEMES)) {
  for (const [image, draw] of Object.entries({ hero, styles, gallery })) await Bun.write(join(assets, `${image}-${name}.svg`), draw(theme));
}
for (const name of ["README.md", "README.zh-CN.md"]) {
  const file = Bun.file(join(import.meta.dir, "..", name));
  const text = await file.text();
  const updated = text.replace(/(?<=badge\/(?:icons|图标)-)\d+|(?<=alt="(?:All |全部 )?)\d+(?= (?:icons|个图标))/g, String(icons.length));
  if (updated !== text) await Bun.write(file, updated);
}
console.log("README 的配图与图标数量已更新");
