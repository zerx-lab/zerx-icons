//! 取色器用的纯函数,移植自 `packages/ui-core/src/components/color.ts`:HSV 是唯一状态,各格式都从它派生。
//! OKLCH 与 sRGB 之间用 Björn Ottosson 的 OKLab 矩阵和 sRGB 传递函数,超出色域按通道裁剪。

use brayer::ui::color::css;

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

	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Hex => "hex",
			Self::Rgb => "rgb",
			Self::Hsl => "hsl",
			Self::Oklch => "oklch",
		}
	}

	pub const fn label(self) -> &'static str {
		match self {
			Self::Hex => "HEX",
			Self::Rgb => "RGB",
			Self::Hsl => "HSL",
			Self::Oklch => "OKLCH",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		Self::ALL.into_iter().find(|f| f.as_str() == value)
	}
}

/// `h` 0–360,其余 0–1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsva {
	pub h: f64,
	pub s: f64,
	pub v: f64,
	pub a: f64,
}

/// 0–1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
	pub r: f64,
	pub g: f64,
	pub b: f64,
}

/// 同一颜色在各格式下的写法,回调给使用者。
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedColor {
	pub h:     f64,
	pub s:     f64,
	pub v:     f64,
	pub a:     f64,
	pub r:     u8,
	pub g:     u8,
	pub b:     u8,
	pub hex:   String,
	pub rgb:   String,
	pub hsl:   String,
	pub oklch: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
	/// 0–1。
	pub l: f64,
	pub c: f64,
	pub h: f64,
}

pub const DEFAULT_COLOR: &str = "#6B97FF";

/* ── HSV ↔ RGB ↔ HSL ── */

pub fn hsv_to_rgb(h: f64, s: f64, v: f64) -> Rgb {
	let channel = |n: f64| {
		let k = (n + h / 60.0) % 6.0;
		v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
	};
	Rgb { r: channel(5.0), g: channel(3.0), b: channel(1.0) }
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

/// 返回 `(h, s, v)`。灰、黑、白没有色相,沿用 `keep_hue`。
pub fn rgb_to_hsv(rgb: Rgb, keep_hue: f64) -> (f64, f64, f64) {
	let max = rgb.r.max(rgb.g).max(rgb.b);
	let delta = max - rgb.r.min(rgb.g).min(rgb.b);
	let s = if delta < GRAY { 0.0 } else { delta / max };
	(if s == 0.0 { keep_hue } else { hue_of(rgb, max, delta) }, s, max)
}

/// 返回 `(h, s, l)`。
pub fn rgb_to_hsl(rgb: Rgb, keep_hue: f64) -> (f64, f64, f64) {
	let max = rgb.r.max(rgb.g).max(rgb.b);
	let min = rgb.r.min(rgb.g).min(rgb.b);
	let delta = max - min;
	let l = (max + min) / 2.0;
	let s = if delta < GRAY { 0.0 } else { delta / (1.0 - (2.0 * l - 1.0).abs()) };
	(if delta < GRAY { keep_hue } else { hue_of(rgb, max, delta) }, s.clamp(0.0, 1.0), l)
}

pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> Rgb {
	let a = s * l.min(1.0 - l);
	let channel = |n: f64| {
		let k = (n + h / 30.0) % 12.0;
		l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
	};
	Rgb { r: channel(0.0), g: channel(8.0), b: channel(4.0) }
}

/* ── OKLCH ── */

fn to_linear(c: f64) -> f64 {
	if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn from_linear(c: f64) -> f64 {
	if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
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
		return Oklch { l: lightness, c: 0.0, h: 0.0 };
	}
	Oklch { l: lightness, c, h: (b.atan2(a).to_degrees() + 360.0) % 360.0 }
}

pub fn oklch_to_rgb(Oklch { l: lightness, c, h }: Oklch) -> Rgb {
	let angle = h.to_radians();
	let (a, b) = (c * angle.cos(), c * angle.sin());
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

/// 解析出的颜色。有色相的写法保留它,灰阶时不丢。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorInput {
	pub rgb: Rgb,
	pub a:   f64,
	pub hue: Option<f64>,
}

/// `#` 可省的 3、4、6、8 位 hex。
fn parse_hex(text: &str) -> Option<ColorInput> {
	let hex = text.strip_prefix('#').unwrap_or(text);
	if !matches!(hex.len(), 3 | 4 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
		return None;
	}
	let short = hex.len() <= 4;
	let at = |i: usize| {
		let width = if short { 1 } else { 2 };
		let value = u8::from_str_radix(&hex[i * width..(i + 1) * width], 16).unwrap_or(0);
		f64::from(if short { value * 17 } else { value }) / 255.0
	};
	let a = if matches!(hex.len(), 4 | 8) { at(3) } else { 1.0 };
	Some(ColorInput { rgb: Rgb { r: at(0), g: at(1), b: at(2) }, a, hue: None })
}

/// 数字,可带 `%` 或 `deg`;返回值与是否百分数。
fn token(text: &str) -> Option<(f64, bool)> {
	let lower = text.to_ascii_lowercase();
	let (number, percent) = match lower.strip_suffix('%') {
		Some(number) => (number, true),
		None => (lower.strip_suffix("deg").unwrap_or(&lower), false),
	};
	let digits = number
		.bytes()
		.all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e'));
	number
		.parse::<f64>()
		.ok()
		.filter(|v| digits && v.is_finite())
		.map(|v| (v, percent))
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
	let mut tokens = [(0.0, false); 4];
	let mut count = 0;
	for part in body
		.split(|c: char| c.is_whitespace() || c == ',' || c == '/')
		.filter(|part| !part.is_empty())
	{
		*tokens.get_mut(count)? = token(part)?;
		count += 1;
	}
	if count < 3 {
		return None;
	}
	let unit = |(value, percent): (f64, bool)| {
		(if percent { value / 100.0 } else { value }).clamp(0.0, 1.0)
	};
	let a = if count == 4 { unit(tokens[3]) } else { 1.0 };
	let wrap = |degrees: f64| degrees.rem_euclid(360.0);
	match name.to_ascii_lowercase().as_str() {
		"rgb" | "rgba" => {
			let channel = |(value, percent): (f64, bool)| {
				(value / if percent { 100.0 } else { 255.0 }).clamp(0.0, 1.0)
			};
			let rgb = Rgb { r: channel(tokens[0]), g: channel(tokens[1]), b: channel(tokens[2]) };
			Some(ColorInput { rgb, a, hue: None })
		},
		"hsl" | "hsla" => {
			let hue = wrap(tokens[0].0);
			let rgb = hsl_to_rgb(hue, unit(tokens[1]), unit(tokens[2]));
			Some(ColorInput { rgb, a, hue: Some(hue) })
		},
		"oklch" => {
			let c = match tokens[1] {
				(value, true) => value / 100.0 * 0.4,
				(value, false) => value.max(0.0),
			};
			let rgb = oklch_to_rgb(Oklch { l: unit(tokens[0]), c, h: wrap(tokens[2].0) });
			Some(ColorInput { rgb, a, hue: None })
		},
		_ => None,
	}
}

/// 解析成 HSVA。灰阶沿用 `keep_hue`;`hsl()` 自带色相时用它。
pub fn to_hsva(color: ColorInput, keep_hue: f64) -> Hsva {
	let (h, s, v) = rgb_to_hsv(color.rgb, color.hue.unwrap_or(keep_hue));
	Hsva { h, s, v, a: color.a }
}

pub fn parse_hsva(input: &str, keep_hue: f64) -> Option<Hsva> {
	parse_color(input).map(|color| to_hsva(color, keep_hue))
}

/// 色板与屏幕取色接受任意 CSS 颜色(含命名色)。
pub fn parse_css_color(input: &str) -> Option<ColorInput> {
	let text = input.trim();
	if text.eq_ignore_ascii_case("transparent") {
		return Some(ColorInput { rgb: Rgb { r: 0.0, g: 0.0, b: 0.0 }, a: 0.0, hue: None });
	}
	// 命名色先查:`add`、`bad` 这样的词也是合法的 3 位 hex,CSS 里省略 `#` 的不算。
	if let Some(rgb8) = css::named(&text.to_ascii_lowercase()) {
		let channel = |v: u8| f64::from(v) / 255.0;
		let rgb = Rgb { r: channel(rgb8.r()), g: channel(rgb8.g()), b: channel(rgb8.b()) };
		return Some(ColorInput { rgb, a: 1.0, hue: None });
	}
	parse_color(text)
}

/* ── 输出 ── */

fn byte(value: f64) -> u8 {
	// 范围内的值取整后一定落在 0–255。
	(value * 255.0).round() as u8
}

pub fn rgb255(color: Hsva) -> (u8, u8, u8) {
	let Rgb { r, g, b } = hsv_to_rgb(color.h, color.s, color.v);
	(byte(r), byte(g), byte(b))
}

/// 三位以内、去掉尾零。
fn alpha_text(a: f64) -> String {
	let mut text = format!("{a:.3}");
	text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
	text
}

/// 小写 `#rrggbb`;`with_alpha` 时追加两位。
pub fn format_hex_alpha(color: Hsva, with_alpha: bool) -> String {
	let (r, g, b) = rgb255(color);
	if with_alpha {
		format!("#{r:02x}{g:02x}{b:02x}{:02x}", byte(color.a))
	} else {
		format!("#{r:02x}{g:02x}{b:02x}")
	}
}

pub fn format_hex(color: Hsva) -> String {
	format_hex_alpha(color, color.a < 1.0)
}

pub fn format_rgb(color: Hsva) -> String {
	let (r, g, b) = rgb255(color);
	if color.a < 1.0 {
		format!("rgba({r}, {g}, {b}, {})", alpha_text(color.a))
	} else {
		format!("rgb({r}, {g}, {b})")
	}
}

/// 从取整后的 RGB 出发,HEX、RGB、HSL 描述的是同一个颜色。取整后的 `(h, s%, l%)`。
pub fn hsl_of(color: Hsva) -> (f64, f64, f64) {
	let (h, s, l) = rgb_to_hsl(rounded_rgb(color), color.h);
	(h.round(), (s * 100.0).round(), (l * 100.0).round())
}

fn rounded_rgb(color: Hsva) -> Rgb {
	let (r, g, b) = rgb255(color);
	let channel = |v: u8| f64::from(v) / 255.0;
	Rgb { r: channel(r), g: channel(g), b: channel(b) }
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
	Oklch { h: sticky_hue.unwrap_or(value.h), ..value }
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
		ColorFormat::Hex => format_hex(color),
		ColorFormat::Rgb => format_rgb(color),
		ColorFormat::Hsl => format_hsl(color),
		ColorFormat::Oklch => format_oklch(color, sticky_hue),
	}
}

pub fn parsed_color(color: Hsva, sticky_hue: Option<f64>) -> ParsedColor {
	let (r, g, b) = rgb255(color);
	ParsedColor {
		h: color.h,
		s: color.s,
		v: color.v,
		a: color.a,
		r,
		g,
		b,
		hex: format_hex(color),
		rgb: format_rgb(color),
		hsl: format_hsl(color),
		oklch: format_oklch(color, sticky_hue),
	}
}

/* ── 通道编辑 ── */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug)]
pub struct ChannelSpec {
	pub channel:  Channel,
	/// 可访问名称与提示。
	pub label:    &'static str,
	pub max:      f64,
	pub step:     f64,
	pub big:      f64,
	/// 超出范围时回绕(色相)。
	pub wrap:     bool,
	pub decimals: usize,
}

const fn spec(channel: Channel, label: &'static str, max: f64) -> ChannelSpec {
	ChannelSpec { channel, label, max, step: 1.0, big: 10.0, wrap: false, decimals: 0 }
}

const fn hue(channel: Channel) -> ChannelSpec {
	ChannelSpec { wrap: true, ..spec(channel, "Hue", 360.0) }
}

const ALPHA: ChannelSpec = spec(Channel::A, "Alpha", 100.0);
const HEX_CHANNELS: &[ChannelSpec] = &[ALPHA];
const RGB_CHANNELS: &[ChannelSpec] = &[
	spec(Channel::R, "Red", 255.0),
	spec(Channel::G, "Green", 255.0),
	spec(Channel::B, "Blue", 255.0),
	ALPHA,
];
const HSL_CHANNELS: &[ChannelSpec] = &[
	hue(Channel::HslH),
	spec(Channel::HslS, "Saturation", 100.0),
	spec(Channel::HslL, "Lightness", 100.0),
	ALPHA,
];
const OKLCH_CHANNELS: &[ChannelSpec] = &[
	spec(Channel::OkL, "Lightness", 100.0),
	ChannelSpec { step: 0.01, big: 0.1, decimals: 2, ..spec(Channel::OkC, "Chroma", 0.4) },
	hue(Channel::OkH),
	ALPHA,
];

impl ColorFormat {
	/// 数值字段。HEX 的第一个字段是文本,这里不列。
	pub const fn channels(self) -> &'static [ChannelSpec] {
		match self {
			Self::Hex => HEX_CHANNELS,
			Self::Rgb => RGB_CHANNELS,
			Self::Hsl => HSL_CHANNELS,
			Self::Oklch => OKLCH_CHANNELS,
		}
	}
}

/// 颜色与 OKLCH 色相黏性。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorState {
	pub color:  Hsva,
	pub ok_hue: Option<f64>,
}

pub fn channel_value(state: ColorState, channel: Channel) -> f64 {
	let color = state.color;
	let rgb = || rgb255(color);
	match channel {
		Channel::A => (color.a * 100.0).round(),
		Channel::R => f64::from(rgb().0),
		Channel::G => f64::from(rgb().1),
		Channel::B => f64::from(rgb().2),
		// 刚键入的 360 保持 360。
		Channel::HslH if color.h == 360.0 => 360.0,
		Channel::HslH => hsl_of(color).0,
		Channel::HslS => hsl_of(color).1,
		Channel::HslL => hsl_of(color).2,
		Channel::OkL => (oklch_of(color, None).l * 100.0).round(),
		Channel::OkC => (oklch_of(color, None).c * 100.0).round() / 100.0,
		Channel::OkH => oklch_of(color, state.ok_hue).h.round(),
	}
}

pub fn channel_text(value: f64, spec: ChannelSpec) -> String {
	let decimals = spec.decimals;
	format!("{value:.decimals$}")
}

/// 色相回绕:361→1、−1→359、恰好 360 保持 360;其余夹在范围内。
pub fn limit_channel(value: f64, spec: ChannelSpec) -> f64 {
	let factor = 10f64.powi(spec.decimals as i32);
	let rounded = (value * factor).round() / factor;
	if spec.wrap && !(0.0..=spec.max).contains(&rounded) {
		return rounded.rem_euclid(360.0);
	}
	rounded.clamp(0.0, spec.max)
}

/// 改一个通道:从当前取整后的 RGB 出发,在该通道所在的空间里改,转回 HSV。结果是灰色时保留原色相。
pub fn set_channel(state: ColorState, spec: ChannelSpec, next: f64) -> ColorState {
	let value = limit_channel(next, spec);
	let ColorState { color, ok_hue } = state;
	let with = |(h, s, v): (f64, f64, f64)| Hsva { h, s, v, a: color.a };
	match spec.channel {
		Channel::A => ColorState { color: Hsva { a: value / 100.0, ..color }, ok_hue },
		Channel::R | Channel::G | Channel::B => {
			let mut rgb = rounded_rgb(color);
			let value = value / 255.0;
			match spec.channel {
				Channel::R => rgb.r = value,
				Channel::G => rgb.g = value,
				_ => rgb.b = value,
			}
			ColorState { color: with(rgb_to_hsv(rgb, color.h)), ok_hue: None }
		},
		Channel::HslH | Channel::HslS | Channel::HslL => {
			// 从取整后的 RGB 出发但不再取整 HSL,否则改一个通道另外两个也跟着跳。
			let (mut h, mut s, mut l) = rgb_to_hsl(rounded_rgb(color), color.h);
			match spec.channel {
				Channel::HslH => h = value,
				Channel::HslS => s = value / 100.0,
				_ => l = value / 100.0,
			}
			let mut next = with(rgb_to_hsv(hsl_to_rgb(h, s, l), h));
			// 键入的色相就是当前色相,即使结果是灰色。
			let typed_hue = spec.channel == Channel::HslH;
			if typed_hue {
				next.h = value;
			}
			ColorState { color: next, ok_hue: ok_hue.filter(|_| !typed_hue) }
		},
		Channel::OkL | Channel::OkC | Channel::OkH => {
			let mut oklch = oklch_of(color, ok_hue);
			match spec.channel {
				Channel::OkL => oklch.l = value / 100.0,
				Channel::OkC => oklch.c = value,
				_ => oklch.h = value,
			}
			ColorState {
				color:  with(rgb_to_hsv(oklch_to_rgb(oklch), color.h)),
				ok_hue: Some(oklch.h),
			}
		},
	}
}

/// 归一成带 alpha 的小写 hex,比较两个颜色是否同一个。
pub fn normalize_color(input: &str) -> Option<String> {
	parse_css_color(input).map(|color| format_hex_alpha(to_hsva(color, 0.0), true))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn hex(input: &str) -> String {
		format_hex(parse_hsva(input, 0.0).unwrap())
	}

	#[test]
	fn parse_table() {
		for (input, expected) in [
			("#6B97FF", "#6b97ff"),
			("6b97ff", "#6b97ff"),
			("#fff", "#ffffff"),
			("#f008", "#ff000088"),
			("rgba(0,0,0,0.5)", "#00000080"),
			("rgb(100% 0% 0% / 50%)", "#ff000080"),
			("hsl(120deg, 100%, 50%)", "#00ff00"),
			("oklch(100% 0 0)", "#ffffff"),
		] {
			assert_eq!(hex(input), expected, "{input}");
		}
		for input in ["", "red", "#12345", "rgb(1,2)", "rgb(1,2,3,4,5)", "hsl(a,b,c)"] {
			assert_eq!(parse_color(input), None, "{input}");
		}
		assert_eq!(normalize_color("white").as_deref(), Some("#ffffffff"));
		assert_eq!(normalize_color("#FFF"), normalize_color("rgb(255,255,255)"));
	}

	#[test]
	fn format_rounding() {
		let color = parse_hsva("rgba(107, 151, 255, 0.5)", 0.0).unwrap();
		assert_eq!(format_rgb(color), "rgba(107, 151, 255, 0.5)");
		assert_eq!(format_hsl(color), "hsla(222, 100%, 71%, 0.5)");
		let opaque = Hsva { a: 1.0, ..color };
		assert_eq!(format_oklch(opaque, None), "oklch(69.3% 0.161 265.2)");
	}

	#[test]
	fn oklch_round_trip() {
		for input in ["#000000", "#ffffff", "#6b97ff", "#ff3b30", "#123456"] {
			let color = parse_hsva(input, 0.0).unwrap();
			let back = oklch_to_rgb(oklch_of(color, None));
			let (h, s, v) = rgb_to_hsv(back, color.h);
			assert_eq!(format_hex(Hsva { h, s, v, a: 1.0 }), input);
		}
	}

	#[test]
	fn hue_survives_gray() {
		let state = ColorState { color: parse_hsva("#6b97ff", 0.0).unwrap(), ok_hue: None };
		let saturation = ColorFormat::Hsl.channels()[1];
		let gray = set_channel(state, saturation, 0.0);
		assert_eq!(gray.color.s, 0.0);
		assert!((gray.color.h - state.color.h).abs() < 0.5);
		assert_eq!(parse_hsva("#808080", 222.0).unwrap().h, 222.0);
		assert_eq!(parse_hsva("hsl(40, 0%, 50%)", 222.0).unwrap().h, 40.0);
	}

	#[test]
	fn sticky_oklch_hue() {
		let state = ColorState { color: parse_hsva("#6b97ff", 0.0).unwrap(), ok_hue: None };
		let [_, chroma, hue_spec, _] = ColorFormat::Oklch.channels() else { panic!() };
		let turned = set_channel(state, *hue_spec, 140.0);
		let gray = set_channel(turned, *chroma, 0.0);
		assert_eq!(channel_value(gray, Channel::OkH), 140.0);
		let back = set_channel(gray, *chroma, 0.1);
		assert_eq!(channel_value(back, Channel::OkH), 140.0);
		// RGB 字段清除黏性。
		assert_eq!(set_channel(back, ColorFormat::Rgb.channels()[0], 10.0).ok_hue, None);
	}

	#[test]
	fn channel_limits() {
		let h = ColorFormat::Hsl.channels()[0];
		assert_eq!(limit_channel(361.0, h), 1.0);
		assert_eq!(limit_channel(-1.0, h), 359.0);
		assert_eq!(limit_channel(360.0, h), 360.0);
		assert_eq!(limit_channel(300.0, ColorFormat::Rgb.channels()[0]), 255.0);
		assert_eq!(channel_text(0.1, ColorFormat::Oklch.channels()[1]), "0.10");
	}
}
