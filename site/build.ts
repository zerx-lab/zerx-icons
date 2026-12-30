// 构建静态站点到 dist:各页面、「全部图标」页的数据、组件预览。
// 组件预览来自 examples/ui-*/dist。Web 目标必须有;原生目标要 Rust 工具链才能构建,缺了只提示,
// 页面不加载它们的预览。`--all` 时缺任何一个都失败,发布完整站点时用。
import { cp, rm } from "node:fs/promises";
import { join } from "node:path";
import { loadIcons, ROOT } from "../compiler/ir.ts";
import { generate } from "./components/generate.ts";
import { TARGETS } from "./components/options.ts";
import { dataFiles } from "./data.ts";

const site = import.meta.dir;
const outdir = join(site, "dist");
// 与开发服务器的目录分开,构建时不影响正在运行的预览。
const pagesDirectory = join(site, ".pages-build");

const previews = await Promise.all(
  TARGETS.map(async ({ id, web }) => {
    const directory = join(ROOT, "examples", `ui-${id}`, "dist");
    const entry = join(directory, web ? "live.js" : "index.html");
    return { id, web, directory, entry, built: await Bun.file(entry).exists() };
  }),
);
const missing = previews.filter(({ built }) => !built);
const required = Bun.argv.includes("--all") ? missing : missing.filter(({ web }) => web);
if (required.length > 0) {
  console.error(`缺少组件预览的构建产物,先构建对应的 examples/ui-*:\n${required.map(({ entry }) => `  ${entry}`).join("\n")}`);
  process.exit(1);
}

await rm(outdir, { recursive: true, force: true });
await Bun.build({
  entrypoints: ["index.html", "icons/index.html", "effects/index.html", "docs/index.html"].map((page) => join(site, page)),
  root: site,
  outdir,
  minify: true,
});
const { pages, code } = await generate(pagesDirectory, previews.filter(({ built }) => built).map(({ id }) => id));
await Bun.build({ entrypoints: pages.map(({ file }) => file), root: pagesDirectory, outdir, splitting: true, minify: true });
await rm(pagesDirectory, { recursive: true });

const files = dataFiles(await loadIcons());
await Promise.all([
  ...[...files].map(([path, body]) => Bun.write(join(outdir, "data", path), body)),
  ...[...code].map(([path, body]) => Bun.write(join(outdir, path), body)),
  ...previews.filter(({ built }) => built).map(({ id, directory }) => cp(directory, join(outdir, "live", id), { recursive: true })),
]);
console.log(`site/dist: ${4 + pages.length} 个页面,${files.size} 个数据文件,${previews.length - missing.length}/${previews.length} 个组件预览`);
if (missing.length > 0) console.log(`没有预览:${missing.map(({ id }) => id).join(", ")}`);
