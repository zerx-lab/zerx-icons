// Brayer:每个图标一个 Rust 关联常量,背后是一份 `stencil_icons::IconData`,框架里收图标的组件都能直接用。
//
// 图形换算到 16 网格:框架给描边图标统一的线宽,单位是 viewBox 单位;而且只有 16×16 的图标才跟随组件给的尺寸。
// 会动的图形用 `data-zx` 标记,动作在 crates/brayer/src/motion.css;属性一律用单引号,Rust 字符串里不必转义,
// crates/brayer/src/markup.rs 也按单引号切分。
import type { BADGES } from "../badges.ts";
import { scalePath } from "../geometry.ts";
import type { Icon } from "../ir.ts";
import { MOTION_KEYFRAMES, motionRules, motionSvg } from "../motion-css.ts";
import { pascalCase } from "../names.ts";
import { scaleIcon } from "../scale.ts";
import { serializeSvg, STYLES, type SvgNode } from "../svg.ts";

const HEADER = "// 由 compiler/emit/brayer.ts 生成,不要手改。\n";
const GRID = 16;
const FACTOR = GRID / 24;

const literal = (node: SvgNode) => JSON.stringify(serializeSvg(node, "").replaceAll('"', "'"));

/** 与框架的 `stencil_icons_build::inspect` 同一套规则;crates/brayer 的测试比对两者。 */
function iconStyle(root: SvgNode): "Stroke" | "Fill" | "Mixed" | "Color" {
  if (root.attrs.stroke !== undefined) return "Stroke";
  const paints = new Set<string>();
  const visit = ({ attrs, children }: SvgNode) => {
    for (const name of ["fill", "stroke", "stop-color"]) if (attrs[name] !== undefined && attrs[name] !== "none") paints.add(attrs[name]);
    children.forEach(visit);
  };
  visit(root);
  if (!paints.delete("currentColor")) return "Color";
  return paints.size > 0 ? "Mixed" : "Fill";
}

/** 徽标的圆片,与图标在它外面留出 1.5 的间隙;同 packages/core 的 `badged()`。 */
const DISC = "M13 17.5a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0z";
const AROUND = "M-4-4h32v32h-32zM11.5 17.5a6 6 0 1 0 12 0a6 6 0 1 0-12 0z";

/** 指向或聚焦这些元素时,里面的图标播放。 */
const TRIGGERS = ["a", "button", "label", '[role="button"]', '[role="menuitem"]', '[role="option"]', '[role="tab"]', "[data-zx-trigger]"];
const FREE = ":not([data-zx-play])";
const active = (target: string) =>
  [
    `:is(${TRIGGERS.join(", ")}):is(:hover, :focus-visible) :host(${FREE}) ${target}`,
    `:host(${FREE}:hover) ${target}`,
    `:host([data-zx-play="on"]) ${target}`,
  ].join(", ");

const MOTION_CSS = `/* 由 compiler/emit/brayer.ts 生成,不要手改。 */
/* 没有安装 kit 主题时的默认外观;主题的 .ico 规则不在层里,总是优先。 */
@layer zerx-icons {
  :host { display: block; flex: none; width: ${GRID}px; height: ${GRID}px; stroke: currentColor; stroke-width: 1.45; }
}
${motionRules(active, GRID / 2)}/* 框架的媒体查询只认 reduce,所以写成事后关掉。 */
@media (prefers-reduced-motion: reduce) {
  [data-zx], [data-zx-layer] { transform: none !important; stroke-dasharray: none !important; transition: none !important; animation: none !important; }
  [data-zx-layer="rest"], [data-zx-layer="rest-hold"] { visibility: visible !important; }
  [data-zx-layer="parts"], [data-zx-layer="parts-hold"] { visibility: hidden !important; }
}
${MOTION_KEYFRAMES}`;

export function emitBrayer(icons: readonly Icon[], badges: typeof BADGES): Map<string, string> {
  const files = new Map<string, string>([["crates/brayer/src/motion.css", MOTION_CSS]]);
  const scaled = icons.map((icon) => scaleIcon(icon, FACTOR));
  const everything: string[] = [];
  for (const style of STYLES) {
    const type = `Zerx${pascalCase(style)}`;
    const entries = scaled.map((icon) => ({ name: icon.name, constant: pascalCase(icon.name), ...motionSvg(icon, style) }));
    files.set(
      `crates/brayer/src/${style}.rs`,
      `${HEADER}use brayer::icons::{IconData, IconStyle};

use crate::icon::{${type}, data};

#[allow(non_upper_case_globals)]
impl ${type} {
${entries
  .map(
    ({ name, constant, still }) => `    /// \`${name}\`
    pub const ${constant}: Self = {
        static ICON: IconData = data("${name}", IconStyle::${iconStyle(still)}, ${literal(still)});
        Self(&ICON)
    };
`,
  )
  .join("")}}
`,
    );
    files.set(
      `crates/brayer/src/motion/${style}.rs`,
      `${HEADER}use super::MotionIcon;
use crate::${type};

/// \`${style}\` 风格会动的图标,交给 [\`ZerxIcon\`](crate::ZerxIcon),每个图标一个常量。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ${type}Motion;

#[allow(non_upper_case_globals)]
impl ${type}Motion {
${entries
  .map(({ name, constant, still, moving }) => {
    const value = moving === still ? `MotionIcon::still(${type}::${constant}.0)` : `MotionIcon::new(${type}::${constant}.0, ${literal(moving)})`;
    return `    /// \`${name}\`\n    pub const ${constant}: MotionIcon = ${value};\n`;
  })
  .join("")}}
`,
    );
    everything.push(...entries.map(({ constant }) => `    crate::${type}Motion::${constant},\n`));
  }
  files.set("crates/brayer/src/tests/all.rs", `${HEADER}use crate::MotionIcon;

/// 全部图标的全部风格,只供测试。
pub(super) const ALL: &[MotionIcon] = &[
${everything.join("")}];
`);
  files.set(
    "crates/brayer/src/badges.rs",
    `${HEADER}use crate::icon::Badge;

pub(crate) const DISC: &str = "${scalePath(DISC, FACTOR)}";
/// 圆片以外、连同间隙以外的区域。
pub(crate) const AROUND: &str = "${scalePath(AROUND, FACTOR)}";

/// 状态徽标,给 [\`ZerxIcon::badge\`](crate::ZerxIcon::badge)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZerxBadge;

#[allow(non_upper_case_globals)]
impl ZerxBadge {
${badges.map(({ name, title, d, color }) => `    /// \`${name}\`:${title.zh}\n    pub const ${pascalCase(name)}: Badge = Badge { name: "${name}", color: "${color}", glyph: "${scalePath(d, FACTOR)}", punched: "${scalePath(DISC + d, FACTOR)}" };\n`).join("")}}
`,
  );
  return files;
}
