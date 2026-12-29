import { type Effect, type EffectOptions, type MountedEffect, mountEffect } from "../../packages/core/effect.js";
import * as catalog from "../../packages/core/effects/index.js";
import { pascalCase } from "../../compiler/names.ts";
import { type Hue, PALETTE, STEPS } from "../../compiler/paint.ts";
import { copyWith, frameworkCode } from "../code.ts";
import { effectInfo } from "../effects-data.ts" with { type: "macro" };
import { readSound, renderPanel, type Settings, stopSound } from "./panel.ts";
import { caption, create, element, language, radio, start, text, TINTS, tint } from "../shared.ts";

const DEFAULT_LEVEL = 0.5;
const PREVIEW_SIZES = [20, 32, 48, 64];

const modules = catalog as Record<string, Effect>;
const items = (await effectInfo()).flatMap((info) => {
  const effect = modules[pascalCase(info.name)];
  return effect ? [{ ...info, effect }] : [];
});
type Group = (typeof items)[number]["group"];
/** 数据已按分组排好。 */
const GROUPS = [...new Set(items.map(({ group }) => group))];

// ───────── 状态 ─────────

const state = { group: "all" as Group | "all", colors: undefined as string[] | undefined, level: DEFAULT_LEVEL, paused: false };
let selected = items[0];
let previewSize = 48;
/** 图库里的常驻,弹窗里的随弹窗开关。 */
const gallery: { mounted: MountedEffect; name: string }[] = [];
let previews: MountedEffect[] = [];

/** 在面板里改过的特效;图库里也显示改后的样子。 */
const changed = new Map<string, Settings>();
const options = (name: string): EffectOptions => ({ colors: state.colors, level: state.level, paused: state.paused, ...changed.get(name) });
function refreshDetail() {
  if (!selected) return;
  const { name } = selected;
  for (const mounted of previews) mounted.update({ ...options(name), sound: readSound });
  for (const tile of gallery) if (tile.name === name) tile.mounted.update(options(name));
  renderUsage();
}
function refresh() {
  for (const { mounted, name } of gallery) mounted.update(options(name));
  renderUsage();
}
function writeAddress() {
  const search = state.group === "all" ? "" : `?group=${state.group}`;
  history.replaceState(null, "", `${location.pathname}${search}${dialog.open ? `#${selected?.name}` : ""}`);
}

// ───────── 图库 ─────────

const captions: { node: HTMLElement; title: { zh: string; en: string } }[] = [];
const sections = GROUPS.map((group) => {
  const members = items.filter((item) => item.group === group);
  const tiles = create("div", "tiles");
  for (const item of members) {
    const canvas = create("canvas");
    canvas.ariaHidden = "true";
    const label = create("span");
    const tile = create("button", "", canvas, label);
    tile.type = "button";
    tile.addEventListener("click", () => {
      selected = item;
      dialog.showModal();
      openDetail();
    });
    captions.push({ node: label, title: item.title });
    gallery.push({ mounted: mountEffect(canvas, item.effect, options(item.name)), name: item.name });
    tiles.append(tile);
  }
  const node = create("section", "group", create("h2", "", caption(group)), tiles);
  element("gallery").append(node);
  return { group, node, count: members.length };
});

for (const group of ["all", ...GROUPS] as const) {
  const count = sections.reduce((sum, section) => sum + (group === "all" || section.group === group ? section.count : 0), 0);
  element("groups").append(
    radio("group", group, () => {
      state.group = group;
      showGroup();
      writeAddress();
    }, caption(group), create("span", "number", String(count))),
  );
}
function showGroup() {
  for (const { group, node } of sections) node.hidden = state.group !== "all" && state.group !== group;
}

// ───────── 工具栏 ─────────

/** 同一色系取深、中、浅三阶,材质才有明暗。 */
const shades = (hue: Hue) => [600, 400, 200].map((step) => PALETTE[hue][STEPS.indexOf(step as (typeof STEPS)[number])] ?? "");
const swatchNames = ([undefined, "ink", ...TINTS] as const).map((choice) => {
  const name = create("span", "sr-only");
  const swatch = radio("colors", choice ?? "own", () => {
    state.colors = choice === undefined ? undefined : choice === "ink" ? ["currentColor"] : shades(choice);
    refresh();
  }, name);
  const [sky, violet, pink] = [PALETTE.sky[4], PALETTE.violet[5], PALETTE.pink[4]];
  swatch.style.setProperty("--swatch", choice === undefined ? `conic-gradient(${sky}, ${violet}, ${pink}, ${sky})` : tint(choice === "ink" ? undefined : choice));
  if (choice === undefined) swatch.querySelector("input")?.setAttribute("checked", "");
  element("colors").append(swatch);
  return { name, key: choice ?? ("ownColors" as const) };
});

const level = element<HTMLInputElement>("level");
const size = element<HTMLInputElement>("size");
function renderSliders() {
  element("level-value").textContent = state.level.toFixed(2);
  element("size-value").textContent = size.value;
  element("gallery").style.setProperty("--size", `${size.value}px`);
}
level.addEventListener("input", () => {
  state.level = level.valueAsNumber;
  renderSliders();
  refresh();
});
size.addEventListener("input", renderSliders);
element("pause").addEventListener("click", () => {
  state.paused = !state.paused;
  element("pause").textContent = text(state.paused ? "resume" : "pause");
  refresh();
});

// ───────── 详情 ─────────

const dialog = element<HTMLDialogElement>("dialog");
for (const side of PREVIEW_SIZES) {
  const choice = radio("preview-size", String(side), () => {
    previewSize = side;
    renderUsage();
  }, create("span", "picture"), document.createTextNode(String(side)));
  choice.querySelector("input")?.toggleAttribute("checked", side === previewSize);
  element("sizes").append(choice);
}
const renderUsage = frameworkCode(element("usage"), ({ effect }) =>
  effect?.({
    name: selected?.name ?? "",
    size: previewSize,
    ...(state.level !== DEFAULT_LEVEL && { level: state.level }),
    ...(state.colors && { colors: state.colors }),
    ...(selected && changed.get(selected.name)),
  }),
);

function showPanel() {
  if (!selected) return;
  const { name, effect } = selected;
  const settings = changed.get(name) ?? { params: {} };
  changed.set(name, settings);
  renderPanel({ info: selected, settings, colors: state.colors ?? effect.colors, level: state.level }, refreshDetail);
}
element("reset").addEventListener("click", () => {
  if (!selected) return;
  changed.delete(selected.name);
  showPanel();
  refreshDetail();
});

function renderDetail() {
  if (!selected) return;
  element("title").textContent = selected.title[language];
  element("name").textContent = selected.name;
  element("group").textContent = text(selected.group);
  element("tags").textContent = selected.tags.join(language === "zh" ? "、" : ", ");
}
function openDetail() {
  if (!selected) return;
  const { effect } = selected;
  const large = create("canvas");
  element("show").replaceChildren(large);
  const small = [...element("sizes").querySelectorAll<HTMLElement>(".picture")].map((picture, index) => {
    const canvas = create("canvas");
    canvas.style.inlineSize = canvas.style.blockSize = `${PREVIEW_SIZES[index]}px`;
    picture.replaceChildren(canvas);
    return canvas;
  });
  previews = [large, ...small].map((canvas) => mountEffect(canvas, effect, { ...options(selected?.name ?? ""), sound: readSound }));
  renderDetail();
  showPanel();
  renderUsage();
  writeAddress();
}
dialog.addEventListener("close", () => {
  for (const mounted of previews) mounted.destroy();
  previews = [];
  stopSound();
  writeAddress();
});
element("close").addEventListener("click", () => dialog.close());
copyWith(element("copy-name"), () => selected?.name);

// ───────── 启动 ─────────

state.group = GROUPS.find((group) => group === new URLSearchParams(location.search).get("group")) ?? "all";
for (const input of document.querySelectorAll<HTMLInputElement>('input[name="group"]')) input.checked = input.value === state.group;
showGroup();
renderSliders();
start("effectsTitle", () => items.length, () => {
  for (const { node, title } of captions) node.textContent = title[language];
  for (const { name, key } of swatchNames) name.textContent = text(key);
  element("pause").textContent = text(state.paused ? "resume" : "pause");
  renderDetail();
  if (dialog.open) showPanel();
});
const named = items.find(({ name }) => name === location.hash.slice(1));
if (named) {
  selected = named;
  dialog.showModal();
  openDetail();
}
