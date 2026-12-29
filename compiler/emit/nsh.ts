// NSH:Rust 关联常量与 TSX 导出常量。静态入口是 `data:` URI,由 nsh-icon 的 `Icon` 绘制;
// motion 入口是给 `MotionIcon`(crates/nsh/src/motion/mod.rs)读的图层串,两种语言共用同一份。
//
// 图层串按叠放顺序一行一层,静态层就是一个 `data:` URI,所以静态图标常量本身也是合法的输入。
// 其余各层是「表头\t内容」:
//   <action> <序号> <tx> <ty> <rotate> <scale> <ox> <oy> <opacity>\t<data URI>   整层做变换或透明度
//   draw <序号> <长度> <线宽> <linecap> <linejoin> <alpha> <颜色>\t<路径数据>      一条描边,同时开始的序号相同
//   rest\t<data URI>                                                     只能是第一行:静止时画它,播放时换成其余各层
// 序号决定 60 ms 的错开;颜色是 currentColor、#RRGGBB 或 linear,x1,y1,x2,y2,偏移:颜色:alpha,…
import { BADGES } from "../badges.ts";
import { strokeLength } from "../geometry.ts";
import { type Icon, stillSvg } from "../ir.ts";
import { type Motion, type PartMotion, strokeOrder } from "../motion.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES, type SvgNode } from "../svg.ts";

const HEADER = "// 由 compiler/emit/nsh.ts 生成,不要手改。\n";
const PAINT_SERVERS = new Set(["linearGradient", "radialGradient", "clipPath"]);

/** nsh-icon 靠查找 `stroke-width='` 改线宽,所以属性必须用单引号。 */
const dataUri = (svg: string) => `data:image/svg+xml,${svg.replaceAll('"', "'").replace(/[%#<>\t\n]/g, encodeURIComponent)}`;

const references = (node: SvgNode, ids: Set<string>) => {
  for (const value of Object.values(node.attrs)) {
    const id = /^url\(#(.*)\)$/.exec(value)?.[1];
    if (id !== undefined) ids.add(id);
  }
  for (const child of node.children) references(child, ids);
};

/** 只含 `children` 与它们用到的渐变、裁剪的整张 SVG。 */
function layerUri(root: SvgNode, defs: readonly SvgNode[], children: SvgNode[]): string {
  const ids = new Set<string>();
  for (const child of children) references(child, ids);
  const used = defs.filter(({ attrs }) => attrs.id !== undefined && ids.has(attrs.id));
  return dataUri(serializeSvg({ tag: "svg", attrs: root.attrs, children: [...used, ...children] }, "zx-"));
}

const round = (value: number) => Math.round(value * 1000) / 1000;

function paintOf(value: string, defs: readonly SvgNode[]): string {
  const id = /^url\(#(.*)\)$/.exec(value)?.[1];
  if (id === undefined) return value;
  const gradient = defs.find(({ attrs }) => attrs.id === id);
  if (gradient?.tag !== "linearGradient" || gradient.attrs.gradientUnits !== "userSpaceOnUse" || gradient.attrs.gradientTransform) {
    throw new Error(`nsh: draw 描边只支持 userSpaceOnUse 的线性渐变,${value} 不是`);
  }
  const { x1 = "0", y1 = "0", x2 = "0", y2 = "0" } = gradient.attrs;
  const stops = gradient.children.map(({ attrs }) => `${attrs.offset ?? "0"}:${attrs["stop-color"] ?? "#000"}:${attrs["stop-opacity"] ?? "1"}`);
  return ["linear", x1, y1, x2, y2, ...stops].join(",");
}

/** 部件里的每条描边一层,属性含从根与各级 `<g>` 继承来的。 */
function strokes(node: SvgNode, inherited: Record<string, string>): { d: string; attrs: Record<string, string> }[] {
  const attrs = { ...inherited, ...node.attrs };
  if (node.tag === "g") return node.children.flatMap((child) => strokes(child, attrs));
  if (node.tag !== "path" || attrs["clip-path"]) throw new Error(`nsh: draw 只支持没有裁剪的 <path>,遇到 <${node.tag}>`);
  return [{ d: (attrs.d ?? "").replace(/\s+/g, " "), attrs }];
}

const movesInside = (node: SvgNode): boolean => node.children.some((child) => child.attrs["data-move"] !== undefined || movesInside(child));

/** 保持叠放顺序:相邻的静态元素合成一层,同一部件的相邻元素合成一层。 */
function layers(root: SvgNode, motion: Motion): string {
  const defs: SvgNode[] = [];
  const strip = (node: SvgNode): SvgNode => ({
    ...node,
    children: node.children.filter((child) => !(PAINT_SERVERS.has(child.tag) && defs.push(child))).map(strip),
  });
  const names = Object.keys(motion.parts);
  const records: string[] = [];
  let run: SvgNode[] = [];
  let part: string | undefined;
  const nextStroke = strokeOrder(motion);
  const flush = () => {
    if (run.length === 0) return;
    const uri = layerUri(root, defs, run);
    run = [];
    if (part === undefined) {
      records.push(uri);
      return;
    }
    const { translate = [0, 0], rotate = 0, scale = 1, origin = [12, 12], opacity = 1 }: PartMotion = motion.parts[part] ?? {};
    records.push(`${[motion.action, names.indexOf(part), ...translate, rotate, scale, ...origin, opacity].join(" ")}\t${uri}`);
  };

  const { children } = strip(root);
  for (const child of children) {
    const move = child.attrs["data-move"];
    if (move === undefined && movesInside(child)) throw new Error("nsh: data-move 只能写在 <svg> 的直接子元素上");
    if (motion.action === "draw" && move !== undefined) {
      flush();
      for (const { d, attrs } of strokes(child, root.attrs)) {
        const alpha = Number(attrs["stroke-opacity"] ?? 1) * Number(attrs.opacity ?? 1);
        const header = [
          "draw",
          nextStroke(move),
          round(strokeLength(d)),
          attrs["stroke-width"] ?? 1,
          attrs["stroke-linecap"] ?? "butt",
          attrs["stroke-linejoin"] ?? "miter",
          round(alpha),
          paintOf(attrs.stroke ?? "none", defs),
        ];
        records.push(`${header.join(" ")}\t${d}`);
      }
      continue;
    }
    if (move !== part) {
      flush();
      part = move;
    }
    run.push(child);
  }
  flush();
  return records.join("\n");
}

export function emitNsh(icons: readonly Icon[]): Map<string, string> {
  const files = new Map<string, string>();
  for (const style of STYLES) {
    const entries = icons.map((icon) => {
      const { name, svg, motion } = icon;
      const node = svg[style];
      const still = stillSvg(icon, style);
      if (!node || !still) throw new Error(`nsh: ${name} 缺少 ${style} 风格`);
      const uri = dataUri(serializeSvg(still, "zx-"));
      let moving = motion && !motion.still?.includes(style) ? layers(node, motion) : undefined;
      // 部件互相重叠的 solid:静止画合并好的整图。
      if (moving !== undefined && still !== node) moving = `rest\t${uri}\n${moving}`;
      return { name, constant: pascalCase(name), uri, moving };
    });
    const type = `Zerx${pascalCase(style)}`;
    files.set(
      `crates/nsh/src/${style}.rs`,
      `${HEADER}use nsh_icon::Icon;

/// \`${style}\` 风格,每个图标一个常量;没有用到的不进二进制。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ${type};

#[allow(non_upper_case_globals)]
impl ${type} {
${entries.map(({ name, constant, uri }) => `    /// \`${name}\`\n    pub const ${constant}: Icon = Icon::new("${name}", "${uri}");\n`).join("")}}
`,
    );
    files.set(`crates/nsh/tsx/${style}.ts`, HEADER + entries.map(({ name, constant, uri }) => `/** \`${name}\` */\nexport const ${constant}: string = "${uri}";\n`).join(""));

    // 静止的图标不重复写一遍 URI,直接指向静态常量。
    const still = entries.filter(({ moving }) => moving === undefined);
    files.set(
      `crates/nsh/src/motion/${style}.rs`,
      `${HEADER}${still.length > 0 ? `use crate::${type};\n\n` : ""}/// \`${style}\` 风格给 \`motion_icon()\` 用的图层串,每个图标一个常量。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ${type}Motion;

#[allow(non_upper_case_globals)]
impl ${type}Motion {
${entries.map(({ name, constant, moving }) => `    /// \`${name}\`\n    pub const ${constant}: &'static str = ${moving === undefined ? `${type}::${constant}.data_uri()` : JSON.stringify(moving)};\n`).join("")}}
`,
    );
    const reexport = still.length > 0 ? `export {\n${still.map(({ constant }) => `  ${constant},\n`).join("")}} from "../${style}";\n` : "";
    files.set(
      `crates/nsh/tsx/motion/${style}.ts`,
      `${HEADER}${reexport}${entries.map(({ name, constant, moving }) => (moving === undefined ? "" : `/** \`${name}\` */\nexport const ${constant}: string = ${JSON.stringify(moving)};\n`)).join("")}`,
    );
  }

  // 徽标:「颜色 图形」,图形见 compiler/badges.ts。
  const badges = BADGES.map(({ name, title, d, color }) => ({ name, title: title.zh, constant: pascalCase(name), value: JSON.stringify(`${color} ${d}`) }));
  files.set(
    "crates/nsh/src/badges.rs",
    `${HEADER}/// 状态徽标,给 \`motion_icon().badge(…)\`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZerxBadge;

#[allow(non_upper_case_globals)]
impl ZerxBadge {
${badges.map(({ name, title, constant, value }) => `    /// \`${name}\`:${title}\n    pub const ${constant}: &'static str = ${value};\n`).join("")}}
`,
  );
  files.set("crates/nsh/tsx/badges.ts", HEADER + badges.map(({ name, title, constant, value }) => `/** \`${name}\`:${title} */\nexport const ${constant}: string = ${value};\n`).join(""));
  return files;
}
