// 打包网页版到 dist/。nsh 打网页包时用的已经是体积优先的 `web` profile
// (opt-level z、fat LTO、codegen-units 1、strip、panic abort),文件名也自带内容哈希。
import { $ } from "bun";
import { readdir, rename, rm } from "node:fs/promises";
import { dirname, join } from "node:path";

const root = import.meta.dir;
const out = join(root, ".nsh/web-out");
const dist = join(root, "dist");
// Cloudflare Pages 的单文件上限
const LIMIT = 25 * 1024 * 1024;

await rm(out, { recursive: true, force: true });
await $`nsh package --target web --out ${out}`.cwd(root).env({ ...process.env, PATH: await toolPath() });

const pages = await Array.fromAsync(new Bun.Glob("**/index.html").scan({ cwd: out }));
if (pages.length !== 1) throw new Error(`expected one index.html in ${out}, found ${pages.length}`);
await rm(dist, { recursive: true, force: true });
await rename(join(out, dirname(pages[0]!)), dist);

let total = 0;
let reported = false;
for (const file of await readdir(dist, { recursive: true, withFileTypes: true })) {
  if (!file.isFile()) continue;
  const path = join(file.parentPath, file.name);
  // Cloudflare 自己压缩,用不到预先压好的副本。
  if (/\.(br|gz)$/.test(file.name)) {
    await rm(path);
    continue;
  }
  // 启动失败时应用自己发不出消息,由启动脚本告诉官网。
  if (/^nsh-start\..+\.js$/.test(file.name)) {
    const marker = "function fail(title, detail) {";
    const text = await Bun.file(path).text();
    if (!text.includes(marker)) throw new Error(`${file.name} no longer contains ${JSON.stringify(marker)}`);
    await Bun.write(
      path,
      text.replace(marker, () => `${marker}\n  if (parent !== window) parent.postMessage({ type: "zerx:error", message: String(detail) }, location.origin);`),
    );
    reported = true;
  }
  const size = Bun.file(path).size;
  if (size > LIMIT) throw new Error(`${file.name} is ${mib(size)}, over the 25 MiB limit`);
  if (file.name.endsWith(".wasm")) console.log(`${file.name}: ${mib(size)} raw, ${mib(Bun.gzipSync(await Bun.file(path).bytes()).length)} gzip`);
  total += size;
}
if (!reported) throw new Error("no nsh-start script in the packaged site");
console.log(`dist: ${mib(total)}`);

/** nsh 按名字调用 `llvm-ar`;Homebrew 的 llvm 不进 PATH,这里替它找。 */
async function toolPath(): Promise<string> {
  const path = process.env.PATH ?? "";
  if (Bun.which("llvm-ar")) return path;
  for (const kegs of ["/opt/homebrew/opt", "/usr/local/opt"]) {
    for (const keg of await readdir(kegs).catch(() => [])) {
      const bin = join(kegs, keg, "bin");
      if (keg.startsWith("llvm") && (await Bun.file(join(bin, "llvm-ar")).exists())) return `${path}:${bin}`;
    }
  }
  throw new Error("llvm-ar not found: install LLVM (brew install llvm)");
}

function mib(bytes: number) {
  return `${(bytes / 1024 / 1024).toFixed(2)} MiB`;
}
