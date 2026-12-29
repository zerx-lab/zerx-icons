// 构建静态站点到 dist:四个页面,加上「全部图标」页的数据。
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { loadIcons } from "../compiler/ir.ts";
import { dataFiles } from "./data.ts";

const site = import.meta.dir;
const outdir = join(site, "dist");
await rm(outdir, { recursive: true, force: true });
await Bun.build({
  entrypoints: ["index.html", "icons/index.html", "effects/index.html", "docs/index.html"].map((page) => join(site, page)),
  root: site,
  outdir,
  minify: true,
});
const files = dataFiles(await loadIcons());
await Promise.all([...files].map(([path, body]) => Bun.write(join(outdir, "data", path), body)));
console.log(`site/dist: 4 个页面,${files.size} 个数据文件`);
