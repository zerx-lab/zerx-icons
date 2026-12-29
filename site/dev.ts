// 预览服务器。图标源在启动时读入,改动后需重启。
import { loadIcons } from "../compiler/ir.ts";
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
const server = Bun.serve({
  port,
  development: true,
  routes: {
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
});
console.log(server.url.href);
