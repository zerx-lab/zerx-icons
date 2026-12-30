/**
 * 取色器用的纯函数:HSV 是唯一状态,各格式都从它派生。
 * OKLCH 与 sRGB 之间用 Björn Ottosson 的 OKLab 矩阵和 sRGB 传递函数,超出色域按通道裁剪。
 */

export type ColorFormat = "hex" | "rgb" | "hsl" | "oklch";

export interface HSVA {
  /** 0–360。 */
  h: number;
  /** 0–1。 */
  s: number;
  v: number;
  a: number;
}

export interface RGB {
  r: number;
  g: number;
  b: number;
}

export interface ParsedColor extends HSVA, RGB {
  hex: string;
  rgb: string;
  hsl: string;
  oklch: string;
}

export interface OKLCH {
  /** 0–1。 */
  l: number;
  c: number;
  h: number;
}

export const defaultColor = "#6B97FF";

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

/* ── HSV ↔ RGB ↔ HSL(RGB 为 0–1) ── */

export function hsvToRgb(h: number, s: number, v: number): RGB {
  const channel = (n: number) => {
    const k = (n + h / 60) % 6;
    return v - v * s * clamp(Math.min(k, 4 - k), 0, 1);
  };
  return { r: channel(5), g: channel(3), b: channel(1) };
}

function hueOf({ r, g, b }: RGB, max: number, delta: number): number {
  if (delta === 0) return 0;
  const sector = max === r ? ((g - b) / delta) % 6 : max === g ? (b - r) / delta + 2 : (r - g) / delta + 4;
  return (sector * 60 + 360) % 360;
}

/** 通道差小于它按灰色算:OKLCH 换算出的灰色三通道只差舍入误差,否则会算出随机色相。 */
const GRAY = 1e-5;

/** `keepHue`:灰、黑、白没有色相,沿用它。 */
export function rgbToHsv(rgb: RGB, keepHue = 0): { h: number; s: number; v: number } {
  const max = Math.max(rgb.r, rgb.g, rgb.b);
  const delta = max - Math.min(rgb.r, rgb.g, rgb.b);
  const s = delta < GRAY ? 0 : delta / max;
  return { h: s === 0 ? keepHue : hueOf(rgb, max, delta), s, v: max };
}

export function rgbToHsl(rgb: RGB, keepHue = 0): { h: number; s: number; l: number } {
  const max = Math.max(rgb.r, rgb.g, rgb.b);
  const min = Math.min(rgb.r, rgb.g, rgb.b);
  const delta = max - min;
  const l = (max + min) / 2;
  const s = delta < GRAY ? 0 : delta / (1 - Math.abs(2 * l - 1));
  return { h: delta < GRAY ? keepHue : hueOf(rgb, max, delta), s: clamp(s, 0, 1), l };
}

export function hslToRgb(h: number, s: number, l: number): RGB {
  const a = s * Math.min(l, 1 - l);
  const channel = (n: number) => {
    const k = (n + h / 30) % 12;
    return l - a * clamp(Math.min(k - 3, 9 - k), -1, 1);
  };
  return { r: channel(0), g: channel(8), b: channel(4) };
}

/* ── OKLCH ── */

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const fromLinear = (c: number) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);

export function rgbToOklch(rgb: RGB): OKLCH {
  const r = toLinear(rgb.r);
  const g = toLinear(rgb.g);
  const b = toLinear(rgb.b);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const c = Math.hypot(A, B);
  // 灰阶的 a、b 只剩舍入误差,不能算出一个随机色相。
  if (c < 1e-6) return { l: L, c: 0, h: 0 };
  return { l: L, c, h: ((Math.atan2(B, A) * 180) / Math.PI + 360) % 360 };
}

export function oklchToRgb({ l: L, c, h }: OKLCH): RGB {
  const angle = (h * Math.PI) / 180;
  const A = c * Math.cos(angle);
  const B = c * Math.sin(angle);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  const channel = (value: number) => clamp(fromLinear(clamp(value, 0, 1)), 0, 1);
  return {
    r: channel(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    g: channel(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    b: channel(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s),
  };
}

/* ── 解析 ── */

const HEX = /^#?([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const FUNCTION = /^(rgba?|hsla?|oklch)\(\s*([^()]*?)\s*\)$/i;
const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?(%|deg)?$/i;

/** 解析出的颜色:RGB 0–1;有色相的写法保留它,灰阶时不丢。 */
export interface ColorInput extends RGB {
  a: number;
  hue?: number;
}

/**
 * hex(3/4/6/8 位,`#` 可省)、`rgb(a)`、`hsl(a)`、`oklch`。命名色不解析,无法解析返回 `null`。
 */
export function parseColor(input: string): ColorInput | null {
  const text = input.trim();
  const hex = HEX.exec(text)?.[1];
  if (hex) {
    const full = hex.length <= 4 ? [...hex].map((char) => char + char).join("") : hex;
    const at = (index: number) => parseInt(full.slice(index, index + 2), 16) / 255;
    return { r: at(0), g: at(2), b: at(4), a: full.length === 8 ? at(6) : 1 };
  }
  const match = FUNCTION.exec(text);
  if (!match) return null;
  const name = (match[1] as string).toLowerCase();
  const tokens = (match[2] as string).split(/[\s,/]+/).filter(Boolean);
  if ((tokens.length !== 3 && tokens.length !== 4) || !tokens.every((token) => NUMBER.test(token))) return null;
  const value = (index: number) => parseFloat(tokens[index] as string);
  const percent = (index: number) => (tokens[index] as string).endsWith("%");
  const unit = (index: number) => clamp(percent(index) ? value(index) / 100 : value(index), 0, 1);
  const a = tokens.length === 4 ? unit(3) : 1;
  if (name.startsWith("rgb")) {
    const channel = (index: number) => clamp(percent(index) ? value(index) / 100 : value(index) / 255, 0, 1);
    return { r: channel(0), g: channel(1), b: channel(2), a };
  }
  const wrap = (degrees: number) => ((degrees % 360) + 360) % 360;
  if (name.startsWith("hsl")) {
    const hue = wrap(value(0));
    return { ...hslToRgb(hue, unit(1), unit(2)), a, hue };
  }
  const c = percent(1) ? (value(1) / 100) * 0.4 : Math.max(0, value(1));
  return { ...oklchToRgb({ l: unit(0), c, h: wrap(value(2)) }), a };
}

/** 解析成 HSVA。灰阶沿用 `keepHue`;`hsl()` 自带色相时用它。 */
export function toHsva(color: ColorInput, keepHue = 0): HSVA {
  const hsv = rgbToHsv(color, color.hue ?? keepHue);
  return { ...hsv, a: color.a };
}

export function parseHsva(input: string | null | undefined, keepHue = 0): HSVA | null {
  const color = input ? parseColor(input) : null;
  return color && toHsva(color, keepHue);
}

/* ── 输出 ── */

export function rgb255(color: HSVA): RGB {
  const { r, g, b } = hsvToRgb(color.h, color.s, color.v);
  return { r: Math.round(r * 255), g: Math.round(g * 255), b: Math.round(b * 255) };
}

const hex2 = (value: number) => value.toString(16).padStart(2, "0");
const alphaText = (a: number) => String(Number(a.toFixed(3)));

export function formatHex(color: HSVA, withAlpha = color.a < 1): string {
  const { r, g, b } = rgb255(color);
  return `#${hex2(r)}${hex2(g)}${hex2(b)}${withAlpha ? hex2(Math.round(color.a * 255)) : ""}`;
}

export function formatRgb(color: HSVA): string {
  const { r, g, b } = rgb255(color);
  return color.a < 1 ? `rgba(${r}, ${g}, ${b}, ${alphaText(color.a)})` : `rgb(${r}, ${g}, ${b})`;
}

/** 从取整后的 RGB 出发,HEX、RGB、HSL 描述的是同一个颜色。 */
export function hslOf(color: HSVA): { h: number; s: number; l: number } {
  const { r, g, b } = rgb255(color);
  const hsl = rgbToHsl({ r: r / 255, g: g / 255, b: b / 255 }, color.h);
  return { h: Math.round(hsl.h), s: Math.round(hsl.s * 100), l: Math.round(hsl.l * 100) };
}

export function formatHsl(color: HSVA): string {
  const { h, s, l } = hslOf(color);
  return color.a < 1 ? `hsla(${h}, ${s}%, ${l}%, ${alphaText(color.a)})` : `hsl(${h}, ${s}%, ${l}%)`;
}

/** `stickyHue`:OKLCH 字段编辑过的色相,显示沿用它,不随取整漂移。 */
export function oklchOf(color: HSVA, stickyHue?: number): OKLCH {
  const { r, g, b } = rgb255(color);
  const value = rgbToOklch({ r: r / 255, g: g / 255, b: b / 255 });
  return { ...value, h: stickyHue ?? value.h };
}

export function formatOklch(color: HSVA, stickyHue?: number): string {
  const { l, c, h } = oklchOf(color, stickyHue);
  const body = `${(l * 100).toFixed(1)}% ${c.toFixed(3)} ${h.toFixed(1)}`;
  return color.a < 1 ? `oklch(${body} / ${alphaText(color.a)})` : `oklch(${body})`;
}

export function formatColor(color: HSVA, format: ColorFormat, stickyHue?: number): string {
  if (format === "rgb") return formatRgb(color);
  if (format === "hsl") return formatHsl(color);
  if (format === "oklch") return formatOklch(color, stickyHue);
  return formatHex(color);
}

export function parsedColor(color: HSVA, stickyHue?: number): ParsedColor {
  return {
    ...color,
    ...rgb255(color),
    hex: formatHex(color),
    rgb: formatRgb(color),
    hsl: formatHsl(color),
    oklch: formatOklch(color, stickyHue),
  };
}

/* ── 通道编辑 ── */

export type ColorChannel = "r" | "g" | "b" | "hslH" | "hslS" | "hslL" | "okL" | "okC" | "okH" | "a";

export interface ChannelSpec {
  channel: ColorChannel;
  /** 可访问名称与提示。 */
  label: string;
  min: number;
  max: number;
  step: number;
  big: number;
  /** 超出范围时回绕(色相)。 */
  wrap?: boolean;
  decimals?: number;
}

const spec = (channel: ColorChannel, label: string, max: number, extra: Partial<ChannelSpec> = {}): ChannelSpec => ({
  channel,
  label,
  min: 0,
  max,
  step: 1,
  big: 10,
  ...extra,
});

const ALPHA = spec("a", "Alpha", 100);

/** HEX 的第一个字段是文本,这里只列数值字段。 */
export const colorChannels: Record<ColorFormat, readonly ChannelSpec[]> = {
  hex: [ALPHA],
  rgb: [spec("r", "Red", 255), spec("g", "Green", 255), spec("b", "Blue", 255), ALPHA],
  hsl: [spec("hslH", "Hue", 360, { wrap: true }), spec("hslS", "Saturation", 100), spec("hslL", "Lightness", 100), ALPHA],
  oklch: [
    spec("okL", "Lightness", 100),
    spec("okC", "Chroma", 0.4, { step: 0.01, big: 0.1, decimals: 2 }),
    spec("okH", "Hue", 360, { wrap: true }),
    ALPHA,
  ],
};

export function channelValue(color: HSVA, channel: ColorChannel, stickyHue?: number): number {
  switch (channel) {
    case "a":
      return Math.round(color.a * 100);
    case "r":
    case "g":
    case "b":
      return rgb255(color)[channel];
    case "hslH":
      // 刚键入的 360 保持 360。
      return color.h === 360 ? 360 : hslOf(color).h;
    case "hslS":
      return hslOf(color).s;
    case "hslL":
      return hslOf(color).l;
    case "okL":
      return Math.round(oklchOf(color).l * 100);
    case "okC":
      return Number(oklchOf(color).c.toFixed(2));
    case "okH":
      return Math.round(oklchOf(color, stickyHue).h);
  }
}

export function channelText(value: number, spec: ChannelSpec): string {
  return spec.decimals ? value.toFixed(spec.decimals) : String(value);
}

/** 色相回绕:361→1、−1→359、恰好 360 保持 360;其余夹在范围内。 */
export function limitChannel(value: number, spec: ChannelSpec): number {
  const factor = 10 ** (spec.decimals ?? 0);
  const rounded = Math.round(value * factor) / factor;
  if (spec.wrap && (rounded > spec.max || rounded < spec.min)) return ((rounded % 360) + 360) % 360;
  return clamp(rounded, spec.min, spec.max);
}

export interface ColorState {
  color: HSVA;
  /** OKLCH 色相黏性。 */
  okHue: number | undefined;
}

/**
 * 改一个通道:从当前取整后的 RGB 出发,在该通道所在的空间里改,转回 HSV。
 * 结果是灰色时保留原色相。
 */
export function setChannel({ color, okHue }: ColorState, spec: ChannelSpec, next: number): ColorState {
  const value = limitChannel(next, spec);
  const { channel } = spec;
  if (channel === "a") return { color: { ...color, a: value / 100 }, okHue };
  if (channel === "r" || channel === "g" || channel === "b") {
    const current = rgb255(color);
    current[channel] = value;
    const hsv = rgbToHsv({ r: current.r / 255, g: current.g / 255, b: current.b / 255 }, color.h);
    return { color: { ...hsv, a: color.a }, okHue: undefined };
  }
  if (channel === "hslH" || channel === "hslS" || channel === "hslL") {
    // 从取整后的 RGB 出发但不再取整 HSL,否则改一个通道另外两个也跟着跳。
    const rgb = rgb255(color);
    const hsl = rgbToHsl({ r: rgb.r / 255, g: rgb.g / 255, b: rgb.b / 255 }, color.h);
    if (channel === "hslH") hsl.h = value;
    else hsl[channel === "hslS" ? "s" : "l"] = value / 100;
    const hsv = rgbToHsv(hslToRgb(hsl.h, hsl.s, hsl.l), hsl.h);
    // 键入的色相就是当前色相,即使结果是灰色。
    if (channel === "hslH") hsv.h = value;
    return { color: { ...hsv, a: color.a }, okHue: channel === "hslH" ? undefined : okHue };
  }
  const oklch = oklchOf(color, okHue);
  if (channel === "okL") oklch.l = value / 100;
  else if (channel === "okC") oklch.c = value;
  else oklch.h = value;
  const hsv = rgbToHsv(oklchToRgb(oklch), color.h);
  return { color: { ...hsv, a: color.a }, okHue: oklch.h };
}

/** 比较两个颜色是否同一个:归一成带 alpha 的小写 hex。 */
export function normalizeColor(input: string): string | null {
  const color = parseHsva(input);
  return color && formatHex(color, true);
}
