/** `<svg>` 上的属性。没有 `label` 即装饰性,对读屏隐藏。 */
export function attributes(icon, { size = 24, label, strokeWidth = icon.strokeWidth } = {}) {
  return {
    viewBox: "0 0 24 24",
    width: size,
    height: size,
    // 只有描边风格有默认线宽,其他风格不受影响。
    ...(icon.strokeWidth === undefined ? {} : { "stroke-width": strokeWidth }),
    ...(label ? { role: "img", "aria-label": label } : { "aria-hidden": "true" }),
  };
}

const DISC = "M13 17.5a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0z";
/** 图标在徽标外留出 1.5 的间隙。 */
const AROUND = "M-4-4h32v32h-32zM11.5 17.5a6 6 0 1 0 12 0a6 6 0 1 0-12 0z";

function badged({ name, style, body: content }, { d, color }, tone = style === "color" ? "color" : "mono") {
  const clip = `zx-${name}-badge`;
  const mark =
    tone === "mono" && style !== "color"
      ? `<path fill="currentColor" fill-rule="evenodd" d="${DISC}${d}"/>`
      : `<path fill="${tone === "color" ? color : "#52607D"}" d="${DISC}"/><path fill="#FFF" fill-rule="evenodd" d="${d}"/>`;
  return `<clipPath id="${clip}"><path clip-rule="evenodd" d="${AROUND}"/></clipPath><g clip-path="url(#${clip})">${content}</g>${mark}`;
}

/**
 * `<svg>` 的内容。同一图标在页面里出现多次时传入各不相同的 `id`:
 * 渐变若引用到被隐藏的副本会画不出来。
 */
export function body(icon, id, { badge, badgeTone } = {}) {
  const content = badge ? badged(icon, badge, badgeTone) : icon.body;
  return id === undefined ? content : content.replaceAll(`zx-${icon.name}-`, `zx-${id.replace(/\W/g, "_")}-`);
}

const escape = (value) => String(value).replace(/[&<"]/g, (character) => `&#${character.charCodeAt(0)};`);

/** 完整的 SVG 文本。 */
export function toSvg(icon, { id, color, class: className, ...options } = {}) {
  const all = { xmlns: "http://www.w3.org/2000/svg", ...attributes(icon, options), color, class: className };
  const text = Object.entries(all)
    .filter(([, value]) => value !== undefined)
    .map(([name, value]) => ` ${name}="${escape(value)}"`)
    .join("");
  return `<svg${text}>${body(icon, id, options)}</svg>`;
}
