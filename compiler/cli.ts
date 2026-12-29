// bun compiler/cli.ts build   生成全部目标
// bun compiler/cli.ts check   重新生成并与仓库内容比对,有差异即失败
import { readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import fluxdown from "../packages/fluxdown/package.json" with { type: "json" };
import { BADGES } from "./badges.ts";
import { checkDesign } from "./design.ts";
import { emitFluxdown } from "./emit/fluxdown.ts";
import { emitGpui } from "./emit/gpui.ts";
import { emitNsh } from "./emit/nsh.ts";
import { emitWeb } from "./emit/web.ts";
import { loadIcons, ROOT } from "./ir.ts";
import { checkMotion } from "./motion.ts";
import { checkPaint } from "./paint.ts";

const command = process.argv[2];
if (command !== "build" && command !== "check") {
  console.error("用法:bun compiler/cli.ts build|check");
  process.exit(2);
}

const icons = await loadIcons();
const problems = icons.flatMap(({ name, meta, svg, motion }) => [
  ...checkDesign(svg).map((problem) => `${name}/${problem}`),
  ...checkMotion(svg, motion).map((problem) => `${name}/${problem}`),
  ...(svg.color ? checkPaint(svg.color, meta.multicolor ?? false).map((problem) => `${name}/color: ${problem}`) : []),
]);
if (problems.length > 0) {
  console.error(`${problems.length} 处不符合设计规范(docs/icon-design.md):\n${problems.join("\n")}`);
  process.exit(1);
}
const files = new Map([...emitFluxdown(icons, fluxdown.version), ...emitWeb(icons, BADGES), ...emitNsh(icons), ...emitGpui(icons, BADGES)]);
/** 每个图标一个文件的目录:图标改名或删除后,旧文件要清掉。 */
const PER_ICON = ["packages/core/icons", "packages/svg/icons"];
const stale: string[] = [];
for (const [path, content] of files) {
  const file = Bun.file(join(ROOT, path));
  if (command === "build") await Bun.write(file, content);
  else if (!(await file.exists()) || (await file.text()) !== content) stale.push(path);
}
for (const directory of PER_ICON) {
  for (const entry of await readdir(join(ROOT, directory), { recursive: true, withFileTypes: true })) {
    const path = join(entry.parentPath, entry.name);
    const relative = path.slice(ROOT.length + 1);
    if (!entry.isFile() || files.has(relative)) continue;
    if (command === "build") await rm(path);
    else stale.push(relative);
  }
}
if (stale.length > 0) {
  console.error(`以下生成物已过期,请运行 bun run build:\n${stale.join("\n")}`);
  process.exit(1);
}
console.log(`${command}: ${icons.length} 个图标,${files.size} 个文件`);
