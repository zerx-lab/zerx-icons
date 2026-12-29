// NSH 的特效:给 `EffectIcon`(crates/nsh/src/effect/mod.rs)读的字符串,Rust 与 TSX 共用同一份。
// 第一行是「起始秒数 颜色 颜色 颜色」,第二行是按参数槽排好的「参数=默认值」,其余是定义 `stage(p)` 的 WGSL;
// uniform 与入口由组件补上。
import { type Effect, toWgsl, WGSL_PRELUDE } from "../effects.ts";
import { pascalCase } from "../names.ts";

const HEADER = "// 由 compiler/emit/nsh-effects.ts 生成,不要手改。\n";

export function emitNshEffects(effects: readonly Effect[]): Map<string, string> {
  const entries = effects.map(({ name, meta, params, glsl }) => ({
    name,
    title: meta.title.zh,
    constant: pascalCase(name),
    value: JSON.stringify(`${[meta.still, ...meta.colors].join(" ")}\n${params.map((param) => `${param.name}=${param.value}`).join(" ")}\n${toWgsl(glsl)}`),
  }));
  return new Map([
    [
      "crates/nsh/src/effect/effects.rs",
      `${HEADER}pub(super) const PRELUDE: &str = ${JSON.stringify(WGSL_PRELUDE)};

/// 特效,给 \`effect_icon().effect(…)\`,每个一个常量;没有用到的不进二进制。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZerxEffect;

#[allow(non_upper_case_globals)]
impl ZerxEffect {
${entries.map(({ name, title, constant, value }) => `    /// \`${name}\`:${title}\n    pub const ${constant}: &'static str = ${value};\n`).join("")}}

#[cfg(test)]
pub(super) const ALL: &[(&str, &str)] = &[
${entries.map(({ name, constant }) => `    ("${name}", ZerxEffect::${constant}),\n`).join("")}];
`,
    ],
    ["crates/nsh/tsx/effects.ts", HEADER + entries.map(({ name, title, constant, value }) => `/** \`${name}\`:${title} */\nexport const ${constant}: string = ${value};\n`).join("")],
  ]);
}
