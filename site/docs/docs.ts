import type { Style } from "../../compiler/svg.ts";
import { codeBlock } from "../code.ts";
import { stageParams } from "../effects-data.ts" with { type: "macro" };
import { FRAMEWORKS } from "../frameworks.ts";
import type { MessageKey } from "../i18n.ts";
import { caption, create, element, language, start, STYLE_ORDER, text } from "../shared.ts";

const SAMPLE = { name: "file-image", style: "line" as Style };
/** 名称里的 solid 已被同名风格的说明占用。 */
const NOTES: Record<string, MessageKey> = {
  react: "reactNote",
  vue: "vueNote",
  svelte: "svelteNote",
  solid: "solidFrameworkNote",
  js: "jsNote",
  svg: "svgNote",
  nsh: "nshNote",
  "nsh-rust": "nsh-rustNote",
  "gpui-kit": "gpui-kitNote",
  brayer: "brayerNote",
};

const main = element("main");
const contents = element("contents");
/** 随语言重写的段落。 */
const updates: (() => void)[] = [];
function live<T extends HTMLElement>(node: T, content: () => string): T {
  updates.push(() => {
    node.textContent = content();
  });
  return node;
}

function group(label: MessageKey) {
  const list = create("ul");
  contents.append(create("h2", "", caption(label)), list);
  return list;
}
function section(list: HTMLElement, id: string, heading: () => Node, ...content: Node[]) {
  const link = create("a", "", heading());
  link.href = `#${id}`;
  list.append(create("li", "", link));
  const node = create("section", "", create(id === "introduction" ? "h1" : "h2", "", heading()), ...content);
  node.id = id;
  main.append(node);
}
const code = (value: string) => {
  const node = create("code", "", value);
  node.translate = false;
  return node;
};
function table(headings: MessageKey[], rows: (Node | string)[][]) {
  const head = create("tr", "", ...headings.map((key) => {
    const cell = create("th", "", caption(key));
    cell.scope = "col";
    return cell;
  }));
  const body = rows.map(([first = "", ...rest]) => {
    const name = create("th", "", first);
    name.scope = "row";
    return create("tr", "", name, ...rest.map((value) => create("td", "", value)));
  });
  return create("div", "scroller", create("table", "", create("thead", "", head), create("tbody", "", ...body)));
}

const basics = group("start");
section(basics, "introduction", () => caption("introduction"), live(create("p", "lead"), () => text("introductionText")));
section(
  basics,
  "install",
  () => caption("installHeading"),
  create("p", "", caption("installText")),
  codeBlock("git clone https://github.com/zerx-lab/zerx-ui.git\ncd zerx-ui\nbun install").node,
  create("p", "", caption("installMore")),
);
section(
  basics,
  "naming",
  () => caption("naming"),
  live(create("p"), () => text("namingText", { example: "file-image → FileImage" })),
  table(
    ["styles", "entry", "colors"],
    STYLE_ORDER.map((style) => [caption(style), code(`/${style}`), caption(style === "color" ? "ownColors" : "followsText")]),
  ),
);
section(
  basics,
  "options",
  () => caption("options"),
  table(
    ["option", "defaultValue", "meaning"],
    [
      [code("size"), live(create("span"), () => text("nshSize", { web: "24", nsh: "16" })), caption("sizeOption")],
      [code("label"), "", caption("labelOption")],
      [code("strokeWidth"), "2", caption("strokeOption")],
      [caption("otherOptions"), "", caption("otherOptionsText")],
    ],
  ),
);

section(
  basics,
  "effects",
  () => caption("effects"),
  create("p", "", caption("effectsText")),
  table(
    ["option", "defaultValue", "meaning"],
    [
      [code("size"), "48", caption("effectSize")],
      [code("colors"), "", caption("effectColors")],
      [code("level"), "0.5", caption("effectLevel")],
      [code("speed"), "1", caption("effectSpeed")],
      [code("paused"), "false", caption("effectPaused")],
      [code("idle"), "false", caption("effectIdle")],
      [code("activation"), "0.22", caption("effectActivation")],
      [code("settle"), "0.65", caption("effectSettle")],
      [code("sound"), "", caption("effectSound")],
      [code("params"), "", caption("effectParams")],
      [code("label"), "", caption("labelOption")],
    ],
  ),
  create("h3", "", caption("params")),
  table(
    ["option", "defaultValue", "range", "meaning"],
    stageParams().map(({ name, value, min, max, title }) => [code(name), String(value), `${min} – ${max}`, live(create("span"), () => title[language])]),
  ),
);

const packages = group("frameworks");
for (const { id, name, install, usage, effect } of FRAMEWORKS) {
  const note = NOTES[id];
  // 静态文件没有线宽可设。
  const options = id === "svg" ? { size: 32, label: "Image" } : { size: 32, strokeWidth: 1.5, label: "Image" };
  section(
    packages,
    id,
    () => {
      const heading = create("span", "", name);
      heading.translate = false;
      return heading;
    },
    ...(note ? [create("p", "", caption(note))] : []),
    create("h3", "", caption("installHeading")),
    codeBlock(install).node,
    create("h3", "", caption("usage")),
    codeBlock(usage(SAMPLE)).node,
    create("h3", "", caption("withOptions")),
    codeBlock(usage({ ...SAMPLE, ...options })).node,
    ...(effect ? [create("h3", "", caption("effects")), codeBlock(effect({ name: "spectrum-orb", size: 64, level: 0.8 })).node] : []),
  );
}

// 目录标出正在看的一节。
const links = new Map([...contents.querySelectorAll("a")].map((link) => [link.hash.slice(1), link]));
const visible = new Set<string>();
const observer = new IntersectionObserver(
  (entries) => {
    for (const { target, isIntersecting } of entries) {
      if (isIntersecting) visible.add(target.id);
      else visible.delete(target.id);
    }
    const current = [...links.keys()].find((id) => visible.has(id));
    if (!current) return;
    for (const [id, link] of links) {
      if (id === current) link.ariaCurrent = "true";
      else link.removeAttribute("aria-current");
    }
  },
  { rootMargin: "-80px 0px -60% 0px" },
);
for (const node of main.children) observer.observe(node);

start("docsTitle", () => 0, () => {
  for (const update of updates) update();
});
// 内容由脚本生成,浏览器打开页面时还找不到锚点。
if (location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView();
