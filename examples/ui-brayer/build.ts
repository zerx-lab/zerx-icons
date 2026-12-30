// 把示例应用编译成网页版,输出到 dist/。
//
//   bun examples/ui-brayer/build.ts
//
// wasm 以 gzip 形式发布(<name>-<hash>.wasm.gz),页面用 DecompressionStream 解压后实例化;
// Cloudflare Pages 单个文件不能超过 25 MiB。
import { $ } from "bun";
import { cp, mkdir, readdir, rm, stat } from "node:fs/promises";
import { join } from "node:path";

type Package = { name: string; version: string };

const LIMIT = 25 * 1024 * 1024;
const NAME = "zerx-ui-brayer";
const CRATE = "zerx-ui-brayer-demo";
const LIB = CRATE.replaceAll("-", "_");
const TRIPLE = "wasm32-unknown-unknown";

const root = import.meta.dir;
// 在这个目录里调用 cargo,rust-toolchain.toml 和 .cargo/config.toml 才生效。
$.cwd(root);

await $`rustup target add ${TRIPLE}`.quiet();
await $`cargo rustc -p ${CRATE} --lib --crate-type cdylib --target ${TRIPLE} --release`;

const metadata: { packages: Package[]; target_directory: string } =
	await $`cargo metadata --format-version 1 --locked`.quiet().json();
const target = metadata.target_directory;

/** wasm-bindgen CLI 的版本必须和 Cargo.lock 里的一致。 */
async function wasmBindgen(): Promise<string> {
	const wanted = metadata.packages.find(p => p.name === "wasm-bindgen")?.version;
	if (!wanted) throw new Error("wasm-bindgen is not in Cargo.lock");
	const own = join(target, "tools", `wasm-bindgen-${wanted}`);
	for (const bin of ["wasm-bindgen", join(own, "bin/wasm-bindgen")]) {
		const have = await $`${bin} --version`.quiet().nothrow();
		if (have.exitCode === 0 && have.text().trim().endsWith(` ${wanted}`)) return bin;
	}
	await $`cargo install wasm-bindgen-cli --version ${wanted} --locked --root ${own}`;
	return join(own, "bin/wasm-bindgen");
}

const work = join(target, "web-bindgen");
await rm(work, { recursive: true, force: true });
const bindgen = await wasmBindgen();
await $`${bindgen} --target web --no-typescript --out-name ${NAME} --out-dir ${work} ${join(target, TRIPLE, "release", `${LIB}.wasm`)}`;

const module = join(work, `${NAME}_bg.wasm`);
if (Bun.which("wasm-opt")) {
	const features = [
		"--enable-simd",
		"--enable-bulk-memory",
		"--enable-nontrapping-float-to-int",
		"--enable-sign-ext",
		"--enable-mutable-globals",
		"--enable-reference-types",
		"--enable-multivalue",
	];
	await $`wasm-opt -Oz ${features} -o ${module} ${module}`;
} else {
	console.warn("wasm-opt not found: the module is not size-optimized further (brew install binaryen)");
}

function hashed(extension: string, bytes: Uint8Array): string {
	const hash = new Bun.CryptoHasher("sha256").update(bytes).digest("hex").slice(0, 10);
	return `${NAME}-${hash}.${extension}`;
}

const out = join(root, "dist");
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

const wasm = await Bun.file(module).bytes();
const packed = Bun.gzipSync(wasm, { level: 9 });
const wasmName = hashed("wasm.gz", packed);
await Bun.write(join(out, wasmName), packed);

const script = await Bun.file(join(work, `${NAME}.js`)).bytes();
const jsName = hashed("js", script);
await Bun.write(join(out, jsName), script);
// 依赖里带 inline_js 时,胶水代码按相对路径引用 snippets/。
if ((await readdir(work)).includes("snippets")) {
	await cp(join(work, "snippets"), join(out, "snippets"), { recursive: true });
}

const page = await Bun.file(join(root, "web/index.html")).text();
await Bun.write(join(out, "index.html"), page.replaceAll("@JS@", jsName).replaceAll("@WASM@", wasmName));

// 内置字体的授权文本随产物分发。
const fonts = join(root, "../../crates/ui-brayer/fonts");
for (const license of ["Inter-OFL.txt", "IoskeleyMono-OFL.txt"]) {
	await cp(join(fonts, license), join(out, license));
}

const mib = (bytes: number) => `${(bytes / 1024 / 1024).toFixed(2)} MiB`;
console.log(`${out}\nwasm: ${mib(wasm.byteLength)} raw, ${mib(packed.byteLength)} gzip`);
for (const entry of await readdir(out, { recursive: true })) {
	const info = await stat(join(out, entry));
	if (info.isFile() && info.size > LIMIT) {
		throw new Error(`${entry} is ${mib(info.size)}, above the 25 MiB per-file limit`);
	}
}
