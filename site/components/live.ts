// 组件预览:进入视口才创建,离开即销毁。
// Web 目标把 /live/<fw>/live.js 直接挂进页面;原生目标是 /live/<target>/index.html 的 iframe,
// 最多同时保留 4 个(每个都带一份 wasm 与 GPU 上下文)。协议见 docs/components.md。
import { create } from "../shared.ts";
import type { LiveConfig, Target } from "./options.ts";
import { choose, config, framework, subscribe, targetOf } from "./settings.ts";
import { both } from "./ui.ts";

const MAX_FRAMES = 4;
const LOADING_DELAY = 160;
const RESPONSE_TIMEOUT = 20_000;

export const siteRoot = new URL(document.body.dataset["root"] ?? "./", location.href);

interface WebHandle {
  update(config: LiveConfig, props?: Record<string, unknown>): void;
  unmount(): void;
}
interface WebModule {
  mount(host: HTMLElement, component: string, demo: string, config: LiveConfig, props?: Record<string, unknown>): WebHandle;
}

export interface MountedPreview {
  setProps(props: Record<string, unknown>): void;
}

/** 这次构建包含预览的目标。静态托管会用首页应答不存在的地址,不能靠请求来判断。 */
const built = (document.documentElement.dataset["previews"] ?? "").split(" ") as Target[];

interface Running {
  update(): void;
  destroy(): void;
}

interface Preview {
  stage: HTMLElement;
  component: string;
  /** 有这个组件的目标,构建时算好。 */
  support: Target[];
  demo: string;
  props?: Record<string, unknown>;
  visible: boolean;
  /** 读者点过“运行”的时刻,名额不够时优先。 */
  requested: number;
  running?: Running;
  paused?: HTMLElement;
}

const sources = new Map<string, Promise<Record<string, string>>>();
/** 某组件在某目标下的示例代码(构建时高亮好),键是示例 id;没写的示例没有键。 */
export function loadSources(component: string, target: Target): Promise<Record<string, string>> {
  const url = new URL(`components/${component}/code/${target}.json`, siteRoot).href;
  let loading = sources.get(url);
  if (!loading) {
    loading = fetch(url).then((response) => {
      if (!response.ok) throw new Error(`${response.status}`);
      return response.json() as Promise<Record<string, string>>;
    });
    sources.set(url, loading);
    // 失败的请求不缓存,下次再试。
    loading.catch(() => sources.delete(url));
  }
  return loading;
}

/** 示例还没写时各目标报的文字都不一样,按构建时有没有它的源码来判断。 */
const failureTitle = ({ component, demo }: Preview, target: Target) =>
  loadSources(component, target).then(
    (byDemo) => both(Object.hasOwn(byDemo, demo) ? "previewFailed" : "previewNone"),
    () => both("previewFailed"),
  );

const found = new Map<string, Promise<boolean>>();
/** 这次构建里有没有某个文件。`--allow-missing` 时目标可能整个缺席。 */
function exists(url: string): Promise<boolean> {
  let result = found.get(url);
  if (!result) {
    result = fetch(url, { method: "HEAD" }).then(
      (response) => response.ok,
      () => false,
    );
    found.set(url, result);
  }
  return result;
}

const stylesheets = new Map<string, Promise<void>>();
/** Web 目标的样式若单独打包成 live.css,挂载前先加载好。 */
function stylesheet(url: string): Promise<void> {
  let loaded = stylesheets.get(url);
  if (!loaded) {
    loaded = exists(url).then((present) => {
      if (!present) return;
      const { promise, resolve } = Promise.withResolvers<void>();
      const link = create("link");
      link.rel = "stylesheet";
      link.href = url;
      link.onload = link.onerror = () => resolve();
      document.head.append(link);
      return promise;
    });
    stylesheets.set(url, loaded);
  }
  return loaded;
}

/** 覆盖在预览上的状态:超过 160ms 才显示加载中;出错时给出说明与换框架的链接,原始报错收在详细信息里。 */
function status({ stage, support }: Preview) {
  const layer = create("div", "status");
  layer.role = "status";
  stage.append(layer);
  let loading = window.setTimeout(() => layer.append(create("span", "spinner"), create("span", "", both("previewLoading"))), LOADING_DELAY);
  const clear = () => {
    window.clearTimeout(loading);
    layer.replaceChildren();
  };
  return {
    ready: clear,
    fail(reason: Node, detail?: string) {
      clear();
      layer.append(create("p", "", reason));
      if (detail) layer.append(create("details", "", create("summary", "", both("previewDetails")), create("code", "", detail)));
      const other = support.find((target) => target !== framework() && built.includes(target));
      if (!other) return;
      const link = create("a", "button", both("tryFramework", { name: targetOf(other).name }));
      link.href = `?framework=${other}`;
      link.addEventListener("click", (event) => {
        event.preventDefault();
        choose("framework", other);
      });
      layer.append(link);
    },
    remove() {
      clear();
      layer.remove();
    },
  };
}

/** 所选目标还没有这个组件,或这次构建没有它的预览:直接说明,不加载目标的代码。 */
function runPending(preview: Preview, target: Target): Running {
  const view = status(preview);
  view.fail(both(preview.support.includes(target) ? "previewMissing" : "previewPending", { name: targetOf(target).name }));
  return { update() {}, destroy: view.remove };
}

function runWeb(preview: Preview, target: Target): Running {
  const view = status(preview);
  const base = new URL(`live/${target}/`, siteRoot);
  const host = create("div", "mount");
  let handle: WebHandle | undefined;
  let destroyed = false;
  const fail = (error: unknown) => {
    host.remove();
    void failureTitle(preview, target).then((title) => {
      if (!destroyed) view.fail(title, error instanceof Error ? error.message : String(error));
    });
  };

  (async () => {
    const entry = new URL("live.js", base).href;
    if (!(await exists(entry))) return view.fail(both("previewMissing", { name: targetOf(target).name }));
    await stylesheet(new URL("live.css", base).href);
    // 路径只有运行时知道,由目标框架决定。
    const module = (await import(entry)) as WebModule;
    if (destroyed) return;
    preview.stage.prepend(host);
    handle = module.mount(host, preview.component, preview.demo, config(), preview.props);
    view.ready();
  })().catch((error: unknown) => {
    if (!destroyed) fail(error);
  });

  return {
    update() {
      try {
        handle?.update(config(), preview.props);
      } catch (error) {
        fail(error);
      }
    },
    destroy() {
      destroyed = true;
      handle?.unmount();
      host.remove();
      view.remove();
    },
  };
}

/** 存活的 iframe 与它的消息处理函数。 */
const frames = new Map<HTMLIFrameElement, (message: { type?: unknown; message?: unknown }) => void>();
window.addEventListener("message", (event) => {
  if (event.origin !== location.origin || !event.data) return;
  for (const [frame, receive] of frames) if (frame.contentWindow === event.source) return receive(event.data);
});

function runFrame(preview: Preview, target: Target): Running {
  const view = status(preview);
  const url = new URL(`live/${target}/index.html`, siteRoot);
  const frame = create("iframe");
  frame.title = `${preview.component}: ${preview.demo}`;
  frame.allow = "clipboard-read; clipboard-write";
  frame.dataset["loading"] = "";
  let ready = false;
  let destroyed = false;
  let timeout = 0;
  const drop = () => {
    window.clearTimeout(timeout);
    frames.delete(frame);
    frame.remove();
  };
  const post = () => {
    const settings = config();
    // 与页面一致的 color-scheme,否则浏览器会给 iframe 垫一层不透明底色。
    frame.style.colorScheme = settings.theme;
    if (ready) frame.contentWindow?.postMessage({ type: "zerx:config", config: settings, props: preview.props }, location.origin);
  };

  (async () => {
    if (!(await exists(url.href))) return view.fail(both("previewMissing", { name: targetOf(target).name }));
    if (destroyed) return;
    const query = new URLSearchParams({ component: preview.component, demo: preview.demo, ...config() });
    if (preview.props) query.set("props", JSON.stringify(preview.props));
    url.search = String(query);
    frames.set(frame, ({ type, message }) => {
      if (type === "zerx:error") {
        drop();
        void failureTitle(preview, target).then((title) => {
          if (!destroyed) view.fail(title, String(message));
        });
        return;
      }
      if (type !== "zerx:ready") return;
      window.clearTimeout(timeout);
      ready = true;
      delete frame.dataset["loading"];
      view.ready();
      // 加载期间设置可能已经变了。
      post();
    });
    frame.src = url.href;
    post();
    preview.stage.prepend(frame);
    timeout = window.setTimeout(() => {
      drop();
      view.fail(both("previewSilent"));
    }, RESPONSE_TIMEOUT);
  })();

  return {
    update: post,
    destroy() {
      destroyed = true;
      window.clearTimeout(timeout);
      frames.delete(frame);
      frame.remove();
      view.remove();
    },
  };
}

const previews = new Map<Element, Preview>();

function stop(preview: Preview) {
  preview.running?.destroy();
  delete preview.running;
  preview.paused?.remove();
  delete preview.paused;
}

/** 名额外的预览显示一个按钮,点了就换给它。 */
function pause(preview: Preview) {
  if (preview.paused) return;
  const button = create("button", "button", both("runPreview"));
  button.type = "button";
  button.addEventListener("click", () => {
    preview.requested = performance.now();
    schedule();
  });
  preview.paused = create("div", "status", button);
  preview.stage.append(preview.paused);
}

/** 离视口中心的距离;已经在运行的略占优势,滚动时不至于来回切换。 */
function distance({ stage, running }: Preview) {
  const box = stage.getBoundingClientRect();
  return Math.abs(box.top + box.height / 2 - window.innerHeight / 2) - (running ? 80 : 0);
}

function apply() {
  scheduled = 0;
  const target = framework();
  const { web } = targetOf(target);
  const visible = [...previews.values()].filter((preview) => preview.visible);
  const available = ({ support }: Preview) => support.includes(target) && built.includes(target);
  const pending = visible.filter((preview) => !available(preview));
  let wanted = visible.filter(available);
  let waiting: Preview[] = [];
  if (!web && wanted.length > MAX_FRAMES) {
    const ranked = wanted.map((preview) => ({ preview, rank: distance(preview) })).sort((a, b) => b.preview.requested - a.preview.requested || a.rank - b.rank);
    wanted = ranked.slice(0, MAX_FRAMES).map(({ preview }) => preview);
    waiting = ranked.slice(MAX_FRAMES).map(({ preview }) => preview);
  }
  // 先销毁再创建,任何时刻都不超过名额。
  for (const preview of previews.values()) if (!preview.visible) stop(preview);
  for (const preview of waiting) {
    if (preview.running) stop(preview);
    pause(preview);
  }
  for (const preview of pending) preview.running ??= runPending(preview, target);
  for (const preview of wanted) {
    if (preview.running) continue;
    stop(preview);
    preview.running = web ? runWeb(preview, target) : runFrame(preview, target);
  }
}
let scheduled = 0;
function schedule() {
  scheduled ||= requestAnimationFrame(apply);
}

const observer = new IntersectionObserver(
  (entries) => {
    for (const { target, isIntersecting } of entries) {
      const preview = previews.get(target);
      if (!preview) continue;
      preview.visible = isIntersecting;
      if (!isIntersecting) preview.requested = 0;
    }
    schedule();
  },
  { rootMargin: "120px 0px" },
);

window.addEventListener(
  "scroll",
  () => {
    if (!targetOf(framework()).web) schedule();
  },
  { passive: true },
);

subscribe((setting) => {
  if (setting !== "framework") {
    for (const { running } of previews.values()) running?.update();
    return;
  }
  for (const preview of previews.values()) stop(preview);
  schedule();
});

/** 预览区的高度由页面写死,挂载前后版面不动。 */
export function mountPreview(stage: HTMLElement): MountedPreview {
  const support = (stage.dataset["support"] ?? "").split(" ") as Target[];
  const preview: Preview = { stage, component: stage.dataset["component"] ?? "", support, demo: stage.dataset["demo"] ?? "", visible: false, requested: 0 };
  previews.set(stage, preview);
  observer.observe(stage);
  return {
    setProps(props) {
      preview.props = props;
      preview.running?.update();
    },
  };
}
