// 每个框架的安装命令与用法代码。首页、图标详情与文档共用。
import { pascalCase } from "../compiler/names.ts";
import brayerCrate from "../crates/ui-brayer/Cargo.toml";
import gpuiCrate from "../crates/ui-gpui/Cargo.toml";
import type { Style } from "../compiler/svg.ts";
import brayerToolchain from "../crates/ui-brayer/rust-toolchain.toml";
import type { Target } from "./components/options.ts";

/** 软件包还没有发布,从与应用同级的本地仓库安装。发布后只需改这里的几条命令。 */
const REPOSITORY = "../zerx-ui";
const installPackage = (id: string) => `bun run --cwd ${REPOSITORY} pack\nnpm i ${REPOSITORY}/dist/${id}.tgz`;

/**
 * 组件库:Web 目标装打包出的两个 tgz(框架包依赖 ui-core),原生目标按本地路径添加 crate。
 * gpui 与 Brayer 应用要直接依赖框架,而且必须与组件库同版本,所以版本从组件库的 Cargo.toml 取。
 */
export function componentInstall(target: Target): string {
  const crate = `cargo add zerx-ui-${target} --path ${REPOSITORY}/crates/ui-${target}`;
  switch (target) {
    case "gpui": {
      const { version, features } = gpuiCrate.dependencies["gpui-kit"];
      return `cargo add gpui-kit@${version} --no-default-features --features ${features.join(",")}\n${crate}`;
    }
    case "brayer": {
      const { git, tag } = brayerCrate.dependencies.brayer;
      return `cargo add brayer --git ${git} --tag ${tag}\n${crate}`;
    }
    case "nsh":
      return `nsh add --path ${REPOSITORY}/crates/ui-nsh`;
    default:
      return `${installPackage("ui-core")} ${REPOSITORY}/dist/ui-${target}.tgz`;
  }
}

/** 取得仓库,放在应用的同级目录。打包 Web 包需要先装仓库的依赖。 */
export function componentClone(target: Target): string {
  const clone = "git clone https://github.com/zerx-lab/zerx-ui";
  return target === "gpui" || target === "nsh" || target === "brayer" ? clone : `${clone}\nbun install --cwd zerx-ui`;
}

const NSH_CAPABILITIES: Record<string, string> = {
  "input-message": "picker",
  "code-block": "clipboard",
  "input-copy": "clipboard",
  breadcrumb: "openUrl",
  card: "openUrl",
  "data-table": "openUrl",
  sidebar: "openUrl",
  "thinking-steps": "openUrl",
};

/**
 * NSH 组件用到的权限。应用没写 `capabilities` 时默认就有;写了就只剩列出的那些,
 * 所以不能让人为了一个组件新写一份,只在已有的里面补一行。
 */
export function componentCapability(target: Target, component: string): string | undefined {
  return target === "nsh" ? NSH_CAPABILITIES[component] : undefined;
}

/** 从零开始的一份接入步骤:建项目、写入这些文件、运行。安装命令在 `componentInstall`。 */
export interface Starter {
  create: string;
  files: { path: string; code: string }[];
  run: string;
}

const vite = (template: string, path: string, code: string, version = "latest"): Starter => ({
  create: `npm create vite@${version} my-app -- --template ${template} --no-interactive\ncd my-app\nnpm i`,
  files: [{ path, code }],
  run: "npm run dev",
});

export function componentStarter(target: Target): Starter {
  switch (target) {
    case "react":
      return vite(
        "react-ts",
        "src/App.tsx",
        `import { Button } from "@zerx-ui/react";

export default function App() {
  return <Button onClick={() => console.log("clicked")}>Get started</Button>;
}`,
      );
    case "vue":
      return vite(
        "vue-ts",
        "src/App.vue",
        `<script setup lang="ts">
import { Button } from "@zerx-ui/vue";

const start = () => console.log("clicked");
</script>

<template>
  <Button @click="start">Get started</Button>
</template>`,
      );
    case "svelte":
      return vite(
        "svelte-ts",
        "src/App.svelte",
        `<script lang="ts">
  import { Button } from "@zerx-ui/svelte";
</script>

<Button onclick={() => console.log("clicked")}>Get started</Button>`,
      );
    case "solid":
      return vite(
        "solid-ts",
        "src/App.tsx",
        `import { Button } from "@zerx-ui/solid";

export default function App() {
  return <Button onClick={() => console.log("clicked")}>Get started</Button>;
}`,
        // 从 9.4.0 起模板改用 Solid 2,组件库要求 1.9。
        "9.3.4",
      );
    case "nsh":
      return {
        create: "nsh init my-app --template ts\ncd my-app",
        files: [
          {
            path: "App.tsx",
            code: `import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Page, ZxTheme } from "zerx-ui-nsh";

function App() {
  return (
    <ZxTheme mode="system">
      <Page>
        <View class="flex-1 items-center justify-center">
          <Button onClick={() => console.log("clicked")}>Get started</Button>
        </View>
      </Page>
    </ZxTheme>
  );
}

mount(() => <Window id="main">{App}</Window>);`,
          },
        ],
        run: "nsh run",
      };
    case "gpui":
      return {
        create: "cargo new my-app\ncd my-app",
        files: [
          {
            path: "src/main.rs",
            code: `use gpui_kit::{prelude::*, *};
use zerx_ui_gpui::*;

struct Main;

impl Render for Main {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.zx().colors();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(color(colors.background))
            .text_color(color(colors.foreground))
            .child(
                Button::new("start")
                    .text("Get started")
                    .on_click(|_, _, _| println!("clicked")),
            )
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        zerx_ui_gpui::init(cx);
        cx.open_window(WindowOptions::default(), |window, cx| {
            let view = cx.new(|_| Main);
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx).font_family(SANS))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}`,
          },
        ],
        run: "cargo run",
      };
    case "brayer":
      return {
        create: "cargo new my-app\ncd my-app",
        files: [
          { path: "rust-toolchain.toml", code: `[toolchain]\nchannel = "${brayerToolchain.toolchain.channel}"` },
          {
            path: "src/main.rs",
            code: `use brayer::{prelude::*, sheet, ui::Document};
use zerx_ui_brayer::{button::Button, theme};

struct MyApp {
    doc: Document,
}

impl Doc for MyApp {
    fn ui(&mut self) -> &mut Document {
        &mut self.doc
    }
}

fn window() -> WindowOptions {
    WindowOptions {
        title: "My app".into(),
        size: Size::new(480.0, 320.0),
        ..WindowOptions::default()
    }
}

#[brayer::app(
    name = "my-app",
    id = "com.example.my-app",
    window = window,
    crate = brayer::window
)]
fn boot(_args: &[String], _mode: Mode) -> Result<MyApp, String> {
    let mut doc = <MyApp as App>::new_ui();
    theme::install(&mut doc);
    doc.add_style(sheet!("app.css"));
    let body = doc.body();
    Button::new("Get started")
        .on_click(|_| println!("clicked"))
        .mount(&mut doc, body);
    Ok(MyApp { doc })
}`,
          },
          { path: "src/app.css", code: "body {\n    display: flex;\n    align-items: center;\n    justify-content: center;\n    height: 100vh;\n}" },
        ],
        run: "cargo run",
      };
  }
}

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

export interface EffectSample {
  name: string;
  size: number;
  colors?: string[];
  level?: number | undefined;
  speed?: number | undefined;
  idle?: boolean | undefined;
  activation?: number | undefined;
  settle?: number | undefined;
  /** 与默认值不同的外观参数。 */
  params?: Record<string, number>;
}

export interface Framework {
  id: string;
  name: string;
  install: string;
  /** 省略 `size` 时的边长。 */
  defaultSize: number;
  usage(sample: Sample): string;
  /** 特效的用法;没有着色器接口的框架省略。 */
  effect?(sample: EffectSample): string;
}

function effectAttributes({ size, colors, level, speed, idle, activation, settle, params = {} }: EffectSample): [string, string][] {
  const entries = Object.entries(params).map(([name, value]) => `${name}: ${value}`);
  const all: [string, unknown][] = [
    ["size", size],
    ["level", level],
    ["speed", speed],
    ["idle", idle || undefined],
    ["activation", activation],
    ["settle", settle],
    ["colors", colors && `[${colors.map((color) => `"${color}"`).join(", ")}]`],
    ["params", entries.length > 0 ? `{ ${entries.join(", ")} }` : undefined],
  ];
  return all.filter(([, value]) => value !== undefined).map(([name, value]) => [name, String(value)]);
}
/** 太长就一行一个属性。 */
function tag(name: string, attributes: string[], indent = "") {
  const line = `<${[name, ...attributes].join(" ")} />`;
  return line.length <= 72 ? line : `<${name}\n${attributes.map((attribute) => `${indent}  ${attribute}\n`).join("")}${indent}/>`;
}
const effectJsx = (sample: EffectSample) => effectAttributes(sample).map(([name, value]) => (value === "true" ? name : `${name}={${value}}`));
/** Rust 的浮点数,至少一位小数。 */
const float = (value: number) => (Number.isInteger(value) ? value.toFixed(1) : String(value));
/** NSH 的颜色是具体值;跟随文字时用主题的文字颜色。 */
const followsText = (colors?: string[]) => colors?.[0] === "currentColor";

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
  effect: (sample) => `import { ${pascalCase(sample.name)} } from "@zerx-icons/${id}/effects";\n\n${tag(pascalCase(sample.name), effectJsx(sample))}`,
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
    effect(sample) {
      const list = effectAttributes(sample).map(([name, value]) => (value === "true" ? name : `:${name}="${value.replaceAll('"', "'")}"`));
      return `<script setup>\nimport { ${pascalCase(sample.name)} } from "@zerx-icons/vue/effects";\n</script>\n\n<template>\n  ${tag(pascalCase(sample.name), list, "  ")}\n</template>`;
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
    effect: (sample) =>
      `<script>\n  import { Effect } from "@zerx-icons/svelte";\n  import { ${pascalCase(sample.name)} } from "@zerx-icons/svelte/effects";\n</script>\n\n${tag("Effect", [`effect={${pascalCase(sample.name)}}`, ...effectJsx(sample)])}`,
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
    effect(sample) {
      const list = effectAttributes(sample).filter(([name]) => name !== "size").map(([name, value]) => `${name}: ${value}`);
      const options = list.length > 0 ? `, { ${list.join(", ")} }` : "";
      return `import { mountEffect } from "@zerx-icons/core/effect";\nimport { ${pascalCase(sample.name)} } from "@zerx-icons/core/effects";\n\ncanvas.style.width = canvas.style.height = "${sample.size}px";\nconst effect = mountEffect(canvas, ${pascalCase(sample.name)}${options});`;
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
    effect({ colors, ...sample }) {
      const themed = followsText(colors);
      const list = [...effectJsx({ ...sample, ...(colors && !themed && { colors }) }), ...(themed ? ['colors={[token("foreground")]}'] : [])];
      return `${themed ? 'import { token } from "nsh";\n' : ""}import { ${pascalCase(sample.name)} } from "zerx-icons-nsh/effects";\nimport { EffectIcon } from "zerx-icons-nsh/motion";\n\n${tag("EffectIcon", [`effect={${pascalCase(sample.name)}}`, ...list])}`;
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
    effect({ name, size, colors, level, speed, idle, activation, settle, params = {} }) {
      const themed = followsText(colors);
      const entries = Object.entries(params).map(([param, value]) => `("${param}".to_owned(), ${float(value)})`);
      const list = themed ? "theme().foreground.into()" : colors?.map((color) => `rgb(0x${color.slice(1).toLowerCase()}).into()`).join(", ");
      const calls = [
        `.effect(ZerxEffect::${pascalCase(name)})`,
        `.size(${size.toFixed(1)})`,
        level !== undefined && `.level(${float(level)})`,
        speed !== undefined && `.speed(${float(speed)})`,
        idle && ".idle(true)",
        activation !== undefined && `.activation(${float(activation)})`,
        settle !== undefined && `.settle(${float(settle)})`,
        list && `.colors(${themed ? "move || " : ""}Some(vec![${list}]))`,
        entries.length > 0 && `.params(Some(BTreeMap::from([${entries.join(", ")}])))`,
      ];
      return `${entries.length > 0 ? "use std::collections::BTreeMap;\n\n" : ""}${themed ? "use nsh_base::theme;\n" : ""}use nsh_core::prelude::*;\nuse zerx_icons_nsh::{ZerxEffect, effect_icon};\n\neffect_icon()${calls.filter(Boolean).map((call) => `\n    ${call}`).join("")}`;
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
    effect({ name, size, colors, level, speed, idle, activation, settle, params = {} }) {
      const themed = followsText(colors);
      const list = themed ? "cx.theme().foreground" : colors?.map((color) => `rgb(0x${color.slice(1).toLowerCase()})`).join(", ");
      const calls = [
        `.size(px(${size.toFixed(1)}))`,
        level !== undefined && `.level(${float(level)})`,
        speed !== undefined && `.speed(${float(speed)})`,
        idle && ".idle(true)",
        activation !== undefined && `.activation(${float(activation)})`,
        settle !== undefined && `.settle(${float(settle)})`,
        list && `.colors([${list}])`,
        ...Object.entries(params).map(([param, value]) => `.param("${param}", ${float(value)})`),
      ];
      return `// zerx-icons-gpui: features = ["effects"]\nuse gpui_kit::${themed ? "{component::ActiveTheme, *}" : "*"};\nuse zerx_icons_gpui::{EffectIcon, ZerxEffect};\n\nEffectIcon::new("${name}", ZerxEffect::${pascalCase(name)})${calls.filter(Boolean).map((call) => `\n    ${call}`).join("")}`;
    },
  },
  {
    id: "brayer",
    name: "Brayer",
    install: `cargo add zerx-icons-brayer --path ${REPOSITORY}/crates/brayer`,
    defaultSize: 16,
    usage({ name, style, size, strokeWidth, label, color, badge, badgeTone, motion }) {
      const type = `Zerx${pascalCase(style)}${motion ? "Motion" : ""}`;
      const calls = [
        size !== undefined && size !== 16 && `.size(${size.toFixed(1)})`,
        badge && `.badge(ZerxBadge::${pascalCase(badge)})`,
        badgeTone && `.badge_tone(BadgeTone::${pascalCase(badgeTone)})`,
        label !== undefined && `.label("${label}")`,
      ].filter(Boolean);
      const tinted = color !== undefined && style !== "color";
      // 图形在 16 网格上,线宽跟着换算。
      const styles = [
        tinted && `.set(Property::Color, Rgba::from_u32(0x${color.slice(1).toUpperCase()}))`,
        strokeWidth !== undefined && style === "line" && `.set(Property::StrokeWidth, ${float(Math.round((strokeWidth * 2000) / 3) / 1000)})`,
      ].filter(Boolean);
      const imports = [badgeTone && "BadgeTone", badge && "ZerxBadge", "ZerxIcon", type].filter(Boolean).join(", ");
      const framework = styles.length > 0 ? `{prelude::*, ui::${tinted ? "{color::Rgba, css::Property}" : "css::Property"}}` : "prelude::*";
      const mount = `doc.mount_component::<ZerxIcon>(\n    parent,\n    ZerxIcon::new(${type}::${pascalCase(name)})${calls.map((call) => `\n        ${call}`).join("")},\n);`;
      return `use brayer::${framework};\nuse zerx_icons_brayer::{${imports}};\n\n${styles.length > 0 ? `let icon = ${mount}\ndoc.style(icon)${styles.map((call) => `\n    ${call}`).join("")};` : mount}`;
    },
    effect({ name, size, colors, level, speed, idle, activation, settle, params = {} }) {
      const themed = followsText(colors);
      const calls = [
        `.size(${size.toFixed(1)})`,
        level !== undefined && `.level(${float(level)})`,
        speed !== undefined && `.speed(${float(speed)})`,
        idle && ".idle(true)",
        activation !== undefined && `.activation(${float(activation)})`,
        settle !== undefined && `.settle(${float(settle)})`,
        themed ? ".text_color()" : colors && `.colors([${colors.map((color) => `0x${color.slice(1).toUpperCase()}`).join(", ")}].map(Rgba::from_u32))`,
        ...Object.entries(params).map(([param, value]) => `.param("${param}", ${float(value)})`),
      ].filter(Boolean);
      const framework = colors && !themed ? "{prelude::*, ui::color::Rgba}" : "prelude::*";
      return `// zerx-icons-brayer: features = ["effects"]\nuse brayer::${framework};\nuse zerx_icons_brayer::{EffectIcon, ZerxEffect};\n\ndoc.mount_component::<EffectIcon>(\n    parent,\n    EffectIcon::new(ZerxEffect::${pascalCase(name)})${calls.map((call) => `\n        ${call}`).join("")},\n);`;
    },
  },
];
