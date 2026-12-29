// 两个页面共用:取元素、文案、语言与主题。
import { type Language, MESSAGES, type MessageKey } from "./i18n.ts";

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
function remember(key: string, value: string | null) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {}
}
function recall(key: string): string | null {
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

/** 填好标记里的文案,再由 `render` 更新脚本生成的部分;切换语言时重来一遍。 */
export function start(title: MessageKey, count: () => number, render: () => void) {
  const translate = () => {
    const values = { count: formatted(count()) };
    document.documentElement.lang = language === "zh" ? "zh-CN" : "en";
    document.title = text(title);
    for (const node of document.querySelectorAll<HTMLElement>("[data-i18n]")) node.textContent = text(node.dataset["i18n"] as MessageKey, values);
    for (const node of document.querySelectorAll<HTMLElement>("[data-i18n-label]")) node.ariaLabel = text(node.dataset["i18nLabel"] as MessageKey, values);
    for (const node of document.querySelectorAll<HTMLInputElement>("[data-i18n-placeholder]")) node.placeholder = text(node.dataset["i18nPlaceholder"] as MessageKey, values);
    render();
  };

  const chosen = document.querySelector<HTMLInputElement>(`#language input[value="${language}"]`);
  if (chosen) chosen.checked = true;
  element("language").addEventListener("change", (event) => {
    language = (event.target as HTMLInputElement).value === "en" ? "en" : "zh";
    remember("language", language);
    translate();
  });

  const scheme = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
  const darkSystem = matchMedia("(prefers-color-scheme: dark)");
  element("theme").addEventListener("click", () => {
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

  translate();
}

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
