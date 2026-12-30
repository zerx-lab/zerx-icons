// 组件区各页的入口:接上左栏、右栏、预览、标签页、搜索与快捷键。
import { copyWith } from "../code.ts";
import { systemDemos } from "./demo-behavior.ts";
import { componentInstall } from "../frameworks.ts";
import { element, language, languageToggle, onLanguage } from "../shared.ts";
import { loadSources, type MountedPreview, mountPreview } from "./live.ts";
import { ACCENTS, type Accent, SETTINGS, type Setting, SHORTCUTS } from "./options.ts";
import { playground } from "./playground.ts";
import { search } from "./search.ts";
import { choose, cycle, framework, subscribe, targetOf, value } from "./settings.ts";
import { both, glide, lightDismiss, picker, tabs } from "./ui.ts";

// ───────── 语言 ─────────

/** 页面标题是纯文本,跟着正文里当前语言的标题走。 */
function retitle() {
  const heading = document.querySelector("h1");
  const title = (heading?.querySelector(`.l-${language}`) ?? heading)?.textContent;
  if (title) document.title = `${title} · Zerx UI`;
}
onLanguage(retitle);
retitle();
element("rail-foot").append(languageToggle());

// ───────── 左栏:高亮、抽屉、搜索 ─────────

for (const list of document.querySelectorAll<HTMLElement>(".nav-list")) glide(list, "a");

const pages = search();
const drawer = element<HTMLDialogElement>("drawer");
const rail = element("rail");
const railBody = element("rail-body");
const menu = element<HTMLButtonElement>("menu-open");
const narrow = matchMedia("(max-width: 859px)");
menu.ariaExpanded = "false";
menu.addEventListener("click", () => {
  // 窄屏上左栏的内容搬进抽屉,关闭时搬回。
  drawer.append(railBody);
  drawer.showModal();
  menu.ariaExpanded = "true";
});
drawer.addEventListener("close", () => {
  rail.append(railBody);
  menu.ariaExpanded = "false";
});
narrow.addEventListener("change", () => {
  if (!narrow.matches && drawer.open) drawer.close();
});
lightDismiss(drawer);

for (const button of document.querySelectorAll("[data-search-open]")) {
  button.addEventListener("click", () => {
    if (drawer.open) drawer.close();
    pages.open();
  });
}
if (!/Mac|iPhone|iPad/.test(navigator.platform)) {
  for (const key of document.querySelectorAll("[data-mod]")) {
    key.textContent = "Ctrl";
    key.classList.remove("symbol");
  }
}

// ───────── 右栏:设置句子 ─────────

const sentence = document.querySelector<HTMLElement>(".sentence");
if (sentence) {
  glide(sentence, ".word");
  for (const trigger of sentence.querySelectorAll<HTMLButtonElement>(".word")) {
    const setting = trigger.dataset["setting"] as Setting;
    picker(
      trigger,
      () => trigger.querySelector(".sr-only")?.textContent?.replace(/: $/, "") ?? setting,
      () =>
        (SETTINGS[setting] as readonly string[]).map((option) => {
          if (setting === "framework") return { value: option, label: targetOf(option).name };
          // 按钮里已经放好全部取值的文字,照抄。
          const label = trigger.querySelector(`[data-when="${setting}:${option}"]`)?.textContent ?? option;
          if (setting !== "accent") return { value: option, label };
          const swatch = document.createElement("i");
          swatch.className = "swatch";
          swatch.style.background = ACCENTS[option as Accent];
          const entry = document.createElement("span");
          entry.append(swatch, label);
          return { value: option, label: entry };
        }),
      () => value(setting),
      (next) => choose(setting, next),
    );
  }
}
for (const list of document.querySelectorAll<HTMLElement>("[data-framework-tabs]")) {
  const mark = tabs(list, (tab) => choose("framework", tab.dataset["value"] ?? framework()));
  const sync = () => {
    const tab = list.querySelector<HTMLElement>(`[data-value="${framework()}"]`);
    mark(tab ?? undefined);
    // 窄屏上标签页横向滚动。只滚这一行,不动页面。
    const scroller = list.parentElement;
    if (tab && scroller) scroller.scrollLeft = tab.offsetLeft - (scroller.clientWidth - tab.offsetWidth) / 2;
  };
  sync();
  subscribe((setting) => {
    if (setting === "framework") sync();
  });
}
for (const button of document.querySelectorAll<HTMLElement>("[data-copy-install]")) {
  copyWith(button, () => componentInstall(framework()));
}
for (const button of document.querySelectorAll<HTMLElement>("[data-copy]")) {
  copyWith(button, () => button.closest(".code")?.querySelector("code")?.textContent ?? undefined);
}

// ───────── 预览与代码 ─────────

let playgroundPreview: MountedPreview | undefined;
for (const stage of document.querySelectorAll<HTMLElement>("[data-preview]")) {
  const preview = mountPreview(stage);
  if (stage.dataset["demo"] === "playground" && stage.closest(".frame")) playgroundPreview = preview;
}
if (playgroundPreview) playground(playgroundPreview.setProps);

/** 代码在构建时高亮好,按框架一个文件,打开代码页时才取。 */
async function showSource(panel: HTMLElement) {
  const target = framework();
  const demo = panel.dataset["source"] ?? "";
  const component = panel.closest(".frame")?.querySelector<HTMLElement>("[data-preview]")?.dataset["component"] ?? "";
  const block = panel.querySelector<HTMLElement>(".code");
  const code = panel.querySelector("code");
  const note = panel.querySelector<HTMLElement>(".source-message");
  if (!block || !code || !note) return;
  let html: string | undefined;
  let problem: DocumentFragment | undefined;
  try {
    html = (await loadSources(component, target))[demo];
    if (html === undefined) problem = both("sourceMissing", { name: targetOf(target).name });
  } catch {
    problem = both("sourceFailed");
  }
  // 等待期间换了框架,由后一次调用负责。
  if (target !== framework()) return;
  block.hidden = html === undefined;
  // 内容是构建时转义并高亮过的。
  code.innerHTML = html ?? "";
  note.replaceChildren(...(problem ? [problem] : []));
}

for (const list of document.querySelectorAll<HTMLElement>(".frame .tabs")) {
  const box = list.closest<HTMLElement>(".frame");
  const stage = box?.querySelector<HTMLElement>("[data-preview]");
  const panel = box?.querySelector<HTMLElement>(".source");
  if (!stage || !panel) continue;
  tabs(list, (tab) => {
    const code = tab.getAttribute("aria-controls") === panel.id;
    panel.hidden = !code;
    stage.inert = code;
    stage.classList.toggle("covered", code);
    if (code) showSource(panel);
  });
}
subscribe((setting) => {
  if (setting !== "framework") return;
  for (const panel of document.querySelectorAll<HTMLElement>(".source:not([hidden])")) showSource(panel);
});

// ───────── System 页的现场演示 ─────────

systemDemos();

// ───────── 快捷键 ─────────

/** 焦点在这些元素里时,按键归它们。 */
const OWN_KEYS = 'input, textarea, select, [contenteditable], [data-preview], [popover], dialog, [role="tablist"], pre, .table-scroll, .demo';

document.addEventListener("keydown", (event) => {
  if ((event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "k") {
    event.preventDefault();
    if (drawer.open) drawer.close();
    pages.toggle();
    return;
  }
  if (event.metaKey || event.ctrlKey || event.altKey || event.defaultPrevented) return;
  if ((event.target as Element).closest(OWN_KEYS)) return;
  const setting = (Object.keys(SHORTCUTS) as Setting[]).find((key) => SHORTCUTS[key] === event.key.toUpperCase());
  if (setting) return cycle(setting, event.shiftKey ? -1 : 1);
  if (event.shiftKey) return;
  const arrow = event.key === "ArrowLeft" ? "previous" : event.key === "ArrowRight" ? "next" : undefined;
  if (arrow) document.querySelector<HTMLAnchorElement>(`[data-arrow="${arrow}"]`)?.click();
});
