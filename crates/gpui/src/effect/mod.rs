//! `EffectIcon`:持续播放的特效。
//!
//! gpui 没有公开自定义着色器,所以每帧由 `gpu` 在后台线程画好、读回,再当作图像交给 gpui。绘制线程从不等待 GPU:
//! 画好后通知视图重绘,重绘时显示这一帧并开始下一帧,于是自动跟随屏幕刷新率,看不见时也自动停下。

mod effects;
mod gpu;
#[cfg(test)]
mod tests;

use std::{sync::Arc, time::Instant};

use gpui::{
    App, Bounds, Context, Corners, ElementId, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderImage, RenderOnce,
    Rgba, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, fill, prelude::FluentBuilder, px,
    rgb, size,
};

pub use effects::ZerxEffect;
use gpu::{Frame, Target};

/// 一个特效:[`ZerxEffect`] 的常量。
#[derive(Clone, Copy)]
pub struct Effect {
    name: &'static str,
    /// 起始时刻,也是减少动态效果时停住的那一帧,单位秒。
    still: f64,
    colors: [u32; 3],
    /// 全部参数与默认值,次序就是参数槽的次序。
    params: &'static [(&'static str, f32)],
    wgsl: &'static str,
}

/// 参数槽的总数,着色器里是 `array<vec4f, 5>`。
const SLOTS: usize = 20;
/// 空闲时放慢的比例。
const CALM_LAG: f64 = 0.7;

impl PartialEq for Effect {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl std::fmt::Debug for Effect {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name)
    }
}

/// 持续播放的特效,默认 48 点见方。
///
/// 系统要求减少动态效果时(`App::reduce_motion`)停在有代表性的一帧;没有可用的 GPU 时是一个纯色圆。
#[derive(IntoElement)]
pub struct EffectIcon {
    id: ElementId,
    style: StyleRefinement,
    label: Option<SharedString>,
    options: Options,
}

#[derive(Clone, Copy)]
struct Options {
    effect: Effect,
    colors: [[f32; 3]; 3],
    level: f32,
    speed: f32,
    paused: bool,
    idle: bool,
    /// 从空闲到思考中、从思考中到空闲的时长,秒。
    activation: f32,
    settle: f32,
    sound: [f32; 3],
    params: [f32; SLOTS],
}

impl EffectIcon {
    /// `id` 在同级元素里不能重复,播放进度跟着它走。
    pub fn new(id: impl Into<ElementId>, effect: Effect) -> Self {
        let options = Options {
            effect,
            colors: effect.colors.map(|color| channels(rgb(color))),
            level: 0.5,
            speed: 1.0,
            paused: false,
            idle: false,
            activation: 0.22,
            settle: 0.65,
            sound: [0.0; 3],
            params: std::array::from_fn(|slot| effect.params.get(slot).map_or(0.0, |&(_, value)| value)),
        };
        Self { id: id.into(), style: StyleRefinement::default(), label: None, options }
    }

    /// 一到三种颜色,不足三种时最后一种补满;省略时用特效自己的。不透明度不起作用。
    pub fn colors<C: Into<Hsla>>(mut self, colors: impl IntoIterator<Item = C>) -> Self {
        let mut colors = colors.into_iter().map(|color| channels(color.into().into()));
        if let Some(mut color) = colors.next() {
            self.options.colors = std::array::from_fn(|index| {
                if index > 0 {
                    color = colors.next().unwrap_or(color);
                }
                color
            });
        }
        self
    }

    /// 活跃程度,0 到 1,默认 0.5;变化会平滑过渡,可以直接接音量。
    pub fn level(mut self, level: f32) -> Self {
        self.options.level = level;
        self
    }

    /// 播放速度,默认 1。
    pub fn speed(mut self, speed: f32) -> Self {
        self.options.speed = speed;
        self
    }

    /// 停在当前这一帧。
    pub fn paused(mut self, paused: bool) -> Self {
        self.options.paused = paused;
        self
    }

    /// 空闲:放慢、收敛并褪色。默认不空闲,即思考中。
    pub fn idle(mut self, idle: bool) -> Self {
        self.options.idle = idle;
        self
    }

    /// 从空闲到思考中的时长,秒,默认 0.22。
    pub fn activation(mut self, seconds: f32) -> Self {
        self.options.activation = seconds;
        self
    }

    /// 从思考中回到空闲的时长,秒,默认 0.65。
    pub fn settle(mut self, seconds: f32) -> Self {
        self.options.settle = seconds;
        self
    }

    /// 低、中、高三个频段的音量,各 0 到 1:分别推动形变、流动与高光。应先自行平滑。
    pub fn sound(mut self, bands: [f32; 3]) -> Self {
        self.options.sound = bands;
        self
    }

    /// 外观参数,如 `glass`、`refraction`、`deform` 与特效自己的参数,名称见 docs/effects.md。
    ///
    /// # Panics
    ///
    /// 特效没有这个参数。
    pub fn param(mut self, name: &str, value: f32) -> Self {
        let Effect { name: effect, params, .. } = self.options.effect;
        let slot = params.iter().position(|&(own, _)| own == name).unwrap_or_else(|| panic!("zerx-icons: 特效 {effect} 没有参数 {name}"));
        self.options.params[slot] = value;
        self
    }

    /// 读屏念出的名称;省略即装饰性图形,对读屏隐藏。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

fn channels(Rgba { r, g, b, .. }: Rgba) -> [f32; 3] {
    [r, g, b]
}

impl Styled for EffectIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EffectIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, style, label, options } = self;
        let state = window.use_keyed_state(id.clone(), cx, |_, cx| {
            cx.on_release(|state: &mut State, cx| state.show(Picture::Pending, cx)).detach();
            State::new(options)
        });
        let sized = style.size.width.is_some() || style.size.height.is_some();
        let mut root = div();
        *root.style() = style;
        root.flex_shrink_0()
            .when(!sized, |root| root.size(px(48.0)))
            .child(canvas(|_, _, _| {}, move |bounds, _, window, cx| paint(options, state, bounds, window, cx)).size_full())
            .id(id)
            .when_some(label, |root, label| root.role(Role::Image).aria_label(label))
    }
}

/// 位图边长的上限(像素),再大就由 gpui 放大。
const MAX_SIDE: u32 = 2048;

#[derive(Clone)]
enum Picture {
    /// 第一帧还没画好。
    Pending,
    Ready(Arc<RenderImage>),
    /// 没有可用的 GPU。
    Unavailable,
}

struct State {
    clock: Clock,
    picture: Picture,
    /// 最近一次开始画的那一帧。
    frame: Option<Frame>,
    rendering: bool,
    target: Option<Target>,
}

impl State {
    fn new(options: Options) -> Self {
        Self { clock: Clock::new(options), picture: Picture::Pending, frame: None, rendering: false, target: None }
    }

    /// 换上新画面,旧的从图集里移除。
    fn show(&mut self, picture: Picture, cx: &mut App) {
        if let Picture::Ready(image) = std::mem::replace(&mut self.picture, picture) {
            cx.drop_image(image, None);
        }
    }

    /// 需要新的一帧就在后台开始画。时刻没有前进就没有新的一帧:测试里的时钟是静止的,否则重绘永远停不下来。
    fn request(&mut self, frame: Frame, cx: &mut Context<Self>) {
        if self.rendering || self.frame == Some(frame) || matches!(self.picture, Picture::Unavailable) {
            return;
        }
        self.rendering = true;
        self.frame = Some(frame);
        let target = self.target.take();
        cx.spawn(async move |this, cx| {
            let rendered = cx.background_executor().spawn(async move { gpu::render(&frame, target).map(|(pixels, target)| (picture(pixels, frame.side), target)) }).await;
            // 元素已经移除时没有地方可放,丢掉即可。
            let _ = this.update(cx, |this, cx| {
                this.rendering = false;
                #[cfg(test)]
                tests::observe(frame);
                let picture = match rendered {
                    Some((image, target)) => {
                        this.target = Some(target);
                        Picture::Ready(image)
                    }
                    None => Picture::Unavailable,
                };
                this.show(picture, cx);
                cx.notify();
            });
        })
        .detach();
    }
}

fn picture(pixels: Vec<u8>, side: u32) -> Arc<RenderImage> {
    let pixels = image::RgbaImage::from_raw(side, side, pixels).expect("zerx-icons: 像素数与边长一致");
    Arc::new(RenderImage::new([image::Frame::new(pixels)]))
}

/// 播放进度。
struct Clock {
    effect: Effect,
    time: f64,
    level: f32,
    /// 空闲的程度,0 到 1。
    calm: f32,
    last: Option<Instant>,
}

impl Clock {
    fn new(options: Options) -> Self {
        Self { effect: options.effect, time: options.effect.still, level: options.level, calm: f32::from(options.idle), last: None }
    }

    fn advance(&mut self, options: Options, playing: bool, now: Instant) {
        if self.effect != options.effect {
            *self = Self::new(options);
        }
        // 从看不见回到看得见时不跳帧。
        let elapsed = self.last.map_or(0.0, |last| now.duration_since(last).as_secs_f64().min(0.1));
        self.last = Some(now);
        if playing {
            let seconds = if options.idle { options.settle } else { options.activation };
            let step = elapsed as f32 / seconds.max(0.001);
            self.calm = (if options.idle { self.calm + step } else { self.calm - step }).clamp(0.0, 1.0);
            self.time += elapsed * f64::from(options.speed) * (1.0 - CALM_LAG * f64::from(self.calm));
            self.level += (options.level - self.level) * (1.0 - (-elapsed / 0.12).exp()) as f32;
        } else {
            self.level = options.level;
            self.calm = f32::from(options.idle);
        }
    }
}

fn paint(options: Options, state: Entity<State>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let points = bounds.size.width.min(bounds.size.height);
    let bounds = Bounds::centered_at(bounds.center(), size(points, points));
    let side = ((f32::from(points) * window.scale_factor()).round() as u32).min(MAX_SIDE);
    if side == 0 || !window.content_mask().bounds.intersects(&bounds) {
        return;
    }
    let now = cx.background_executor().now();
    let playing = !options.paused && !cx.reduce_motion();
    let picture = state.update(cx, |state, cx| {
        state.clock.advance(options, playing, now);
        let Clock { time, level, calm, .. } = state.clock;
        let Options { effect, colors, sound, params, .. } = options;
        state.request(Frame { effect, time, level, calm, sound, params, colors, side, points: points.into() }, cx);
        state.picture.clone()
    });
    match picture {
        Picture::Pending => {}
        Picture::Ready(image) => {
            // 只在图集分配失败时出错,这一帧不画即可。
            let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
        }
        Picture::Unavailable => {
            // 与特效主体同样大小。
            let diameter = points * (20.0 / 24.0);
            let [r, g, b] = options.colors[1];
            let disc = Bounds::centered_at(bounds.center(), size(diameter, diameter));
            window.paint_quad(fill(disc, Rgba { r, g, b, a: 1.0 }).corner_radii(diameter / 2.0));
        }
    }
}
