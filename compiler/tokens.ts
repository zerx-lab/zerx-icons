// tokens/tokens.json 的 schema 与读取。颜色混合和弹簧求解在这里,各目标拿到同一份数值。
import { join } from "node:path";
import { z } from "zod";
import { ROOT } from "./ir.ts";

/** 字符串是颜色字面量(`#RRGGBB`、`rgb(r g b / a)`、`transparent`)或另一个颜色 token 的名字;`amount` 是第一个颜色占的百分比,`space` 不写时为 oklab。 */
export type ColorExpr = string | { light: ColorExpr; dark: ColorExpr } | { mix: [ColorExpr, ColorExpr]; amount: number; space?: "srgb" | undefined };
export type Theme = "light" | "dark";
/** sRGB,各分量 0..1,alpha 未预乘。 */
export type Rgba = [number, number, number, number];

const ColorExpr: z.ZodType<ColorExpr> = z.lazy(() =>
  z.union([
    z.string().min(1),
    z.strictObject({ light: ColorExpr, dark: ColorExpr }),
    z.strictObject({ mix: z.tuple([ColorExpr, ColorExpr]), amount: z.number().min(0).max(100), space: z.literal("srgb").optional() }),
  ]),
);

const px = z.number().nonnegative();
const Layers = z.array(z.string()).min(1);
const Shadows = z.array(Layers).length(8);
/** 依次是 `shadow-2-inset`、`shadow-3-inset`。 */
const InsetShadows = z.tuple([Layers, Layers]);
const FontStack = z.array(z.string().min(1)).min(1);
const Role = z.tuple([px, px]);
const TypeStep = z.strictObject({ display: Role, title: Role, subtitle: Role, body: Role, caption: Role, micro: Role });
const Size = z.strictObject({
  control: px,
  icon: px,
  "pad-control": px,
  "pad-row": px,
  gap: px,
  "segment-item": px,
  "segment-pad": px,
  "touch-field": px,
});
const Radius = z.strictObject({ item: px, control: px, container: px, focus: px, merged: px, key: px });
const Weight = z.strictObject({ wght: z.number().int(), opsz: z.number() });
/** `duration` 与 `exit` 单位是 ms。 */
const Spring = z.strictObject({
  duration: z.number().int().positive(),
  bounce: z.number().min(0).lt(1),
  exit: z.number().int().positive(),
});
const Bezier = z.tuple([z.number(), z.number(), z.number(), z.number()]);
/** 三档速度之外、参照专用的时长:贝塞尔曲线,或同 `spring` 定义的弹簧。`duration` 单位是 ms。 */
const Timing = z.union([
  z.strictObject({ duration: z.number().int().positive(), curve: Bezier }),
  z.strictObject({ duration: z.number().int().positive(), bounce: z.number().min(0).lt(1) }),
]);

const Tokens = z.strictObject({
  colors: z.record(z.string().regex(/^[a-z]+(-[a-z0-9]+)*$/), ColorExpr),
  overlay: z.strictObject({ light: z.string(), dark: z.string() }),
  shadows: z.strictObject({ light: Shadows, dark: Shadows }),
  shadowInset: z.strictObject({ light: InsetShadows, dark: InsetShadows }),
  font: z.strictObject({ sans: FontStack, mono: FontStack }),
  typeScale: z.strictObject({ default: TypeStep, compact: TypeStep }),
  size: z.strictObject({ default: Size, compact: Size }),
  radius: z.strictObject({ sharp: Radius, rounded: Radius, pill: Radius }),
  fontWeight: z.strictObject({ normal: Weight, semibold: Weight, bold: Weight }),
  z: z.strictObject({ sticky: z.number().int(), overlay: z.number().int(), modal: z.number().int(), popover: z.number().int(), tooltip: z.number().int() }),
  spring: z.strictObject({ fast: Spring, moderate: Spring, slow: Spring }),
  /** 退场的 `cubic-bezier()` 控制点。 */
  easeExit: Bezier,
  timings: z.record(z.string().regex(/^[a-z]+(-[a-z]+)*$/), Timing),
});
export type Tokens = z.infer<typeof Tokens>;
export type SpringToken = Pick<z.infer<typeof Spring>, "duration" | "bounce">;

export async function loadTokens(file = join(ROOT, "tokens/tokens.json")): Promise<Tokens> {
  const tokens = Tokens.safeParse(await Bun.file(file).json());
  if (!tokens.success) throw new Error(`tokens/tokens.json: ${z.prettifyError(tokens.error)}`);
  return tokens.data;
}

export function parseColor(text: string): Rgba | undefined {
  if (text === "transparent") return [0, 0, 0, 0];
  const hex = /^#([0-9A-Fa-f]{6})$/.exec(text)?.[1];
  if (hex) {
    const value = Number.parseInt(hex, 16);
    return [(value >> 16) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255, 1];
  }
  const rgb = /^rgb\((\d+) (\d+) (\d+) \/ ([\d.]+)\)$/.exec(text);
  return rgb ? [Number(rgb[1]) / 255, Number(rgb[2]) / 255, Number(rgb[3]) / 255, Number(rgb[4])] : undefined;
}

/** 把表达式在某个主题下算成具体颜色,结果与浏览器的 `light-dark()` 和 `color-mix(in oklab, …)` 一致。 */
export function resolveColor(colors: Tokens["colors"], expr: ColorExpr, theme: Theme): Rgba {
  if (typeof expr === "string") {
    const literal = parseColor(expr);
    if (literal) return literal;
    const target = colors[expr];
    if (target === undefined) throw new Error(`tokens/tokens.json: 未知的颜色 "${expr}"`);
    return resolveColor(colors, target, theme);
  }
  if ("mix" in expr) {
    const [first, second] = expr.mix;
    return mixColors(resolveColor(colors, first, theme), resolveColor(colors, second, theme), expr.amount / 100, expr.space ?? "oklab");
  }
  return resolveColor(colors, expr[theme], theme);
}

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const toSrgb = (c: number) => Math.min(1, Math.max(0, c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055));

function toOklab([red, green, blue]: Rgba): [number, number, number] {
  const r = toLinear(red);
  const g = toLinear(green);
  const b = toLinear(blue);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

/** 与 CSS 一样按预乘 alpha 插值,所以混 `transparent` 只改 alpha。 */
function mixColors(first: Rgba, second: Rgba, share: number, space: "oklab" | "srgb"): Rgba {
  const weightFirst = first[3] * share;
  const weightSecond = second[3] * (1 - share);
  const alpha = weightFirst + weightSecond;
  if (alpha === 0) return [0, 0, 0, 0];
  const from = space === "oklab" ? toOklab(first) : first;
  const to = space === "oklab" ? toOklab(second) : second;
  const mixed = [0, 1, 2].map((i) => (from[i]! * weightFirst + to[i]! * weightSecond) / alpha) as [number, number, number];
  if (space === "srgb") return [...mixed, alpha];
  const [L, a, b] = mixed;
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    toSrgb(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    toSrgb(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    toSrgb(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
    alpha,
  ];
}

/** 弹簧在 `duration` 时允许剩下的位移,与 `motion` 库一致。 */
const REST = 0.001;

export interface SpringPhysics {
  /** 无阻尼角频率,rad/s。 */
  omega: number;
  /** 阻尼比。 */
  zeta: number;
  /** 质量为 1 时的刚度与阻尼。 */
  stiffness: number;
  damping: number;
}

/**
 * `motion` 库 duration + bounce 形式的弹簧(findSpring):在 `duration` 时剩余位移降到 0.001 并直接到位。
 * 与 SwiftUI 的同名参数不是一回事,那边的 duration 是感知时长,到点时还没停稳。
 */
export function springPhysics({ duration, bounce }: SpringToken): SpringPhysics {
  const zeta = 1 - bounce;
  /** ω · duration */
  let phase: number;
  if (zeta < 1) {
    phase = -Math.log((REST * Math.sqrt(1 - zeta * zeta)) / zeta) / zeta;
  } else {
    // 临界阻尼没有闭式解:用牛顿法解 (1 + x)·e^-x = REST。
    phase = 5;
    for (let i = 0; i < 12; i++) phase += ((1 + phase) * Math.exp(-phase) - REST) / (phase * Math.exp(-phase));
  }
  const omega = phase / (duration / 1000);
  return { omega, zeta, stiffness: omega * omega, damping: 2 * zeta * omega };
}

/** 从静止出发、目标为 1 的弹簧在 `seconds` 时的位置。 */
export function springPosition({ omega, zeta }: SpringPhysics, seconds: number): number {
  const decay = Math.exp(-zeta * omega * seconds);
  if (zeta >= 1) return 1 - decay * (1 + omega * seconds);
  const damped = omega * Math.sqrt(1 - zeta * zeta);
  return 1 - decay * (Math.cos(damped * seconds) + ((zeta * omega) / damped) * Math.sin(damped * seconds));
}
