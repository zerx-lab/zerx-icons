//! 取色器用的纯函数,移植自 `packages/ui-core/src/components/color.ts` 和
//! `color-picker.ts` 的状态部分:HSV 是唯一状态,各格式都从它派生。OKLCH 与 sRGB 之间用
//! Björn Ottosson 的 OKLab 矩阵和 sRGB 传递函数,超出色域按通道裁剪。

use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::Color;
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Oklch,
}

impl ColorFormat {
    pub const ALL: [ColorFormat; 4] = [Self::Hex, Self::Rgb, Self::Hsl, Self::Oklch];

    pub fn name(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Oklch => "OKLCH",
        }
    }
}

/// `h` 0–360,其余 0–1。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsva {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}

/// 0–1。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// `l` 0–1。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

pub const DEFAULT_COLOR: &str = "#6B97FF";

/// JS 的 `Math.round`:正好一半时向正无穷。
fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}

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

fn hue_of(Rgb { r, g, b }: Rgb, max: f64, delta: f64) -> f64 {
    if delta == 0.0 {
        return 0.0;
    }
    let sector = if max == r {
        ((g - b) / delta) % 6.0
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    (sector * 60.0 + 360.0) % 360.0
}

/// 通道差小于它按灰色算:OKLCH 换算出的灰色三通道只差舍入误差,否则会算出随机色相。
const GRAY: f64 = 1e-5;

/// `(h, s, v)`。`keep_hue`:灰、黑、白没有色相,沿用它。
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

/// `(h, s, l)`。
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

/* ── OKLCH ── */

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

pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let (r, g, b) = (to_linear(rgb.r), to_linear(rgb.g), to_linear(rgb.b));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let lightness = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
    let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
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

pub fn oklch_to_rgb(Oklch { l: lightness, c, h }: Oklch) -> Rgb {
    let (sin, cos) = h.to_radians().sin_cos();
    let (a, b) = (c * cos, c * sin);
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    let channel = |value: f64| from_linear(value.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    Rgb {
        r: channel(4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s),
        g: channel(-1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s),
        b: channel(-0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s),
    }
}

/* ── 解析 ── */

/// 解析出的颜色;有色相的写法保留它,灰阶时不丢。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorInput {
    pub rgb: Rgb,
    pub a: f64,
    pub hue: Option<f64>,
}

fn parse_hex(text: &str) -> Option<ColorInput> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    if !matches!(digits.len(), 3 | 4 | 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    let short = digits.len() <= 4;
    let count = if short { digits.len() } else { digits.len() / 2 };
    let width = if short { 4 } else { 8 };
    let channel = |index: usize| {
        let byte = (value >> (width * (count - 1 - index) as u32)) & if short { 0xF } else { 0xFF };
        f64::from(if short { byte * 17 } else { byte }) / 255.0
    };
    Some(ColorInput {
        rgb: Rgb {
            r: channel(0),
            g: channel(1),
            b: channel(2),
        },
        a: if count == 4 { channel(3) } else { 1.0 },
        hue: None,
    })
}

/// `[+-]?数字(e±n)?(%|deg)?`,返回值和是否带 `%`。
fn number(token: &str) -> Option<(f64, bool)> {
    let lower = token.to_ascii_lowercase();
    let (body, percent) = match lower.strip_suffix('%') {
        Some(body) => (body, true),
        None => (lower.strip_suffix("deg").unwrap_or(&lower), false),
    };
    let digits = body.strip_prefix(['+', '-']).unwrap_or(body);
    (digits.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        && body.bytes().all(|b| b.is_ascii_digit() || b"+-.e".contains(&b)))
    .then(|| body.parse::<f64>().ok())
    .flatten()
    .map(|value| (value, percent))
}

/// hex(3/4/6/8 位,`#` 可省)、`rgb(a)`、`hsl(a)`、`oklch`。命名色不解析。
pub fn parse_color(input: &str) -> Option<ColorInput> {
    let text = input.trim();
    if let Some(hex) = parse_hex(text) {
        return Some(hex);
    }
    let (name, rest) = text.split_once('(')?;
    let body = rest.strip_suffix(')')?;
    if body.contains(['(', ')']) {
        return None;
    }
    let tokens = body
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|token| !token.is_empty())
        .map(number)
        .collect::<Option<Vec<_>>>()?;
    if !matches!(tokens.len(), 3 | 4) {
        return None;
    }
    let value = |index: usize| tokens[index].0;
    let percent = |index: usize| tokens[index].1;
    let unit = |index: usize| {
        if percent(index) {
            value(index) / 100.0
        } else {
            value(index)
        }
        .clamp(0.0, 1.0)
    };
    let a = if tokens.len() == 4 { unit(3) } else { 1.0 };
    let wrap = |degrees: f64| degrees.rem_euclid(360.0);
    match name.to_ascii_lowercase().as_str() {
        "rgb" | "rgba" => {
            let channel = |index: usize| {
                (value(index) / if percent(index) { 100.0 } else { 255.0 }).clamp(0.0, 1.0)
            };
            Some(ColorInput {
                rgb: Rgb {
                    r: channel(0),
                    g: channel(1),
                    b: channel(2),
                },
                a,
                hue: None,
            })
        }
        "hsl" | "hsla" => {
            let hue = wrap(value(0));
            Some(ColorInput {
                rgb: hsl_to_rgb(hue, unit(1), unit(2)),
                a,
                hue: Some(hue),
            })
        }
        "oklch" => {
            let c = if percent(1) {
                value(1) / 100.0 * 0.4
            } else {
                value(1).max(0.0)
            };
            Some(ColorInput {
                rgb: oklch_to_rgb(Oklch {
                    l: unit(0),
                    c,
                    h: wrap(value(2)),
                }),
                a,
                hue: None,
            })
        }
        _ => None,
    }
}

/// 解析成 HSVA。灰阶沿用 `keep_hue`;`hsl()` 自带色相时用它。
pub fn to_hsva(color: ColorInput, keep_hue: f64) -> Hsva {
    let (h, s, v) = rgb_to_hsv(color.rgb, color.hue.unwrap_or(keep_hue));
    Hsva {
        h,
        s,
        v,
        a: color.a,
    }
}

pub fn parse_hsva(input: &str, keep_hue: f64) -> Option<Hsva> {
    parse_color(input).map(|color| to_hsva(color, keep_hue))
}

/* ── 输出 ── */

pub fn rgb255(color: Hsva) -> [u8; 3] {
    let rgb = hsv_to_rgb(color.h, color.s, color.v);
    [rgb.r, rgb.g, rgb.b].map(|c| round(c * 255.0).clamp(0.0, 255.0) as u8)
}

fn rgb_of([r, g, b]: [u8; 3]) -> Rgb {
    Rgb {
        r: f64::from(r) / 255.0,
        g: f64::from(g) / 255.0,
        b: f64::from(b) / 255.0,
    }
}

/// 三位小数、去掉多余的 0。
fn alpha_text(a: f64) -> String {
    let text = format!("{a:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn format_hex(color: Hsva, with_alpha: bool) -> String {
    let [r, g, b] = rgb255(color);
    let mut text = format!("#{r:02x}{g:02x}{b:02x}");
    if with_alpha {
        let a = round(color.a * 255.0).clamp(0.0, 255.0) as u8;
        text.push_str(&format!("{a:02x}"));
    }
    text
}

pub fn format_rgb(color: Hsva) -> String {
    let [r, g, b] = rgb255(color);
    if color.a < 1.0 {
        format!("rgba({r}, {g}, {b}, {})", alpha_text(color.a))
    } else {
        format!("rgb({r}, {g}, {b})")
    }
}

/// 从取整后的 RGB 出发,HEX、RGB、HSL 描述的是同一个颜色。取整后的 `(h, s%, l%)`。
pub fn hsl_of(color: Hsva) -> (f64, f64, f64) {
    let (h, s, l) = rgb_to_hsl(rgb_of(rgb255(color)), color.h);
    (round(h), round(s * 100.0), round(l * 100.0))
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
    let value = rgb_to_oklch(rgb_of(rgb255(color)));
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
        ColorFormat::Rgb => format_rgb(color),
        ColorFormat::Hsl => format_hsl(color),
        ColorFormat::Oklch => format_oklch(color, sticky_hue),
        ColorFormat::Hex => format_hex(color, color.a < 1.0),
    }
}

/// 触发器和 HEX 字段里不带 `#` 的大写写法。
pub fn hex_text(color: Hsva) -> String {
    format_hex(color, color.a < 1.0)[1..].to_ascii_uppercase()
}

/* ── 通道编辑 ── */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelSpec {
    pub channel: Channel,
    /// 可访问名称与提示。
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub big: f64,
    /// 超出范围时回绕(色相)。
    pub wrap: bool,
    pub decimals: u8,
}

const fn spec(channel: Channel, label: &'static str, max: f64) -> ChannelSpec {
    ChannelSpec {
        channel,
        label,
        min: 0.0,
        max,
        step: 1.0,
        big: 10.0,
        wrap: false,
        decimals: 0,
    }
}

const fn hue(channel: Channel) -> ChannelSpec {
    ChannelSpec {
        wrap: true,
        ..spec(channel, "Hue", 360.0)
    }
}

const ALPHA: ChannelSpec = spec(Channel::A, "Alpha", 100.0);

/// HEX 的第一个字段是文本,这里只列数值字段。
pub fn color_channels(format: ColorFormat) -> &'static [ChannelSpec] {
    const HEX: &[ChannelSpec] = &[ALPHA];
    const RGB: &[ChannelSpec] = &[
        spec(Channel::R, "Red", 255.0),
        spec(Channel::G, "Green", 255.0),
        spec(Channel::B, "Blue", 255.0),
        ALPHA,
    ];
    const HSL: &[ChannelSpec] = &[
        hue(Channel::HslH),
        spec(Channel::HslS, "Saturation", 100.0),
        spec(Channel::HslL, "Lightness", 100.0),
        ALPHA,
    ];
    const OKLCH: &[ChannelSpec] = &[
        spec(Channel::OkL, "Lightness", 100.0),
        ChannelSpec {
            step: 0.01,
            big: 0.1,
            decimals: 2,
            ..spec(Channel::OkC, "Chroma", 0.4)
        },
        hue(Channel::OkH),
        ALPHA,
    ];
    match format {
        ColorFormat::Hex => HEX,
        ColorFormat::Rgb => RGB,
        ColorFormat::Hsl => HSL,
        ColorFormat::Oklch => OKLCH,
    }
}

pub fn channel_value(color: Hsva, channel: Channel, sticky_hue: Option<f64>) -> f64 {
    match channel {
        Channel::A => round(color.a * 100.0),
        Channel::R => f64::from(rgb255(color)[0]),
        Channel::G => f64::from(rgb255(color)[1]),
        Channel::B => f64::from(rgb255(color)[2]),
        // 刚键入的 360 保持 360。
        Channel::HslH if color.h == 360.0 => 360.0,
        Channel::HslH => hsl_of(color).0,
        Channel::HslS => hsl_of(color).1,
        Channel::HslL => hsl_of(color).2,
        Channel::OkL => round(oklch_of(color, None).l * 100.0),
        Channel::OkC => round(oklch_of(color, None).c * 100.0) / 100.0,
        Channel::OkH => round(oklch_of(color, sticky_hue).h),
    }
}

pub fn channel_text(value: f64, spec: &ChannelSpec) -> String {
    format!("{value:.*}", usize::from(spec.decimals))
}

/// 色相回绕:361→1、−1→359、恰好 360 保持 360;其余夹在范围内。
pub fn limit_channel(value: f64, spec: &ChannelSpec) -> f64 {
    let factor = 10f64.powi(i32::from(spec.decimals));
    let rounded = round(value * factor) / factor;
    if spec.wrap && (rounded > spec.max || rounded < spec.min) {
        return rounded.rem_euclid(360.0);
    }
    rounded.clamp(spec.min, spec.max)
}

/// 面板的状态:当前颜色和 OKLCH 的黏性色相。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorState {
    pub color: Hsva,
    pub ok_hue: Option<f64>,
}

/// 改一个通道:从当前取整后的 RGB 出发,在该通道所在的空间里改,转回 HSV。
/// 结果是灰色时保留原色相。
pub fn set_channel(state: ColorState, spec: &ChannelSpec, next: f64) -> ColorState {
    let ColorState { color, ok_hue } = state;
    let value = limit_channel(next, spec);
    let with = |(h, s, v): (f64, f64, f64), ok_hue| ColorState {
        color: Hsva {
            h,
            s,
            v,
            a: color.a,
        },
        ok_hue,
    };
    match spec.channel {
        Channel::A => ColorState {
            color: Hsva {
                a: value / 100.0,
                ..color
            },
            ok_hue,
        },
        Channel::R | Channel::G | Channel::B => {
            let mut current = rgb255(color);
            let index = match spec.channel {
                Channel::R => 0,
                Channel::G => 1,
                _ => 2,
            };
            current[index] = value as u8;
            with(rgb_to_hsv(rgb_of(current), color.h), None)
        }
        Channel::HslH | Channel::HslS | Channel::HslL => {
            // 从取整后的 RGB 出发但不再取整 HSL,否则改一个通道另外两个也跟着跳。
            let (mut h, mut s, mut l) = rgb_to_hsl(rgb_of(rgb255(color)), color.h);
            match spec.channel {
                Channel::HslH => h = value,
                Channel::HslS => s = value / 100.0,
                _ => l = value / 100.0,
            }
            let mut hsv = rgb_to_hsv(hsl_to_rgb(h, s, l), h);
            // 键入的色相就是当前色相,即使结果是灰色。
            if spec.channel == Channel::HslH {
                hsv.0 = value;
                with(hsv, None)
            } else {
                with(hsv, ok_hue)
            }
        }
        Channel::OkL | Channel::OkC | Channel::OkH => {
            let mut oklch = oklch_of(color, ok_hue);
            match spec.channel {
                Channel::OkL => oklch.l = value / 100.0,
                Channel::OkC => oklch.c = value,
                _ => oklch.h = value,
            }
            with(
                rgb_to_hsv(oklch_to_rgb(oklch), color.h),
                Some(oklch.h),
            )
        }
    }
}

/* ── 色板与取色 ── */

/// 色板与屏幕取色接受任意 CSS 颜色(含命名色)。
pub fn css_color(input: &str) -> Option<ColorInput> {
    parse_color(input).or_else(|| {
        let Color(packed) = Color::parse(input)?;
        let [r, g, b, a] = packed.to_be_bytes().map(|c| f64::from(c) / 255.0);
        Some(ColorInput {
            rgb: Rgb { r, g, b },
            a,
            hue: None,
        })
    })
}

/// 整色写入(色板、屏幕取色、HEX 字段)。灰阶保留当前色相:`hsl()` 色板自带的色相 0
/// 不能盖掉它。解析不了返回 `None`。
pub fn pick_color(current: Hsva, input: &str) -> Option<ColorState> {
    let color = ColorInput {
        hue: None,
        ..css_color(input)?
    };
    Some(ColorState {
        color: to_hsva(color, current.h),
        ok_hue: None,
    })
}

/// 归一成带 alpha 的小写 hex 后比较。
pub fn swatch_selected(color: Hsva, swatch: &str) -> bool {
    css_color(swatch)
        .is_some_and(|input| format_hex(to_hsva(input, 0.0), true) == format_hex(color, true))
}

/// 色板的一项:颜色,可带名称。TSX 里是 `string | { color, label? }`。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ColorSwatchItem {
    pub color: SharedString,
    pub label: Option<SharedString>,
}

impl From<&str> for ColorSwatchItem {
    fn from(color: &str) -> Self {
        Self {
            color: color.to_owned().into(),
            label: None,
        }
    }
}

impl JsValue for ColorSwatchItem {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | { color: string; label?: string }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_string().is_some() {
            return Ok(Self {
                color: SharedString::from_js(value)?,
                label: None,
            });
        }
        Ok(Self {
            color: SharedString::from_js(value.field("color")?.get())?,
            label: Option::<SharedString>::from_js(value.field("label")?.get())?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.color.to_js(host)
    }
}

/* ── 状态 ── */

/// 回调的第二个参数:当前颜色的各种写法。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ParsedColor {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
}

pub fn parsed_color(state: ColorState) -> ParsedColor {
    let Hsva { h, s, v, a } = state.color;
    let [r, g, b] = rgb255(state.color).map(u32::from);
    ParsedColor {
        h,
        s,
        v,
        a,
        r,
        g,
        b,
        hex: format_hex(state.color, a < 1.0),
        rgb: format_rgb(state.color),
        hsl: format_hsl(state.color),
        oklch: format_oklch(state.color, state.ok_hue),
    }
}

/// 面板内部的状态:颜色,加上判断受控值要不要重新解析所需的两条记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ColorModel {
    pub state: ColorState,
    /// 已经看过的受控值。
    seen: Option<SharedString>,
    /// 面板自己刚发出的字符串。
    emitted: Option<String>,
}

impl ColorModel {
    /// 解析不了时从纯红开始。
    pub fn new(value: &str) -> Self {
        let red = Hsva {
            h: 0.0,
            s: 1.0,
            v: 1.0,
            a: 1.0,
        };
        Self {
            state: ColorState {
                color: parse_hsva(value, 0.0).unwrap_or(red),
                ok_hue: None,
            },
            seen: None,
            emitted: None,
        }
    }

    /// 受控值变了才同步。自己发出的字符串回传时不重新解析(取整会让拇指跳动、色相丢失),
    /// 解析不了的值忽略。
    pub fn sync(&mut self, value: &SharedString) {
        if self.seen.as_ref() == Some(value) {
            return;
        }
        self.seen = Some(value.clone());
        if self.emitted.as_deref() == Some(&**value) {
            return;
        }
        if let Some(color) = parse_hsva(value, self.state.color.h) {
            self.state = ColorState {
                color,
                ok_hue: None,
            };
            self.emitted = None;
        }
    }

    /// 换成 `next`,返回按 `format` 发出的字符串。
    pub fn change(&mut self, next: ColorState, format: ColorFormat) -> String {
        let value = format_color(next.color, format, next.ok_hue);
        self.state = next;
        self.emitted = Some(value.clone());
        value
    }
}

#[cfg(test)]
mod tests;
