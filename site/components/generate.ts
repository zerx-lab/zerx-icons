// 生成组件区的静态 HTML。入口写到 `directory`,目录结构与发布后的地址一致,
// 交给 Bun 打包;build.ts 与 dev.ts 共用。
import { mkdir, rm } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { ROOT } from "../../compiler/ir.ts";
import { escape, json, say } from "./html.ts";
import { MESSAGES } from "../i18n.ts";
import { loadComponents } from "./meta.ts";
import { ACCENTS, ATTRIBUTES, RADII, SETTINGS, type Setting, SIZES, type Target, TARGETS } from "./options.ts";
import { codeFiles } from "./sources.ts";
import { frameworks, type Support } from "./system/frameworks.ts";
import { SYSTEM_PAGES } from "./system/registry.ts";
import { componentPage, ICONS, icon, type Page, rail, showcasePage, systemPage } from "./templates.ts";

const here = import.meta.dir;

/** 首次绘制前应用记住的设置,避免闪烁与版面跳动。 */
const BOOT = `try {
        const root = document.documentElement;
        const get = (key) => localStorage.getItem(key);
        const oneOf = (value, list, fallback) => (list.includes(value) ? value : fallback);
        const scheme = get("color-scheme");
        if (scheme === "light" || scheme === "dark") {
          document.querySelector('meta[name="color-scheme"]').content = scheme;
          root.dataset.zxTheme = root.dataset.themeSetting = scheme;
        }
        root.lang = (get("language") ?? navigator.language).startsWith("zh") ? "zh-CN" : "en";
        const stored = ${json({ ...Object.fromEntries(TARGETS.map(({ id, siteId }) => [siteId, id])), "nsh-rust": "nsh" })}[get("framework")];
        root.dataset.framework = oneOf(new URLSearchParams(location.search).get("framework") ?? stored, ${json(SETTINGS.framework)}, "react");
        root.dataset.zxRadius = oneOf(get("zx-radius"), ${json(RADII)}, "${RADII[0]}");
        root.dataset.zxSize = oneOf(get("zx-size"), ${json(SIZES)}, "${SIZES[0]}");
        const accents = ${json(ACCENTS)};
        const accent = get("zx-accent");
        if (Object.hasOwn(accents, accent) && accent !== "${SETTINGS.accent[0]}") {
          root.dataset.accent = accent;
          root.style.setProperty("--zx-accent", accents[accent]);
        }
      } catch {}`;

/** 带 `data-when="设置:取值"` 的内容只在根元素是该取值时显示。 */
const WHEN = (Object.keys(SETTINGS) as Setting[])
  .flatMap((setting) => SETTINGS[setting].map((value) => `:root:not([${ATTRIBUTES[setting]}="${value}"]) [data-when="${setting}:${value}"] { display: none !important; }`))
  .join("\n      ");

export interface Generated {
  /** 路由(如 `components/button/`)与它的 HTML 入口文件。 */
  pages: { route: string; file: string }[];
  /** 按需加载的示例代码:地址到 JSON 文本。 */
  code: Map<string, string>;
}

/** `directory` 会先清空。`built` 是有构建产物的目标;页面不为其余目标加载预览。 */
export async function generate(directory: string, built: readonly Target[] = TARGETS.map(({ id }) => id)): Promise<Generated> {
  const components = await loadComponents();
  const code = new Map<string, string>();
  const support: Support = {};
  for (const { name, demos } of components) {
    const ids = [...new Set(["playground", ...demos.map(({ id }) => id)])];
    const files = await codeFiles(name, ids);
    for (const { target, body } of files) code.set(`components/${name}/code/${target}.json`, body);
    support[name] = files.filter(({ supported }) => supported).map(({ target }) => target);
  }
  const previews: Support = Object.fromEntries(Object.entries(support).map(([name, targets]) => [name, targets.filter((target) => built.includes(target))]));
  const catalog = { components, support: previews, systems: [frameworks(components, support), ...SYSTEM_PAGES] };
  const template = await Bun.file(join(here, "index.html")).text();
  await rm(directory, { recursive: true, force: true });
  await mkdir(directory, { recursive: true });
  await Bun.write(join(directory, ".gitignore"), "*\n");

  const all: Page[] = [showcasePage(catalog), ...catalog.systems.map((page) => systemPage(catalog, page)), ...catalog.components.map((component) => componentPage(catalog, component))];
  const pages = await Promise.all(
    all.map(async ({ route, title, description, main }) => {
      const file = join(directory, route, "index.html");
      const root = "../".repeat(route.split("/").length - 1);
      const asset = (path: string) => relative(dirname(file), path);
      const values: Record<string, string> = {
        boot: BOOT,
        style: WHEN,
        title: escape(`${title.zh} · Zerx UI`),
        description: escape(description.zh.replaceAll("`", "")),
        icon: asset(join(ROOT, "icons/file-layers/color.svg")),
        css: asset(join(here, "components.css")),
        js: asset(join(here, "components.ts")),
        root,
        skip: say("skipToContent"),
        menuLabel: `aria-label="${escape(MESSAGES.zh.menu)}" data-i18n-label="menu"`,
        searchLabel: `aria-label="${escape(MESSAGES.zh.searchPages)}" data-i18n-label="searchPages"`,
        noPages: say("noPages"),
        menuIcon: icon(ICONS.menu),
        searchIcon: icon(ICONS.search),
        rail: rail(catalog, route, root),
        main: main(root),
      };
      // 用函数替换,内容里的 `$` 不会被当作替换记号。
      await Bun.write(file, template.replace(/\{\{(\w+)\}\}/g, (_, name: string) => values[name] ?? ""));
      return { route, file };
    }),
  );

  return { pages, code };
}
