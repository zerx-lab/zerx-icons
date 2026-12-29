//! `motion_icon()`(TSX 的 `<MotionIcon>`):悬停动画与状态徽标。
//!
//! 图层串由 compiler/emit/nsh.ts 生成,格式写在那里;动作的时长与缓动同 Web 端的 motion.css。
//! 静态图标的 `data:` URI 是只有一层的图层串,所以也能直接传进来叠徽标。

mod color;
mod duotone;
mod line;
mod solid;
#[cfg(test)]
mod tests;

pub use color::ZerxColorMotion;
pub use duotone::ZerxDuotoneMotion;
pub use line::ZerxLineMotion;
pub use solid::ZerxSolidMotion;

use std::{cell::Cell, f32::consts::TAU, sync::LazyLock};

use nsh_core::{
    Color, Hsla, SvgPaint, TransformKind, TransformOrigin,
    canvas::{CanvasGradient, LineCap, LineJoin, svg_path},
    element::ImageSrc,
    prelude::*,
};

/// 徽标跟随文字颜色,还是用自己的颜色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum BadgeTone {
    Mono,
    Color,
}

/// The props of [`MotionIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MotionIconProps {
    /// 图标:`zerx-icons-nsh/motion/<风格>` 的常量(Rust:`ZerxLineMotion::Folder`),
    /// 或静态图标常量(Rust:`ZerxLine::Folder.data_uri()`)。
    pub icon: Prop<SharedString>,
    /// 宽高(点)。
    #[prop(default = 16.0)]
    pub size: Prop<f32>,
    /// 读屏念出的名称;省略即装饰性图标,对读屏隐藏。
    pub label: Prop<Option<SharedString>>,
    /// 给了则由它决定是否处于悬停状态(外层按钮用);省略时跟随鼠标。
    pub hover: Prop<Option<bool>>,
    /// 右下角的状态徽标:`zerx-icons-nsh/badges` 的常量(Rust:`ZerxBadge::Plus`)。
    pub badge: Prop<Option<SharedString>>,
    /// 省略时彩色风格用徽标的颜色,其余风格用文字颜色。
    pub badge_tone: Prop<Option<BadgeTone>>,
}

/// 悬停时播放动画的图标,可叠状态徽标;单色风格跟随文字颜色。系统要求减少动态效果时保持静止。
#[component]
pub fn MotionIcon(props: MotionIconProps) -> impl IntoElement {
    let pointed = signal(false);
    let hovered = computed(move || props.hover.get().unwrap_or_else(|| pointed.get()));
    view()
        .size(move || px(props.size.get()))
        .flex_shrink_0()
        .accessible(move || props.label.get().is_some())
        .accessibility_elements_hidden(move || props.label.get().is_none())
        .role(AccessibilityRole::Image)
        .label(move || props.label.get().unwrap_or_default())
        .on_mouse_enter(move |_: &MouseEvent| pointed.set(true))
        .on_mouse_leave(move |_: &MouseEvent| pointed.set(false))
        .child(dynamic(move || {
            let badge = props.badge.get();
            layers(&props.icon.get(), badge.as_deref(), props.badge_tone.get(), props.size.get(), hovered)
        }))
}

#[derive(Clone, Copy)]
enum Action {
    Hold,
    Nudge,
    Spin,
    Swing,
    Pop,
    Blink,
    Draw,
}

/// 一个部件(或一条描边)的进度:0 是静止,1 是动作的极限姿态;
/// `draw` 反过来,0 是画完,1 是还没开始画。
#[derive(Clone, Copy)]
struct Track {
    action: Action,
    index: usize,
    value: AnimatedValue,
}

const EASE: Easing = Easing::Bezier(0.2, 0.8, 0.2, 1.0);
/// CSS 的 `ease-in-out`。
const EASE_IN_OUT: Easing = Easing::Bezier(0.42, 0.0, 0.58, 1.0);

impl Action {
    /// 一遍的时长(毫秒)。
    fn duration(self) -> f32 {
        match self {
            Self::Hold => 460.0,
            Self::Nudge => 400.0,
            Self::Spin => 800.0,
            Self::Swing | Self::Blink | Self::Draw => 600.0,
            Self::Pop => 250.0,
        }
    }
}

/// 第 `index` 个部件晚多少毫秒开始。
fn delay(index: usize) -> f32 {
    index as f32 * 60.0
}

impl Track {
    fn play(&self, hovered: bool) {
        let value = self.value;
        let duration = self.action.duration();
        let delay = delay(self.index);
        let visit = |easing: Easing| {
            value.keyframes([0.0, 1.0, 0.0].map(Keyframe::new), KeyframeTiming::new(duration).easing(easing).delay(delay));
        };
        let timing = |to: f32, easing: Easing| {
            let mut timing = Timing::new(duration, easing);
            timing.delay_ms = delay;
            value.timing_with(to, timing);
        };
        if let Action::Hold = self.action {
            timing(if hovered { 1.0 } else { 0.0 }, EASE);
            return;
        }
        // 其余动作播一次:离开时回到静止,再次悬停从头播。
        value.set(0.0);
        if !hovered {
            return;
        }
        match self.action {
            Action::Hold => {}
            Action::Nudge | Action::Pop => visit(EASE),
            Action::Blink => visit(EASE_IN_OUT),
            Action::Spin => {
                value.keyframes([0.0, 1.0].map(Keyframe::new), KeyframeTiming::new(duration).easing(EASE).delay(delay));
            }
            Action::Swing => {
                let frames = [(0.0, 0.0), (0.2, 1.0), (0.45, -0.7), (0.7, 0.4), (0.88, -0.15), (1.0, 0.0)];
                value.keyframes(
                    frames.map(|(offset, at)| Keyframe::at(offset, at)),
                    KeyframeTiming::new(duration).easing(EASE_IN_OUT).delay(delay),
                );
            }
            Action::Draw => {
                // 等待错开时间的描边先藏起来。
                value.set(1.0);
                timing(0.0, EASE_IN_OUT);
            }
        }
    }
}

/// 静止图与部件层之间的切换:0 画静止图,1 画部件。
#[derive(Clone, Copy)]
struct Swap {
    value: AnimatedValue,
    /// 整个动作的时长,含各部件的错开。
    total: f32,
    hold: bool,
}

impl Swap {
    fn play(&self, hovered: bool) {
        // 到时间后直接切回,没有过渡。
        let back = || {
            let mut timing = Timing::new(1.0, Easing::Linear);
            timing.delay_ms = self.total;
            self.value.timing_with(0.0, timing);
        };
        match (hovered, self.hold) {
            (true, true) => self.value.set(1.0),
            (true, false) => {
                self.value.set(1.0);
                back();
            }
            // 等部件退回原位再换。
            (false, true) => back(),
            (false, false) => self.value.set(0.0),
        }
    }
}

const UNIT: f32 = 24.0;

/// 图层串与徽标 → 叠放的视图。部件动在各自的层里,徽标的挖空在外层,不跟着动。
fn layers(icon: &SharedString, badge: Option<&str>, tone: Option<BadgeTone>, size: f32, hovered: Memo<bool>) -> Vec<AnyElement> {
    let mut tracks: Vec<Track> = Vec::new();
    let mut elements = Vec::new();
    let mut lines = icon.lines().peekable();
    // solid 的部件互相重叠时,静止画合并好的整图,播放时换成部件层。
    let rest = lines.next_if(|line| line.starts_with("rest\t")).and_then(|line| line.split_once('\t'));
    while let Some(line) = lines.next() {
        let Some((head, content)) = line.split_once('\t') else {
            // 单层(静态图标)不复制串。
            let source = if line.len() == icon.len() { icon.clone() } else { line.to_owned().into() };
            elements.push(picture(source.into(), size).into_element());
            continue;
        };
        let mut fields = head.split(' ');
        let kind = fields.next().unwrap_or_default();
        if kind == "draw" {
            // 相邻的描边画在同一块画布上。
            let mut painter = stroke(Painter::new().scale(size / UNIT, size / UNIT), head, content, &mut tracks);
            while let Some((head, content)) = lines.peek().and_then(|next| next.split_once('\t')).filter(|(head, _)| head.starts_with("draw ")) {
                painter = stroke(painter, head, content, &mut tracks);
                lines.next();
            }
            elements.push(canvas(painter).absolute().top_0().left_0().size(px(size)).into_element());
            continue;
        }
        let action = match kind {
            "hold" => Action::Hold,
            "nudge" => Action::Nudge,
            "spin" => Action::Spin,
            "swing" => Action::Swing,
            "pop" => Action::Pop,
            "blink" => Action::Blink,
            _ => panic!("zerx-icons: 未知动作 {kind}"),
        };
        let index = number(fields.next()) as usize;
        let value = match tracks.iter().find(|track| track.index == index) {
            Some(track) => track.value,
            None => {
                let value = animated_value(0.0);
                tracks.push(Track { action, index, value });
                value
            }
        };
        let [tx, ty, rotate, scale, ox, oy, opacity] = std::array::from_fn(|_| number(fields.next()));
        let mut layer = picture(SharedString::from(content.to_owned()).into(), size).transform_origin(TransformOrigin {
            x: relative(ox / UNIT),
            y: relative(oy / UNIT),
            z: px(0.0),
        });
        // 顺序即 CSS 的 translate() rotate() scale()。
        if tx != 0.0 {
            layer = layer.bind_transform(TransformKind::TranslateX, &value.mul(tx * size / UNIT));
        }
        if ty != 0.0 {
            layer = layer.bind_transform(TransformKind::TranslateY, &value.mul(ty * size / UNIT));
        }
        if rotate != 0.0 {
            layer = layer.bind_transform(TransformKind::Rotate, &value.mul(rotate));
        }
        if scale != 1.0 {
            layer = layer.bind_transform(TransformKind::Scale, &value.mul(scale - 1.0).add(1.0));
        }
        if opacity != 1.0 {
            layer = layer.bind_opacity(&value.mul(opacity - 1.0).add(1.0));
        }
        elements.push(layer.into_element());
    }

    let swap = rest.zip(tracks.first()).map(|((_, source), first)| {
        let last = tracks.iter().map(|track| track.index).max().unwrap_or(0);
        let swap = Swap {
            value: animated_value(0.0),
            total: first.action.duration() + delay(last),
            hold: matches!(first.action, Action::Hold),
        };
        let moving = view().absolute().top_0().left_0().size(px(size)).bind_opacity(&swap.value).children(std::mem::take(&mut elements));
        let still = picture(SharedString::from(source.to_owned()).into(), size).bind_opacity(&swap.value.mul(-1.0).add(1.0));
        elements = vec![still.into_element(), moving.into_element()];
        swap
    });

    if !tracks.is_empty() {
        #[cfg(test)]
        tests::observe(swap.iter().map(|swap| swap.value).chain(tracks.iter().map(|track| track.value)));
        let playing = Cell::new(false);
        effect(move || {
            let reduced = reduce_motion();
            let on = hovered.get() && !reduced;
            if playing.replace(on) == on {
                return;
            }
            // 减少动态效果时不退回,直接复位。
            if reduced {
                for value in swap.iter().map(|swap| swap.value).chain(tracks.iter().map(|track| track.value)) {
                    value.set(0.0);
                }
                return;
            }
            if let Some(swap) = &swap {
                swap.play(on);
            }
            for track in &tracks {
                track.play(on);
            }
        });
    }

    let Some(badge) = badge else { return elements };
    let holed = view().absolute().top_0().left_0().size(px(size)).clip_path(HOLE.clone()).children(elements);
    vec![holed.into_element(), picture(mark(badge, icon, tone), size).into_element()]
}

fn picture(source: ImageSrc, size: f32) -> Svg {
    svg(source).absolute().top_0().left_0().size(px(size))
}

fn number(field: Option<&str>) -> f32 {
    field.and_then(|field| field.parse().ok()).expect("zerx-icons: 图层串里缺数值")
}

/// 往画布上加一条描边:`draw 序号 长度 线宽 linecap linejoin alpha 颜色`。
fn stroke(painter: Painter, head: &str, path: &str, tracks: &mut Vec<Track>) -> Painter {
    let mut fields = head.split(' ').skip(1);
    let index = number(fields.next()) as usize;
    let length = number(fields.next());
    let width = number(fields.next());
    let cap = match fields.next() {
        Some("round") => LineCap::Round,
        Some("square") => LineCap::Square,
        _ => LineCap::Butt,
    };
    let join = match fields.next() {
        Some("round") => LineJoin::Round,
        Some("bevel") => LineJoin::Bevel,
        _ => LineJoin::Miter,
    };
    let alpha = number(fields.next());
    let paint = fields.next().unwrap_or("currentColor");

    let value = animated_value(0.0);
    tracks.push(Track { action: Action::Draw, index, value });
    // 虚线一段长过整条路径,间隔再长一点:偏移到头时两端的圆头都不露出来。
    let painter = painter
        .global_alpha(alpha)
        .line_width(width)
        .line_cap(cap)
        .line_join(join)
        .line_dash(&[px(length), px(length + 1.0)])
        .line_dash_offset(&value.mul(length + 0.5));
    let painter = if paint == "currentColor" {
        painter.stroke_style_from_view(SvgPaint::CurrentColor)
    } else if let Some(gradient) = paint.strip_prefix("linear,") {
        painter.stroke_style(linear(gradient))
    } else {
        painter.stroke_style(hex(paint))
    };
    painter.stroke_path(&svg_path(path))
}

fn hex(color: &str) -> Color {
    Color::parse(color).expect("zerx-icons: 图层串里的颜色无法解析")
}

/// `x1,y1,x2,y2,偏移:颜色:alpha,…`
fn linear(gradient: &str) -> CanvasGradient {
    let mut fields = gradient.split(',');
    let [x1, y1, x2, y2] = std::array::from_fn(|_| number(fields.next()));
    let start = CanvasGradient::linear(point(px(x1), px(y1)), point(px(x2), px(y2)));
    fields.fold(start, |gradient, stop| {
        let mut parts = stop.split(':');
        let offset = number(parts.next());
        let color = hex(parts.next().unwrap_or_default());
        gradient.add_color_stop(Percentage(offset), Hsla::from(color).opacity(number(parts.next())))
    })
}

/// 徽标圆片在 24 网格里的圆心与半径,图标在它外面留 1.5 的间隙;同 packages/core 的 `badged()`。
const DISC: &str = "M13 17.5a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0z";
const CENTER: f32 = 17.5;
const HOLE_RADIUS: f32 = 6.0;

/// 整块减去徽标处的圆:沿一条零宽的缝进出,`evenodd` 下缝两边抵消。
static HOLE: LazyLock<SharedString> = LazyLock::new(|| {
    let percent = |at: f32| at / UNIT * 100.0;
    let circle: Vec<String> = (0..=32)
        .map(|step| {
            let (sin, cos) = (step as f32 / 32.0 * TAU).sin_cos();
            format!("{:.2}% {:.2}%", percent(CENTER + HOLE_RADIUS * cos), percent(CENTER + HOLE_RADIUS * sin))
        })
        .collect();
    format!("polygon(evenodd, 0% 0%, 100% 0%, 100% 100%, 0% 100%, 0% 0%, {}, 0% 0%)", circle.join(", ")).into()
});

/// 徽标本身。`badge` 是「颜色 图形」。单色风格的图标里有 `currentColor`,彩色的没有。
fn mark(badge: &str, icon: &str, tone: Option<BadgeTone>) -> ImageSrc {
    let (color, glyph) = badge.split_once(' ').unwrap_or(("#52607D", badge));
    let mono_icon = icon.contains("currentColor");
    let tone = tone.unwrap_or(if mono_icon { BadgeTone::Mono } else { BadgeTone::Color });
    let body = if tone == BadgeTone::Mono && mono_icon {
        format!(r#"<path fill="currentColor" fill-rule="evenodd" d="{DISC}{glyph}"/>"#)
    } else {
        let disc = if tone == BadgeTone::Color { color } else { "#52607D" };
        format!(r##"<path fill="{disc}" d="{DISC}"/><path fill="#FFF" fill-rule="evenodd" d="{glyph}"/>"##)
    };
    ImageSrc::svg_markup(&format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{body}</svg>"#))
}
