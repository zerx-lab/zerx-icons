// 每个框架的安装命令与用法代码。首页、图标详情与文档共用。
import { pascalCase } from "../compiler/names.ts";
import type { Style } from "../compiler/svg.ts";

/** 软件包还没有发布,从与应用同级的本地仓库安装。发布后只需改这里的几条命令。 */
const REPOSITORY = "../zerx-icons";
const installPackage = (id: string) => `bun run --cwd ${REPOSITORY} pack\nnpm i ${REPOSITORY}/dist/${id}.tgz`;

export interface Sample {
  name: string;
  style: Style;
  size?: number;
  strokeWidth?: number;
  label?: string;
  /** 十六进制颜色。 */
  color?: string;
}

export interface Framework {
  id: string;
  name: string;
  install: string;
  /** 省略 `size` 时的边长。 */
  defaultSize: number;
  usage(sample: Sample): string;
}

type Attribute = [name: string, value: number | string];
function attributes({ size, strokeWidth, label, color }: Sample, defaultSize: number): Attribute[] {
  const all: [string, number | string | undefined][] = [["size", size === defaultSize ? undefined : size], ["strokeWidth", strokeWidth], ["color", color], ["label", label]];
  return all.filter((entry): entry is Attribute => entry[1] !== undefined);
}
const jsx = (list: Attribute[]) => list.map(([name, value]) => (typeof value === "number" ? ` ${name}={${value}}` : ` ${name}="${value}"`)).join("");

const component = (id: string, name: string): Framework => ({
  id,
  name,
  install: installPackage(id),
  defaultSize: 24,
  usage(sample) {
    const icon = pascalCase(sample.name);
    return `import { ${icon} } from "@zerx-icons/${id}/${sample.style}";\n\n<${icon}${jsx(attributes(sample, 24))} />`;
  },
});

export const FRAMEWORKS: readonly [Framework, ...Framework[]] = [
  component("react", "React"),
  {
    id: "vue",
    name: "Vue",
    install: installPackage("vue"),
    defaultSize: 24,
    usage(sample) {
      const icon = pascalCase(sample.name);
      const list = attributes(sample, 24).map(([name, value]) => (typeof value === "number" ? ` :${name === "strokeWidth" ? "stroke-width" : name}="${value}"` : ` ${name}="${value}"`));
      return `<script setup>\nimport { ${icon} } from "@zerx-icons/vue/${sample.style}";\n</script>\n\n<template>\n  <${icon}${list.join("")} />\n</template>`;
    },
  },
  {
    id: "svelte",
    name: "Svelte",
    install: installPackage("svelte"),
    defaultSize: 24,
    usage(sample) {
      const icon = pascalCase(sample.name);
      return `<script>\n  import { Icon } from "@zerx-icons/svelte";\n  import { ${icon} } from "@zerx-icons/svelte/${sample.style}";\n</script>\n\n<Icon icon={${icon}}${jsx(attributes(sample, 24))} />`;
    },
  },
  component("solid", "Solid"),
  {
    id: "js",
    name: "JavaScript",
    install: installPackage("core"),
    defaultSize: 24,
    usage(sample) {
      const icon = pascalCase(sample.name);
      const list = attributes(sample, 24).map(([name, value]) => `${name}: ${JSON.stringify(value)}`);
      const options = list.length > 0 ? `, { ${list.join(", ")} }` : "";
      return `import { toSvg } from "@zerx-icons/core";\nimport { ${icon} } from "@zerx-icons/core/${sample.style}";\n\nelement.innerHTML = toSvg(${icon}${options});`;
    },
  },
  {
    id: "svg",
    name: "SVG",
    install: installPackage("svg"),
    defaultSize: 24,
    usage({ name, style, size = 24, label = "" }) {
      return `import url from "@zerx-icons/svg/${style}/${name}.svg";\n\nelement.innerHTML = \`<img src="\${url}" width="${size}" height="${size}" alt="${label}">\`;`;
    },
  },
  {
    id: "nsh",
    name: "NSH",
    install: `nsh add nsh-icon\nnsh add --path ${REPOSITORY}/crates/nsh`,
    defaultSize: 16,
    usage({ color, ...sample }) {
      const icon = pascalCase(sample.name);
      const tint = sample.style === "color" ? "" : ` class="${color ? `text-[${color}]` : "text-foreground"}"`;
      return `import { Icon } from "nsh-icon";\nimport { ${icon} } from "zerx-icons-nsh/${sample.style}";\n\n<Icon icon={${icon}}${jsx(attributes(sample, 16))}${tint} />`;
    },
  },
  {
    id: "nsh-rust",
    name: "NSH Rust",
    install: `cargo add zerx-icons-nsh --path ${REPOSITORY}/crates/nsh`,
    defaultSize: 16,
    usage({ name, style, size, strokeWidth, label, color }) {
      const type = `Zerx${pascalCase(style)}`;
      const icon = `${type}::${pascalCase(name)}`;
      const source = strokeWidth === undefined ? icon : `${icon}.src_with_stroke_width(${strokeWidth.toFixed(1)})`;
      const call = label === undefined ? `icon(${source})` : `labeled_icon(${source}, "${label}")`;
      const sized = size === undefined || size === 16 ? "" : `.size(px(${size.toFixed(1)}))`;
      const tint = color === undefined ? "" : `.text_color(rgb(0x${color.slice(1).toLowerCase()}))`;
      return `use nsh_core::prelude::*;\nuse zerx_icons_nsh::{${type}, ${label === undefined ? "icon" : "labeled_icon"}};\n\n${call}${sized}${tint}`;
    },
  },
];
