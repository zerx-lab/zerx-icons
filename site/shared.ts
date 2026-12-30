// 各页面共用:取元素、文案、页头、语言与主题。
import { type Hue, PALETTE, STEPS } from "../compiler/paint.ts";
import type { Style } from "../compiler/svg.ts";
import { PAGES } from "./components/site-pages.ts";
import { type Language, MESSAGES, type MessageKey } from "./i18n.ts";

/** 风格的展示顺序,第一个是默认风格。新增风格时加在这里。 */
export const STYLE_ORDER = ["color", "line", "duotone", "solid"] as const satisfies Style[];

/** 单色图标可选的颜色;浅色主题用深一阶,深色主题用浅一阶。 */
export const TINTS = ["blue", "violet", "pink", "orange", "green"] as const satisfies Hue[];
export const tint = (hue?: Hue) => (hue ? `light-dark(${PALETTE[hue][STEPS.indexOf(600)]}, ${PALETTE[hue][STEPS.indexOf(400)]})` : "var(--ink)");

export const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

export function element<T extends HTMLElement = HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) throw new Error(`页面缺少 #${id}`);
  return found as T;
}
export function create<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", ...children: (Node | string)[]): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  node.append(...children);
  return node;
}

/** localStorage 被禁用时页面照常工作,只是不记住选择。 */
export function remember(key: string, value: string | null) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {}
}
export function recall(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export let language: Language = (recall("language") ?? navigator.language).startsWith("zh") ? "zh" : "en";

export const text = (key: MessageKey, values: Record<string, string> = {}) =>
  MESSAGES[language][key].replace(/\{(\w+)\}/g, (_, name: string) => values[name] ?? "");
export const formatted = (count: number) => count.toLocaleString(language === "zh" ? "zh-CN" : "en");

/** 随语言更新的文字。 */
export function caption(key: MessageKey) {
  const node = create("span", "", text(key));
  node.dataset["i18n"] = key;
  return node;
}
export function radio(name: string, value: string, change: () => void, ...content: Node[]) {
  const input = create("input");
  Object.assign(input, { type: "radio", name, value });
  input.addEventListener("change", change);
  return create("label", "", input, ...content);
}

function translateMarkup(values: Record<string, string> = {}) {
  document.documentElement.lang = language === "zh" ? "zh-CN" : "en";
  for (const node of document.querySelectorAll<HTMLElement>("[data-i18n]")) node.textContent = text(node.dataset["i18n"] as MessageKey, values);
  for (const node of document.querySelectorAll<HTMLElement>("[data-i18n-label]")) node.ariaLabel = text(node.dataset["i18nLabel"] as MessageKey, values);
  for (const node of document.querySelectorAll<HTMLInputElement>("[data-i18n-placeholder]")) node.placeholder = text(node.dataset["i18nPlaceholder"] as MessageKey, values);
}
let translate = translateMarkup;

/** 静态页面用:切换语言后,`render` 更新脚本生成的部分。 */
export function onLanguage(render: () => void) {
  translate = () => {
    translateMarkup();
    render();
  };
}

/** 填好标记里的文案,再由 `render` 更新脚本生成的部分;切换语言时重来一遍。 */
export function start(title: MessageKey, count: () => number, render: () => void) {
  translate = () => {
    document.title = text(title);
    translateMarkup({ count: formatted(count()) });
    render();
  };
  translate();
}

// ───────── 页头:各页相同,`<body data-page>` 决定当前项 ─────────

/** 按钮写的是另一种语言的名称,用那种语言标注。 */
export function languageToggle() {
  const other = create("button", "text-button");
  other.type = "button";
  const showOther = () => {
    other.textContent = language === "zh" ? "English" : "中文";
    other.lang = language === "zh" ? "en" : "zh-CN";
  };
  showOther();
  other.addEventListener("click", () => {
    language = language === "zh" ? "en" : "zh";
    remember("language", language);
    showOther();
    translate();
  });
  return other;
}

function buildHeader(bar: HTMLElement) {
  const current = document.body.dataset["page"];
  const root = current === "home" ? "./" : "../";
  const wordmark = create("a", "wordmark", "Zerx UI");
  wordmark.href = root;
  wordmark.translate = false;
  if (current === "home") wordmark.ariaCurrent = "page";

  const navigation = create("nav");
  navigation.dataset["i18nLabel"] = "navigation";
  for (const { page, path, label } of PAGES) {
    const link = create("a", "", caption(label));
    link.href = root + path;
    if (page === current) link.ariaCurrent = "page";
    navigation.append(link);
  }

  const [toDark, toLight] = [caption("toDark"), caption("toLight")];
  toDark.className = "when-light";
  toLight.className = "when-dark";
  const theme = create("button", "text-button", toDark, toLight);
  theme.type = "button";
  theme.id = "theme";
  const scheme = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
  const darkSystem = matchMedia("(prefers-color-scheme: dark)");
  theme.addEventListener("click", () => {
    if (!scheme) return;
    const system = darkSystem.matches ? "dark" : "light";
    const shown = scheme.content === "light dark" ? system : scheme.content;
    const target = shown === "dark" ? "light" : "dark";
    // 与系统一致就等于撤销覆盖,之后继续跟随系统。
    const override = target === system ? null : target;
    scheme.content = override ?? "light dark";
    remember("color-scheme", override);
  });
  window.addEventListener("storage", (event) => {
    if (event.key === "color-scheme" && scheme) scheme.content = event.newValue ?? "light dark";
  });

  bar.append(wordmark, navigation, create("div", "preferences", languageToggle(), theme));
}
// 组件区没有页头,导航在左栏。
const header = document.getElementById("header");
if (header) buildHeader(header);
translateMarkup();

/** 指针拖动期间回调位移,松手后回调一次 `end`。 */
export function trackDrag(target: HTMLElement, move: (dx: number, dy: number) => void, end: () => void) {
  target.addEventListener("pointerdown", (down) => {
    if (down.button !== 0) return;
    target.setPointerCapture(down.pointerId);
    const drag = new AbortController();
    target.addEventListener("pointermove", (event) => move(event.clientX - down.clientX, event.clientY - down.clientY), { signal: drag.signal });
    target.addEventListener(
      "lostpointercapture",
      () => {
        drag.abort();
        end();
      },
      { signal: drag.signal },
    );
  });
}
