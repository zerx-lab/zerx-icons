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
  /** 状态徽标的名称。 */
  badge?: string;
  badgeTone?: "mono" | "color";
  /** 同时引入悬停动画的样式。 */
  motion?: boolean;
}

export interface Framework {
  id: string;
  name: string;
  install: string;
  /** 省略 `size` 时的边长。 */
  defaultSize: number;
  usage(sample: Sample): string;
}

/** `code` 是变量名,原样写出,不加引号。 */
type Value = number | string | { code: string };
type Attribute = [name: string, value: Value];
function attributes({ size, strokeWidth, label, color, badge, badgeTone }: Sample, defaultSize: number): Attribute[] {
  const all: [string, Value | undefined][] = [
    ["size", size === defaultSize ? undefined : size],
    ["strokeWidth", strokeWidth],
    ["color", color],
    ["badge", badge === undefined ? undefined : { code: pascalCase(badge) }],
    ["badgeTone", badgeTone],
    ["label", label],
  ];
  return all.filter((entry): entry is Attribute => entry[1] !== undefined);
}
const literal = (value: Exclude<Value, string>) => (typeof value === "number" ? String(value) : value.code);
const jsx = (list: Attribute[]) => list.map(([name, value]) => (typeof value === "string" ? ` ${name}="${value}"` : ` ${name}={${literal(value)}}`)).join("");
/** 徽标与动画样式的引入语句,每行一条。 */
const extras = (id: string, { badge, motion }: Sample) =>
  [badge && `import { ${pascalCase(badge)} } from "@zerx-icons/${id}/badges";`, motion && `import "@zerx-icons/${id}/motion.css";`].filter(Boolean).map((line) => `\n${line}`).join("");

const component = (id: string, name: string): Framework => ({
  id,
  name,
  install: installPackage(id),
  defaultSize: 24,
  usage(sample) {
    const icon = pascalCase(sample.name);
    return `import { ${icon} } from "@zerx-icons/${id}/${sample.style}";${extras(id, sample)}\n\n<${icon}${jsx(attributes(sample, 24))} />`;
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
      const list = attributes(sample, 24).map(([name, value]) => {
        const attribute = name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
        return typeof value === "string" ? ` ${attribute}="${value}"` : ` :${attribute}="${literal(value)}"`;
      });
      return `<script setup>\nimport { ${icon} } from "@zerx-icons/vue/${sample.style}";${extras("vue", sample)}\n</script>\n\n<template>\n  <${icon}${list.join("")} />\n</template>`;
    },
  },
  {
    id: "svelte",
    name: "Svelte",
    install: installPackage("svelte"),
    defaultSize: 24,
    usage(sample) {
      const icon = pascalCase(sample.name);
      return `<script>\n  import { Icon } from "@zerx-icons/svelte";\n  import { ${icon} } from "@zerx-icons/svelte/${sample.style}";${extras("svelte", sample).replaceAll("\n", "\n  ")}\n</script>\n\n<Icon icon={${icon}}${jsx(attributes(sample, 24))} />`;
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
      const list = attributes(sample, 24).map(([name, value]) => `${name}: ${typeof value === "string" ? JSON.stringify(value) : literal(value)}`);
      const options = list.length > 0 ? `, { ${list.join(", ")} }` : "";
      return `import { toSvg } from "@zerx-icons/core";\nimport { ${icon} } from "@zerx-icons/core/${sample.style}";${extras("core", sample)}\n\nelement.innerHTML = toSvg(${icon}${options});`;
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
      if (sample.motion || sample.badge) {
        const badge = sample.badge ? `\nimport { ${pascalCase(sample.badge)} } from "zerx-icons-nsh/badges";` : "";
        return `import { MotionIcon } from "zerx-icons-nsh/motion";\nimport { ${icon} } from "zerx-icons-nsh/${sample.motion ? "motion/" : ""}${sample.style}";${badge}\n\n<MotionIcon icon={${icon}}${jsx(attributes(sample, 16))}${tint} />`;
      }
      return `import { Icon } from "nsh-icon";\nimport { ${icon} } from "zerx-icons-nsh/${sample.style}";\n\n<Icon icon={${icon}}${jsx(attributes(sample, 16))}${tint} />`;
    },
  },
  {
    id: "nsh-rust",
    name: "NSH Rust",
    install: `cargo add zerx-icons-nsh --path ${REPOSITORY}/crates/nsh`,
    defaultSize: 16,
    usage({ name, style, size, strokeWidth, label, color, badge, badgeTone, motion }) {
      const type = `Zerx${pascalCase(style)}`;
      const icon = `${type}::${pascalCase(name)}`;
      if (motion || badge) {
        const imports = [badgeTone && "BadgeTone", badge && "ZerxBadge", motion ? `${type}Motion` : type, "motion_icon"].filter(Boolean).join(", ");
        const calls = [
          `.icon(${motion ? `${type}Motion::${pascalCase(name)}` : `${icon}.data_uri()`})`,
          badge && `.badge(ZerxBadge::${pascalCase(badge)})`,
          badgeTone && `.badge_tone(BadgeTone::${pascalCase(badgeTone)})`,
          size !== undefined && size !== 16 && `.size(${size.toFixed(1)})`,
          label !== undefined && `.label("${label}")`,
          color !== undefined && `.text_color(rgb(0x${color.slice(1).toLowerCase()}))`,
        ];
        return `use nsh_core::prelude::*;\nuse zerx_icons_nsh::{${imports}};\n\nmotion_icon()${calls.filter(Boolean).map((call) => `\n    ${call}`).join("")}`;
      }
      const source = strokeWidth === undefined ? icon : `${icon}.src_with_stroke_width(${strokeWidth.toFixed(1)})`;
      const call = label === undefined ? `icon(${source})` : `labeled_icon(${source}, "${label}")`;
      const sized = size === undefined || size === 16 ? "" : `.size(px(${size.toFixed(1)}))`;
      const tint = color === undefined ? "" : `.text_color(rgb(0x${color.slice(1).toLowerCase()}))`;
      return `use nsh_core::prelude::*;\nuse zerx_icons_nsh::{${type}, ${label === undefined ? "icon" : "labeled_icon"}};\n\n${call}${sized}${tint}`;
    },
  },
  {
    id: "gpui-kit",
    name: "gpui-kit",
    install: `cargo add zerx-icons-gpui --path ${REPOSITORY}/crates/gpui --features kit`,
    defaultSize: 16,
    usage({ name, style, size, strokeWidth, label, color, badge, badgeTone, motion }) {
      const type = `Zerx${pascalCase(style)}`;
      const icon = `${type}::${pascalCase(name)}`;
      const calls = [
        size !== undefined && size !== 16 && `.size(px(${size.toFixed(1)}))`,
        color !== undefined && style !== "color" && `.text_color(rgb(0x${color.slice(1).toLowerCase()}))`,
        strokeWidth !== undefined && `.stroke_width(${strokeWidth.toFixed(1)})`,
        badge && `.badge(ZerxBadge::${pascalCase(badge)})`,
        badgeTone && `.badge_tone(BadgeTone::${pascalCase(badgeTone)})`,
        label !== undefined && `.label("${label}")`,
      ].filter(Boolean);
      const imports = [badgeTone && "BadgeTone", badge && "ZerxBadge", "ZerxIcon", motion ? `${type}Motion` : type].filter(Boolean).join(", ");
      const source = motion ? `ZerxIcon::animated("${name}", ${type}Motion::${pascalCase(name)})` : `ZerxIcon::new(${icon})`;
      return `use gpui_kit::*;\nuse zerx_icons_gpui::{${imports}};\n\n${source}${calls.map((call) => `\n    ${call}`).join("")}`;
    },
  },
];
