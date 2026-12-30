//! `ThinkingIndicator`:图形在圆与无穷号之间变形,配轮换并带扫光的词语。扫光文字也给 ThinkingSteps 用。
//! 手感记录见 `components/thinking-indicator/craft.md`。
//!
//! ```ignore
//! ThinkingIndicator::new("thinking")
//! ```

use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::animation::{Lerp as _, cubic_bezier};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ElementId, HighlightStyle, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Role,
    SharedString, StrokeOptions, StyleRefinement, StyledText, Window, canvas, div, point, px,
};

use crate::primitives::{TextExt as _, TextRole, Weight};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};
use crate::tokens::{Curve, Timing};

/// 只念一次的静态文字。
const LABEL: &str = "Thinking…";
const WORDS: [&str; 4] = ["Thinking", "Pondering", "Planning", "Refining"];
/// 占宽用的最长词。
const LONGEST: &str = "Pondering";
/// 每个词停留的时间。
const WORD: Duration = Duration::from_millis(4000);
/// 换词时上下移动的距离,占行高的比例。
const TRAVEL: f32 = 0.8;
/// 扫光亮带的半宽,占文字宽度的比例。
const BAND: f32 = 0.45;

fn eased(timing: Timing, progress: f32) -> f32 {
    match timing.curve {
        Curve::Bezier([x1, y1, x2, y2]) => cubic_bezier(x1, y1, x2, y2)(progress.clamp(0.0, 1.0)),
        Curve::Spring { .. } => progress.clamp(0.0, 1.0),
    }
}

/// 从组件第一次画出起经过的时间。
fn elapsed(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Duration {
    let started = window.use_keyed_state(id, cx, |_, cx| cx.background_executor().now());
    cx.background_executor()
        .now()
        .saturating_duration_since(*started.read(cx))
}

/// 带扫光的一行文字;减少动态效果时是静止的 `muted-foreground` 纯色。字号字重跟随外层。
#[derive(IntoElement)]
pub(crate) struct Shimmer {
    id: ElementId,
    text: SharedString,
}

pub(crate) fn shimmer(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Shimmer {
    Shimmer {
        id: id.into(),
        text: text.into(),
    }
}

impl RenderOnce for Shimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.zx().colors();
        if cx.reduce_motion() {
            return div()
                .text_color(color(colors.muted_foreground))
                .child(self.text);
        }
        let (base, highlight) = (color(colors.shimmer_base), color(colors.shimmer_highlight));
        let period = Timing::LOOP_SHIMMER.duration.as_secs_f32();
        let phase = elapsed(self.id, window, cx).as_secs_f32() % period / period;
        // 亮带中心从右向左扫过,两端都在可见区外。
        let center = 1.5 - 2.0 * eased(Timing::LOOP_SHIMMER, phase);
        window.request_animation_frame();
        let count = self.text.chars().count() as f32;
        let highlights: Vec<_> = self
            .text
            .char_indices()
            .enumerate()
            .map(|(index, (at, c))| {
                let position = (index as f32 + 0.5) / count;
                let strength = (1.0 - (position - center).abs() / BAND).max(0.0);
                let style = HighlightStyle {
                    color: Some(base.lerp(&highlight, strength)),
                    ..Default::default()
                };
                (at..at + c.len_utf8(), style)
            })
            .collect();
        div()
            .text_color(base)
            .child(StyledText::new(self.text).with_highlights(highlights))
    }
}

/// 图形的控制点:起点 + 4 段三次贝塞尔的(控制点, 控制点, 终点),24×24 视框。
type Shape = [(f32, f32); 13];

/// 从正上方起顺时针。
const CIRCLE_A: Shape = [
    (12.0, 8.0),
    (14.21, 8.0),
    (16.0, 9.79),
    (16.0, 12.0),
    (16.0, 14.21),
    (14.21, 16.0),
    (12.0, 16.0),
    (9.79, 16.0),
    (8.0, 14.21),
    (8.0, 12.0),
    (8.0, 9.79),
    (9.79, 8.0),
    (12.0, 8.0),
];

/// 从正下方起逆时针,与 A 绕向相反,穿过无穷号时一直朝一个方向流动。
const CIRCLE_B: Shape = [
    (12.0, 16.0),
    (14.21, 16.0),
    (16.0, 14.21),
    (16.0, 12.0),
    (16.0, 9.79),
    (14.21, 8.0),
    (12.0, 8.0),
    (9.79, 8.0),
    (8.0, 9.79),
    (8.0, 12.0),
    (8.0, 14.21),
    (9.79, 16.0),
    (12.0, 16.0),
];

const INFINITY: Shape = [
    (12.0, 12.0),
    (14.0, 8.5),
    (19.0, 8.5),
    (19.0, 12.0),
    (19.0, 15.5),
    (14.0, 15.5),
    (12.0, 12.0),
    (10.0, 8.5),
    (5.0, 8.5),
    (5.0, 12.0),
    (5.0, 15.5),
    (10.0, 15.5),
    (12.0, 12.0),
];

/// 圆A → 无穷 → 圆B → 无穷 → 圆A,每段 1.5s 各自缓动。
fn glyph_at(elapsed: Duration) -> Shape {
    const FRAMES: [Shape; 5] = [CIRCLE_A, INFINITY, CIRCLE_B, INFINITY, CIRCLE_A];
    let period = Timing::LOOP_GLYPH.duration.as_secs_f32();
    let turn = elapsed.as_secs_f32() % period / period * 4.0;
    let index = (turn as usize).min(3);
    let t = eased(Timing::LOOP_GLYPH, turn - index as f32);
    let (from, to) = (FRAMES[index], FRAMES[index + 1]);
    std::array::from_fn(|i| {
        (
            from[i].0 + (to[i].0 - from[i].0) * t,
            from[i].1 + (to[i].1 - from[i].1) * t,
        )
    })
}

fn paint_glyph(shape: Shape, bounds: Bounds<Pixels>, window: &mut Window) {
    let scale = f32::from(bounds.size.width) / 24.0;
    let at = |(x, y): (f32, f32)| bounds.origin + point(px(x * scale), px(y * scale));
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: 1.5 * scale,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    }));
    path.move_to(at(shape[0]));
    for curve in shape[1..].chunks_exact(3) {
        path.cubic_bezier_to(at(curve[2]), at(curve[0]), at(curve[1]));
    }
    path.close();
    let color = window.text_style().color;
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// 思考状态指示。`id` 在同一层级里唯一。
#[derive(IntoElement)]
pub struct ThinkingIndicator {
    id: ElementId,
    show_icon: bool,
    size: Option<ZxSize>,
    style: StyleRefinement,
}

impl ThinkingIndicator {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            show_icon: true,
            size: None,
            style: StyleRefinement::default(),
        }
    }

    /// 默认显示图形。
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for ThinkingIndicator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ThinkingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let muted = color(cx.zx().colors().muted_foreground);
        let reduce = cx.reduce_motion();
        let key = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let time = if reduce {
            Duration::ZERO
        } else {
            window.request_animation_frame();
            elapsed(key("clock"), window, cx)
        };
        let shape = if reduce { INFINITY } else { glyph_at(time) };
        let glyph_size = match size {
            ZxSize::Default => 20.0,
            ZxSize::Compact => 18.0,
        };
        let line = TextRole::Body.metrics(size).line_height;

        let step = (time.as_millis() / WORD.as_millis()) as usize;
        let since = Duration::from_millis((time.as_millis() % WORD.as_millis()) as u64);
        let progress = |timing: Timing| {
            eased(timing, since.as_secs_f32() / timing.duration.as_secs_f32())
        };
        let entering = if step == 0 { 1.0 } else { progress(Timing::WORD_IN) };
        let leaving = (step > 0 && since < Timing::WORD_OUT.duration).then(|| progress(Timing::WORD_OUT));
        let word = |index: usize, opacity: f32, offset: f32| {
            let word = WORDS[index % WORDS.len()];
            div()
                .debug_selector(move || format!("zx-thinking-{word}"))
                .absolute()
                .left_0()
                .top(px(offset * line * TRAVEL))
                .opacity(opacity)
                .whitespace_nowrap()
                .child(shimmer((key("word"), word), word))
        };

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Status)
            .aria_label(LABEL)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .zx_text(TextRole::Body, size)
            .zx_weight(Weight::Normal)
            .text_color(muted)
            .when(self.show_icon, |root| {
                root.child(
                    div().debug_selector(|| "zx-thinking-glyph".into()).flex_none().child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| paint_glyph(shape, bounds, window),
                        )
                        .size(px(glyph_size)),
                    ),
                )
            })
            .child(
                div()
                    .debug_selector(|| "zx-thinking-words".into())
                    .relative()
                    .flex_none()
                    .h(px(line))
                    .overflow_hidden()
                    .child(div().invisible().whitespace_nowrap().child(LONGEST))
                    .children(leaving.map(|p| word(step + WORDS.len() - 1, 1.0 - p, -p)))
                    .child(word(step, entering, 1.0 - entering)),
            );
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_glyph_keyframes_and_loop_continuity() {
        let at = |millis| glyph_at(Duration::from_millis(millis));
        assert_eq!(at(0), CIRCLE_A);
        assert_eq!(at(1500), INFINITY);
        assert_eq!(at(3000), CIRCLE_B);
        assert_eq!(at(4500), INFINITY);
        assert_eq!(at(6000), CIRCLE_A);
        for (x, y) in at(5999).into_iter().zip(CIRCLE_A).flat_map(|(a, b)| [(a.0, b.0), (a.1, b.1)]) {
            assert!((x - y).abs() < 0.01);
        }
    }
}
