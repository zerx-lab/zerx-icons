// 特效源 → IR。源是受限的 GLSL:Web 原样使用,其他目标由 `toWgsl` 机械转写。写法限制与依据见 docs/effects.md。
import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { z } from "zod";
import { ROOT } from "./ir.ts";
import { type Hue, PALETTE, STEPS } from "./paint.ts";

/** 展示顺序即分组顺序。 */
export const EFFECT_GROUPS = ["material", "particle", "light"] as const;

/** 色板里的一格,写作 `violet-500`。 */
const Color = z.string().transform((value, context) => {
  const [, hue = "", step = ""] = /^([a-z]+)-(\d+)$/.exec(value) ?? [];
  const hex = PALETTE[hue as Hue]?.[STEPS.indexOf(Number(step) as (typeof STEPS)[number])];
  if (hex) return hex as string;
  context.addIssue(`颜色 ${value} 不在色板`);
  return z.NEVER;
});
const Title = z.strictObject({ zh: z.string().min(1), en: z.string().min(1) });
const Knob = z
  .strictObject({ name: z.string().regex(/^[a-z]{3,}$/, "参数名是三个以上的小写字母"), title: Title, min: z.number(), max: z.number(), step: z.number().positive(), value: z.number() })
  .refine(({ min, max, value }) => min <= value && value <= max, "默认值不在范围内");

export type EffectParam = z.infer<typeof Knob>;

/** 全部特效共用的参数,在 effects/stage.glsl 里生效。次序就是参数槽的次序,只能在末尾追加。 */
export const STAGE_PARAMS = [
  { name: "scale", group: "shape", title: { zh: "大小", en: "Scale" }, min: 0.4, max: 1, step: 0.01, value: 1 },
  { name: "deform", group: "shape", title: { zh: "轮廓形变", en: "Contour motion" }, min: 0, max: 1, step: 0.01, value: 0 },
  { name: "breathe", group: "shape", title: { zh: "呼吸", en: "Breathing" }, min: 0, max: 1, step: 0.01, value: 0 },
  { name: "twist", group: "shape", title: { zh: "扭转", en: "Twist" }, min: -1, max: 1, step: 0.01, value: 0 },
  { name: "brightness", group: "color", title: { zh: "亮度", en: "Brightness" }, min: 0.2, max: 2, step: 0.01, value: 1 },
  { name: "saturation", group: "color", title: { zh: "饱和度", en: "Saturation" }, min: 0, max: 2, step: 0.01, value: 1 },
  { name: "shade", group: "color", title: { zh: "明暗", en: "Shading" }, min: 0, max: 1, step: 0.01, value: 0 },
  { name: "glow", group: "color", title: { zh: "外发光", en: "Outer glow" }, min: 0, max: 1, step: 0.01, value: 0 },
  { name: "glass", group: "glass", title: { zh: "开启玻璃罩", en: "Glass shell" }, min: 0, max: 1, step: 1, value: 0 },
  { name: "refraction", group: "glass", title: { zh: "折射强度", en: "Refraction" }, min: 0, max: 1, step: 0.01, value: 0.44 },
  { name: "highlight", group: "glass", title: { zh: "边缘高光", en: "Rim highlight" }, min: 0, max: 1, step: 0.01, value: 0.28 },
  { name: "dispersion", group: "glass", title: { zh: "色散", en: "Dispersion" }, min: 0, max: 1, step: 0.01, value: 0.24 },
  { name: "lens", group: "glass", title: { zh: "折射宽度", en: "Refraction width" }, min: 0, max: 1, step: 0.01, value: 0.18 },
  { name: "rim", group: "glass", title: { zh: "边缘强度", en: "Edge intensity" }, min: 0, max: 1, step: 0.01, value: 0.18 },
] as const satisfies (EffectParam & { group: "shape" | "color" | "glass" })[];

/** 参数槽的总数,着色器里是 `array<vec4f, 5>`;共用参数之外还能放六个特效自己的。 */
const SLOTS = 20;

const Meta = z.strictObject({
  title: Title,
  group: z.enum(EFFECT_GROUPS),
  colors: z.tuple([Color, Color, Color]),
  /** 起始时刻,也是减少动态效果时停住的那一帧,单位秒。 */
  still: z.number().min(0),
  /** 玻璃罩的半边长与圆角半径,省略时是主体的圆。 */
  shell: z.tuple([z.number(), z.number()]).default([0.8333, 0.8333]),
  /** 开启玻璃罩时内容缩小的倍数。环、边框这类画在边缘的图形要大于 1,否则落在折射区里看不见。 */
  fit: z.number().min(1).max(1.5).default(1),
  /** 共用参数里与众不同的默认值。 */
  defaults: z.partialRecord(z.enum(STAGE_PARAMS.map(({ name }) => name)), z.number()).default({}),
  /** 特效自己的参数;着色器里写大写的名称。 */
  knobs: z.array(Knob).max(SLOTS - STAGE_PARAMS.length).default([]),
  tags: z.array(z.string().min(1)),
});

export interface Effect {
  name: string;
  meta: z.infer<typeof Meta>;
  /** 全部参数与默认值,次序就是参数槽的次序:先是共用的,再是自己的。 */
  params: EffectParam[];
  /** 定义 `vec4 stage(vec2 p)` 的 GLSL,只带用到的共用函数,已去掉注释与缩进,参数名已换成 `P[…]`。 */
  glsl: string;
}

const TYPES: Record<string, string> = { float: "f32", int: "i32", vec2: "vec2f", vec3: "vec3f", vec4: "vec4f" };
const TYPE = Object.keys(TYPES).join("|");
const FUNCTION = new RegExp(`^(${TYPE}) (\\w+)\\(([^)]*)\\) \\{$`);
const CONSTANT = new RegExp(`^const (${TYPE}) (\\w+) = (.+);$`);

interface Definition {
  name: string;
  lines: string[];
}

/** 顶层只有常量与函数,函数以行首的 `}` 收尾。 */
function definitions(source: string): Definition[] {
  const found: Definition[] = [];
  let open: Definition | undefined;
  for (const line of source.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, "").split("\n")) {
    if (line.trim() === "") continue;
    if (open) {
      open.lines.push(line.trim());
      if (line === "}") open = undefined;
      continue;
    }
    const name = FUNCTION.exec(line)?.[2];
    const constant = CONSTANT.exec(line)?.[2];
    if (!name && !constant) throw new Error(`顶层只能是常量或函数:${line}`);
    const definition = { name: name ?? constant ?? "", lines: [line] };
    found.push(definition);
    if (name) open = definition;
  }
  if (open) throw new Error(`函数 ${open.name} 没有以行首的 } 收尾`);
  return found;
}

/** WGSL 没有或含义不同的写法。 */
const FORBIDDEN: [RegExp, string][] = [
  [/\?/, "三元运算,改用 mix/step 或 if"],
  [/\bmod\(/, "mod(),改用 wrap()"],
  [/\bdFd[xy]\(|\bfwidth\(/, "屏幕导数,抗锯齿改用 cover()"],
  [/^\s*#/m, "预处理指令"],
  [/\b(?:else )?if \([^{]*$/m, "没有花括号的 if"],
];

/** 着色器的输入,参数不能与它们重名。 */
const INPUTS = ["TIME", "LEVEL", "PX", "DETAIL", "CALM", "SOUND"];

/** 参数的大写名 → 参数槽。 */
function bindParams(glsl: string, params: readonly EffectParam[], own: readonly Definition[]): string {
  const taken = new Set([...INPUTS, ...own.map(({ name }) => name)]);
  const slots = new Map<string, string>();
  for (const [index, { name }] of params.entries()) {
    const word = name.toUpperCase();
    if (taken.has(word)) throw new Error(`参数 ${name} 与已有的 ${word} 重名`);
    if (!new RegExp(`\\b${word}\\b`).test(glsl)) throw new Error(`参数 ${name} 没有用到`);
    taken.add(word);
    slots.set(word, `P[${index >> 2}].${"xyzw"[index & 3]}`);
  }
  return glsl.replace(/\b[A-Z]+\b/g, (word) => slots.get(word) ?? word);
}

/** 从 `stage` 出发,只留下用得到的定义,保持先定义后使用的顺序。 */
function link(all: readonly Definition[]): string {
  const names = all.map(({ name }) => name);
  const repeated = names.find((name, index) => names.indexOf(name) !== index);
  if (repeated) throw new Error(`${repeated} 重复定义`);
  const used = new Set<string>();
  const visit = (name: string) => {
    const definition = all.find((candidate) => candidate.name === name);
    if (!definition || used.has(name)) return;
    used.add(name);
    for (const [word] of definition.lines.join("\n").matchAll(/[A-Za-z_]\w*/g)) visit(word);
  };
  visit("stage");
  if (!used.has("effect")) throw new Error("缺少 vec4 effect(vec2 p)");
  return all.filter(({ name }) => used.has(name)).flatMap(({ lines }) => lines).join("\n");
}

/** 读取并校验全部特效,按分组、再按名称排序;有任何问题时一次性列出。 */
export async function loadEffects(directory = join(ROOT, "effects")): Promise<Effect[]> {
  const problems: string[] = [];
  const [library = [], stage = []] = await Promise.all(["lib.glsl", "stage.glsl"].map(async (file) => definitions(await Bun.file(join(directory, file)).text())));
  const names = (await readdir(directory, { withFileTypes: true })).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
  const effects = await Promise.all(
    names.map(async (name): Promise<Effect | undefined> => {
      if (!/^[a-z]+(-[a-z0-9]+)*$/.test(name)) problems.push(`${name}: 名称必须是 kebab-case 且不以数字开头`);
      const meta = Meta.safeParse(await Bun.file(join(directory, name, "meta.json")).json());
      if (!meta.success) {
        problems.push(`${name}/meta.json: ${z.prettifyError(meta.error)}`);
        return undefined;
      }
      try {
        const { shell, fit, defaults, knobs } = meta.data;
        const params = [...STAGE_PARAMS.map(({ group: _, ...param }) => ({ ...param, value: defaults[param.name] ?? param.value })), ...knobs];
        const outline = definitions(`const vec2 SHELL = vec2(${shell.join(", ")});\nconst float FIT = ${fit.toFixed(2)};`);
        const all = [...library, ...outline, ...definitions(await Bun.file(join(directory, name, "effect.glsl")).text()), ...stage];
        const glsl = bindParams(link(all), params, all);
        for (const [pattern, reason] of FORBIDDEN) if (pattern.test(glsl)) problems.push(`${name}/effect.glsl: 不能用${reason}`);
        return { name, meta: meta.data, params, glsl };
      } catch (error) {
        problems.push(`${name}/effect.glsl: ${error instanceof Error ? error.message : String(error)}`);
        return undefined;
      }
    }),
  );
  if (problems.length > 0) throw new Error(`特效源有 ${problems.length} 个问题:\n${problems.join("\n")}`);
  return effects.filter((effect) => effect !== undefined).sort((a, b) => EFFECT_GROUPS.indexOf(a.meta.group) - EFFECT_GROUPS.indexOf(b.meta.group));
}

/** 特效可读的输入与 `hash`,放在 `toWgsl()` 的结果之前;各 crate 的入口负责给输入赋值。Web 的对应部分在 packages/core/effect.js。 */
export const WGSL_PRELUDE = `var<private> TIME: f32;
var<private> LEVEL: f32;
var<private> PX: f32;
var<private> DETAIL: f32;
var<private> CALM: f32;
var<private> SOUND: vec3f;
var<private> P: array<vec4f, ${SLOTS / 4}>;
var<private> C1: vec3f;
var<private> C2: vec3f;
var<private> C3: vec3f;
fn hash(p: vec2f) -> f32 {
let q = bitcast<vec2u>(vec2i(floor(p)));
var h = (q.x * 1597334677u) ^ (q.y * 3812015801u);
h = (h ^ (h >> 16u)) * 2246822519u;
h = h ^ (h >> 13u);
return f32(h & 16777215u) / 16777215.0;
}
`;

/** GLSL 的类型都写在明处,所以逐行替换即可;结果由 crates/nsh 与 crates/gpui 的测试编译。 */
export function toWgsl(glsl: string): string {
  const type = (name = "") => TYPES[name] ?? name;
  return glsl
    .split("\n")
    .map((line) => {
      const signature = FUNCTION.exec(line);
      if (signature) {
        const [, result, name, parameters = ""] = signature;
        const list = parameters.split(", ").map((parameter) => {
          const [kind, id] = parameter.split(" ");
          return `${id}: ${type(kind)}`;
        });
        return `fn ${name}(${list.join(", ")}) -> ${type(result)} {`;
      }
      return line
        .replace(CONSTANT, (_, kind, name, value) => `const ${name}: ${type(kind)} = ${value};`)
        .replace(new RegExp(`(^|\\()(${TYPE}) (\\w+)(?= =|;)`, "g"), (_, before, kind, name) => `${before}var ${name}: ${type(kind)}`)
        .replace(new RegExp(`\\b(${TYPE})\\(`, "g"), (_, kind) => `${type(kind)}(`)
        .replace(/\batan\(/g, "atan2(");
    })
    .join("\n");
}
