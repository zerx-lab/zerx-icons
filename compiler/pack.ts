// bun run pack   把各 npm 包打成 dist/<name>.tgz,供其他项目从本地安装
//
// 不能直接安装 packages/ 里的目录:core 是工作区依赖,外面解析不到;软链还会带进第二份框架。
// 因此把 core 放进每个框架包,导入改成相对路径,一个 tgz 就能装。
// 不用 bundledDependencies:bun 仍会去注册表找它。发布到 npm 后 core 是普通依赖,不需要这一步。
import { mkdir, mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $ } from "bun";
import core from "../packages/core/package.json" with { type: "json" };
import { ROOT } from "./ir.ts";

/** `@zerx-icons/core`、`…/line` 与 `…/line/folder` 三种写法。 */
const CORE_IMPORT = /"@zerx-icons\/core((?:\/[a-z0-9-]+)*)"/g;

/** 按 core 的 `exports` 找到入口对应的文件。 */
function corePath(entry: string): string {
  const targets: Record<string, string | { default: string }> = core.exports;
  const [, directory = "", name = ""] = /^(.*\/)([^/]+)$/.exec(`.${entry}`) ?? [];
  const target = targets[`.${entry}`] ?? targets[`${directory}*`];
  const file = (typeof target === "string" ? target : target?.default)?.replace("*", name);
  if (!file) throw new Error(`@zerx-icons/core 没有入口 ${entry}`);
  return file.replace("./", "./core/");
}
const out = join(ROOT, "dist");
await rm(out, { recursive: true, force: true });
await mkdir(out);
const work = await mkdtemp(join(tmpdir(), "zerx-icons-"));

/** 按包自己的 `files` 清单打包后解开。 */
async function unpack(name: string): Promise<string> {
  const archive = join(work, `${name}.tgz`);
  const directory = join(work, name);
  await mkdir(directory);
  await $`bun pm pack --filename ${archive}`.cwd(join(ROOT, "packages", name)).quiet();
  await $`tar -xzf ${archive} -C ${directory}`;
  return join(directory, "package");
}

try {
  const coreDirectory = await unpack("core");
  for (const name of ["core", "react", "vue", "svelte", "solid", "svg"]) {
    const directory = name === "core" ? coreDirectory : await unpack(name);
    const manifest = Bun.file(join(directory, "package.json"));
    const { dependencies, ...content } = await manifest.json();
    if (dependencies) {
      await Bun.write(manifest, `${JSON.stringify(content, null, 2)}\n`);
      // 框架包的文件都在包的根目录,相对路径因此固定。
      for (const file of await readdir(directory)) {
        if (!/\.(js|ts|svelte)$/.test(file)) continue;
        const source = Bun.file(join(directory, file));
        const local = (await source.text()).replace(CORE_IMPORT, (_, entry: string) => `"${corePath(entry)}"`);
        await Bun.write(source, local);
      }
      await $`cp -R ${coreDirectory} ${join(directory, "core")}`;
    }
    await $`tar -czf ${join(out, `${name}.tgz`)} -C ${join(directory, "..")} package`;
    console.log(`dist/${name}.tgz`);
  }
} finally {
  await rm(work, { recursive: true });
}
