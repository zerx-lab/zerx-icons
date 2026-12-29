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

/**
 * `<svg>` 的内容。同一图标在页面里出现多次时传入各不相同的 `id`:
 * 渐变若引用到被隐藏的副本会画不出来。
 */
export function body(icon, id) {
  return id === undefined ? icon.body : icon.body.replaceAll(`zx-${icon.name}-`, `zx-${id.replace(/\W/g, "_")}-`);
}

const escape = (value) => String(value).replace(/[&<"]/g, (character) => `&#${character.charCodeAt(0)};`);

/** 完整的 SVG 文本。 */
export function toSvg(icon, { id, color, class: className, ...options } = {}) {
  const all = { xmlns: "http://www.w3.org/2000/svg", ...attributes(icon, options), color, class: className };
  const text = Object.entries(all)
    .filter(([, value]) => value !== undefined)
    .map(([name, value]) => ` ${name}="${escape(value)}"`)
    .join("");
  return `<svg${text}>${body(icon, id)}</svg>`;
}
