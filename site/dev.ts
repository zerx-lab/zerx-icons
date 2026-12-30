// 预览服务器。图标源、组件的 meta.json 与示例代码在启动时读入,改动后需重启。
import { join, sep } from "node:path";
import { loadIcons, ROOT } from "../compiler/ir.ts";
import { generate } from "./components/generate.ts";
import { TARGETS } from "./components/options.ts";
import { dataFiles } from "./data.ts";
import docs from "./docs/index.html";
import effects from "./effects/index.html";
import icons from "./icons/index.html";
import home from "./index.html";

const port = Number(process.env["PORT"] ?? 3000);
// 同一端口可以分别监听 IPv4 与 IPv6 而不报错,localhost 会连到先启动的旧服务,所以先探测。
const occupied = await Bun.connect({ hostname: "localhost", port, socket: { data() {} } }).then(
  (socket) => {
    socket.end();
    return true;
  },
  () => false,
);
if (occupied) {
  console.error(`端口 ${port} 已被占用。先停掉旧的预览(lsof -nP -iTCP:${port} -sTCP:LISTEN),或用 PORT 指定其他端口。`);
  process.exit(1);
}

const files = dataFiles(await loadIcons());

const { pages, code } = await generate(join(import.meta.dir, ".pages"));
const components = Object.fromEntries(
  await Promise.all(
    pages.map(async ({ route, file }) => {
      // 页面文件在启动时才生成,路径只能运行时给出。
      const { default: page } = (await import(file)) as { default: Bun.HTMLBundle };
      return [
        [`/${route}`, page],
        [`/${route.slice(0, -1)}`, Response.redirect(`/${route}`, 301)],
      ] as const;
    }),
  ).then((entries) => entries.flat()),
);
const sources = Object.fromEntries([...code].map(([path, body]) => [`/${path}`, new Response(body, { headers: { "Content-Type": "application/json" } })]));

/** 与发布后相同的地址:`/live/<target>/…` 取自该示例应用的 dist。 */
async function live(request: Request) {
  const [, , target = "", ...rest] = new URL(request.url).pathname.split("/");
  const directory = join(ROOT, "examples", `ui-${target}`, "dist");
  const path = join(directory, decodeURIComponent(rest.join("/")) || "index.html");
  const file = Bun.file(path);
  if (!TARGETS.some(({ id }) => id === target) || !path.startsWith(directory + sep) || !(await file.exists())) return new Response(null, { status: 404 });
  // 文件名不带 hash,不写明的话浏览器会一直用旧的构建结果。
  return new Response(file, { headers: { "Cache-Control": "no-cache" } });
}

const server = Bun.serve({
  port,
  development: true,
  routes: {
    ...components,
    ...sources,
    "/live/*": live,
    "/": home,
    "/icons": Response.redirect("/icons/", 301),
    "/icons/": icons,
    "/effects": Response.redirect("/effects/", 301),
    "/effects/": effects,
    "/docs": Response.redirect("/docs/", 301),
    "/docs/": docs,
    "/data/*": (request) => {
      const body = files.get(new URL(request.url).pathname.slice("/data/".length));
      return body === undefined ? new Response(null, { status: 404 }) : new Response(body, { headers: { "Content-Type": "application/json" } });
    },
  },
  fetch: () => new Response(null, { status: 404 }),
});
console.log(server.url.href);
