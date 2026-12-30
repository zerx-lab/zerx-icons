// token → Web(CSS、TS)、gpui、NSH、Brayer。
//
// 动效:`enter-<tier>` 就是弹簧的 duration。`ease-<tier>` 是这段时间内的弹簧曲线,两者必须成对使用:
// `motion` 库 duration + bounce 形式的弹簧恰好在 duration 时停稳,换别的时长会把曲线整体拉伸。
// Web 用 `linear()` 对曲线采样;Brayer 不支持 `linear()`,用等价的 `spring()`,参数见 `brayerEasing`。
import { type ColorExpr, parseColor, resolveColor, type Rgba, springPhysics, springPosition, type SpringToken, type Theme, type Tokens } from "../tokens.ts";

const NOTICE = "由 compiler/emit/tokens.ts 根据 tokens/tokens.json 生成,不要手改。";
const RUST_TARGETS = ["gpui", "nsh", "brayer"];
/** `linear()` 的分段数;80ms 到 240ms 的过渡里,与真实曲线的偏差不到 1%。 */
const SEGMENTS = 40;

export function emitTokens(tokens: Tokens): Map<string, string> {
  const rust = emitRust(tokens);
  return new Map([
    ["packages/ui-core/src/tokens.css", emitCss(tokens, false)],
    ["packages/ui-core/src/tokens.ts", emitTypescript(tokens)],
    ...RUST_TARGETS.map((target): [string, string] => [`crates/ui-${target}/src/tokens.rs`, rust]),
    ["crates/ui-brayer/src/tokens.css", emitCss(tokens, true)],
  ]);
}

const round = (value: number, digits: number) => Number(value.toFixed(digits));
const entries = <T extends object>(value: T) => Object.entries(value) as [keyof T & string, T[keyof T]][];

// ---- CSS ----

function cssColor(expr: ColorExpr): string {
  if (typeof expr === "string") return parseColor(expr) ? expr : `var(--zx-${expr})`;
  if ("mix" in expr) return `color-mix(in ${expr.space ?? "oklab"}, ${cssColor(expr.mix[0])} ${expr.amount}%, ${cssColor(expr.mix[1])})`;
  return `light-dark(${cssColor(expr.light)}, ${cssColor(expr.dark)})`;
}

function linearEasing(spring: SpringToken): string {
  const physics = springPhysics(spring);
  const points = Array.from({ length: SEGMENTS }, (_, i) => round(springPosition(physics, (spring.duration / 1000) * (i / SEGMENTS)), 4));
  return `linear(${[...points, 1].join(", ")})`;
}

const fontStack = (names: string[]) => names.map((name) => (/^(system-ui|sans-serif|ui-monospace|monospace)$/.test(name) ? name : `"${name}"`)).join(", ");

/**
 * Brayer 的 `spring(response, bounce)` 是 SwiftUI 的定义:ω = 2π / response,阻尼比 = 1 - bounce。
 * 按 ω 换算出 response,过渡时长仍取 `enter-<tier>`,得到的曲线与 Web 相同。
 */
function brayerEasing(spring: SpringToken): string {
  return `spring(${round(((2 * Math.PI) / springPhysics(spring).omega) * 1000, 2)}ms, ${spring.bounce})`;
}

function rule(selectors: string[], declarations: string[], indent = ""): string {
  return `${selectors.map((selector) => indent + selector).join(",\n")} {\n${declarations.map((line) => `${indent}  ${line};\n`).join("")}${indent}}\n`;
}

function emitCss(tokens: Tokens, brayer: boolean): string {
  const { accent, ...colors } = tokens.colors;
  if (accent === undefined) throw new Error("tokens/tokens.json: 缺少颜色 accent");

  /** 深浅两套结构不同、没法写进 `light-dark()` 的变量。 */
  const switched = (theme: Theme) => [
    `--zx-overlay: ${parseColor(tokens.overlay[theme])!.slice(0, 3).map((channel) => Math.round(channel * 255)).join(" ")}`,
    ...tokens.shadows[theme].map((layers, i) => `--zx-shadow-${i + 1}: ${layers.join(", ")}`),
    ...tokens.shadowInset[theme].map((layers, i) => `--zx-shadow-${i + 2}-inset: ${layers.join(", ")}`),
  ];

  const root = [
    // Brayer 把 `light dark` 当作浅色,跟随系统只能靠下面的 @media。
    `color-scheme: ${brayer ? "light" : "light dark"}`,
    `--zx-accent: ${cssColor(accent)}`,
    ...entries(tokens.font).map(([name, stack]) => `--zx-font-${name}: ${fontStack(stack)}`),
    ...entries(tokens.fontWeight).flatMap(([name, { wght, opsz }]) => [`--zx-fw-${name}: ${wght}`, `--zx-opsz-${name}: ${opsz}`]),
    ...entries(tokens.z).map(([name, value]) => `--zx-z-${name}: ${value}`),
    ...entries(tokens.spring).flatMap(([tier, spring]) => [
      `--zx-enter-${tier}: ${spring.duration}ms`,
      `--zx-exit-${tier}: ${spring.exit}ms`,
      `--zx-ease-${tier}: ${brayer ? brayerEasing(spring) : linearEasing(spring)}`,
    ]),
    `--zx-ease-exit: cubic-bezier(${tokens.easeExit.join(", ")})`,
    ...Object.entries(tokens.timings).flatMap(([name, timing]) => [
      `--zx-time-${name}: ${timing.duration}ms`,
      `--zx-curve-${name}: ${"curve" in timing ? `cubic-bezier(${timing.curve.join(", ")})` : brayer ? brayerEasing(timing) : linearEasing(timing)}`,
    ]),
  ];

  const size = (step: "default" | "compact") => [
    ...entries(tokens.size[step]).map(([name, value]) => `--zx-${name}: ${value}px`),
    ...entries(tokens.typeScale[step]).flatMap(([role, [fontSize, lineHeight]]) => [`--zx-fs-${role}: ${fontSize}px`, `--zx-lh-${role}: ${lineHeight}px`]),
  ];
  const radius = (shape: keyof Tokens["radius"]) => entries(tokens.radius[shape]).map(([name, value]) => `--zx-radius-${name}: ${value}px`);

  const systemDark = [...(brayer ? ["color-scheme: dark"] : []), ...switched("dark")];
  return [
    `/* ${NOTICE} */\n`,
    rule([":root"], root),
    rule([":root", "[data-zx-theme]"], [...Object.entries(colors).map(([name, expr]) => `--zx-${name}: ${cssColor(expr)}`), ...switched("light")]),
    `@media (prefers-color-scheme: dark) {\n${rule([":root:not([data-zx-theme])"], systemDark, "  ")}}\n`,
    rule(['[data-zx-theme="light"]'], ["color-scheme: light"]),
    rule(['[data-zx-theme="dark"]'], ["color-scheme: dark", ...switched("dark")]),
    rule([":root", '[data-zx-size="default"]'], size("default")),
    rule(['[data-zx-size="compact"]'], size("compact")),
    rule([":root", '[data-zx-radius="rounded"]'], radius("rounded")),
    rule(['[data-zx-radius="sharp"]'], radius("sharp")),
    rule(['[data-zx-radius="pill"]'], radius("pill")),
  ].join("\n");
}

// ---- TypeScript ----

function emitTypescript(tokens: Tokens): string {
  /** 对象的键转成 camelCase。 */
  const camelKeys = (_: string, value: unknown) =>
    value && typeof value === "object" && !Array.isArray(value)
      ? Object.fromEntries(Object.entries(value).map(([key, item]) => [key.replace(/-(\w)/g, (_match, letter: string) => letter.toUpperCase()), item]))
      : value;
  const constant = (name: string, value: unknown, doc?: string) => `${doc ? `/** ${doc} */\n` : ""}export const ${name} = ${JSON.stringify(value, camelKeys, 2)} as const;\n`;
  const map = <T extends object, U>(value: T, transform: (item: T[keyof T]) => U) => Object.fromEntries(entries(value).map(([key, item]) => [key, transform(item)]));
  return [
    `// ${NOTICE}\n`,
    constant(
      "spring",
      map(tokens.spring, ({ duration, bounce, exit }) => ({ duration: duration / 1000, bounce, exit: exit / 1000 })),
      "单位是秒;`duration` + `bounce` 按 `motion` 库的定义,在 `duration` 时停稳。",
    ),
    constant("easeExit", tokens.easeExit, "退场的 `cubic-bezier()` 控制点。"),
    constant("accent", tokens.colors.accent),
    constant("font", map(tokens.font, fontStack), "CSS `font-family` 的值。"),
    constant("size", tokens.size),
    constant("radius", tokens.radius),
    constant("typeScale", map(tokens.typeScale, (step) => map(step, ([size, lineHeight]) => ({ size, lineHeight })))),
    constant("fontWeight", tokens.fontWeight),
    constant("z", tokens.z),
    constant(
      "timings",
      map(tokens.timings, (timing) => ({ ...timing, duration: timing.duration / 1000 })),
      "参照专用时长,只用在 docs/components.md 列出的地方。单位是秒;有 `bounce` 的是弹簧,定义同 `spring`。",
    ),
    [
      "export type Tier = keyof typeof spring;",
      "export type SizeName = keyof typeof size;",
      "export type RadiusName = keyof typeof radius;",
      "export type TypeRoleName = keyof typeof typeScale.default;",
      "export type TimingName = keyof typeof timings;",
      "",
    ].join("\n"),
  ].join("\n");
}

// ---- Rust ----

const snakeCase = (name: string) => name.replaceAll("-", "_");
const constantCase = (name: string) => snakeCase(name).toUpperCase();
const float = (value: number) => (Number.isInteger(value) ? `${value}.0` : `${value}`);
const hex = (color: Rgba) => `0x${color.map((channel) => Math.round(channel * 255).toString(16).padStart(2, "0")).join("").toUpperCase()}`;

function rustShadow(layer: string): string {
  const match = /^(inset )?(\S+) (\S+) (\S+) (\S+) (.+)$/.exec(layer);
  const lengths = match?.slice(2, 6).map((length) => Number(length.replace(/px$/, "")));
  const color = parseColor(match?.[6] ?? "");
  if (!match || !lengths || lengths.some(Number.isNaN) || !color) throw new Error(`tokens/tokens.json: 阴影层 "${layer}" 应为 "[inset] x y blur spread 颜色"`);
  const [x, y, blur, spread] = lengths.map(float);
  return `Shadow { inset: ${match[1] !== undefined}, x: ${x}, y: ${y}, blur: ${blur}, spread: ${spread}, color: ${hex(color)} }`;
}

/** 字段一行一个,与 rustfmt 的写法一致。 */
function rustStruct(doc: string, name: string, fields: [string, string][]): string {
  return `/// ${doc}\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct ${name} {\n${fields.map(([field, type]) => `    pub ${field}: ${type},\n`).join("")}}\n`;
}

/** 常量表手工排版更紧凑,不让 rustfmt 改动,否则 `check` 会报过期。 */
function rustImpl(name: string, items: string[]): string {
  return `#[rustfmt::skip]\nimpl ${name} {\n${items.join("\n")}}\n`;
}

function rustConst(name: string, type: string, fields: [string, string][]): string {
  return `    pub const ${name}: ${type} = ${type} {\n${fields.map(([field, value]) => `        ${field}: ${value},\n`).join("")}    };\n`;
}

/** 按层级取字段,超出 1..=8 时取端点。 */
function rustLevel(field: string, type: string): string {
  const arms = [2, 3, 4, 5, 6, 7].map((level) => `            ${level} => self.${field}_${level},\n`).join("");
  return `    /// \`level\` 从 1 到 8,超出范围取最近的一级。\n    pub const fn ${field}(&self, level: u8) -> ${type} {\n        match level {\n            0 | 1 => self.${field}_1,\n${arms}            _ => self.${field}_8,\n        }\n    }\n`;
}

function emitRust(tokens: Tokens): string {
  const colorNames = Object.keys(tokens.colors);
  const shadows = (theme: Theme): [string, string[]][] => [
    ...tokens.shadows[theme].map((layers, i): [string, string[]] => [`shadow_${i + 1}`, layers]),
    ...tokens.shadowInset[theme].map((layers, i): [string, string[]] => [`shadow_${i + 2}_inset`, layers]),
  ];
  const palette = (theme: Theme): [string, string][] => [
    ...colorNames.map((name): [string, string] => [snakeCase(name), hex(resolveColor(tokens.colors, name, theme))]),
    ["overlay", hex(parseColor(tokens.overlay[theme])!)],
    ...shadows(theme).map(([name, layers]): [string, string] => [name, `&[\n${layers.map((layer) => `            ${rustShadow(layer)},\n`).join("")}        ]`]),
  ];

  const sizeFields = Object.keys(tokens.size.default);
  const roles = Object.keys(tokens.typeScale.default);
  const sizes = (step: "default" | "compact"): [string, string][] => [
    ...entries(tokens.size[step]).map(([name, value]): [string, string] => [snakeCase(name), float(value)]),
    ...entries(tokens.typeScale[step]).map(([role, [size, lineHeight]]): [string, string] => [role, `TypeRole { size: ${float(size)}, line_height: ${float(lineHeight)} }`]),
  ];

  const radiusFields = Object.keys(tokens.radius.rounded);

  const spring = (token: Tokens["spring"]["fast"]): [string, string][] => {
    const { stiffness, damping } = springPhysics(token);
    return [
      ["duration", `Duration::from_millis(${token.duration})`],
      ["bounce", float(token.bounce)],
      ["exit", `Duration::from_millis(${token.exit})`],
      ["stiffness", float(round(stiffness, 2))],
      ["damping", float(round(damping, 2))],
    ];
  };

  const timing = (token: Tokens["timings"][string]): [string, string][] => {
    let curve: string;
    if ("curve" in token) curve = `Curve::Bezier([${token.curve.map(float).join(", ")}])`;
    else {
      const { stiffness, damping } = springPhysics(token);
      curve = `Curve::Spring { bounce: ${float(token.bounce)}, stiffness: ${float(round(stiffness, 2))}, damping: ${float(round(damping, 2))} }`;
    }
    return [
      ["duration", `Duration::from_millis(${token.duration})`],
      ["curve", curve],
    ];
  };

  return [
    `// ${NOTICE}\n//! 设计 token。颜色是 \`0xRRGGBBAA\`,长度是逻辑像素。\n#![allow(dead_code)]\n\nuse std::time::Duration;\n`,

    rustStruct("一层阴影,含义同 CSS 的 `box-shadow`。", "Shadow", [
      ["inset", "bool"],
      ["x", "f32"],
      ["y", "f32"],
      ["blur", "f32"],
      ["spread", "f32"],
      ["color", "u32"],
    ]),
    rustStruct("一个主题的颜色与阴影。`overlay` 只用 RGB,alpha 由使用处决定;阴影层按 CSS 顺序,第一层在最上面。\n/// `accent` 及由它混出的颜色按默认强调色算好,换强调色时要在运行时重算。", "Palette", [
      ...[...colorNames.map(snakeCase), "overlay"].map((name): [string, string] => [name, "u32"]),
      ...shadows("light").map(([name]): [string, string] => [name, "&'static [Shadow]"]),
    ]),
    rustImpl("Palette", [
      rustConst("LIGHT", "Palette", palette("light")),
      rustConst("DARK", "Palette", palette("dark")),
      rustLevel("surface", "u32"),
      rustLevel("shadow", "&'static [Shadow]"),
    ]),

    rustStruct("一级字号与行高。", "TypeRole", [
      ["size", "f32"],
      ["line_height", "f32"],
    ]),
    rustStruct("一档尺寸。", "Sizes", [
      ...sizeFields.map((name): [string, string] => [snakeCase(name), "f32"]),
      ...roles.map((role): [string, string] => [role, "TypeRole"]),
    ]),
    rustImpl("Sizes", [rustConst("DEFAULT", "Sizes", sizes("default")), rustConst("COMPACT", "Sizes", sizes("compact"))]),

    rustStruct("一种圆角风格。", "Radii", radiusFields.map((name): [string, string] => [name, "f32"])),
    rustImpl(
      "Radii",
      entries(tokens.radius).map(([shape, radii]) => rustConst(constantCase(shape), "Radii", entries(radii).map(([name, value]): [string, string] => [name, float(value)]))),
    ),

    rustStruct("字重与配套的光学尺寸,对应 `wght`、`opsz` 两个可变轴。", "FontWeight", [
      ["wght", "f32"],
      ["opsz", "f32"],
    ]),
    rustImpl(
      "FontWeight",
      entries(tokens.fontWeight).map(([name, { wght, opsz }]) => rustConst(constantCase(name), "FontWeight", [["wght", float(wght)], ["opsz", float(opsz)]])),
    ),

    rustStruct(
      "一档动效。`duration`、`bounce` 按 `motion` 库的定义,弹簧在 `duration` 时停稳,不能当 SwiftUI 的同名参数用;\n/// `stiffness`、`damping` 是换算好的质量为 1 的物理参数。`exit` 是退场时长,配 [`EASE_EXIT`]。",
      "Spring",
      [
        ["duration", "Duration"],
        ["bounce", "f32"],
        ["exit", "Duration"],
        ["stiffness", "f32"],
        ["damping", "f32"],
      ],
    ),
    rustImpl("Spring", entries(tokens.spring).map(([tier, token]) => rustConst(constantCase(tier), "Spring", spring(token)))),

    "/// 时间曲线。弹簧的三个参数含义同 [`Spring`]。\n#[derive(Clone, Copy, Debug, PartialEq)]\npub enum Curve {\n    /// `cubic-bezier()` 控制点 `[x1, y1, x2, y2]`。\n    Bezier([f32; 4]),\n    Spring { bounce: f32, stiffness: f32, damping: f32 },\n}\n",
    rustStruct("参照专用时长,只用在 docs/components.md 列出的地方,不是新的速度档。", "Timing", [
      ["duration", "Duration"],
      ["curve", "Curve"],
    ]),
    rustImpl("Timing", Object.entries(tokens.timings).map(([name, token]) => rustConst(constantCase(name), "Timing", timing(token)))),

    [
      "/// 退场的 `cubic-bezier()` 控制点 `[x1, y1, x2, y2]`。",
      `pub const EASE_EXIT: [f32; 4] = [${tokens.easeExit.map(float).join(", ")}];`,
      "",
      "/// 字体栈,靠前的优先。",
      ...entries(tokens.font).map(([name, stack]) => `#[rustfmt::skip]\npub const FONT_${constantCase(name)}: &[&str] = &[${stack.map((family) => `"${family}"`).join(", ")}];`),
      "",
      "/// 跨组件浮层的层级。",
      ...entries(tokens.z).map(([name, value]) => `pub const Z_${constantCase(name)}: i32 = ${value};`),
      "",
    ].join("\n"),
  ].join("\n");
}
