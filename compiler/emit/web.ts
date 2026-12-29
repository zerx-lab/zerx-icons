// Web:core 是图标数据,一个图标一个模块;svg 是静态文件;各框架包是对 core 的具名封装。
// 运行时(toSvg、createIcon 等)手写在各包的 index 里,这里只生成随图标变化的文件。
import type { Icon } from "../ir.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES, type Style, type SvgNode } from "../svg.ts";

/** 每个图标包成一个组件的框架;Svelte 用 `<Icon icon={…}>`,直接转出 core 的数据。 */
const COMPONENT_PACKAGES = ["react", "vue", "solid"];
const HEADER = "// 由 compiler/emit/web.ts 生成,不要手改。\n";

/** 根元素的颜色与描边移到内层 `<g>`;线宽留给外层 `<svg>`,使用者才能覆盖。 */
function split(root: SvgNode, idPrefix: string): { body: string; strokeWidth?: number } {
  const { xmlns, viewBox, "stroke-width": strokeWidth, ...paint } = root.attrs;
  const inner = Object.keys(paint).length > 0 ? serializeSvg({ tag: "g", attrs: paint, children: root.children }, idPrefix) : root.children.map((child) => serializeSvg(child, idPrefix)).join("");
  return strokeWidth === undefined ? { body: inner } : { body: inner, strokeWidth: Number(strokeWidth) };
}

function svgOf({ name, svg }: Icon, style: Style): SvgNode {
  const node = svg[style];
  if (!node) throw new Error(`web: ${name} 缺少 ${style} 风格`);
  return node;
}

export function emitWeb(icons: readonly Icon[]): Map<string, string> {
  const files = new Map<string, string>();
  const names = icons.map(({ name }) => ({ name, component: pascalCase(name) }));
  for (const style of STYLES) {
    for (const icon of icons) {
      const node = svgOf(icon, style);
      const idPrefix = `zx-${icon.name}-`;
      files.set(`packages/core/icons/${style}/${icon.name}.js`, `export default ${JSON.stringify({ name: icon.name, style, ...split(node, idPrefix) })};\n`);
      files.set(`packages/svg/icons/${style}/${icon.name}.svg`, `${serializeSvg(node, idPrefix)}\n`);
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
