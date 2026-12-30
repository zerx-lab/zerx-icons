// bun run pack   把各 npm 包打成 dist/<name>.tgz,供其他项目从本地安装
//
// 不能直接安装 packages/ 里的目录:core 是工作区依赖,外面解析不到;软链还会带进第二份框架。
// 因此把 core 放进每个框架包,导入改成相对路径,一个 tgz 就能装。
// 不用 bundledDependencies:bun 仍会去注册表找它。发布到 npm 后 core 是普通依赖,不需要这一步。
//
// 组件库的包(ui-*)不做内联:ui-core 是框架包的普通依赖,安装时两个 tgz 一起装。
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

/** Vite 预打包依赖时解析不了 `.svelte.ts` 里的类型标注,所以 Svelte 包发编译后的 JS 与类型声明。 */
async function packSvelte() {
  const directory = await unpack("ui-svelte");
  await $`bunx svelte-package -i src -o ${join(directory, "dist")}`.cwd(join(ROOT, "packages", "ui-svelte")).quiet();
  await rm(join(directory, "src"), { recursive: true });
  const manifest = Bun.file(join(directory, "package.json"));
  const { exports, scripts: _, devDependencies: __, ...content } = await manifest.json();
  const compiled = Object.fromEntries(
    Object.entries<string | { default: string }>(exports).map(([entry, target]) => {
      const path = (typeof target === "string" ? target : target.default).replace("./src/", "./dist/").replace(/\.ts$/, "");
      return [entry, { types: `${path}.d.ts`, svelte: `${path}.js`, default: `${path}.js` }];
    }),
  );
  await Bun.write(manifest, `${JSON.stringify({ ...content, files: ["dist"], exports: compiled }, null, 2)}\n`);
  await $`tar -czf ${join(out, "ui-svelte.tgz")} -C ${join(directory, "..")} package`;
  console.log("dist/ui-svelte.tgz");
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
  // `bun pm pack` 会把 `workspace:*` 换成实际版本号。
  for (const name of ["ui-core", "ui-react", "ui-vue", "ui-solid"]) {
    await $`bun pm pack --filename ${join(out, `${name}.tgz`)}`.cwd(join(ROOT, "packages", name)).quiet();
    console.log(`dist/${name}.tgz`);
  }
  await packSvelte();
} finally {
  await rm(work, { recursive: true });
}
