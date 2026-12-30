// 构建官网嵌入用的 wasm:cargo(按体积优化)→ wasm-bindgen → wasm-opt → gzip,产物在 dist/。
import { $ } from "bun";
import { cp, exists, mkdir, rm } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const dist = join(root, "dist");
const TARGET = "wasm32-unknown-unknown";
const CRATE = "zerx_ui_gpui_example";
// Cloudflare Pages 的单文件上限。
const LIMIT = 25 * 1024 * 1024;

$.cwd(root);
// 默认 1 MiB 的栈装不下 gpui 较深的渲染树。
await $`cargo rustc --release --lib --target ${TARGET} --crate-type cdylib -- -C link-arg=-zstack-size=8388608`;
const { target_directory: targetDirectory } = (await $`cargo metadata --format-version 1 --no-deps`.json()) as {
  target_directory: string;
};

const staging = join(targetDirectory, "bindgen");
await rm(staging, { recursive: true, force: true });
const bindgen = await wasmBindgen();
await $`${bindgen} ${join(targetDirectory, TARGET, "release", `${CRATE}.wasm`)} --target web --no-typescript --out-dir ${staging} --out-name app`;

let wasmPath = join(staging, "app_bg.wasm");
const wasmOpt = Bun.which("wasm-opt");
if (wasmOpt) {
  const optimized = join(staging, "app_opt.wasm");
  await $`${wasmOpt} -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-multivalue --enable-reference-types ${wasmPath} -o ${optimized}`;
  wasmPath = optimized;
} else {
  console.warn("wasm-opt 不在 PATH 里,跳过");
}

const wasm = await Bun.file(wasmPath).bytes();
const compressed = Bun.gzipSync(wasm, { level: 9 });
const script = await Bun.file(join(staging, "app.js")).bytes();
const wasmName = `app-${hash(compressed)}.wasm.gz`;
const scriptName = `app-${hash(script)}.js`;

console.log(`wasm ${megabytes(wasm.length)},gzip 后 ${megabytes(compressed.length)}`);
if (compressed.length > LIMIT) {
  console.error(`${wasmName} 超过单文件上限 ${megabytes(LIMIT)}`);
  process.exit(1);
}

await rm(dist, { recursive: true, force: true });
await mkdir(dist, { recursive: true });
const html = await Bun.file(join(root, "web", "index.html")).text();
await Promise.all([
  Bun.write(join(dist, wasmName), compressed),
  Bun.write(join(dist, scriptName), script),
  Bun.write(join(dist, "index.html"), html.replaceAll("__JS__", scriptName).replaceAll("__WASM__", wasmName)),
]);
// 依赖里带内联 JS 时,胶水代码按相对路径引用这个目录。
const snippets = join(staging, "snippets");
if (await exists(snippets)) await cp(snippets, join(dist, "snippets"), { recursive: true });

/** 版本与 Cargo.lock 一致的 wasm-bindgen CLI;PATH 里的对不上时装一份到 target 下,不动全局的。 */
async function wasmBindgen(): Promise<string> {
  const lock = Bun.TOML.parse(await Bun.file(join(root, "Cargo.lock")).text()) as {
    package: { name: string; version: string }[];
  };
  const version = lock.package.find(({ name }) => name === "wasm-bindgen")?.version;
  if (!version) throw new Error("Cargo.lock 里没有 wasm-bindgen");

  const prefix = join(targetDirectory, `wasm-bindgen-${version}`);
  const local = join(prefix, "bin", "wasm-bindgen");
  for (const binary of ["wasm-bindgen", local]) {
    const { stdout, exitCode } = await $`${binary} --version`.nothrow().quiet();
    if (exitCode === 0 && stdout.toString().trim() === `wasm-bindgen ${version}`) return binary;
  }
  await $`cargo install wasm-bindgen-cli --version ${version} --locked --root ${prefix}`;
  return local;
}

function hash(bytes: Uint8Array): string {
  return new Bun.CryptoHasher("sha256").update(bytes).digest("hex").slice(0, 10);
}

function megabytes(bytes: number): string {
  return `${(bytes / 1024 / 1024).toFixed(2)} MiB`;
}
