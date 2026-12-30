// 组件区各页的静态内容:左栏、右栏、总览页、组件页与 System 页。只在生成页面时用。
import { componentCapability, componentClone, componentInstall, componentStarter } from "../frameworks.ts";
import type { MessageKey } from "../i18n.ts";
import { apiSection } from "./api-table.ts";
import { demoMarkup } from "./demo-markup.ts";
import { both, escape, json, labelled, message, say } from "./html.ts";
import type { Bilingual, Component, Control } from "./meta.ts";
import { type Accent, ACCENTS, sentenceCase, SETTINGS, SHORTCUTS, type Setting, type Target, TARGETS } from "./options.ts";
import { PAGES } from "./site-pages.ts";
import { highlight } from "./sources.ts";
import type { Support } from "./system/frameworks.ts";
import type { Block, SystemPage } from "./system/types.ts";

export const ICONS = {
  search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14Zm9 16-4-4",
  menu: "M4 7h16M4 12h16M4 17h16",
  previous: "M19 12H5m6-6-6 6 6 6",
  next: "M5 12h14m-6-6 6 6-6 6",
  chevron: "m8 10 4 4 4-4",
};
export const icon = (path: string) =>
  `<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${path}"/></svg>`;

export interface Page {
  /** 相对站点根目录,以 `/` 结尾。 */
  route: string;
  title: Bilingual;
  description: Bilingual;
  main: (root: string) => string;
}

export interface Catalog {
  components: Component[];
  support: Support;
  systems: readonly SystemPage[];
}

/** 写进 `data-support`:支持这个组件的目标,空格分隔。 */
const supportOf = ({ support }: Catalog, name: string) => (support[name] ?? []).join(" ");

const componentRoute = ({ name }: Component) => `components/${name}/`;
const systemRoute = ({ id }: SystemPage) => `components/system/${id}/`;

/** 左右方向键与标题旁箭头的翻页顺序。 */
const order = ({ components, systems }: Catalog) => [
  { route: "components/", title: message("showcase") },
  ...systems.map((page) => ({ route: systemRoute(page), title: page.title })),
  ...components.map((component) => ({ route: componentRoute(component), title: { en: component.title, zh: component.title } })),
];

// ───────── 左栏 ─────────

export function rail(catalog: Catalog, current: string, root: string): string {
  const item = (route: string, label: Bilingual, keywords: string[] = []) =>
    `<li><a href="${root}${route}"${route === current ? ' aria-current="page"' : ""} data-search="${escape([label.en, label.zh, ...keywords].join(" ").toLowerCase())}">${both(label)}</a></li>`;
  const group = (id: string, label: MessageKey, items: string[]) =>
    `<h2 class="rail-label nav-label" id="${id}"><span>${say(label)}</span><span class="count">${items.length}</span></h2>
<ul class="nav-list" aria-labelledby="${id}">${items.join("")}</ul>`;
  const pages = PAGES.map(({ page, path, label }) => item(path, message(page === "components" ? "showcase" : label)));
  const systems = catalog.systems.map((page) => item(systemRoute(page), page.title, [page.description.en, page.description.zh]));
  const components = catalog.components.map((component) =>
    item(componentRoute(component), { en: component.title, zh: component.title }, [component.name, component.group, component.description.en, component.description.zh]),
  );
  return `<div class="rail-body" id="rail-body">
<button type="button" class="search-trigger" data-search-open aria-haspopup="dialog" aria-keyshortcuts="Meta+K Control+K">${icon(ICONS.search)}<span>${say("searchPages")}</span><span class="keys" aria-hidden="true"><kbd class="symbol" data-mod>⌘</kbd><kbd>K</kbd></span></button>
<a class="brand" href="${root}" translate="no">Zerx UI</a>
<nav ${labelled("navigation")}>
<ul class="nav-list">${pages.join("")}</ul>
${group("nav-system", "systemGroup", systems)}
${group("nav-components", "componentsTitle", components)}
</nav>
<div class="rail-foot" id="rail-foot"></div>
</div>`;
}

// ───────── 右栏 ─────────

type Value = (typeof SETTINGS)[Exclude<Setting, "framework">][number];
const VALUE_LABELS: Record<Value, MessageKey> = {
  system: "themeSystem",
  light: "themeLight",
  dark: "themeDark",
  blue: "blue",
  violet: "violet",
  pink: "pink",
  orange: "orange",
  green: "green",
  sharp: "radiusSharp",
  rounded: "radiusRounded",
  pill: "radiusPill",
  default: "sizeDefault",
  compact: "sizeCompact",
};
const SETTING_LABELS: Record<Setting, MessageKey> = {
  framework: "framework",
  theme: "themeSetting",
  accent: "accentSetting",
  radius: "radiusSetting",
  size: "sizeSetting",
};

/** 一个可选的词:按钮里放齐全部取值,按根元素的属性只显示当前那个,所以脚本运行前就是对的。 */
function word(setting: Setting, language: "en" | "zh"): string {
  const options: readonly string[] = SETTINGS[setting];
  const values = options
    .map((value) => {
      const label = setting === "framework" ? TARGETS.find(({ id }) => id === value)?.name : message(VALUE_LABELS[value as Value])[language];
      const swatch = setting === "accent" ? `<i class="swatch" style="background: ${ACCENTS[value as Accent]}"></i>` : "";
      return `<span data-when="${setting}:${value}">${swatch}${escape(label ?? value)}</span>`;
    })
    .join("");
  return `<span class="word-slot"><button type="button" class="word" data-setting="${setting}" aria-haspopup="listbox" aria-expanded="false" aria-keyshortcuts="${SHORTCUTS[setting]}"><span class="sr-only">${escape(message(SETTING_LABELS[setting])[language])}: </span>${values}</button><kbd aria-hidden="true">${SHORTCUTS[setting]}</kbd></span>`;
}

const sentence = () => `<div class="sentence">
<p class="l-en" lang="en">Start a new ${word("framework", "en")} app with a ${word("theme", "en")} theme, ${word("accent", "en")} accents, ${word("radius", "en")} corners at ${word("size", "en")} size.</p>
<p class="l-zh" lang="zh-CN">新建一个 ${word("framework", "zh")} 应用:主题${word("theme", "zh")},强调色${word("accent", "zh")},边角${word("radius", "zh")},尺寸${word("size", "zh")}。</p>
</div>`;

function controlRow(control: Control, index: number): string {
  const label = `control-${index}`;
  const named = `aria-labelledby="${label}"`;
  const field = (() => {
    switch (control.control) {
      case "switch":
        return `<button type="button" role="switch" class="switch" aria-checked="${control.default}" ${named}><span></span></button>`;
      case "select":
        return `<button type="button" class="value" id="${label}-value" aria-haspopup="listbox" aria-expanded="false" aria-labelledby="${label} ${label}-value"><span>${escape(sentenceCase(control.default))}</span>${icon(ICONS.chevron)}</button>`;
      case "text":
        return `<input type="text" value="${escape(control.default)}" ${named} autocomplete="off" spellcheck="false" />`;
      case "number":
        return `<input type="number" value="${control.default}" ${named} />`;
    }
  })();
  return `<li data-index="${index}"><span id="${label}">${both(control.label)}</span>${field}</li>`;
}

function panel(controls: Control[]): string {
  const playground =
    controls.length === 0
      ? ""
      : `<section class="controls" aria-labelledby="controls-title">
<div class="rail-label"><h2 id="controls-title">${say("playground")}</h2><button type="button" class="text-button" id="reset" data-i18n="reset">${message("reset").zh}</button></div>
<ul class="control-list">${controls.map(controlRow).join("")}</ul>
<script type="application/json" id="playground-data">${json(controls)}</script>
</section>`;
  return `<aside class="panel" aria-labelledby="settings-title">
<h2 class="rail-label" id="settings-title"><span>${say("settingsHeading")}</span></h2>
${sentence()}
<button type="button" class="button primary wide" data-i18n="copyInstall" data-copy-install>${message("copyInstall").zh}</button>
${playground}
</aside>`;
}

// ───────── 正文 ─────────

function arrows(catalog: Catalog, current: string, root: string): string {
  const pages = order(catalog);
  const at = pages.findIndex(({ route }) => route === current);
  const arrow = (offset: number, key: "previous" | "next") => {
    const target = pages[at + offset];
    const name = labelled(key === "previous" ? "previousPage" : "nextPage");
    return target
      ? `<a class="icon-button" href="${root}${target.route}" data-arrow="${key}" title="${escape(target.title.en)}" ${name}>${icon(ICONS[key])}</a>`
      : `<button type="button" class="icon-button" disabled ${name}>${icon(ICONS[key])}</button>`;
  };
  return `<div class="arrows">${arrow(-1, "previous")}${arrow(1, "next")}</div>`;
}

/** 标题区、右栏、正文三块,顺序就是窄屏上的顺序。 */
function layout(head: string, body: string, controls: Control[] = []): string {
  return `<div class="page-head">${head}</div>
${panel(controls)}
<div class="page-body">${body}</div>`;
}

const heading = (catalog: Catalog, route: string, root: string, title: string, lede: string) =>
  `<div class="title-row"><h1>${title}</h1>${arrows(catalog, route, root)}</div><p class="lede">${lede}</p>`;

/** 预览与代码两个标签页,高度固定,切换与加载都不移动版面。 */
function frame(component: string, support: string, demo: string, height: number, labelledBy: string): string {
  return `<div class="frame" style="--preview-height: ${height}px">
<div class="frame-bar"><div class="tabs" role="tablist" aria-labelledby="${labelledBy}">
<button type="button" role="tab" id="${demo}-preview-tab" aria-controls="${demo}-preview" aria-selected="true">${say("preview")}</button>
<button type="button" role="tab" id="${demo}-code-tab" aria-controls="${demo}-code" aria-selected="false" tabindex="-1">${say("source")}</button>
</div></div>
<div class="frame-body">
<div class="stage" role="tabpanel" id="${demo}-preview" aria-labelledby="${demo}-preview-tab" data-preview data-component="${component}" data-support="${support}" data-demo="${demo}"><noscript>${say("previewsNeedScript")}</noscript></div>
<div class="source" role="tabpanel" id="${demo}-code" aria-labelledby="${demo}-code-tab" data-source="${demo}" hidden>
<div class="code"><pre tabindex="0" translate="no"><code></code></pre><button type="button" class="text-button" data-i18n="copy" data-copy>${message("copy").zh}</button></div>
<p class="source-message" role="status"></p>
</div>
</div>
</div>`;
}

/** 每个框架各写一份,只显示当前框架的。 */
const perTarget = (render: (target: Target) => string) => TARGETS.map(({ id }) => `<div data-when="framework:${id}">${render(id)}</div>`).join("");

/** 框架标签页。选中项由脚本按当前设置标出,与右栏、快捷键共用一份状态。 */
const frameworkTabs = () => `<div class="framework-tabs"><div class="tabs" role="tablist" data-framework-tabs ${labelled("framework")}>${TARGETS.map(
  ({ id, name }) => `<button type="button" role="tab" id="setup-${id}" aria-controls="setup-panel" aria-selected="false" tabindex="-1" data-value="${id}" translate="no">${name}</button>`,
).join("")}</div></div>`;

const copyable = (code: string, html = escape(code)) =>
  `<div class="code"><pre tabindex="0" translate="no"><code>${html}</code></pre><button type="button" class="text-button" data-i18n="copy" data-copy>${message("copy").zh}</button></div>`;

function setupSteps(target: Target): string {
  const { create, files, run } = componentStarter(target);
  const step = (key: MessageKey, body: string, path = "") => {
    const { en, zh } = message(key);
    return `<li><p>${both({ en: en.replace("{path}", path), zh: zh.replace("{path}", path) })}</p>${body}</li>`;
  };
  return `<ol class="steps">${[
    step("setupClone", copyable(componentClone(target))),
    step("setupCreate", copyable(create)),
    step("setupInstall", copyable(componentInstall(target))),
    ...files.map(({ path, code }) => step("setupFile", copyable(code, highlight(code)), path)),
    step("setupRun", copyable(run)),
  ].join("")}</ol>`;
}

function capability(target: Target, component: string): string {
  const name = componentCapability(target, component);
  if (!name) return "";
  const { en, zh } = message("setupCapability");
  return `<p>${both({ en: en.replace("{name}", name), zh: zh.replace("{name}", name) })}</p>`;
}

function installation(component: Component): string {
  return `<section class="doc-section" aria-labelledby="installation-${component.name}">
<div class="install-row"><div><h2 id="installation-${component.name}">${say("installationHeading")}</h2><p>${say("installationNote")}</p></div><button type="button" class="button primary" data-i18n="copyInstall" data-copy-install>${message("copyInstall").zh}</button></div>
${frameworkTabs()}
<div class="setup" role="tabpanel" id="setup-panel" aria-labelledby="installation-${component.name}">
${perTarget((id) => `<div class="code quiet"><pre tabindex="0" translate="no"><code>${escape(componentInstall(id))}</code></pre></div>${capability(id, component.name)}`)}
<details><summary>${say("setupSteps")}</summary>${perTarget(setupSteps)}</details>
</div>
</section>`;
}

export function componentPage(catalog: Catalog, component: Component): Page {
  const route = componentRoute(component);
  const { name, title, description, demos, parts, playground } = component;
  const support = supportOf(catalog, name);
  const height = demos.find(({ id }) => id === "playground")?.height ?? Math.max(320, ...demos.map((demo) => demo.height));
  return {
    route,
    title: { en: title, zh: title },
    description,
    main: (root) => {
      const sections = demos
        .filter(({ id }) => id !== "playground")
        .map(
          (demo) =>
            `<section class="doc-section" aria-labelledby="demo-${demo.id}"><h2 id="demo-${demo.id}">${both(demo.title)}</h2>${demo.description ? `<p>${both(demo.description)}</p>` : ""}${frame(name, support, demo.id, demo.height, `demo-${demo.id}`)}</section>`,
        )
        .join("\n");
      const body = `${installation(component)}
<section class="doc-section" aria-labelledby="demo-playground"><h2 id="demo-playground">${say("playground")}</h2>${frame(name, support, "playground", height, "demo-playground")}</section>
${sections}
${apiSection(parts)}`;
      return layout(heading(catalog, route, root, escape(title), both(description)), body, playground);
    },
  };
}

/** 占一行的磁贴放得下的示例高度,更高的占两行。行高在 components.css 的 `.tiles`。 */
const TILE_DEMO = 300;

export function showcasePage(catalog: Catalog): Page {
  const route = "components/";
  return {
    route,
    title: message("componentsTitle"),
    description: message("componentsLede"),
    main: (root) => {
      const [first] = catalog.components;
      const [system] = catalog.systems;
      const start = first ? componentRoute(first) : system ? systemRoute(system) : route;
      const head = `${heading(catalog, route, root, say("componentsTitle"), say("componentsLede"))}
<div class="actions"><a class="button primary" href="${root}${start}">${say("getStarted")}</a><a class="button" href="${root}docs/">${say("docs")}</a></div>`;
      const tiles = catalog.components
        .map(
          (component) =>
            `<article class="tile" data-span="${component.showcase.span}" data-rows="${(component.demos.find(({ id }) => id === component.showcase.demo)?.height ?? 0) > TILE_DEMO ? 2 : 1}"><div class="stage" data-preview data-component="${component.name}" data-support="${supportOf(catalog, component.name)}" data-demo="${component.showcase.demo}"></div>
<h2><a href="${root}${componentRoute(component)}">${escape(component.title)}</a></h2><p class="sr-only">${both(component.description)}</p></article>`,
        )
        .join("\n");
      return layout(head, tiles ? `<div class="tiles">${tiles}</div>` : `<p class="empty">${say("noComponents")}</p>`);
    },
  };
}

function block(content: Block): string {
  switch (content.kind) {
    case "text":
      return `<p>${both(content.text)}</p>`;
    case "list":
      return `<ul class="prose-list">${content.items.map((item) => `<li>${both(item)}</li>`).join("")}</ul>`;
    case "table":
      return `<div class="table-scroll" tabindex="0"><table class="api"><thead><tr>${content.head.map((cell) => `<th scope="col">${both(cell)}</th>`).join("")}</tr></thead><tbody>${content.rows
        .map((row) => `<tr>${row.map((cell) => `<td>${typeof cell === "string" ? `<code>${escape(cell)}</code>` : both(cell)}</td>`).join("")}</tr>`)
        .join("")}</tbody></table></div>`;
    case "setup":
      return `${frameworkTabs()}<div class="setup" role="tabpanel" id="setup-panel" ${labelled("setupSteps")}>${perTarget(setupSteps)}</div>`;
    default:
      return demoMarkup(content);
  }
}

export function systemPage(catalog: Catalog, page: SystemPage): Page {
  const route = systemRoute(page);
  return {
    route,
    title: page.title,
    description: page.description,
    main: (root) => {
      const body = page.sections
        .map((section) => `<section class="doc-section" aria-labelledby="${section.id}"><h2 id="${section.id}">${both(section.title)}</h2>${section.blocks.map(block).join("")}</section>`)
        .join("\n");
      return layout(heading(catalog, route, root, both(page.title), both(page.description)), body);
    },
  };
}
