// NSH:Rust 关联常量与 TSX 导出常量,由 nsh-icon 的 `Icon` 绘制。
import type { Icon } from "../ir.ts";
import { pascalCase } from "../names.ts";
import { serializeSvg, STYLES } from "../svg.ts";

const HEADER = "// 由 compiler/emit/nsh.ts 生成,不要手改。\n";

/** nsh-icon 靠查找 `stroke-width='` 改线宽,所以属性必须用单引号。 */
const dataUri = (svg: string) => `data:image/svg+xml,${svg.replaceAll('"', "'").replace(/[%#<>]/g, encodeURIComponent)}`;

export function emitNsh(icons: readonly Icon[]): Map<string, string> {
  const files = new Map<string, string>();
  for (const style of STYLES) {
    const entries = icons.map(({ name, svg }) => {
      const node = svg[style];
      if (!node) throw new Error(`nsh: ${name} 缺少 ${style} 风格`);
      return { name, constant: pascalCase(name), uri: dataUri(serializeSvg(node, "zx-")) };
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
  }
  return files;
}
