// Web:core 是图标数据,一个图标一个模块;svg 是静态文件;各框架包是对 core 的具名封装。
// 运行时(toSvg、createIcon 等)手写在各包的 index 里,这里只生成随图标变化的文件。
import type { BADGES } from "../badges.ts";
import type { Icon } from "../ir.ts";
import { MOTION_KEYFRAMES, motionRules, motionSvg } from "../motion-css.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES, type SvgNode } from "../svg.ts";

/** 每个图标包成一个组件的框架;Svelte 用 `<Icon icon={…}>`,直接转出 core 的数据。 */
const COMPONENT_PACKAGES = ["react", "vue", "solid"];
const HEADER = "// 由 compiler/emit/web.ts 生成,不要手改。\n";

const TRIGGERS = ["svg", "a", "button", "summary", "label", '[role="button"]', '[role="menuitem"]', '[role="option"]', '[role="tab"]', "[data-zx-trigger]"];
const ACTIVE = `:is(${TRIGGERS.map((trigger) => `${trigger}:hover`).join(", ")}, ${TRIGGERS.map((trigger) => `${trigger}:focus-visible`).join(", ")}, [data-zx-play])`;
/** 图标内容只带 `data-zx` 标记与数值,动作全在这份样式里;不引入它,图标就是静态的。 */
const MOTION_CSS = `/* 由 compiler/emit/web.ts 生成,不要手改。 */
@media (prefers-reduced-motion: no-preference) {
${motionRules((target) => `${ACTIVE} ${target}`, 12)}}
${MOTION_KEYFRAMES}`;

/** 根元素的颜色与描边移到内层 `<g>`;线宽留给外层 `<svg>`,使用者才能覆盖。 */
function split(root: SvgNode, idPrefix: string): { body: string; strokeWidth?: number } {
  const { xmlns, viewBox, "stroke-width": strokeWidth, ...paint } = root.attrs;
  const inner = Object.keys(paint).length > 0 ? serializeSvg({ tag: "g", attrs: paint, children: root.children }, idPrefix) : root.children.map((child) => serializeSvg(child, idPrefix)).join("");
  return strokeWidth === undefined ? { body: inner } : { body: inner, strokeWidth: Number(strokeWidth) };
}

export function emitWeb(icons: readonly Icon[], badges: typeof BADGES): Map<string, string> {
  const files = new Map<string, string>();
  const names = icons.map(({ name }) => ({ name, component: pascalCase(name) }));
  for (const target of ["core", "svelte", ...COMPONENT_PACKAGES]) files.set(`packages/${target}/motion.css`, MOTION_CSS);
  files.set("packages/core/badges.js", HEADER + badges.map(({ name, d, color }) => `export const ${pascalCase(name)} = ${JSON.stringify({ name, d, color })};\n`).join(""));
  files.set("packages/core/badges.d.ts", `${HEADER}import type { Badge } from "./index.js";\n\n${badges.map(({ name }) => `export declare const ${pascalCase(name)}: Badge;\n`).join("")}`);
  for (const target of ["svelte", ...COMPONENT_PACKAGES]) for (const extension of ["js", "d.ts"]) files.set(`packages/${target}/badges.${extension}`, `${HEADER}export * from "@zerx-icons/core/badges";\n`);
  for (const style of STYLES) {
    for (const icon of icons) {
      const { still, moving } = motionSvg(icon, style);
      const idPrefix = `zx-${icon.name}-`;
      files.set(`packages/core/icons/${style}/${icon.name}.js`, `export default ${JSON.stringify({ name: icon.name, style, ...split(moving, idPrefix) })};\n`);
      files.set(`packages/svg/icons/${style}/${icon.name}.svg`, `${serializeSvg(still, idPrefix)}\n`);
    }
    files.set(`packages/core/icons/${style}/index.js`, HEADER + names.map(({ name, component }) => `export { default as ${component} } from "./${name}.js";\n`).join(""));
    files.set(
      `packages/core/icons/${style}/index.d.ts`,
      `${HEADER}import type { Icon } from "../../index.js";\n\n${names.map(({ component }) => `export declare const ${component}: Icon;\n`).join("")}`,
    );
    for (const target of COMPONENT_PACKAGES) {
      files.set(
        `packages/${target}/${style}.js`,
        `${HEADER}import { createIcon } from "./index.js";\n${names.map(({ name, component }) => `import ${component}Icon from "@zerx-icons/core/${style}/${name}";\n`).join("")}\n${names.map(({ component }) => `export const ${component} = /* @__PURE__ */ createIcon("${component}", ${component}Icon);\n`).join("")}`,
      );
      files.set(
        `packages/${target}/${style}.d.ts`,
        `${HEADER}import type { IconComponent } from "./index.js";\n\n${names.map(({ component }) => `export declare const ${component}: IconComponent;\n`).join("")}`,
      );
    }
    files.set(`packages/svelte/${style}.js`, `${HEADER}export * from "@zerx-icons/core/${style}";\n`);
    files.set(`packages/svelte/${style}.d.ts`, `${HEADER}export * from "@zerx-icons/core/${style}";\n`);
  }
  return files;
}
