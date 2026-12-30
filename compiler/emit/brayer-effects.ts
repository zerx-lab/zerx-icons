// Brayer 的特效:每个一个 `Effect` 常量。uniform 与入口在 crates/brayer/src/effect/gpu.rs。
import { type Effect, toWgsl, WGSL_PRELUDE } from "../effects.ts";
import { pascalCase } from "../names.ts";

/** Rust 的浮点数字面量。 */
const float = (value: number) => (Number.isInteger(value) ? value.toFixed(1) : String(value));

export function emitBrayerEffects(effects: readonly Effect[]): Map<string, string> {
  const entries = effects.map(({ name, meta, params, glsl }) => ({
    constant: pascalCase(name),
    source: `    /// \`${name}\`:${meta.title.zh}
    pub const ${pascalCase(name)}: Effect = Effect {
        name: "${name}",
        still: ${float(meta.still)},
        colors: [${meta.colors.map((color) => `0x${color.slice(1).toUpperCase()}`).join(", ")}],
        params: &[${params.map((param) => `("${param.name}", ${float(param.value)})`).join(", ")}],
        wgsl: ${JSON.stringify(toWgsl(glsl))},
    };
`,
  }));
  return new Map([
    [
      "crates/brayer/src/effect/effects.rs",
      `// 由 compiler/emit/brayer-effects.ts 生成,不要手改。
use super::Effect;

pub(super) const PRELUDE: &str = ${JSON.stringify(WGSL_PRELUDE)};

/// 特效,给 [\`EffectIcon\`](super::EffectIcon),每个一个常量;没有用到的不进二进制。
pub struct ZerxEffect;

#[allow(non_upper_case_globals)]
impl ZerxEffect {
${entries.map(({ source }) => source).join("")}}

#[cfg(test)]
pub(super) const ALL: &[Effect] = &[
${entries.map(({ constant }) => `    ZerxEffect::${constant},\n`).join("")}];
`,
    ],
  ]);
}
