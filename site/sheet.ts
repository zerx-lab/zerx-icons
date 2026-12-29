// 评审用的对照图:bun run sheet <图标名…>
// 四种风格 × 16/24/48/96px × 浅色与深色,旁边放基准图标和同分类图标。写到 dist/sheet/,需要本机有 Chrome。
import { join } from "node:path";
import { type Icon, loadIcons, ROOT } from "../compiler/ir.ts";
import { STYLES } from "../compiler/svg.ts";
import { markup } from "./data.ts";

const names = process.argv.slice(2);
const icons = await loadIcons();
const find = (name: string): Icon => {
  const icon = icons.find((candidate) => candidate.name === name);
  if (!icon) throw new Error(`没有图标 ${name}`);
  return icon;
};
if (names.length === 0) throw new Error("用法:bun run sheet <图标名…>");
const chrome = [process.env.CHROME, "google-chrome-stable", "google-chrome", "chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"]
  .map((command) => command && Bun.which(command))
  .find(Boolean);
if (!chrome) throw new Error("找不到 Chrome,用环境变量 CHROME 指定路径");

/** 渐变 id 在同一页里会重复,所以每个图标各自成一张图;`color` 决定 currentColor。 */
const image = (icon: Icon, style: (typeof STYLES)[number], size: number, ink: string) => {
  const svg = markup(icon, style);
  if (!svg) return "";
  return `<img width="${size}" height="${size}" src="data:image/svg+xml,${encodeURIComponent(svg.replace("<svg", `<svg color="${ink}"`))}">`;
};
const BASELINE = ["file", "file-html", "file-sheet"];
const THEMES = [["#FFFFFF", "#1B2230"], ["#0F141D", "#E6EAF1"]] as const;
const WIDTH = 1400;

for (const name of names) {
  const icon = find(name);
  const peers = icons.filter(({ meta, name: other }) => meta.category === icon.meta.category && other !== name);
  const height = 520 + Math.ceil((peers.length + 1) / 13) * 48;
  const panel = ([paper, ink]: (typeof THEMES)[number]) =>
    `<section style="background:${paper};color:${ink}">${STYLES.map(
      (style) =>
        `<div class="row"><b>${style}</b>${[16, 24, 48, 96].map((size) => image(icon, style, size, ink)).join("")}<i></i>${BASELINE.map((other) => image(find(other), style, 24, ink)).join("")}${BASELINE.map((other) => image(find(other), style, 48, ink)).join("")}</div>`,
    ).join("")}<p>${icon.meta.category}</p><div class="peers">${[icon, ...peers].map((other) => image(other, "color", 32, ink)).join("")}</div></section>`;
  const html = `<!doctype html><meta charset="utf-8"><style>body{margin:0;display:grid;grid-template-columns:1fr 1fr;font:13px system-ui}section{padding:24px;height:${height}px;box-sizing:border-box}.row{display:flex;align-items:center;gap:16px;height:112px}b{width:56px}i{width:1px;height:64px;background:#8884}p{margin:0 0 8px}.peers{display:flex;flex-wrap:wrap;gap:16px}</style>${THEMES.map(panel).join("")}`;
  const page = join(ROOT, `dist/sheet/${name}.html`);
  const shot = join(ROOT, `dist/sheet/${name}.png`);
  await Bun.write(page, html);
  const { exitCode, stderr } = Bun.spawnSync([chrome, "--headless", "--hide-scrollbars", "--force-device-scale-factor=2", `--window-size=${WIDTH},${height}`, `--screenshot=${shot}`, `file://${page}`]);
  if (exitCode !== 0) throw new Error(stderr.toString());
  console.log(shot);
}
