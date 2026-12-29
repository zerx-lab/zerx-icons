import { type Hue, PALETTE, STEPS } from "../../compiler/paint.ts";
import type { Style } from "../../compiler/svg.ts";
import { copyWith, frameworkCode } from "../code.ts";
import type { CatalogIndex, Chunk, Entry } from "../data.ts";
import { BADGES } from "../badges.ts" with { type: "macro" };
import { type Badge, drawing, exported, fillStack, withBadge } from "../drawing.ts";
import { caption, create, element, formatted, language, radio, reducedMotion, start, STYLE_ORDER, text, TINTS, tint, trackDrag } from "../shared.ts";

const DEFAULT_SIZE = 40;
const HEADING_HEIGHT = 56;
const GAP = 8;
/** 视口上下各多画这么多像素,滚动时不露白。 */
const OVERSCAN = 480;

// ───────── 数据 ─────────

let catalog: CatalogIndex = { version: "", chunkSize: 1, categories: [], styles: [], icons: [] };
let haystacks: string[] = [];
let indexByName = new Map<string, number>();

async function fetchJson<T>(path: string): Promise<T> {
  const response = await fetch(new URL(`../data/${path}`, document.baseURI));
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return response.json() as Promise<T>;
}

const chunks = new Map<string, Chunk>();
const pending = new Map<string, Promise<void>>();
const chunkPath = (icon: number, style: Style) => `${catalog.version}/${style}/${Math.floor(icon / catalog.chunkSize)}.json`;

/** 已加载就返回 SVG 文本,否则 undefined。 */
const markup = (icon: number, style: Style) => chunks.get(chunkPath(icon, style))?.[icon % catalog.chunkSize] ?? undefined;

/** 同一片只请求一次,到达后重画网格;失败后允许重试。 */
function load(icon: number, style: Style): Promise<void> {
  const path = chunkPath(icon, style);
  if (chunks.has(path)) return Promise.resolve();
  let request = pending.get(path);
  if (!request) {
    request = fetchJson<Chunk>(path)
      .then((chunk) => {
        chunks.set(path, chunk);
        if (results.length > 0) hideMessage();
        schedulePaint();
      })
      .finally(() => pending.delete(path));
    pending.set(path, request);
  }
  return request;
}

const hasStyle = ([, , , , styles]: Entry, style: Style) => (styles & (1 << catalog.styles.indexOf(style))) !== 0;
const titleOf = (entry: Entry) => (language === "zh" ? entry[1] : entry[2]);
const accentOf = (entry: Entry) => `light-dark(${entry[5]}, ${entry[6]})`;

// ───────── 状态与地址 ─────────

const state = { query: "", category: "all", style: "color" as Style, tint: undefined as Hue | undefined, size: DEFAULT_SIZE };
/** 键盘所在的图标,也是详情里显示的图标。 */
let selected = -1;
/** 详情打开时,图标名写进地址。 */
let opened = false;
/** 详情里可以单独换风格,不影响网格。 */
let detailStyle: Style = "color";
const badges: Badge[] = BADGES();
let badge: Badge | undefined;
let badgeTone: "mono" | "color" = "color";
/** 选中的徽标;不适合叠徽标的图标没有。 */
const shownBadge = () => (catalog.icons[selected]?.[9] ? badge : undefined);

function readAddress() {
  const params = new URLSearchParams(location.search);
  state.query = params.get("q")?.trim() ?? "";
  state.category = catalog.categories.find((category) => category === params.get("category")) ?? "all";
  state.style = STYLE_ORDER.find((style) => style === params.get("style")) ?? "color";
  state.tint = TINTS.find((hue) => hue === params.get("tint"));
  const size = Number(params.get("size"));
  state.size = size >= 16 && size <= 96 ? size : DEFAULT_SIZE;
  const named = indexByName.get(location.hash.slice(1));
  opened = named !== undefined;
  if (named !== undefined) selected = named;
  badge = badges.find(({ name }) => name === params.get("badge"));
  badgeTone = params.get("tone") === "mono" ? "mono" : "color";
  detailStyle = state.style;
}
function address() {
  const params = new URLSearchParams();
  if (state.query) params.set("q", state.query);
  if (state.category !== "all") params.set("category", state.category);
  const style = opened ? detailStyle : state.style;
  if (style !== "color") params.set("style", style);
  if (state.tint) params.set("tint", state.tint);
  if (state.size !== DEFAULT_SIZE) params.set("size", String(state.size));
  if (opened && badge) {
    params.set("badge", badge.name);
    if (badgeTone === "mono") params.set("tone", badgeTone);
  }
  const search = params.size > 0 ? `?${params}` : "";
  return `${location.pathname}${search}${opened ? `#${catalog.icons[selected]?.[0]}` : ""}`;
}
let addressTimer = 0;
/** 合并连续输入:浏览器会限制 replaceState 的频率。 */
function writeAddress() {
  window.clearTimeout(addressTimer);
  addressTimer = window.setTimeout(() => history.replaceState(history.state, "", address()), 200);
}

// ───────── 搜索 ─────────

/** 符合条件的图标下标,按显示顺序。 */
let results: number[] = [];

function search() {
  const query = state.query.toLowerCase();
  const words = query.split(/\s+/).filter(Boolean);
  const totals = catalog.categories.map(() => 0);
  const only = catalog.categories.findIndex((category) => category === state.category);
  // 三档:名称就是查询词、名称或标题里有词以它开头、其他匹配。同档保持目录顺序。
  const tiers: [number[], number[], number[]] = [[], [], []];
  catalog.icons.forEach((entry, icon) => {
    const haystack = haystacks[icon] ?? "";
    if (!hasStyle(entry, state.style) || !words.every((word) => haystack.includes(word))) return;
    totals[entry[3]] = (totals[entry[3]] ?? 0) + 1;
    if (only >= 0 && entry[3] !== only) return;
    const name = entry[0];
    const label = titleOf(entry).toLowerCase();
    if (!query || name === query || name.endsWith(`-${query}`) || label === query) tiers[0].push(icon);
    else if (`-${name}`.includes(`-${query}`) || ` ${label}`.includes(` ${query}`)) tiers[1].push(icon);
    else tiers[2].push(icon);
  });
  results = tiers.flat();

  const total = totals.reduce((sum, count) => sum + count, 0);
  for (const [category, number] of categoryNumbers) number.textContent = formatted(category === "all" ? total : (totals[catalog.categories.indexOf(category as never)] ?? 0));
  element("count").textContent = text(results.length === 1 ? "result" : "results", { count: formatted(results.length) });
  if (results.length === 0) showMessage(text("empty", { query: state.query }), text("clear"), clearFilters);
  else hideMessage();
  if (!opened && !results.includes(selected)) selected = results[0] ?? -1;
}

// ───────── 虚拟网格:行高固定,只有视口附近的行在 DOM 里 ─────────

const grid = element("grid");
const tools = element("tools");

interface Row {
  top: number;
  height: number;
  /** 本行图标在 `results` 里的范围;分类标题行两者相等。 */
  start: number;
  end: number;
}
let rows: Row[] = [];
let columns = 1;
let cellWidth = 0;
let painted = new Map<string, HTMLElement>();

function layout() {
  const width = grid.clientWidth;
  columns = Math.max(1, Math.floor((width + GAP) / (Math.max(104, state.size + 48) + GAP)));
  cellWidth = (width - GAP * (columns - 1)) / columns;
  const cellHeight = state.size + 76;
  grid.style.setProperty("--icon-size", `${state.size}px`);
  grid.style.setProperty("--cell-width", `${cellWidth}px`);
  grid.style.setProperty("--cell-height", `${cellHeight}px`);

  // 搜索结果按相关度排,不分组。
  const grouped = state.query === "" && state.category === "all";
  const categoryAt = (position: number) => catalog.icons[results[position] ?? -1]?.[3];
  rows = [];
  let top = 0;
  const add = (height: number, start: number, end: number) => {
    rows.push({ top, height, start, end });
    top += height;
  };
  for (let start = 0; start < results.length; ) {
    const category = categoryAt(start);
    if (grouped && (start === 0 || category !== categoryAt(start - 1))) add(HEADING_HEIGHT, start, start);
    let end = Math.min(results.length, start + columns);
    if (grouped) while (categoryAt(end - 1) !== category) end--;
    add(cellHeight + GAP, start, end);
    start = end;
  }
  grid.style.blockSize = `${top}px`;
}

/** 第一个底边低于 `y` 的行。 */
function rowAt(y: number) {
  let low = 0;
  let high = rows.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    const row = rows[middle];
    if (row && row.top + row.height <= y) low = middle + 1;
    else high = middle;
  }
  return low;
}

function paint() {
  const from = -grid.getBoundingClientRect().top - OVERSCAN;
  const to = from + window.innerHeight + OVERSCAN * 2;
  const next = new Map<string, HTMLElement>();
  for (let index = rowAt(from); index < rows.length; index++) {
    const row = rows[index];
    if (!row || row.top > to) break;
    if (row.start === row.end) {
      const category = catalog.categories[catalog.icons[results[row.start] ?? -1]?.[3] ?? -1];
      if (!category) continue;
      const heading = painted.get(category) ?? create("h2");
      heading.role = "presentation";
      heading.textContent = text(category);
      heading.style.transform = `translateY(${row.top}px)`;
      next.set(category, heading);
      continue;
    }
    for (let position = row.start; position < row.end; position++) {
      const icon = results[position];
      const entry = icon === undefined ? undefined : catalog.icons[icon];
      if (icon === undefined || !entry) continue;
      const key = `icon-${entry[0]}`;
      const cell = painted.get(key) ?? createCell(icon, entry, key);
      cell.style.transform = `translate(${(position - row.start) * (cellWidth + GAP)}px, ${row.top}px)`;
      cell.ariaPosInSet = String(position + 1);
      cell.ariaSetSize = String(results.length);
      cell.ariaSelected = String(icon === selected);
      const label = cell.lastElementChild;
      if (label && label.textContent !== titleOf(entry)) label.textContent = titleOf(entry);
      next.set(key, cell);
    }
  }
  for (const [key, node] of painted) if (!next.has(key)) node.remove();
  for (const [key, node] of next) if (!painted.has(key)) grid.append(node);
  painted = next;
  const active = `icon-${catalog.icons[selected]?.[0]}`;
  if (painted.has(active)) grid.setAttribute("aria-activedescendant", active);
  else grid.removeAttribute("aria-activedescendant");
  draw();
}

function createCell(icon: number, entry: Entry, id: string) {
  const cell = create("div", "cell flood", create("span", "picture"), create("span", "label"));
  cell.id = id;
  cell.role = "option";
  cell.dataset["icon"] = String(icon);
  cell.style.setProperty("--accent", accentOf(entry));
  return cell;
}

/** 给已加载的格子画上图标;还缺的合并成一批请求,飞快滚过的不请求。 */
function draw() {
  let missing = false;
  for (const cell of painted.values()) {
    const icon = Number(cell.dataset["icon"]);
    const picture = cell.firstElementChild;
    if (Number.isNaN(icon) || !picture || cell.dataset["drawn"] === state.style) continue;
    const svg = markup(icon, state.style);
    if (svg) {
      picture.replaceChildren(drawing(svg));
      cell.dataset["drawn"] = state.style;
    } else missing = true;
  }
  if (missing) loadTimer ||= window.setTimeout(loadVisible, 60);
}
let loadTimer = 0;
async function loadVisible() {
  loadTimer = 0;
  const { style } = state;
  const wanted = new Map<string, number>();
  for (const cell of painted.values()) {
    const icon = Number(cell.dataset["icon"]);
    if (!Number.isNaN(icon) && !markup(icon, style)) wanted.set(chunkPath(icon, style), icon);
  }
  await Promise.all(
    [...wanted.values()].map((icon) =>
      load(icon, style).catch(() => showMessage(text("failed"), text("retry"), () => {
        hideMessage();
        draw();
      })),
    ),
  );
}

let frame = 0;
const schedulePaint = () => {
  frame ||= requestAnimationFrame(() => {
    frame = 0;
    paint();
  });
};
window.addEventListener("scroll", schedulePaint, { passive: true });

/** 重排后让原来在最上面的图标留在原位。 */
function relayout() {
  const offset = tools.getBoundingClientRect().bottom - grid.getBoundingClientRect().top;
  const before = rows[rowAt(offset)];
  const anchor = before && results[before.start];
  layout();
  if (before && anchor !== undefined && window.scrollY > 0) {
    const row = rowOf(anchor);
    if (row) window.scrollBy({ top: row.top - before.top, behavior: "instant" });
  }
  paint();
}
let knownWidth = 0;
new ResizeObserver(() => {
  if (grid.clientWidth === knownWidth) return;
  knownWidth = grid.clientWidth;
  relayout();
}).observe(grid);
window.addEventListener("resize", schedulePaint);

function rowOf(icon: number) {
  const position = results.indexOf(icon);
  return position < 0 ? undefined : rows.find((row) => position >= row.start && position < row.end);
}
function reveal(icon: number) {
  const row = rowOf(icon);
  if (!row) return;
  const top = grid.getBoundingClientRect().top + row.top;
  const upper = tools.getBoundingClientRect().bottom;
  if (top < upper) window.scrollBy({ top: top - upper, behavior: "instant" });
  else if (top + row.height > window.innerHeight) window.scrollBy({ top: top + row.height - window.innerHeight, behavior: "instant" });
}

/** 条件变化:重新搜索并回到开头。 */
function refresh() {
  search();
  window.scrollTo({ top: 0, behavior: "instant" });
  layout();
  paint();
  writeAddress();
}

// ───────── 提示 ─────────

let messageAction = () => {};
function showMessage(content: string, action: string, run: () => void) {
  element("message-text").textContent = content;
  element("message-action").textContent = action;
  messageAction = run;
  element("message").hidden = false;
}
function hideMessage() {
  element("message").hidden = true;
}
element("message-action").addEventListener("click", () => messageAction());
function clearFilters() {
  state.query = queryInput.value = "";
  state.category = "all";
  renderControls();
  refresh();
  queryInput.focus();
}

// ───────── 筛选控件 ─────────

const queryInput = element<HTMLInputElement>("query");
const sizeInput = element<HTMLInputElement>("size");
const categoryNumbers = new Map<string, HTMLElement>();

for (const style of STYLE_ORDER) {
  element("styles").append(radio("style", style, () => setStyle(style), caption(style)));
  element("variants").append(
    radio("variant", style, () => {
      detailStyle = style;
      renderDetail();
      writeAddress();
    }, create("span", "picture"), caption(style)),
  );
}
for (const hue of [undefined, ...TINTS]) {
  const name = caption(hue ?? "ink");
  name.className = "sr-only";
  const choice = radio("tint", hue ?? "", () => {
    state.tint = hue;
    renderControls();
    writeAddress();
  }, name);
  choice.style.setProperty("--swatch", tint(hue));
  element("tints").append(choice);
}
for (const tone of ["mono", "color"] as const) {
  element("badge-tones").append(
    radio("badge-tone", tone, () => {
      badgeTone = tone;
      renderDetail();
      writeAddress();
    }, caption(tone === "mono" ? "badgeMono" : "badgeColor")),
  );
}
const badgeNames = [undefined, ...badges].map((choice) => {
  const name = create("span", "sr-only");
  element("badges").append(
    radio("badge", choice?.name ?? "", () => {
      badge = choice;
      renderDetail();
      writeAddress();
    }, create("span", "picture"), name),
  );
  return { name, choice };
});
const motionInput = element<HTMLInputElement>("motion");
motionInput.addEventListener("change", () => renderUsage());
let playTimer = 0;
element("play").addEventListener("click", () => {
  const preview = element("preview");
  window.clearTimeout(playTimer);
  preview.removeAttribute("data-zx-play");
  // 取消进行中的动画与退回过渡并重排,连续点击才会从静止姿态重新播。
  for (const animation of preview.getAnimations({ subtree: true })) animation.cancel();
  void preview.offsetWidth;
  preview.setAttribute("data-zx-play", "");
  playTimer = window.setTimeout(() => preview.removeAttribute("data-zx-play"), 1100);
});
let previewSize = 24;
for (const size of [16, 24, 32, 48]) {
  element("sizes").append(
    radio("preview-size", String(size), () => {
      previewSize = size;
      renderUsage();
    }, create("span", "picture"), create("span", "", String(size))),
  );
}
document.querySelector('input[name="preview-size"][value="24"]')?.toggleAttribute("checked", true);
function buildCategories() {
  for (const category of ["all", ...catalog.categories] as const) {
    const number = create("span", "number");
    categoryNumbers.set(category, number);
    element("categories").append(
      radio("category", category, () => {
        state.category = category;
        refresh();
      }, caption(category), number),
    );
  }
  const effects = create("a", "", caption("effects"));
  effects.href = "../effects/";
  element("categories").append(effects);
}
function setStyle(style: Style) {
  state.style = style;
  renderControls();
  search();
  relayout();
  writeAddress();
}
function renderControls() {
  if (queryInput.value.trim() !== state.query) queryInput.value = state.query;
  sizeInput.value = String(state.size);
  element("size-value").textContent = String(state.size);
  for (const input of document.querySelectorAll<HTMLInputElement>('input[type="radio"]')) {
    if (input.name === "category") input.checked = input.value === state.category;
    if (input.name === "style") input.checked = input.value === state.style;
    if (input.name === "tint") input.checked = input.value === (state.tint ?? "");
  }
  // 彩色风格有自己的颜色,不受文字颜色影响。
  element("tints").hidden = state.style === "color";
  document.body.style.setProperty("--tint", tint(state.tint));
}
queryInput.addEventListener("input", () => {
  state.query = queryInput.value.trim();
  refresh();
});
sizeInput.addEventListener("input", () => {
  state.size = sizeInput.valueAsNumber;
  element("size-value").textContent = String(state.size);
  relayout();
  writeAddress();
});
document.addEventListener("keydown", (event) => {
  if (event.key !== "/" || event.metaKey || event.ctrlKey || event.altKey || event.target === queryInput || dialog.open) return;
  event.preventDefault();
  queryInput.focus();
});

// ───────── 选中 ─────────

grid.addEventListener("click", (event) => {
  const cell = (event.target as Element).closest<HTMLElement>(".cell");
  if (!cell) return;
  selected = Number(cell.dataset["icon"]);
  paint();
  openDialog();
});
grid.addEventListener("keydown", (event) => {
  if (event.metaKey || event.ctrlKey || event.altKey) return;
  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    if (selected >= 0) openDialog();
    return;
  }
  const position = results.indexOf(selected);
  let target: number | undefined;
  if (event.key === "ArrowRight") target = position + 1;
  else if (event.key === "ArrowLeft") target = position - 1;
  else if (event.key === "Home") target = 0;
  else if (event.key === "End") target = results.length - 1;
  else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    const cells = rows.filter((row) => row.end > row.start);
    const index = cells.findIndex((row) => position >= row.start && position < row.end);
    const row = cells[index + (event.key === "ArrowDown" ? 1 : -1)];
    const column = position - (cells[index]?.start ?? 0);
    if (row) target = Math.min(row.start + column, row.end - 1);
  } else return;
  event.preventDefault();
  const icon = target === undefined ? undefined : results[target];
  if (icon === undefined) return;
  selected = icon;
  reveal(icon);
  paint();
});

// ───────── 详情 ─────────

const dialog = element<HTMLDialogElement>("dialog");

function openDialog() {
  if (dialog.open) return;
  detailStyle = state.style;
  opened = true;
  // 压入一条记录,后退键就能关闭详情。
  window.clearTimeout(addressTimer);
  history.replaceState(history.state, "", address().split("#")[0]);
  history.pushState({ dialog: true }, "", address());
  renderDetail();
  dialog.showModal();
}
dialog.addEventListener("close", () => {
  if ((history.state as { dialog?: boolean } | null)?.dialog) history.back();
  else if (opened) {
    opened = false;
    writeAddress();
  }
  grid.focus({ preventScroll: true });
});
element("close").addEventListener("click", () => dialog.close());
if (!("closedBy" in HTMLDialogElement.prototype)) {
  // Safari 还没有 closedby。按下与松开都在外面才关,免得拖选文字时误关。
  const outside = (event: PointerEvent) => {
    const box = dialog.getBoundingClientRect();
    return event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom;
  };
  let pressedOutside = false;
  dialog.addEventListener("pointerdown", (event) => {
    pressedOutside = outside(event);
  });
  dialog.addEventListener("pointerup", (event) => {
    if (pressedOutside && outside(event)) dialog.close();
  });
}
window.addEventListener("popstate", () => {
  window.clearTimeout(addressTimer);
  readAddress();
  renderControls();
  search();
  relayout();
  if (opened) {
    renderDetail();
    if (!dialog.open) dialog.showModal();
  } else if (dialog.open) dialog.close();
});

/** 复制与下载的 SVG:选了颜色就写死那个颜色,否则保留 `currentColor`。 */
const tintHex = () => (state.tint && detailStyle !== "color" ? PALETTE[state.tint][STEPS.indexOf(600)] : undefined);
function exportedDetail() {
  const svg = markup(selected, detailStyle);
  return svg && exported(withBadge(svg, detailStyle, shownBadge(), badgeTone)).replaceAll("currentColor", tintHex() ?? "currentColor");
}

const renderUsage = frameworkCode(element("usage"), ({ usage }) => {
  const name = catalog.icons[selected]?.[0];
  const color = tintHex();
  const mark = shownBadge();
  const ownTone = detailStyle === "color" ? "color" : "mono";
  return name
    ? usage({
        name,
        style: detailStyle,
        size: previewSize,
        motion: motionInput.checked,
        ...(color && { color }),
        ...(mark && { badge: mark.name }),
        ...(mark && badgeTone !== ownTone && { badgeTone }),
      })
    : "";
});

/** 详情里的四种风格来自四个切片;加载途中换了图标就作废。 */
async function renderDetail() {
  const icon = selected;
  const entry = catalog.icons[icon];
  if (!entry) return;
  const [name, , , category, , , , tags, files] = entry;
  const available = STYLE_ORDER.filter((style) => hasStyle(entry, style));
  if (!available.includes(detailStyle)) detailStyle = available[0] ?? "color";
  element("preview").style.setProperty("--accent", accentOf(entry));
  element("preview").classList.toggle("field", detailStyle === "color");
  element("title").textContent = titleOf(entry);
  element("name").textContent = name;
  element("category").textContent = text(catalog.categories[category] ?? "all");
  element("facts").replaceChildren(
    ...([["tags", tags], ["files", files]] as const)
      .filter(([, values]) => values.length > 0)
      .map(([key, values]) => create("div", "", create("dt", "", text(key)), create("dd", "", values.join(", ")))),
  );
  for (const input of element("variants").querySelectorAll("input")) input.checked = input.value === detailStyle;
  for (const input of element("badges").querySelectorAll("input")) input.checked = input.value === (badge?.name ?? "");
  for (const input of element("badge-tones").querySelectorAll("input")) input.checked = input.value === badgeTone;
  for (const { name, choice } of badgeNames) name.textContent = choice?.title[language] ?? text("noBadge");
  element("badge-options").hidden = !entry[9];
  renderUsage();
  await Promise.all(available.map((style) => load(icon, style))).catch(() => {});
  if (icon !== selected) return;

  for (const label of element("variants").querySelectorAll("label")) {
    const svg = markup(icon, label.querySelector("input")?.value as Style);
    label.hidden = !svg;
    if (svg) label.querySelector(".picture")?.replaceChildren(drawing(svg));
  }
  const plain = markup(icon, detailStyle);
  if (!plain) return;
  for (const label of element("badges").querySelectorAll("label")) {
    const choice = badges.find(({ name }) => name === label.querySelector("input")?.value);
    label.querySelector(".picture")?.replaceChildren(drawing(withBadge(plain, detailStyle, choice, badgeTone)));
  }
  const svg = withBadge(plain, detailStyle, shownBadge(), badgeTone);
  fillStack(element("stack"), svg);
  for (const label of element("sizes").querySelectorAll("label")) {
    const small = drawing(svg);
    const size = label.querySelector("input")?.value ?? "";
    small.setAttribute("width", size);
    small.setAttribute("height", size);
    label.querySelector(".picture")?.replaceChildren(small);
  }
  const download = element<HTMLAnchorElement>("download");
  download.href = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(exportedDetail() ?? "")}`;
  download.download = `${name}-${detailStyle}.svg`;
}

copyWith(element("copy-svg"), exportedDetail);
copyWith(element("copy-name"), () => catalog.icons[selected]?.[0]);

const stage = element("stage");
trackDrag(
  stage,
  (dx, dy) => {
    // 稍微拆开,转动才看得出层次。
    stage.style.setProperty("--spread", reducedMotion.matches ? "0" : "0.4");
    stage.style.setProperty("--turn-x", String(dy * -0.3));
    stage.style.setProperty("--turn-y", String(dx * 0.3));
  },
  () => {
    for (const name of ["--spread", "--turn-x", "--turn-y"]) stage.style.setProperty(name, "0");
  },
);

// ───────── 启动 ─────────

async function open() {
  try {
    catalog = await fetchJson<CatalogIndex>("index.json");
  } catch {
    showMessage(text("failed"), text("retry"), () => location.reload());
    return;
  }
  haystacks = catalog.icons.map(([name, zh, en, , , , , tags, files]) => [name, zh, en, ...tags, ...files].join(" ").toLowerCase());
  indexByName = new Map(catalog.icons.map(([name], icon) => [name, icon]));
  buildCategories();
  readAddress();
  renderControls();
  start("iconsTitle", () => catalog.icons.length, () => {
    search();
    layout();
    paint();
    if (opened) renderDetail();
  });
  if (!opened) return;
  reveal(selected);
  paint();
  dialog.showModal();
}
open();
