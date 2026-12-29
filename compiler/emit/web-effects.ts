// Web 的特效:core 里一个特效一个模块,各框架包是具名封装。
// 着色器外壳、共享画布与播放都手写在 packages/core/effect.js,这里只生成随特效变化的文件。
import type { Effect } from "../effects.ts";
import { pascalCase } from "../names.ts";

const COMPONENT_PACKAGES = ["react", "vue", "solid"];
const HEADER = "// 由 compiler/emit/web-effects.ts 生成,不要手改。\n";

export function emitWebEffects(effects: readonly Effect[]): Map<string, string> {
  const files = new Map<string, string>();
  /** `knobs` 是特效自己的参数名的联合类型,编辑器据此补全。 */
  const names = effects.map(({ name, meta }) => ({ name, component: pascalCase(name), knobs: meta.knobs.map((knob) => `"${knob.name}"`).join(" | ") || "never" }));
  for (const { name, meta, params, glsl } of effects) {
    const defaults = Object.fromEntries(params.map((param) => [param.name, param.value]));
    files.set(`packages/core/effects/${name}.js`, `export default ${JSON.stringify({ name, colors: meta.colors, still: meta.still, params: defaults, glsl })};\n`);
  }
  files.set("packages/core/effects/index.js", HEADER + names.map(({ name, component }) => `export { default as ${component} } from "./${name}.js";\n`).join(""));
  files.set("packages/core/effects/index.d.ts", `${HEADER}import type { Effect } from "../effect.js";\n\n${names.map(({ component, knobs }) => `export declare const ${component}: Effect<${knobs}>;\n`).join("")}`);
  for (const target of COMPONENT_PACKAGES) {
    files.set(
      `packages/${target}/effects.js`,
      `${HEADER}import { defineEffect } from "./effect.js";\n${names.map(({ name, component }) => `import ${component}Effect from "@zerx-icons/core/effects/${name}";\n`).join("")}\n${names.map(({ component }) => `export const ${component} = /* @__PURE__ */ defineEffect("${component}", ${component}Effect);\n`).join("")}`,
    );
    files.set(`packages/${target}/effects.d.ts`, `${HEADER}import type { EffectComponent } from "./effect.js";\n\n${names.map(({ component, knobs }) => `export declare const ${component}: EffectComponent<${knobs}>;\n`).join("")}`);
  }
  for (const extension of ["js", "d.ts"]) {
    files.set(`packages/svelte/effects.${extension}`, `${HEADER}export * from "@zerx-icons/core/effects";\n`);
    for (const target of ["svelte", ...COMPONENT_PACKAGES]) files.set(`packages/${target}/sound.${extension}`, `${HEADER}export * from "@zerx-icons/core/sound";\n`);
  }
  return files;
}
