//! 加载指示:两段对称的弧,转得快时拉长、停顿时缩成两点,一圈用 `LOOP_SPIN`。
//! 减少动态效果时放慢一倍,不停。画法与 Web 版 Button 的 spinner 相同(16 网格)。

use std::f32::consts::{PI, TAU};

use nsh_core::SvgPaint;
use nsh_core::canvas::LineCap;
use nsh_core::element::{Animation, CanvasView, Painter, Timing};
use nsh_core::prelude::*;

use crate::theme::reduced_motion;
use crate::tokens;

const GRID: f32 = 16.0;
const RADIUS: f32 = 6.25;
const STROKE: f32 = 1.5;
/// 弧长的一半,占整圈的比例:缩成点时不取 0(圆头线帽要有长度才画得出)。
const MIN_HALF: f32 = 0.00005;
const MAX_HALF: f32 = 0.13;

/// 边长 `size()` 的 spinner,颜色跟随文字颜色。挂载即转,随所在组件一起销毁。
pub fn spinner(size: impl Fn() -> f32 + 'static) -> CanvasView {
    let token = tokens::Timing::LOOP_SPIN;
    let slow = if reduced_motion() { 2.0 } else { 1.0 };
    let turn = token.duration.as_secs_f32() * 1000.0 * slow;
    let easing = match token.curve {
        tokens::Curve::Bezier([x1, y1, x2, y2]) => Easing::Bezier(x1, y1, x2, y2),
        tokens::Curve::Spring { .. } => Easing::Linear,
    };

    let angle = animated_value(0.0);
    let start = animated_value(-MIN_HALF * TAU);
    let end = animated_value(MIN_HALF * TAU);
    Animation::timing(&angle, TAU, Timing::new(turn, easing))
        .looped(None)
        .start();
    for (value, side) in [(&start, -TAU), (&end, TAU)] {
        Animation::sequence([
            Animation::timing(value, side * MAX_HALF, Timing::new(turn / 2.0, easing)),
            Animation::timing(value, side * MIN_HALF, Timing::new(turn / 2.0, easing)),
        ])
        .looped(None)
        .start();
    }

    canvas(move || {
        let side = size();
        Painter::new()
            .scale(side / GRID, side / GRID)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_width(STROKE)
            .line_cap(LineCap::Round)
            .translate(GRID / 2.0, GRID / 2.0)
            .rotate(&angle)
            .begin_path()
            .arc(0.0, 0.0, RADIUS, &start, &end)
            .stroke()
            .rotate(PI)
            .begin_path()
            .arc(0.0, 0.0, RADIUS, &start, &end)
            .stroke()
    })
    .flex_shrink_0()
}
