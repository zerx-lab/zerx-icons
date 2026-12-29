import { drawing, fillStack } from "./drawing.ts";
import { home } from "./home-data.ts" with { type: "macro" };
import { create, element, formatted, language, reducedMotion, start, text } from "./shared.ts";

// 宏在打包时执行,这里拿到的已是普通对象。
const { count, reel, wall, chart } = await home();

// ───────── 开场:滚动时图标逐层拆开,换成下一种风格再合拢 ─────────

const track = element("reel");
const scene = element("scene");
const subject = element("subject");
let current = 0;

const step = () => (track.offsetHeight - scene.offsetHeight) / (reel.length - 1);
const buttons = reel.map((_, index) => {
  const button = create("button");
  button.type = "button";
  button.addEventListener("click", () => window.scrollTo({ top: track.offsetTop + index * step() }));
  element("reel-list").append(create("li", "", button));
  return button;
});
track.style.setProperty("--count", String(reel.length));

function show(index: number) {
  const shown = reel[index];
  if (!shown) return;
  current = index;
  fillStack(element("reel-stack"), shown.svg);
  scene.style.setProperty("--accent", shown.accent);
  labelReel();
}
function labelReel() {
  buttons.forEach((button, index) => {
    const style = reel[index]?.style;
    if (style) button.textContent = text(style);
    button.setAttribute("aria-current", String(index === current));
  });
  const style = reel[current]?.style;
  if (!style) return;
  element("giant").textContent = text(style);
  element("note").textContent = text(`${style}Note`);
}

const ramp = (from: number, to: number, value: number) => {
  const x = Math.min(1, Math.max(0, (value - from) / (to - from)));
  return x * x * (3 - 2 * x);
};
let frame = 0;
function followScroll() {
  frame = 0;
  const position = Math.min(reel.length - 1, Math.max(0, (window.scrollY - track.offsetTop) / step()));
  const index = Math.round(position);
  if (index !== current) show(index);
  // 每一档中段保持合拢,接近换图标时才拆开、淡出。
  const away = reducedMotion.matches ? 0 : Math.abs(position - index);
  scene.style.setProperty("--spread", String(ramp(0.15, 0.5, away)));
  scene.style.setProperty("--shown", String(1 - ramp(0.38, 0.5, away)));
}
window.addEventListener("scroll", () => {
  frame ||= requestAnimationFrame(followScroll);
}, { passive: true });

scene.addEventListener("pointermove", (event) => {
  if (event.pointerType !== "mouse" || reducedMotion.matches) return;
  subject.style.setProperty("--turn-y", String((event.clientX / window.innerWidth - 0.5) * 44));
  subject.style.setProperty("--turn-x", String((0.5 - event.clientY / window.innerHeight) * 32));
});
scene.addEventListener("pointerleave", () => {
  subject.style.removeProperty("--turn-x");
  subject.style.removeProperty("--turn-y");
});

// ───────── 图标墙与深浅色对比 ─────────

const wallLinks = wall.map(({ name, accent, svg }) => {
  const link = create("a", "flood", drawing(svg));
  link.href = `icons/#${name}`;
  link.style.setProperty("--accent", accent);
  element("wall").append(create("li", "", link));
  return link;
});

for (const side of document.querySelectorAll(".chart")) side.append(...chart.flat().map(drawing));
const divider = element<HTMLInputElement>("divider");
divider.addEventListener("input", () => {
  // 滑块宽 44px,中心走不到两端;换算成中心的真实位置,分隔线才跟手。
  element("compare").style.setProperty("--split", `calc(22px + (100% - 44px) * ${divider.valueAsNumber / 100})`);
});

show(0);
start("homeTitle", () => count, () => {
  labelReel();
  element("count").textContent = formatted(count);
  wallLinks.forEach((link, index) => {
    link.ariaLabel = wall[index]?.title[language] ?? "";
  });
});
followScroll();
