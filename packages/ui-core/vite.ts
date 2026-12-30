import type { UserConfig } from "vite";

/** 示例工程的公共配置:产物是 `dist/live.js`、`dist/live.css` 和按需加载的示例分块。 */
export function liveConfig(entry: string, command: "build" | "serve"): UserConfig {
  return {
    base: "./",
    // 库模式不替换它,产物要能直接在页面里跑。
    define: command === "build" ? { "process.env.NODE_ENV": JSON.stringify("production") } : {},
    build: {
      lib: { entry, formats: ["es"], fileName: () => "live.js", cssFileName: "live" },
      outDir: "dist",
      emptyOutDir: true,
    },
  };
}
