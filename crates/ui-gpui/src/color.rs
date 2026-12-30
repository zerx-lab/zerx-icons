//! 取色器用的纯函数:HSV 是唯一状态,各格式都从它派生。
//! OKLCH 与 sRGB 之间用 Björn Ottosson 的 OKLab 矩阵和 sRGB 传递函数,超出色域按通道裁剪。
//! 与 `packages/ui-core/src/components/color.ts` 一一对应。

/// 显示格式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Oklch,
}

impl ColorFormat {
    pub const ALL: [Self; 4] = [Self::Hex, Self::Rgb, Self::Hsl, Self::Oklch];

    /// 格式菜单与触发器上的名字。
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Oklch => "OKLCH",
        }
    }
}

/// `h` 0–360,`s`、`v`、`a` 0–1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsva {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}

/// 通道 0–1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// `l` 0–1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

/// 解析出的颜色:RGB 0–1;有色相的写法保留它,灰阶时不丢。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorInput {
    pub rgb: Rgb,
    pub a: f64,
    pub hue: Option<f64>,
}

/// 回调给出的颜色:HSVA、0–255 的 RGB 与四种写法。
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedColor {
    pub hsva: Hsva,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
}

/// 通道差小于它按灰色算:OKLCH 换算出的灰色三通道只差舍入误差,否则会算出随机色相。
const GRAY: f64 = 1e-5;

pub fn hsv_to_rgb(h: f64, s: f64, v: f64) -> Rgb {
    let channel = |n: f64| {
        let k = (n + h / 60.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    Rgb {
        r: channel(5.0),
        g: channel(3.0),
        b: channel(1.0),
    }
}

fn hue_of(rgb: Rgb, max: f64, delta: f64) -> f64 {
    if delta == 0.0 {
        return 0.0;
    }
    let sector = if max == rgb.r {
        ((rgb.g - rgb.b) / delta) % 6.0
    } else if max == rgb.g {
        (rgb.b - rgb.r) / delta + 2.0
    } else {
        (rgb.r - rgb.g) / delta + 4.0
    };
    (sector * 60.0 + 360.0) % 360.0
}

/// `keep_hue`:灰、黑、白没有色相,沿用它。返回 `(h, s, v)`。
pub fn rgb_to_hsv(rgb: Rgb, keep_hue: f64) -> (f64, f64, f64) {
    let max = rgb.r.max(rgb.g).max(rgb.b);
    let delta = max - rgb.r.min(rgb.g).min(rgb.b);
    let s = if delta < GRAY { 0.0 } else { delta / max };
    let h = if s == 0.0 {
        keep_hue
    } else {
        hue_of(rgb, max, delta)
    };
    (h, s, max)
}

/// 返回 `(h, s, l)`,`s`、`l` 0–1。
pub fn rgb_to_hsl(rgb: Rgb, keep_hue: f64) -> (f64, f64, f64) {
    let max = rgb.r.max(rgb.g).max(rgb.b);
    let min = rgb.r.min(rgb.g).min(rgb.b);
    let delta = max - min;
    let l = (max + min) / 2.0;
    let s = if delta < GRAY {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };
    let h = if delta < GRAY {
        keep_hue
    } else {
        hue_of(rgb, max, delta)
    };
    (h, s.clamp(0.0, 1.0), l)
}

pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> Rgb {
    let a = s * l.min(1.0 - l);
    let channel = |n: f64| {
        let k = (n + h / 30.0) % 12.0;
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Rgb {
        r: channel(0.0),
        g: channel(8.0),
        b: channel(4.0),
    }
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

#[allow(clippy::excessive_precision)]
pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let (r, g, b) = (to_linear(rgb.r), to_linear(rgb.g), to_linear(rgb.b));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let lightness = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
    let b = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
    let c = a.hypot(b);
    // 灰阶的 a、b 只剩舍入误差,不能算出一个随机色相。
    if c < 1e-6 {
        return Oklch {
            l: lightness,
            c: 0.0,
            h: 0.0,
        };
    }
    Oklch {
        l: lightness,
        c,
        h: (b.atan2(a).to_degrees() + 360.0) % 360.0,
    }
}

#[allow(clippy::excessive_precision)]
pub fn oklch_to_rgb(color: Oklch) -> Rgb {
    let angle = color.h.to_radians();
    let a = color.c * angle.cos();
    let b = color.c * angle.sin();
    let l = (color.l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (color.l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (color.l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    let channel = |value: f64| from_linear(value.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    Rgb {
        r: channel(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        g: channel(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        b: channel(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s),
    }
}

/* ── 解析 ── */

fn parse_hex(text: &str) -> Option<ColorInput> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if !matches!(hex.len(), 3 | 4 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let short = hex.len() <= 4;
    let at = |index: usize| -> f64 {
        let value = if short {
            u8::from_str_radix(&hex[index..=index], 16).unwrap_or(0) * 17
        } else {
            u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap_or(0)
        };
        f64::from(value) / 255.0
    };
    let alpha = hex.len() == 4 || hex.len() == 8;
    Some(ColorInput {
        rgb: Rgb {
            r: at(0),
            g: at(1),
            b: at(2),
        },
        a: if alpha { at(3) } else { 1.0 },
        hue: None,
    })
}

/// `[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?(%|deg)?`,返回数值与是否带 `%`。
fn parse_number(token: &str) -> Option<(f64, bool)> {
    let (body, percent) = if let Some(body) = token.strip_suffix('%') {
        (body, true)
    } else if token.len() >= 3 && token.is_char_boundary(token.len() - 3) {
        let (head, tail) = token.split_at(token.len() - 3);
        if tail.eq_ignore_ascii_case("deg") {
            (head, false)
        } else {
            (token, false)
        }
    } else {
        (token, false)
    };
    // 挡掉 `inf`、`nan` 这类 `f64` 能解析的写法。
    let numeric = body
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'));
    let value = body.parse::<f64>().ok().filter(|_| numeric)?;
    Some((value, percent))
}

fn wrap_degrees(degrees: f64) -> f64 {
    degrees.rem_euclid(360.0)
}

/// hex(3/4/6/8 位,`#` 可省)、`rgb(a)`、`hsl(a)`、`oklch`。命名色不解析,无法解析返回 `None`。
pub fn parse_color(input: &str) -> Option<ColorInput> {
    let text = input.trim();
    if let Some(color) = parse_hex(text) {
        return Some(color);
    }
    let (name, rest) = text.split_once('(')?;
    let body = rest.strip_suffix(')')?;
    if body.contains(['(', ')']) {
        return None;
    }
    let is = |other: &str| name.eq_ignore_ascii_case(other);
    let (rgb, hsl) = (is("rgb") || is("rgba"), is("hsl") || is("hsla"));
    if !rgb && !hsl && !is("oklch") {
        return None;
    }
    let mut tokens = [(0.0, false); 4];
    let mut count = 0;
    for token in body
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|t| !t.is_empty())
    {
        *tokens.get_mut(count)? = parse_number(token)?;
        count += 1;
    }
    if count < 3 {
        return None;
    }
    let unit = |(value, percent): (f64, bool)| {
        if percent { value / 100.0 } else { value }.clamp(0.0, 1.0)
    };
    let a = if count == 4 { unit(tokens[3]) } else { 1.0 };
    if rgb {
        let channel = |(value, percent): (f64, bool)| {
            (value / if percent { 100.0 } else { 255.0 }).clamp(0.0, 1.0)
        };
        return Some(ColorInput {
            rgb: Rgb {
                r: channel(tokens[0]),
                g: channel(tokens[1]),
                b: channel(tokens[2]),
            },
            a,
            hue: None,
        });
    }
    if hsl {
        let hue = wrap_degrees(tokens[0].0);
        return Some(ColorInput {
            rgb: hsl_to_rgb(hue, unit(tokens[1]), unit(tokens[2])),
            a,
            hue: Some(hue),
        });
    }
    let c = if tokens[1].1 {
        tokens[1].0 / 100.0 * 0.4
    } else {
        tokens[1].0.max(0.0)
    };
    Some(ColorInput {
        rgb: oklch_to_rgb(Oklch {
            l: unit(tokens[0]),
            c,
            h: wrap_degrees(tokens[2].0),
        }),
        a,
        hue: None,
    })
}

/// 解析成 HSVA。灰阶沿用 `keep_hue`;`hsl()` 自带色相时用它。
pub fn to_hsva(color: ColorInput, keep_hue: f64) -> Hsva {
    let (h, s, v) = rgb_to_hsv(color.rgb, color.hue.unwrap_or(keep_hue));
    Hsva { h, s, v, a: color.a }
}

pub fn parse_hsva(input: &str, keep_hue: f64) -> Option<Hsva> {
    parse_color(input).map(|color| to_hsva(color, keep_hue))
}

/* ── 输出 ── */

/// 取整到 0–255 的 RGB。
pub fn rgb255(color: Hsva) -> (u8, u8, u8) {
    let rgb = hsv_to_rgb(color.h, color.s, color.v);
    let byte = |c: f64| (c * 255.0).round() as u8;
    (byte(rgb.r), byte(rgb.g), byte(rgb.b))
}

fn rounded_rgb(color: Hsva) -> Rgb {
    let (r, g, b) = rgb255(color);
    Rgb {
        r: f64::from(r) / 255.0,
        g: f64::from(g) / 255.0,
        b: f64::from(b) / 255.0,
    }
}

fn alpha_text(a: f64) -> String {
    let text = format!("{a:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn format_hex(color: Hsva, with_alpha: bool) -> String {
    let (r, g, b) = rgb255(color);
    if with_alpha {
        format!("#{r:02x}{g:02x}{b:02x}{:02x}", (color.a * 255.0).round() as u8)
    } else {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

pub fn format_rgb(color: Hsva) -> String {
    let (r, g, b) = rgb255(color);
    if color.a < 1.0 {
        format!("rgba({r}, {g}, {b}, {})", alpha_text(color.a))
    } else {
        format!("rgb({r}, {g}, {b})")
    }
}

/// 从取整后的 RGB 出发,HEX、RGB、HSL 描述的是同一个颜色。返回整数度与百分比。
pub fn hsl_of(color: Hsva) -> (f64, f64, f64) {
    let (h, s, l) = rgb_to_hsl(rounded_rgb(color), color.h);
    (h.round(), (s * 100.0).round(), (l * 100.0).round())
}

pub fn format_hsl(color: Hsva) -> String {
    let (h, s, l) = hsl_of(color);
    if color.a < 1.0 {
        format!("hsla({h}, {s}%, {l}%, {})", alpha_text(color.a))
    } else {
        format!("hsl({h}, {s}%, {l}%)")
    }
}

/// `sticky_hue`:OKLCH 字段编辑过的色相,显示沿用它,不随取整漂移。
pub fn oklch_of(color: Hsva, sticky_hue: Option<f64>) -> Oklch {
    let value = rgb_to_oklch(rounded_rgb(color));
    Oklch {
        h: sticky_hue.unwrap_or(value.h),
        ..value
    }
}

pub fn format_oklch(color: Hsva, sticky_hue: Option<f64>) -> String {
    let Oklch { l, c, h } = oklch_of(color, sticky_hue);
    let body = format!("{:.1}% {c:.3} {h:.1}", l * 100.0);
    if color.a < 1.0 {
        format!("oklch({body} / {})", alpha_text(color.a))
    } else {
        format!("oklch({body})")
    }
}

pub fn format_color(color: Hsva, format: ColorFormat, sticky_hue: Option<f64>) -> String {
    match format {
        ColorFormat::Hex => format_hex(color, color.a < 1.0),
        ColorFormat::Rgb => format_rgb(color),
        ColorFormat::Hsl => format_hsl(color),
        ColorFormat::Oklch => format_oklch(color, sticky_hue),
    }
}

pub fn parsed_color(color: Hsva, sticky_hue: Option<f64>) -> ParsedColor {
    let (r, g, b) = rgb255(color);
    ParsedColor {
        hsva: color,
        r,
        g,
        b,
        hex: format_hex(color, color.a < 1.0),
        rgb: format_rgb(color),
        hsl: format_hsl(color),
        oklch: format_oklch(color, sticky_hue),
    }
}

/// 比较两个颜色是否同一个:归一成带 alpha 的小写 hex。
pub fn normalize_color(input: &str) -> Option<String> {
    parse_hsva(input, 0.0).map(|color| format_hex(color, true))
}

/* ── 通道编辑 ── */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorChannel {
    R,
    G,
    B,
    HslH,
    HslS,
    HslL,
    OkL,
    OkC,
    OkH,
    A,
}

/// 一个数值字段的范围与步长。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelSpec {
    pub channel: ColorChannel,
    /// 可访问名称与提示。
    pub label: &'static str,
    pub max: f64,
    pub step: f64,
    pub big: f64,
    /// 超出范围时回绕(色相)。
    pub wrap: bool,
    pub decimals: u8,
}

const fn spec(channel: ColorChannel, label: &'static str, max: f64) -> ChannelSpec {
    ChannelSpec {
        channel,
        label,
        max,
        step: 1.0,
        big: 10.0,
        wrap: false,
        decimals: 0,
    }
}

const fn hue(channel: ColorChannel) -> ChannelSpec {
    ChannelSpec {
        wrap: true,
        ..spec(channel, "Hue", 360.0)
    }
}

const ALPHA: ChannelSpec = spec(ColorChannel::A, "Alpha", 100.0);
const RGB_CHANNELS: &[ChannelSpec] = &[
    spec(ColorChannel::R, "Red", 255.0),
    spec(ColorChannel::G, "Green", 255.0),
    spec(ColorChannel::B, "Blue", 255.0),
    ALPHA,
];
const HSL_CHANNELS: &[ChannelSpec] = &[
    hue(ColorChannel::HslH),
    spec(ColorChannel::HslS, "Saturation", 100.0),
    spec(ColorChannel::HslL, "Lightness", 100.0),
    ALPHA,
];
const OKLCH_CHANNELS: &[ChannelSpec] = &[
    spec(ColorChannel::OkL, "Lightness", 100.0),
    ChannelSpec {
        step: 0.01,
        big: 0.1,
        decimals: 2,
        ..spec(ColorChannel::OkC, "Chroma", 0.4)
    },
    hue(ColorChannel::OkH),
    ALPHA,
];

/// 一种格式下的数值字段。HEX 的第一个字段是文本,这里只列数值字段。
pub const fn color_channels(format: ColorFormat) -> &'static [ChannelSpec] {
    match format {
        ColorFormat::Hex => &[ALPHA],
        ColorFormat::Rgb => RGB_CHANNELS,
        ColorFormat::Hsl => HSL_CHANNELS,
        ColorFormat::Oklch => OKLCH_CHANNELS,
    }
}

pub fn channel_value(color: Hsva, channel: ColorChannel, sticky_hue: Option<f64>) -> f64 {
    match channel {
        ColorChannel::A => (color.a * 100.0).round(),
        ColorChannel::R => f64::from(rgb255(color).0),
        ColorChannel::G => f64::from(rgb255(color).1),
        ColorChannel::B => f64::from(rgb255(color).2),
        // 刚键入的 360 保持 360。
        ColorChannel::HslH if color.h == 360.0 => 360.0,
        ColorChannel::HslH => hsl_of(color).0,
        ColorChannel::HslS => hsl_of(color).1,
        ColorChannel::HslL => hsl_of(color).2,
        ColorChannel::OkL => (oklch_of(color, None).l * 100.0).round(),
        ColorChannel::OkC => (oklch_of(color, None).c * 100.0).round() / 100.0,
        ColorChannel::OkH => oklch_of(color, sticky_hue).h.round(),
    }
}

pub fn channel_text(value: f64, spec: &ChannelSpec) -> String {
    if spec.decimals == 0 {
        format!("{value}")
    } else {
        format!("{value:.*}", usize::from(spec.decimals))
    }
}

/// 色相回绕:361→1、−1→359、恰好 360 保持 360;其余夹在范围内。
pub fn limit_channel(value: f64, spec: &ChannelSpec) -> f64 {
    let factor = 10f64.powi(i32::from(spec.decimals));
    let rounded = (value * factor).round() / factor;
    if spec.wrap && (rounded > spec.max || rounded < 0.0) {
        return wrap_degrees(rounded);
    }
    rounded.clamp(0.0, spec.max)
}

/// 颜色加上 OKLCH 色相黏性。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorState {
    pub color: Hsva,
    pub ok_hue: Option<f64>,
}

/// 改一个通道:从当前取整后的 RGB 出发,在该通道所在的空间里改,转回 HSV。结果是灰色时保留原色相。
pub fn set_channel(state: ColorState, spec: &ChannelSpec, next: f64) -> ColorState {
    let ColorState { color, ok_hue } = state;
    let value = limit_channel(next, spec);
    let with = |(h, s, v): (f64, f64, f64), ok_hue| ColorState {
        color: Hsva { h, s, v, a: color.a },
        ok_hue,
    };
    match spec.channel {
        ColorChannel::A => ColorState {
            color: Hsva {
                a: value / 100.0,
                ..color
            },
            ok_hue,
        },
        ColorChannel::R | ColorChannel::G | ColorChannel::B => {
            let mut rgb = rounded_rgb(color);
            match spec.channel {
                ColorChannel::R => rgb.r = value / 255.0,
                ColorChannel::G => rgb.g = value / 255.0,
                _ => rgb.b = value / 255.0,
            }
            with(rgb_to_hsv(rgb, color.h), None)
        }
        ColorChannel::HslH | ColorChannel::HslS | ColorChannel::HslL => {
            // 从取整后的 RGB 出发但不再取整 HSL,否则改一个通道另外两个也跟着跳。
            let (mut h, mut s, mut l) = rgb_to_hsl(rounded_rgb(color), color.h);
            match spec.channel {
                ColorChannel::HslH => h = value,
                ColorChannel::HslS => s = value / 100.0,
                _ => l = value / 100.0,
            }
            let (mut hue, sat, val) = rgb_to_hsv(hsl_to_rgb(h, s, l), h);
            // 键入的色相就是当前色相,即使结果是灰色。
            let edits_hue = spec.channel == ColorChannel::HslH;
            if edits_hue {
                hue = value;
            }
            with((hue, sat, val), ok_hue.filter(|_| !edits_hue))
        }
        ColorChannel::OkL | ColorChannel::OkC | ColorChannel::OkH => {
            let mut oklch = oklch_of(color, ok_hue);
            match spec.channel {
                ColorChannel::OkL => oklch.l = value / 100.0,
                ColorChannel::OkC => oklch.c = value,
                _ => oklch.h = value,
            }
            with(rgb_to_hsv(oklch_to_rgb(oklch), color.h), Some(oklch.h))
        }
    }
}
