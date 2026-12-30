/** 官网内嵌预览与本地调试页共用的部分,四个 Web 框架一致。协议见 `docs/components.md`。 */
import { setReducedMotion, setTimeScale } from "./motion";

export interface LiveConfig {
  theme: "light" | "dark";
  accent: string;
  radius: "sharp" | "rounded" | "pill";
  size: "default" | "compact";
}

export interface LiveHandle {
  update(config: LiveConfig, props?: Record<string, unknown>): void;
  unmount(): void;
}

export type Mount = (
  host: HTMLElement,
  component: string,
  demo: string,
  config: LiveConfig,
  props?: Record<string, unknown>,
) => LiveHandle;

export interface LiveScope {
  /** 弹层挂到这里:它和 `host` 带同样的配置。 */
  portal: HTMLElement;
  apply(config: LiveConfig): void;
  destroy(): void;
}

function applyConfig(node: HTMLElement, config: LiveConfig): void {
  node.setAttribute("data-zx-theme", config.theme);
  node.setAttribute("data-zx-radius", config.radius);
  node.setAttribute("data-zx-size", config.size);
  node.style.setProperty("--zx-accent", config.accent);
}

export function liveScope(host: HTMLElement, config: LiveConfig): LiveScope {
  // 挂在 body 上,弹层才不会被预览卡片裁掉。
  const portal = document.createElement("div");
  portal.setAttribute("data-zx-portal", "");
  document.body.append(portal);
  const apply = (next: LiveConfig) => {
    applyConfig(host, next);
    applyConfig(portal, next);
  };
  apply(config);
  return {
    portal,
    apply,
    destroy() {
      portal.remove();
      for (const name of ["data-zx-theme", "data-zx-radius", "data-zx-size"]) host.removeAttribute(name);
      host.style.removeProperty("--zx-accent");
    },
  };
}

/** `modules` 是 `import.meta.glob("./demos/*\/*")` 的结果;找不到示例直接抛错。 */
export function findDemo<M>(modules: Record<string, () => Promise<M>>, component: string, demo: string): () => Promise<M> {
  const prefix = `./demos/${component}/${demo}.`;
  const path = Object.keys(modules).find((key) => key.startsWith(prefix));
  const load = path === undefined ? undefined : modules[path];
  if (!load) throw new Error(`没有示例 ${component}/${demo}`);
  return load;
}

/** 构建产物的样式表在 `live.js` 旁边,挂载前先载入,避免无样式的一帧。 */
export function loadStylesheet(href: string): Promise<void> {
  let link = document.querySelector<HTMLLinkElement>(`link[href="${href}"]`);
  if (link?.sheet) return Promise.resolve();
  if (!link) {
    link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = href;
    document.head.append(link);
  }
  // 使用方的 `lib` 可能只到 ES2022,没有 Promise.withResolvers,只能用构造函数写法。
  return new Promise((resolve) => {
    link.addEventListener("load", () => resolve(), { once: true });
    link.addEventListener("error", () => resolve(), { once: true });
  });
}

/**
 * 本地调试页。查询参数:`component`、`demo`、`theme`、`accent`、`radius`、`size`、
 * `props`(JSON)、`speed`(如 `0.1`)、`reduced`(`1`)。不带 `component` 时列出全部示例。
 */
export function runDevPage(mount: Mount, paths: readonly string[]): void {
  const query = new URLSearchParams(location.search);
  const host = document.getElementById("root");
  if (!host) throw new Error("调试页缺少 #root");
  const config: LiveConfig = {
    theme: (query.get("theme") ?? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")) as LiveConfig["theme"],
    accent: query.get("accent") ?? "#6B97FF",
    radius: (query.get("radius") ?? "rounded") as LiveConfig["radius"],
    size: (query.get("size") ?? "default") as LiveConfig["size"],
  };
  document.documentElement.setAttribute("data-zx-theme", config.theme);
  document.body.style.cssText =
    "margin:0;padding:24px;font-family:system-ui,sans-serif;background:var(--zx-background);color:var(--zx-foreground)";
  const speed = Number(query.get("speed") ?? 1);
  if (speed > 0) setTimeScale(speed);
  if (query.get("reduced") === "1") setReducedMotion(true);

  const component = query.get("component");
  if (component) {
    const props = query.get("props");
    mount(host, component, query.get("demo") ?? "playground", config, props ? (JSON.parse(props) as Record<string, unknown>) : undefined);
    return;
  }
  const list = document.createElement("ul");
  for (const path of paths) {
    const match = /\/demos\/([^/]+)\/([^/.]+)\./.exec(path);
    if (!match) continue;
    const [, name = "", id = ""] = match;
    const link = document.createElement("a");
    const next = new URLSearchParams(query);
    next.set("component", name);
    next.set("demo", id);
    link.href = `?${next}`;
    link.textContent = `${name} / ${id}`;
    const item = document.createElement("li");
    item.append(link);
    list.append(item);
  }
  host.replaceChildren(list);
  // 还没有示例文件时给出提示。
  if (!list.childElementCount) host.textContent = "src/demos/ 下还没有示例。";
}
