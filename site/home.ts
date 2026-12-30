import { PALETTE } from "../compiler/paint.ts";
import type { Style } from "../compiler/svg.ts";
import { type Effect, mountEffect } from "../packages/core/effect.js";
import { Bubble, DotMorph, DotSphere, DotVortex, GlowFrame, HaloRing, MagmaOrb, Mercury, OpalOrb, SilkOrb, SpectrumOrb } from "../packages/core/effects/index.js";
import { frameworkCode } from "./code.ts";
import { TARGETS } from "./components/options.ts";
import { drawing, fillStack, KEYLINES } from "./drawing.ts";
import { home } from "./home-data.ts" with { type: "macro" };
import { create, element, formatted, language, radio, reducedMotion, start, STYLE_ORDER, text, TINTS, tint } from "./shared.ts";

// 宏在打包时执行,这里拿到的已是普通对象。
const { count, tiles, keylines, categories, effectTitles, components } = await home();
const effectCount = Object.keys(effectTitles).length;

// ───────── 首屏:图标、特效与组件各一格 ─────────

element("specimen").append(...STYLE_ORDER.flatMap((value) => tiles.slice(0, 4).map(({ svg }) => drawing(svg[value]))));
mountEffect(element<HTMLCanvasElement>("hero-effect"), SilkOrb);
frameworkCode(element("install"), ({ install }) => install);

// ───────── 图标:切换风格,指到哪个图标就在大格里拆开哪个 ─────────

let style: Style = STYLE_ORDER[0];
let subject = 0;
const field = element("subject");

function showSubject(index: number) {
  const tile = tiles[index];
  if (!tile) return;
  subject = index;
  fillStack(element("stack"), tile.svg[style]);
  field.style.setProperty("--accent", tile.accent);
  element("heading-icon").replaceChildren(drawing(tile.svg[style]));
  labelSubject();
}
function labelSubject() {
  element("subject-title").textContent = tiles[subject]?.title[language] ?? "";
  element("subject-name").textContent = tiles[subject]?.name ?? "";
}

const links = tiles.map(({ accent }, index) => {
  const link = create("a", "flood");
  link.style.setProperty("--accent", accent);
  link.style.setProperty("--index", String(index));
  link.addEventListener("pointerenter", () => showSubject(index));
  link.addEventListener("focus", () => showSubject(index));
  return link;
});
element("tiles").append(...links);

function setStyle(next: Style) {
  style = next;
  links.forEach((link, index) => {
    const tile = tiles[index];
    if (!tile) return;
    link.href = `icons/${style === STYLE_ORDER[0] ? "" : `?style=${style}`}#${tile.name}`;
    link.replaceChildren(drawing(tile.svg[style]));
  });
  showSubject(subject);
}

const styleNames = STYLE_ORDER.map((value) => {
  const caption = create("span");
  const choice = radio("style", value, () => setStyle(value), caption);
  if (value === style) choice.querySelector("input")?.setAttribute("checked", "");
  element("styles").append(choice);
  return caption;
});

field.addEventListener("pointermove", (event) => {
  if (event.pointerType !== "mouse" || reducedMotion.matches) return;
  const box = field.getBoundingClientRect();
  field.style.setProperty("--turn-y", String(((event.clientX - box.left) / box.width - 0.5) * 36));
  field.style.setProperty("--turn-x", String((0.5 - (event.clientY - box.top) / box.height) * 28));
});
field.addEventListener("pointerleave", () => {
  field.style.removeProperty("--turn-x");
  field.style.removeProperty("--turn-y");
});

// ───────── 风格对照:左侧说明与右侧每一行对齐 ─────────

const methods = STYLE_ORDER.map((value) => {
  const [name, note] = [create("dt"), create("dd")];
  element("methods").append(create("div", "", name, note));
  return { value, name, note };
});
const compare = element("compare");
compare.style.setProperty("--rows", String(STYLE_ORDER.length));
const charted = tiles.filter((_, index) => index % 2 === 0);
for (const side of compare.querySelectorAll(".chart")) side.append(...STYLE_ORDER.flatMap((value) => charted.map(({ svg }) => drawing(svg[value]))));
const divider = element<HTMLInputElement>("divider");
divider.addEventListener("input", () => {
  // 滑块宽 44px,中心走不到两端;换算成中心的真实位置,分隔线才跟手。
  compare.style.setProperty("--split", `calc(22px + (100% - 44px) * ${divider.valueAsNumber / 100})`);
});

// ───────── 尺寸、颜色、关键线、色板 ─────────

const [first, second, third, fourth] = tiles;
if (first) {
  for (const size of [16, 24, 32, 48, 64]) {
    const icon = drawing(first.svg.line);
    icon.style.inlineSize = icon.style.blockSize = `${size}px`;
    element("sizes").append(icon);
  }
}
for (const tile of [first, second, third, fourth]) if (tile) element("tinted").append(drawing(tile.svg.duotone));

const tintNames = [undefined, ...TINTS].map((hue) => {
  const name = create("span", "sr-only");
  const choice = radio("tint", hue ?? "ink", () => element("tint").style.setProperty("--tint", tint(hue)), name);
  choice.style.setProperty("--swatch", tint(hue));
  if (!hue) choice.querySelector("input")?.setAttribute("checked", "");
  element("swatches").append(choice);
  return { name, key: hue ?? ("ink" as const) };
});

keylines.forEach((svg, index) => {
  const guide = drawing(KEYLINES);
  const current = guide.children[index];
  current?.classList.add("current");
  // 移到最后,免得被其他轮廓压住。
  if (current) guide.append(current);
  element("keylines").append(create("div", "", drawing(svg), guide));
});

for (const steps of Object.values(PALETTE)) {
  for (const color of steps) {
    const swatch = create("i");
    swatch.style.background = color;
    element("palette").append(swatch);
  }
}

// ───────── 分类 ─────────

const categoryLinks = categories.map(({ category, count: total, samples }) => {
  const [name, amount] = [create("span"), create("span", "quiet")];
  const link = create("a", "", create("span", "caption", name, amount), create("span", "samples", ...samples.map(drawing)));
  link.href = `icons/?category=${category}`;
  element("categories").append(create("li", "", link));
  return { category, total, name, amount };
});

// ───────── 特效:实时播放,三组各取几个 ─────────

const showcase: Effect[] = [SpectrumOrb, DotSphere, OpalOrb, HaloRing, DotVortex, Mercury, DotMorph, MagmaOrb, GlowFrame, Bubble];
const effectLinks = showcase.map((effect) => {
  const canvas = create("canvas");
  canvas.ariaHidden = "true";
  const link = create("a", "flood", canvas);
  link.href = `effects/#${effect.name}`;
  mountEffect(canvas, effect);
  element("effects").append(link);
  return { link, title: effectTitles[effect.name] };
});

// ───────── 组件:全部名称,各自链到文档页 ─────────

element("component-links").append(
  ...components.map(({ name, title }) => {
    const link = create("a", "", title);
    link.href = `components/${name}/`;
    link.lang = "en";
    return create("li", "", link);
  }),
);

setStyle(style);
start("homeTitle", () => count, () => {
  element("component-count").textContent = formatted(components.length);
  element("components-lede").textContent = text("componentsHomeLede", { count: formatted(components.length), targets: formatted(TARGETS.length) });
  const names = STYLE_ORDER.map((value) => text(value));
  element("icon-count").textContent = formatted(count);
  element("effect-count").textContent = formatted(effectCount);
  element("effects-lede").textContent = text("effectsLede", { count: formatted(effectCount) });
  for (const { link, title } of effectLinks) link.ariaLabel = title?.[language] ?? "";
  element("icons-lede").textContent = text("iconsLede", {
    count: formatted(count),
    styles: new Intl.ListFormat(language === "zh" ? "zh-CN" : "en", { type: "conjunction" }).format(language === "zh" ? names : names.map((name) => name.toLowerCase())),
  });
  styleNames.forEach((caption, index) => {
    caption.textContent = names[index] ?? "";
  });
  for (const { value, name, note } of methods) {
    name.textContent = text(value);
    note.textContent = text(`${value}Note`);
  }
  for (const { name, key } of tintNames) name.textContent = text(key);
  for (const { category, total, name, amount } of categoryLinks) {
    name.textContent = text(category);
    amount.textContent = formatted(total);
  }
  links.forEach((link, index) => {
    link.ariaLabel = tiles[index]?.title[language] ?? "";
  });
  labelSubject();
});
