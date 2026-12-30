//! 组件内部用的图标,图形与 `packages/ui-core/src/glyphs.ts` 一致:24 网格,只描边,
//! 线宽 1.5,圆头线帽与圆角连接。颜色跟随文字颜色。按钮的 loading 圈也在这里。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::fmt::Write as _;
use std::panic::Location;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::animation::cubic_bezier;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, LineCap, LineJoin, ParentElement as _, PathBuilder, PathStyle, Pixels, Refineable as _,
    RenderOnce, SharedString, StrokeOptions, StyleRefinement, Styled, TransformationMatrix, Window,
    canvas, div, point, px,
};

use crate::theme::resolve_size;
use crate::tokens::{Curve, Timing};

/// 静止时的线宽(24 网格里的单位)。
pub(crate) const STROKE_WIDTH: f32 = 1.5;

/// 图标名。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    Check,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    ChevronUp,
    ChevronsUpDown,
    Close,
    Plus,
    Minus,
    Search,
    Copy,
    ArrowUp,
    ArrowRight,
    ArrowLeft,
    ArrowDown,
    Stop,
    Spinner,
    Circle,
    Dot,
    Dots,
    Calendar,
    Eyedropper,
    Paperclip,
    File,
    Image,
    Sidebar,
    ExternalLink,
    Trash,
    Pencil,
    Grip,
    Pin,
    Eye,
    EyeOff,
    Filter,
    Sort,
    Columns,
    Info,
    Alert,
    Success,
    Undo,
    /// 使用者自带的图形:24 网格里的描边路径,每项一条 SVG 路径的 `d`。
    /// 画法与内置图标相同,在按钮里同样随悬停变粗。
    Custom(&'static [&'static str]),
}

const FRAME: &str = "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z";

impl Glyph {
    /// 每一项是一条 SVG 路径的 `d`。
    pub const fn paths(self) -> &'static [&'static str] {
        match self {
            Self::Check => &["M5 12.5l4.5 4.5L19 7.5"],
            Self::ChevronDown => &["M6 9l6 6 6-6"],
            Self::ChevronRight => &["M9 6l6 6-6 6"],
            Self::ChevronLeft => &["M15 6l-6 6 6 6"],
            Self::ChevronUp => &["M6 15l6-6 6 6"],
            Self::ChevronsUpDown => &["M8 9l4-4 4 4", "M8 15l4 4 4-4"],
            Self::Close => &["M6 6l12 12", "M18 6L6 18"],
            Self::Plus => &["M12 5v14", "M5 12h14"],
            Self::Minus => &["M5 12h14"],
            Self::Search => &[
                "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0z",
                "M15.2 15.2L20 20",
            ],
            Self::Copy => &[
                "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
                "M5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1",
            ],
            Self::ArrowUp => &["M12 19V5", "M6 11l6-6 6 6"],
            Self::ArrowRight => &["M5 12h14", "M13 6l6 6-6 6"],
            Self::ArrowLeft => &["M19 12H5", "M11 6l-6 6 6 6"],
            Self::ArrowDown => &["M12 5v14", "M6 13l6 6 6-6"],
            Self::Stop => &[
                "M8 7h8a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1z",
                "M8.25 8.25h7.5v7.5h-7.5z",
                "M9.5 9.5h5v5h-5z",
                "M10.75 10.75h2.5v2.5h-2.5z",
                "M12 12h.01",
            ],
            Self::Spinner => &["M20 12a8 8 0 1 1-8-8"],
            Self::Circle => &["M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"],
            Self::Dot => &[
                "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
                "M13.75 12a1.75 1.75 0 1 1-3.5 0 1.75 1.75 0 0 1 3.5 0z",
                "M12.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
            ],
            Self::Dots => &[
                "M5.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M12.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M19.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
            ],
            Self::Calendar => &[
                "M6 5h12a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z",
                "M4 10h16",
                "M8 3v4",
                "M16 3v4",
            ],
            Self::Eyedropper => &[
                "M12.5 6.5l5 5",
                "M14.5 8.5l3-3a2.12 2.12 0 0 1 3 3l-3 3",
                "M13.5 7.5L5 16v3h3l8.5-8.5",
            ],
            Self::Paperclip => &[
                "M19 11.5l-6.8 6.8a4.2 4.2 0 0 1-6-6L13 5.5a2.8 2.8 0 0 1 4 4l-6.8 6.8a1.4 1.4 0 0 1-2-2L14.5 8",
            ],
            Self::File => &[
                "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5z",
                "M13.5 3v4.5H18",
            ],
            Self::Image => &[
                FRAME,
                "M10.5 9a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0z",
                "M20 15l-4.5-4.5L6 20",
            ],
            Self::Sidebar => &[FRAME, "M9.5 4v16"],
            Self::ExternalLink => &[
                "M14 4h6v6",
                "M20 4l-9 9",
                "M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4",
            ],
            Self::Trash => &[
                "M4 7h16",
                "M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2",
                "M6 7l.9 12.1a2 2 0 0 0 2 1.9h6.2a2 2 0 0 0 2-1.9L18 7",
                "M10 11v6",
                "M14 11v6",
            ],
            Self::Pencil => &[
                "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1z",
                "M13.5 6.5l3 3",
            ],
            Self::Grip => &[
                "M9.5 6a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M15.5 6a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M9.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M15.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M9.5 18a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
                "M15.5 18a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
            ],
            Self::Pin => &["M9 4h6", "M10 4v6l-3 3.5V15h10v-1.5L14 10V4", "M12 15v6"],
            Self::Eye => &[
                "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6z",
                "M14.5 12a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z",
            ],
            Self::EyeOff => &[
                "M9.9 6.3A9.4 9.4 0 0 1 12 6c5.5 0 9 6 9 6a17 17 0 0 1-2.4 3.1",
                "M6.1 7.7C4.1 9.4 3 12 3 12s3.5 6 9 6a9 9 0 0 0 4-.9",
                "M10.2 10.2a2.5 2.5 0 0 0 3.6 3.6",
                "M4 4l16 16",
            ],
            Self::Filter => &["M4 5h16l-6 7v6l-4 2v-8z"],
            Self::Sort => &[
                "M8 5v14",
                "M4.5 15.5L8 19l3.5-3.5",
                "M16 19V5",
                "M12.5 8.5L16 5l3.5 3.5",
            ],
            Self::Columns => &[FRAME, "M9.33 4v16", "M14.67 4v16"],
            Self::Info => &[
                "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
                "M12 11v5",
                "M12 8h.01",
            ],
            Self::Alert => &[
                "M10.3 4.9a2 2 0 0 1 3.4 0l7 12.1a2 2 0 0 1-1.7 3H5a2 2 0 0 1-1.7-3z",
                "M12 9.5v4",
                "M12 16.5h.01",
            ],
            Self::Success => &[
                "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
                "M8 12.5l2.7 2.7L16 9.8",
            ],
            Self::Undo => &["M8 5L4 9l4 4", "M4 9h10.5a5.5 5.5 0 0 1 0 11H11"],
            Self::Custom(paths) => paths,
        }
    }
}

/// 一个图标元素。默认边长是当前区域的图标尺寸,颜色跟随文字颜色;两者都可用样式方法改。
pub fn glyph(glyph: Glyph) -> GlyphIcon {
    GlyphIcon {
        glyph,
        angle: 0.0,
        stroke_width: None,
        style: StyleRefinement::default(),
    }
}

#[derive(IntoElement)]
pub struct GlyphIcon {
    glyph: Glyph,
    /// 顺时针旋转角度(度),只影响绘制。
    angle: f32,
    stroke_width: Option<f32>,
    style: StyleRefinement,
}

impl GlyphIcon {
    /// 绕中心顺时针旋转,单位是度;只影响绘制,不影响布局。
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// 固定线宽;不传时静止 1.5,在按钮里随悬停变粗。
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(width);
        self
    }
}

impl Styled for GlyphIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GlyphIcon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let unsized_ = self.style.size.width.is_none() && self.style.size.height.is_none();
        let mut root = div().flex_shrink_0();
        root.style().refine(&self.style);
        if unsized_ {
            root = root.size(px(resolve_size(None, cx).sizes().icon));
        }
        let (glyph, explicit, angle) = (self.glyph, self.stroke_width, self.angle);
        root.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    let width = explicit.unwrap_or_else(|| STROKE.get());
                    let (path, svg) = svg_for(glyph, width);
                    let color = window.text_style().color;
                    let mut transform = TransformationMatrix::unit();
                    if angle != 0.0 {
                        let center = bounds.center().scale(window.scale_factor());
                        transform = transform
                            .translate(center)
                            .rotate(gpui_kit::radians(angle.to_radians()))
                            .translate(point(-center.x, -center.y));
                    }
                    // 只在图集分配失败时出错,这一帧不画即可。
                    let _ = window.paint_svg(
                        bounds,
                        path,
                        Some(svg.as_bytes()),
                        transform,
                        color,
                        cx,
                    );
                },
            )
            .size_full(),
        )
    }
}

thread_local! {
    static STROKE: Cell<f32> = const { Cell::new(STROKE_WIDTH) };
    /// (图标, 线宽×20) → 图集键与 SVG。线宽过渡只会产生几档,所以不设上限。
    static SVGS: RefCell<HashMap<(Glyph, u16), (SharedString, Rc<str>)>> = RefCell::default();
}

fn svg_for(glyph: Glyph, width: f32) -> (SharedString, Rc<str>) {
    let step = (width * 20.0).round() as u16;
    SVGS.with_borrow_mut(|cache| {
        cache
            .entry((glyph, step))
            .or_insert_with(|| {
                let width = f32::from(step) / 20.0;
                let mut svg = format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round">"##
                );
                for d in glyph.paths() {
                    let _ = write!(svg, r#"<path d="{d}"/>"#);
                }
                svg.push_str("</svg>");
                (format!("zx-glyph/{glyph:?}/{step}").into(), svg.into())
            })
            .clone()
    })
}

/// 让子树里没指定线宽的图标用 `width`。按钮悬停时图标变粗靠它,包括使用者自己放进去的图标。
pub(crate) fn stroke_scope(width: f32, child: impl IntoElement) -> StrokeScope {
    StrokeScope {
        width,
        child: child.into_any_element(),
    }
}

pub(crate) struct StrokeScope {
    width: f32,
    child: AnyElement,
}

impl Element for StrokeScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let outer = STROKE.replace(self.width);
        self.child.paint(window, cx);
        STROKE.set(outer);
    }
}

/// 加载圈某一时刻的形状。弧长按整圈 100 计,两段弧对称。
#[derive(Clone, Copy, Debug, PartialEq)]
struct SpinnerFrame {
    /// 整体转角,度。
    turn: f32,
    start: f32,
    length: f32,
}

/// 转一圈用 `loop-spin`;减少动态效果时慢一倍,不停。
fn spinner_frame(elapsed: Duration, reduced: bool) -> SpinnerFrame {
    let Timing { duration, curve } = Timing::LOOP_SPIN;
    let Curve::Bezier([x1, y1, x2, y2]) = curve else {
        unreachable!("loop-spin 是贝塞尔曲线");
    };
    let ease = cubic_bezier(x1, y1, x2, y2);
    let period = if reduced { duration * 2 } else { duration };
    let t = (elapsed.as_secs_f32() / period.as_secs_f32()).fract();
    // 前半圈拉长,后半圈缩回两点。
    let stretch = if t < 0.5 {
        ease(t * 2.0)
    } else {
        1.0 - ease(t * 2.0 - 1.0)
    };
    SpinnerFrame {
        turn: ease(t) * 360.0,
        start: 25.0 + (12.0 - 25.0) * stretch,
        length: 0.01 + (26.0 - 0.01) * stretch,
    }
}

/// 按钮的 loading 圈,边长同图标。坐标按 16 网格:圆心 (8, 8),半径 6.25。
#[derive(IntoElement)]
pub(crate) struct Spinner;

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let started = window.use_keyed_state("zx-spinner", cx, |_, cx| {
            cx.background_executor().now()
        });
        let elapsed = cx
            .background_executor()
            .now()
            .saturating_duration_since(*started.read(cx));
        let frame = spinner_frame(elapsed, cx.reduce_motion());
        window.request_animation_frame();
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint_spinner(frame, bounds, window),
        )
        .size(px(resolve_size(None, cx).sizes().icon))
        .flex_shrink_0()
    }
}

fn paint_spinner(frame: SpinnerFrame, bounds: Bounds<Pixels>, window: &mut Window) {
    let scale = bounds.size.width.as_f32() / 16.0;
    let radius = 6.25 * scale;
    let center = bounds.center();
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: STROKE_WIDTH * scale,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    }));
    let at = |angle: f32, along: f32| {
        // `along` 是沿切线方向的偏移,给贝塞尔控制点用。
        let (sin, cos) = angle.sin_cos();
        point(
            center.x + px(radius * cos - along * sin),
            center.y + px(radius * sin + along * cos),
        )
    };
    // 每段弧不超过 94°,一条三次贝塞尔足够。
    let sweep = frame.length / 100.0 * TAU;
    let handle = 4.0 / 3.0 * (sweep / 4.0).tan() * radius;
    for half in [0.0, 50.0] {
        // 路径起点在 3 点钟方向,整体转 -90° 后从 12 点开始。
        let from = (frame.start + half) / 100.0 * TAU - FRAC_PI_2 + frame.turn.to_radians();
        let to = from + sweep;
        path.move_to(at(from, 0.0));
        path.cubic_bezier_to(at(to, 0.0), at(from, handle), at(to, -handle));
    }
    let color = window.text_style().color;
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_breathes_between_two_dots_and_two_arcs() {
        let start = spinner_frame(Duration::ZERO, false);
        assert_eq!((start.turn, start.start, start.length), (0.0, 25.0, 0.01));
        let half = spinner_frame(Duration::from_millis(500), false);
        assert!((half.turn - 180.0).abs() < 1.0);
        assert!((half.start - 12.0).abs() < 0.1);
        assert!((half.length - 26.0).abs() < 0.1);
    }

    #[test]
    fn spinner_runs_at_half_speed_under_reduced_motion() {
        let slow = spinner_frame(Duration::from_millis(1000), true);
        let normal = spinner_frame(Duration::from_millis(500), false);
        assert!((slow.turn - normal.turn).abs() < 0.01);
        assert!((slow.length - normal.length).abs() < 0.01);
    }
}
