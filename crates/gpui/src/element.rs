//! `ZerxIcon`:画任意风格的图标,可叠徽标、可播放动画。
//!
//! gpui 的 `svg()` 只画单色蒙版,`img()` 不能变换。所以静止的单色图标走引擎的蒙版(与 gpui-kit 的 `Icon` 同一条路径),
//! 其余情况按设备像素栅格化整张 SVG:渐变、裁剪与叠放都和源文件一致,动画逐帧改写部件的属性。

use std::{collections::HashMap, fmt::Write, panic::Location, sync::Arc};

use gpui::{
    App, Bounds, Corners, DevicePixels, ElementId, Entity, Global, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderImage, RenderOnce, Rgba, Role, SMOOTH_SVG_SCALE_FACTOR, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, SvgSize, TransformationMatrix, Window, canvas, div, prelude::FluentBuilder, size,
};

use crate::{
    Art, Badge, BadgeTone, MotionIcon,
    motion::{Part, Phase, Playback},
};

/// 一个图标元素。没有设尺寸时与文字一样高;单色风格跟随文字颜色,也可以用 `text_color()` 单独指定。
///
/// 系统要求减少动态效果时(`App::reduce_motion`)保持静止。
#[derive(IntoElement)]
pub struct ZerxIcon {
    id: ElementId,
    icon: MotionIcon,
    style: StyleRefinement,
    label: Option<SharedString>,
    hover: Option<bool>,
    badge: Option<Badge>,
    tone: Option<BadgeTone>,
    stroke_width: Option<f32>,
}

impl ZerxIcon {
    /// 静态图标:`ZerxLine::Folder`、`ZerxColor::Folder` 等常量。
    #[track_caller]
    pub fn new(icon: impl Into<Art>) -> Self {
        Self::build(ElementId::CodeLocation(*Location::caller()), MotionIcon::still(icon.into()))
    }

    /// 悬停时播放动画的图标:`ZerxLineMotion::Folder` 等常量。`id` 在同级元素里不能重复。
    pub fn animated(id: impl Into<ElementId>, icon: MotionIcon) -> Self {
        Self::build(id.into(), icon)
    }

    fn build(id: ElementId, icon: MotionIcon) -> Self {
        Self { id, icon, style: StyleRefinement::default(), label: None, hover: None, badge: None, tone: None, stroke_width: None }
    }

    /// 替换元素的 id。静态图标默认用代码位置,在列表里带 `label` 时要各给一个。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// 读屏念出的名称;省略即装饰性图标,对读屏隐藏。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 由外层决定是否处于悬停状态;省略时跟随鼠标。
    pub fn hover(mut self, hover: impl Into<Option<bool>>) -> Self {
        self.hover = hover.into();
        self
    }

    /// 右下角的状态徽标:`ZerxBadge::Plus` 等常量。
    pub fn badge(mut self, badge: impl Into<Option<Badge>>) -> Self {
        self.badge = badge.into();
        self
    }

    /// 省略时彩色风格用徽标的颜色,其余风格用文字颜色。
    pub fn badge_tone(mut self, tone: BadgeTone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// 线宽,默认 2;只影响 `line` 与 `duotone`。
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(width);
        self
    }
}

impl Styled for ZerxIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ZerxIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = Look {
            art: self.icon.still,
            tone: self.tone.unwrap_or(if self.icon.still.mono { BadgeTone::Mono } else { BadgeTone::Color }),
            badge: self.badge,
            stroke_width: self.stroke_width,
        };
        let state = (!self.icon.parts.is_empty()).then(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| {
                cx.on_release(|state: &mut State, cx| state.clear(None, cx)).detach();
                State::default()
            })
        });

        let text = window.text_style().font_size.to_pixels(window.rem_size());
        let sized = self.style.size.width.is_some() || self.style.size.height.is_some();
        let mut root = div();
        *root.style() = self.style;
        let motion = state.clone().map(|state| (state, self.icon, self.hover));
        let root = root.flex_shrink_0().when(!sized, |root| root.size(text)).child(
            canvas(|_, _, _| {}, move |bounds, _, window, cx| paint(&look, motion, bounds, window, cx)).size_full(),
        );
        if state.is_none() && self.label.is_none() {
            return root.into_any_element();
        }
        root.id(self.id)
            .when_some(self.label, |root, label| root.role(Role::Image).aria_label(label))
            .when_some(state, |root, state| {
                root.on_hover(move |&pointed, _, cx| {
                    state.update(cx, |state, cx| {
                        state.pointed = pointed;
                        cx.notify();
                    })
                })
            })
            .into_any_element()
    }
}

/// 除颜色、尺寸与动画外,决定图形的全部内容。
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub(crate) art: Art,
    pub(crate) badge: Option<Badge>,
    pub(crate) tone: BadgeTone,
    pub(crate) stroke_width: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct LookKey {
    path: &'static str,
    badge: Option<&'static str>,
    tone: BadgeTone,
    stroke_width: Option<u32>,
}

/// 圆片在 24 网格里的位置,与图标在它外面留出 1.5 的间隙;同 packages/core 的 `badged()`。
const DISC: &str = "M13 17.5a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0z";
const AROUND: &str = "M-4-4h32v32h-32zM11.5 17.5a6 6 0 1 0 12 0a6 6 0 1 0-12 0z";
const NEUTRAL: &str = "#52607D";

impl Look {
    fn key(&self) -> LookKey {
        LookKey {
            path: self.art.path,
            badge: self.badge.map(|badge| badge.name),
            tone: self.tone,
            stroke_width: self.stroke_width.map(f32::to_bits),
        }
    }

    /// 只有文字颜色,可以当蒙版画。
    fn mask(&self) -> bool {
        self.art.mono && (self.badge.is_none() || self.tone == BadgeTone::Mono)
    }

    /// 组合成完整的 SVG。`ink` 是 `0xRRGGBBAA` 的文字颜色,省略则保留 `currentColor`;
    /// `frame` 是动画用的 SVG、部件与进度。
    pub(crate) fn compose(&self, ink: Option<u32>, frame: Option<(&str, &[Part], &[f32])>) -> String {
        let svg = frame.map_or(self.art.svg, |(svg, ..)| svg);
        let (head, body) = svg.split_once('>').expect("zerx-icons: 生成的 SVG 有根元素");
        let body = body.strip_suffix("</svg>").expect("zerx-icons: 生成的 SVG 有根元素");
        let opacity = ink.map_or(1.0, |ink| (ink & 0xFF) as f32 / 255.0);
        let mut out = String::with_capacity(svg.len() + 640);

        const STROKE_WIDTH: &str = "stroke-width='";
        match self.stroke_width.zip(head.split_once(STROKE_WIDTH)) {
            Some((width, (before, after))) => {
                let after = after.trim_start_matches(|character| character != '\'');
                let _ = write!(out, "{before}{STROKE_WIDTH}{width}{after}>");
            }
            None => {
                out.push_str(head);
                out.push('>');
            }
        }
        let clip = if self.badge.is_some() {
            let _ = write!(out, "<clipPath id='zx-badge'><path clip-rule='evenodd' d='{AROUND}'/></clipPath>");
            " clip-path='url(#zx-badge)'"
        } else {
            ""
        };
        let _ = write!(out, "<g opacity='{opacity}'{clip}>");
        let mut chunks = body.split(" data-zx='");
        out.push_str(chunks.next().unwrap_or_default());
        if let Some((_, parts, values)) = frame {
            for chunk in chunks {
                let (index, rest) = chunk.split_once('\'').expect("zerx-icons: data-zx 有引号");
                let index: usize = index.parse().expect("zerx-icons: data-zx 是序号");
                parts[index].write(&mut out, values[index]);
                out.push_str(rest);
            }
        }
        out.push_str("</g>");
        // 根元素可能带描边,徽标不继承。
        if let Some(Badge { color, glyph, .. }) = self.badge {
            let _ = if self.mask() {
                write!(out, "<path stroke='none' fill='currentColor' fill-rule='evenodd' opacity='{opacity}' d='{DISC}{glyph}'/>")
            } else {
                let disc = if self.tone == BadgeTone::Color { color } else { NEUTRAL };
                write!(
                    out,
                    "<path stroke='none' fill='{disc}' d='{DISC}'/><path stroke='none' fill='#FFF' fill-rule='evenodd' d='{glyph}'/>"
                )
            };
        }
        out.push_str("</svg>");
        match ink {
            Some(ink) => out.replace("currentColor", &format!("#{:06x}", ink >> 8)),
            None => out,
        }
    }
}

/// 静止图形的缓存。键里的图标、徽标都是常量,尺寸与颜色则可能随意变化,所以位图有上限。
#[derive(Default)]
struct Cache {
    /// 组合过的蒙版:交给引擎的路径与 SVG。
    masks: HashMap<LookKey, (SharedString, Arc<str>)>,
    images: HashMap<ImageKey, (Arc<RenderImage>, u64)>,
    clock: u64,
}

impl Global for Cache {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct ImageKey {
    look: LookKey,
    ink: Option<u32>,
    side: i32,
}

const MAX_IMAGES: usize = 256;
/// 位图边长的上限(像素),再大就由引擎放大。
const MAX_SIDE: i32 = 2048;

#[derive(Default)]
struct State {
    pointed: bool,
    playback: Playback,
    /// 正在显示的那一帧。
    frame: Option<Frame>,
}

struct Frame {
    key: ImageKey,
    values: Vec<f32>,
    image: Arc<RenderImage>,
}

impl State {
    fn clear(&mut self, window: Option<&mut Window>, cx: &mut App) {
        if let Some(frame) = self.frame.take() {
            cx.drop_image(frame.image, window);
        }
    }
}

fn paint(look: &Look, motion: Option<(Entity<State>, MotionIcon, Option<bool>)>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let side = bounds.size.width.min(bounds.size.height);
    let bounds = Bounds::centered_at(bounds.center(), size(side, side));
    // 与引擎画蒙版时的倍率一致,静止与播放之间切换时边缘不变。
    let side = ((f32::from(side) * window.scale_factor()).round() * SMOOTH_SVG_SCALE_FACTOR).min(MAX_SIDE as f32) as i32;
    if side <= 0 {
        return;
    }
    let color = window.text_style().color;
    let ink = look.art.mono.then(|| u32::from(Rgba::from(color)));
    let key = ImageKey { look: look.key(), ink, side };

    let frame = motion.and_then(|(state, icon, hover)| {
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        state.update(cx, |state, cx| {
            let phase = state.playback.advance(&icon, hover.unwrap_or(state.pointed), reduced, now);
            #[cfg(test)]
            crate::tests::observe(phase);
            match phase {
                Phase::Still => {
                    state.clear(Some(window), cx);
                    return None;
                }
                Phase::Moving => window.request_animation_frame(),
                Phase::Held => {}
            }
            let values = &state.playback.values;
            if let Some(frame) = state.frame.as_ref().filter(|frame| frame.key == key && frame.values == *values) {
                return Some(frame.image.clone());
            }
            let image = rasterize(&look.compose(ink, Some((icon.svg, icon.parts, values))), side, cx);
            let frame = Frame { key, values: values.clone(), image: image.clone() };
            state.clear(Some(window), cx);
            state.frame = Some(frame);
            Some(image)
        })
    });
    let image = match frame {
        Some(image) => image,
        None if look.mask() => return paint_mask(look, key.look, bounds, window, cx),
        None => still_image(look, key, window, cx),
    };
    // 只在图集分配失败时出错,这一帧不画即可。
    let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
}

fn paint_mask(look: &Look, key: LookKey, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let color = window.text_style().color;
    let matrix = TransformationMatrix::default();
    let _ = if look.badge.is_none() && look.stroke_width.is_none() {
        let path = SharedString::new_static(look.art.path);
        window.paint_svg(bounds, path, Some(look.art.svg.as_bytes()), matrix, color, cx)
    } else {
        let (path, svg) = cx
            .default_global::<Cache>()
            .masks
            .entry(key)
            .or_insert_with(|| {
                let badge = key.badge.unwrap_or_default();
                let width = look.stroke_width.map(|width| width.to_string()).unwrap_or_default();
                (format!("{}?badge={badge}&stroke-width={width}", key.path).into(), look.compose(None, None).into())
            })
            .clone();
        window.paint_svg(bounds, path, Some(svg.as_bytes()), matrix, color, cx)
    };
}

fn still_image(look: &Look, key: ImageKey, window: &mut Window, cx: &mut App) -> Arc<RenderImage> {
    let cache = cx.default_global::<Cache>();
    cache.clock += 1;
    let clock = cache.clock;
    if let Some((image, used)) = cache.images.get_mut(&key) {
        *used = clock;
        return image.clone();
    }
    let image = rasterize(&look.compose(key.ink, None), key.side, cx);
    let images = &mut cx.default_global::<Cache>().images;
    let oldest = (images.len() >= MAX_IMAGES).then(|| images.iter().min_by_key(|(_, (_, used))| *used).map(|(key, _)| *key)).flatten();
    let evicted = oldest.and_then(|oldest| images.remove(&oldest));
    images.insert(key, (image.clone(), clock));
    if let Some((evicted, _)) = evicted {
        cx.drop_image(evicted, Some(window));
    }
    image
}

fn rasterize(svg: &str, side: i32, cx: &App) -> Arc<RenderImage> {
    let renderer = cx.svg_renderer();
    let side = DevicePixels(side);
    renderer
        .parse_svg(svg.as_bytes())
        .and_then(|svg| renderer.render_parsed(&svg, SvgSize::ExactSize(size(side, side))))
        .expect("zerx-icons: 生成的 SVG 可以绘制")
}
