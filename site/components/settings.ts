// 全局设置。当前值就记在根元素的属性上(首次绘制前由页面里的脚本写好),这里负责修改、记忆与通知。
import { recall, remember } from "../shared.ts";
import { ACCENTS, type Accent, ATTRIBUTES, type LiveConfig, SETTINGS, type Setting, type Target, TARGETS } from "./options.ts";

const root = document.documentElement;
const darkSystem = matchMedia("(prefers-color-scheme: dark)");
const scheme = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
const listeners: ((setting: Setting) => void)[] = [];

export const subscribe = (listener: (setting: Setting) => void) => void listeners.push(listener);
export const value = (setting: Setting): string => root.getAttribute(ATTRIBUTES[setting]) ?? SETTINGS[setting][0];
export const framework = () => value("framework") as Target;
export const targetOf = (id: string) => TARGETS.find((target) => target.id === id) ?? TARGETS[0];

export function config(): LiveConfig {
  const theme = value("theme");
  return {
    theme: theme === "system" ? (darkSystem.matches ? "dark" : "light") : (theme as LiveConfig["theme"]),
    accent: ACCENTS[value("accent") as Accent],
    radius: value("radius") as LiveConfig["radius"],
    size: value("size") as LiveConfig["size"],
  };
}

function notify(setting: Setting) {
  for (const listener of listeners) listener(setting);
}

/** 地址里带上框架,复制链接给别人时看到的是同一个框架。 */
function reflect(target: Target) {
  const url = new URL(location.href);
  url.searchParams.set("framework", target);
  history.replaceState(history.state, "", url);
  remember("framework", targetOf(target).siteId);
}

function applyTheme(theme: string) {
  const override = theme === "system" ? null : theme;
  root.setAttribute(ATTRIBUTES.theme, theme);
  if (override) root.dataset["zxTheme"] = override;
  else delete root.dataset["zxTheme"];
  if (scheme) scheme.content = override ?? "light dark";
}

export function choose(setting: Setting, next: string) {
  if (value(setting) === next) return;
  root.setAttribute(ATTRIBUTES[setting], next);
  switch (setting) {
    case "framework":
      reflect(next as Target);
      break;
    case "theme":
      applyTheme(next);
      remember("color-scheme", next === "system" ? null : next);
      break;
    case "accent":
      // 默认色交回给 token。
      if (next === SETTINGS.accent[0]) root.style.removeProperty("--zx-accent");
      else root.style.setProperty("--zx-accent", ACCENTS[next as Accent]);
      remember("zx-accent", next);
      break;
    default:
      remember(`zx-${setting}`, next);
  }
  notify(setting);
}

/** 快捷键:在取值间循环。 */
export function cycle(setting: Setting, offset: 1 | -1) {
  const options: readonly string[] = SETTINGS[setting];
  choose(setting, options[(options.indexOf(value(setting)) + offset + options.length) % options.length] ?? value(setting));
}

if (new URLSearchParams(location.search).has("framework") || framework() !== SETTINGS.framework[0]) reflect(framework());
darkSystem.addEventListener("change", () => {
  if (value("theme") === "system") notify("theme");
});
// 其他标签页或页面改了主题。
window.addEventListener("storage", (event) => {
  if (event.key !== "color-scheme") return;
  applyTheme(recall("color-scheme") ?? "system");
  notify("theme");
});
