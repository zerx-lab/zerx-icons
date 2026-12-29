// gpui / gpui-kit:每个图标一个 Rust 关联常量,内容是整张 SVG。
//
// 动画用的 SVG 里,会动的部件带 `data-zx='<序号>'`,crates/gpui/src/motion.rs 逐帧在那里填入变换:
//   hold、nudge、spin、swing、pop、blink   包住部件的 `<g>`,序号是部件在 motion.json 里的次序
//   draw                                   每条描边自己,序号是描边的次序
// 序号也决定 60 ms 的错开;描边可以同时开始,次序另写在 `Part::Stroke` 的 `order`。
// 属性一律用单引号,Rust 字符串里不必转义。
import type { BADGES } from "../badges.ts";
import { strokeLength } from "../geometry.ts";
import { type Icon, stillSvg } from "../ir.ts";
import { type Motion, type PartMotion, strokeOrder } from "../motion.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES, type SvgNode } from "../svg.ts";

const HEADER = "// 由 compiler/emit/gpui.ts 生成,不要手改。\n";

const literal = (node: SvgNode) => JSON.stringify(serializeSvg(node, "zx-").replaceAll('"', "'"));
/** Rust 的 f32 字面量必须有小数点。 */
const float = (value: number) => (Number.isInteger(value) ? `${value}.0` : String(value));
const pair = ([x, y]: readonly [number, number]) => `[${float(x)}, ${float(y)}]`;

/** 标出部件的 SVG,以及按序号排列的 `Part`。 */
function moving(root: SvgNode, motion: Motion): { svg: SvgNode; parts: string[] } {
  const names = Object.keys(motion.parts);
  const drawn: string[] = [];
  const nextStroke = strokeOrder(motion);

  const strokes = (node: SvgNode, part: string): SvgNode => {
    if (node.tag === "g") return { ...node, children: node.children.map((child) => strokes(child, part)) };
    if (node.tag !== "path") throw new Error(`gpui: draw 只支持 <path>,遇到 <${node.tag}>`);
    const length = Math.round(strokeLength(node.attrs.d ?? "") * 1000) / 1000;
    return { ...node, attrs: { ...node.attrs, "data-zx": String(drawn.push(`Part::Stroke { length: ${float(length)}, order: ${nextStroke(part)} }`) - 1) } };
  };
  const mark = (node: SvgNode): SvgNode => {
    const children: SvgNode[] = [];
    // 同一部件的相邻元素放进一组,淡出时重叠处才不会透出来。
    let open: { move: string; group: SvgNode } | undefined;
    for (const child of node.children) {
      const move = child.attrs["data-move"];
      if (move === undefined || motion.action === "draw") {
        open = undefined;
        children.push(move === undefined ? mark(child) : strokes(child, move));
      } else if (open?.move === move) {
        open.group.children.push(child);
      } else {
        open = { move, group: { tag: "g", attrs: { "data-zx": String(names.indexOf(move)) }, children: [child] } };
        children.push(open.group);
      }
    }
    return { ...node, children };
  };

  const svg = mark(root);
  if (motion.action === "draw") return { svg, parts: drawn };
  const parts = Object.values<PartMotion>(motion.parts).map(({ translate = [0, 0], rotate = 0, scale = 1, origin = [12, 12], opacity }) =>
    opacity === undefined
      ? `Part::Pose { translate: ${pair(translate)}, rotate: ${float(rotate)}, scale: ${float(scale)}, origin: ${pair(origin)} }`
      : `Part::Fade { opacity: ${float(opacity)} }`,
  );
  return { svg, parts };
}

export function emitGpui(icons: readonly Icon[], badges: typeof BADGES): Map<string, string> {
  const files = new Map<string, string>();
  const everything: string[] = [];
  for (const style of STYLES) {
    const type = `Zerx${pascalCase(style)}`;
    const kind = style === "color" ? "ColorIcon" : "MonoIcon";
    const entries = icons.map((icon) => {
      const { name, svg, motion } = icon;
      const node = svg[style];
      const still = stillSvg(icon, style);
      if (!node || !still) throw new Error(`gpui: ${name} 缺少 ${style} 风格`);
      return { name, constant: pascalCase(name), still, moving: motion && !motion.still?.includes(style) ? { action: motion.action, ...moving(node, motion) } : undefined };
    });

    files.set(
      `crates/gpui/src/${style}.rs`,
      `${HEADER}use crate::icon::${kind};

/// \`${style}\` 风格,每个图标一个常量;没有用到的不进二进制。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ${type};

#[allow(non_upper_case_globals)]
impl ${type} {
${entries.map(({ name, constant, still }) => `    /// \`${name}\`\n    pub const ${constant}: ${kind} = ${kind}::new("zerx/${style}/${name}.svg", ${literal(still)});\n`).join("")}}
`,
    );
    files.set(
      `crates/gpui/src/motion/${style}.rs`,
      `${HEADER}use super::{Action, MotionIcon, Part};
use crate::${type};

/// \`${style}\` 风格给 \`ZerxIcon::animated()\` 用的图标,每个图标一个常量。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ${type}Motion;

#[allow(non_upper_case_globals)]
impl ${type}Motion {
${entries
  .map(({ name, constant, moving }) => {
    const value = moving
      ? `MotionIcon::new(${type}::${constant}.art(), Action::${pascalCase(moving.action)}, &[${moving.parts.join(", ")}], ${literal(moving.svg)})`
      : `MotionIcon::still(${type}::${constant}.art())`;
    return `    /// \`${name}\`\n    pub const ${constant}: MotionIcon = ${value};\n`;
  })
  .join("")}}
`,
    );
    everything.push(...entries.map(({ constant }) => `    crate::${type}Motion::${constant},\n`));
  }
  files.set("crates/gpui/src/tests/all.rs", `${HEADER}use crate::MotionIcon;

/// 全部图标的全部风格,只供测试。
pub(super) const ALL: &[MotionIcon] = &[
${everything.join("")}];
`);
  files.set(
    "crates/gpui/src/badges.rs",
    `${HEADER}use crate::icon::Badge;

/// 状态徽标,给 \`ZerxIcon::badge()\`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZerxBadge;

#[allow(non_upper_case_globals)]
impl ZerxBadge {
${badges.map(({ name, title, d, color }) => `    /// \`${name}\`:${title.zh}\n    pub const ${pascalCase(name)}: Badge = Badge { name: "${name}", color: "${color}", glyph: "${d}" };\n`).join("")}}
`,
  );
  return files;
}
