//! 思考状态指示:变形图形加轮换的扫光词语。手感记录见 `components/thinking-indicator/craft.md`。

use std::time::Duration;

use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::{AccessibilityState, SvgPaint};
use nsh_core::element::{
    AnimatedNode, Animation, CanvasArg, CanvasView, Painter, Spawned, Timing, set_interval,
};
use nsh_core::prelude::*;
use nsh_core::time::now;

use crate::primitives::{shimmer, timed};
use crate::theme::{Size, color, reduced_motion, scope_size};
use crate::tokens::{self, FontWeight as Weight};
use crate::typography::{TextRole, type_role, typed};

#[cfg(test)]
mod tests;

const LABEL: &str = "Thinking…";
const WORDS: [&str; 4] = ["Thinking", "Pondering", "Planning", "Refining"];
/// 每个词停留的时间。
const WORD_DWELL: Duration = Duration::from_millis(4000);
/// 换词时滑动的距离,占行高的比例。
const SLIDE: f32 = 0.8;
const GLYPH_GRID: f32 = 24.0;
const GLYPH_STROKE: f32 = 1.5;

/// 起点加 4 段三次贝塞尔,控制点一一对应,逐点插值即可变形。
type Shape = [f32; 26];

/// 顺时针圆,从正上方起。
#[rustfmt::skip]
const CIRCLE_A: Shape = [
    12.0, 8.0,
    14.21, 8.0, 16.0, 9.79, 16.0, 12.0,
    16.0, 14.21, 14.21, 16.0, 12.0, 16.0,
    9.79, 16.0, 8.0, 14.21, 8.0, 12.0,
    8.0, 9.79, 9.79, 8.0, 12.0, 8.0,
];
/// 逆时针圆,从正下方起:与 A 绕向相反,穿过无穷号时一直朝一个方向流动。
#[rustfmt::skip]
const CIRCLE_B: Shape = [
    12.0, 16.0,
    14.21, 16.0, 16.0, 14.21, 16.0, 12.0,
    16.0, 9.79, 14.21, 8.0, 12.0, 8.0,
    9.79, 8.0, 8.0, 9.79, 8.0, 12.0,
    8.0, 14.21, 9.79, 16.0, 12.0, 16.0,
];
#[rustfmt::skip]
const INFINITY: Shape = [
    12.0, 12.0,
    14.0, 8.5, 19.0, 8.5, 19.0, 12.0,
    19.0, 15.5, 14.0, 15.5, 12.0, 12.0,
    10.0, 8.5, 5.0, 8.5, 5.0, 12.0,
    5.0, 15.5, 10.0, 15.5, 12.0, 12.0,
];
const FRAMES: [&Shape; 5] = [&CIRCLE_A, &INFINITY, &CIRCLE_B, &INFINITY, &CIRCLE_A];

#[derive(Clone, Copy)]
enum Coord {
    Still(f32),
    Moving(AnimatedNode),
}

impl Coord {
    fn arg(&self) -> CanvasArg {
        match self {
            Coord::Still(value) => (*value).into(),
            Coord::Moving(node) => node.into(),
        }
    }
}

/// 在圆与无穷号之间循环变形的图形;减少动态效果时停在无穷号。
fn morphing(side: impl Fn() -> f32 + Copy + 'static) -> CanvasView {
    // 整数相位对应一个关键帧
    let phase = animated_value(1.0);
    effect(move || {
        phase.stop();
        if reduced_motion() {
            phase.set(1.0);
            return;
        }
        phase.set(0.0);
        let (ms, easing) = timed(tokens::Timing::LOOP_GLYPH);
        let quarter = Timing::new(ms / 4.0, easing);
        Animation::sequence((1..=4).map(|frame| Animation::timing(&phase, frame as f32, quarter)))
            .looped(None)
            .start();
    });
    let coords: [Coord; 26] = std::array::from_fn(|i| {
        let values = FRAMES.map(|frame| frame[i]);
        if values.iter().all(|value| *value == values[0]) {
            Coord::Still(values[0])
        } else {
            Coord::Moving(phase.interpolate(&[0.0, 1.0, 2.0, 3.0, 4.0], &values))
        }
    });
    canvas(move || {
        let scale = side() / GLYPH_GRID;
        let at = |i: usize| Point {
            x: coords[i].arg(),
            y: coords[i + 1].arg(),
        };
        let mut painter = Painter::new()
            .scale(scale, scale)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_width(GLYPH_STROKE)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .begin_path()
            .move_to(coords[0].arg(), coords[1].arg());
        for curve in 0..4 {
            let start = 2 + curve * 6;
            painter = painter.bezier_curve_to(at(start), at(start + 2), at(start + 4));
        }
        painter.close_path().stroke()
    })
    .size(move || -> Length { px(side()).into() })
    .flex_shrink_0()
}

/// 当前显示第几个词:按经过的时间取,切回前台直接是当前的词,不补播。
fn rotating() -> Signal<usize> {
    let shown = signal(0_usize);
    let started = now();
    let timer: Stored<Option<Spawned<()>>> = stored(None);
    effect(move || {
        if let Some(task) = timer.with(Option::take) {
            task.cancel();
        }
        if reduced_motion() {
            shown.set(0);
            return;
        }
        let tick = move || {
            let passed = now().duration_since(started).as_millis() / WORD_DWELL.as_millis();
            let index = (passed % WORDS.len() as u128) as usize;
            if shown.get_untracked() != index {
                shown.set(index);
            }
        };
        untracked(tick);
        let task = set_interval(WORD_DWELL, tick);
        timer.with(|slot| *slot = Some(task));
    });
    shown
}

/// 所有词叠在一格,最长的词撑开宽度;新词从下方滑入,旧词向上滑出。
fn words(shown: Signal<usize>) -> impl IntoElement {
    let layers: [(AnimatedValue, AnimatedValue); 4] = std::array::from_fn(|i| {
        (
            animated_value(if i == 0 { 1.0 } else { 0.0 }),
            animated_value(0.0),
        )
    });
    let previous = stored(0_usize);
    effect(move || {
        let next = shown.get();
        let last = previous.with(|previous| std::mem::replace(previous, next));
        if last == next {
            return;
        }
        untracked(|| {
            let distance = SLIDE * type_role(TextRole::Body).line_height;
            for (i, (opacity, y)) in layers.iter().enumerate() {
                opacity.stop();
                y.stop();
                if i != next && i != last {
                    opacity.set(0.0);
                }
            }
            if reduced_motion() {
                layers[last].0.set(0.0);
                layers[next].0.set(1.0);
                layers[next].1.set(0.0);
                return;
            }
            let (ms, easing) = timed(tokens::Timing::WORD_IN);
            layers[next].0.set(0.0);
            layers[next].1.set(distance);
            layers[next].0.timing(1.0, ms, easing);
            layers[next].1.timing(0.0, ms, easing);
            let (ms, easing) = timed(tokens::Timing::WORD_OUT);
            layers[last].0.timing(0.0, ms, easing);
            layers[last].1.timing(-distance, ms, easing);
        });
    });
    view()
        .grid()
        .overflow_hidden()
        .accessibility_elements_hidden(true)
        .children(layers.into_iter().zip(WORDS).enumerate().map(move |(i, ((opacity, y), word))| {
            view()
                .col_start(1)
                .row_start(1)
                .items_start()
                .test_id(&format!("thinking-{word}"))
                .accessibility_state(move || AccessibilityState {
                    selected: shown.get() == i,
                    ..AccessibilityState::default()
                })
                .bind_opacity(&opacity)
                .bind_translate_y(&y)
                .child(shimmer(move || {
                    typed(text(word), TextRole::Body, Weight::NORMAL).whitespace_nowrap()
                }))
        }))
}

/// The props of [`ThinkingIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingIndicatorProps {
    /// Show the morphing glyph before the word.
    #[prop(default = true)]
    pub show_icon: Prop<bool>,
    /// Size step. Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
}

/// A status line with a glyph morphing between a circle and an infinity sign,
/// and a shimmering word that rotates.
#[component]
pub fn ThinkingIndicator(props: ThinkingIndicatorProps) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let side = move || match size() {
        Size::Default => 20.0,
        Size::Compact => 18.0,
    };
    let show_icon = props.show_icon;
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(8.0))
        .role(AccessibilityRole::Status)
        .label(LABEL)
        .child(when(
            move || show_icon.get(),
            move || {
                view()
                    .flex_shrink_0()
                    .text_color(color(|p| p.muted_foreground))
                    .accessibility_elements_hidden(true)
                    .test_id("thinking-glyph")
                    .child(morphing(side))
            },
        ))
        .child(words(rotating()))
}
