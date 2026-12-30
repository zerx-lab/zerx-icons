//! `EffectIcon`:持续播放的特效。
//!
//! 着色器由框架的渲染器画进自己的图层([`gpu::Node`]),不读回像素;滚出视野时不再要新的一帧。

mod effects;
mod gpu;
#[cfg(test)]
mod tests;

use std::{convert::Infallible, sync::Arc};

use brayer::{
    css,
    ui::{Document, NodeId, PaintCx, Painted, RetainedComponent, Sheet, Tag, color::Rgba, css::Property, gfx},
};
pub use effects::ZerxEffect;
use gpu::{Frame, Node};

use crate::element::describe;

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
/// 系统要求减少动态效果时停在有代表性的一帧。
#[derive(Clone, Debug)]
pub struct EffectIcon {
    options: Options,
    label: Option<String>,
    size: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
struct Options {
    effect: Effect,
    /// 省略时跟随文字颜色。
    colors: Option<[[f32; 3]; 3]>,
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
    pub fn new(effect: Effect) -> Self {
        let options = Options {
            effect,
            colors: Some(effect.colors.map(|color| channels(Rgba::from_u32(color)))),
            level: 0.5,
            speed: 1.0,
            paused: false,
            idle: false,
            activation: 0.22,
            settle: 0.65,
            sound: [0.0; 3],
            params: std::array::from_fn(|slot| effect.params.get(slot).map_or(0.0, |&(_, value)| value)),
        };
        Self { options, label: None, size: None }
    }

    /// 一到三种颜色,不足三种时最后一种补满;省略时用特效自己的。不透明度不起作用。
    pub fn colors(mut self, colors: impl IntoIterator<Item = Rgba>) -> Self {
        let mut colors = colors.into_iter().map(channels);
        if let Some(mut color) = colors.next() {
            self.options.colors = Some(std::array::from_fn(|index| {
                if index > 0 {
                    color = colors.next().unwrap_or(color);
                }
                color
            }));
        }
        self
    }

    /// 跟随文字颜色,主题切换时一起变。
    pub fn text_color(mut self) -> Self {
        self.options.colors = None;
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
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 边长;省略时由样式决定。
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

fn channels(Rgba([r, g, b, _]): Rgba) -> [f32; 3] {
    [r, g, b]
}

impl RetainedComponent for EffectIcon {
    type Props<'a> = Self;
    type State = Self;
    type Action = Infallible;

    const SHEET: Option<(&'static str, &'static Sheet)> = {
        static SHEET: Sheet = css!("@layer zerx-icons { :host { flex: none; width: 48px; height: 48px; } }");
        Some(("zerx-effect", &SHEET))
    };

    fn mount(doc: &mut Document, parent: NodeId, icon: Self) -> (NodeId, Self) {
        let root = doc.create(Tag::Div);
        doc.append(parent, root);
        doc.set_painted(root, EffectPainted { options: icon.options, clock: Clock::new(icon.options), node: Arc::default() });
        (root, icon)
    }

    fn patch(doc: &mut Document, root: NodeId, state: &mut Self, icon: Self) {
        doc.update_painted::<EffectPainted, _>(root, |painted| painted.options = icon.options);
        *state = icon;
    }

    fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
        match state.size {
            Some(size) => doc.style(root).set(Property::Width, size).set(Property::Height, size),
            None => doc.style(root).clear(Property::Width).clear(Property::Height),
        };
        describe(doc, root, state.label.as_deref());
    }
}

struct EffectPainted {
    options: Options,
    clock: Clock,
    node: Arc<Node>,
}

impl Painted for EffectPainted {
    fn paint(&mut self, cx: &mut PaintCx<'_>) {
        let content = cx.content.raw();
        let side = content.w.min(content.h);
        if side <= 0.0 || !cx.in_view(cx.content) {
            return;
        }
        let playing = !self.options.paused && !cx.doc.preferences().reduce_motion;
        self.clock.advance(self.options, playing, cx.now);
        let Clock { time, level, calm, .. } = self.clock;
        let Options { effect, colors, sound, params, .. } = self.options;
        let colors = colors.unwrap_or_else(|| [channels(cx.style.color(Property::Color)); 3]);
        self.node.show(Frame { effect, time, level, calm, sound, params, colors });

        let square = gfx::Rect::new(content.x + (content.w - side) / 2.0, content.y + (content.h - side) / 2.0, side, side);
        let node: Arc<dyn gfx::RenderNode> = self.node.clone();
        cx.scene.node(square, gfx::Radii::ZERO, &node);
        if playing {
            cx.request_frame();
        }
    }
}

/// 播放进度。
struct Clock {
    effect: Effect,
    time: f64,
    level: f32,
    /// 空闲的程度,0 到 1。
    calm: f32,
    /// 上一帧的文档时间,毫秒。
    last: Option<f64>,
}

impl Clock {
    fn new(options: Options) -> Self {
        Self { effect: options.effect, time: options.effect.still, level: options.level, calm: f32::from(options.idle), last: None }
    }

    fn advance(&mut self, options: Options, playing: bool, now: f64) {
        if self.effect != options.effect {
            *self = Self::new(options);
        }
        // 从看不见回到看得见时不跳帧。
        let elapsed = self.last.map_or(0.0, |last| ((now - last) / 1000.0).clamp(0.0, 0.1));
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
