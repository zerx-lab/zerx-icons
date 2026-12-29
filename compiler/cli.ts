// bun compiler/cli.ts build   生成全部目标
// bun compiler/cli.ts check   重新生成并与仓库内容比对,有差异即失败
import { join } from "node:path";
import fluxdown from "../packages/fluxdown/package.json" with { type: "json" };
import { checkDesign } from "./design.ts";
import { emitFluxdown } from "./emit/fluxdown.ts";
import { loadIcons, ROOT } from "./ir.ts";
import { checkPaint } from "./paint.ts";

const command = process.argv[2];
if (command !== "build" && command !== "check") {
  console.error("用法:bun compiler/cli.ts build|check");
  process.exit(2);
}

const icons = await loadIcons();
const problems = icons.flatMap(({ name, meta, svg }) => [
  ...checkDesign(svg).map((problem) => `${name}/${problem}`),
  ...(svg.color ? checkPaint(svg.color, meta.multicolor ?? false).map((problem) => `${name}/color: ${problem}`) : []),
]);
if (problems.length > 0) {
  console.error(`${problems.length} 处不符合设计规范(docs/icon-design.md):\n${problems.join("\n")}`);
  process.exit(1);
}
const files = emitFluxdown(icons, fluxdown.version);
const stale: string[] = [];
for (const [path, content] of files) {
  const file = Bun.file(join(ROOT, path));
  if (command === "build") await Bun.write(file, content);
  else if (!(await file.exists()) || (await file.text()) !== content) stale.push(path);
}
if (stale.length > 0) {
  console.error(`以下生成物已过期,请运行 bun run build:\n${stale.join("\n")}`);
  process.exit(1);
}
console.log(`${command}: ${icons.length} 个图标,${files.size} 个文件`);
