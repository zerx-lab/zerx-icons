// 预览服务器。图标源在启动时读入,改动后需重启。
import { loadIcons } from "../compiler/ir.ts";
import { dataFiles } from "./data.ts";
import icons from "./icons/index.html";
import home from "./index.html";

const files = dataFiles(await loadIcons());
const server = Bun.serve({
  port: Number(process.env["PORT"] ?? 3000),
  development: true,
  routes: {
    "/": home,
    "/icons": Response.redirect("/icons/", 301),
    "/icons/": icons,
    "/data/*": (request) => {
      const body = files.get(new URL(request.url).pathname.slice("/data/".length));
      return body === undefined ? new Response(null, { status: 404 }) : new Response(body, { headers: { "Content-Type": "application/json" } });
    },
  },
});
console.log(server.url.href);
