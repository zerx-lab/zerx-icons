//! 组件内部用的图标,与 `packages/ui-core/src/glyphs.ts` 同名、同路径、同网格(24×24)。
//! 只描边:圆头线帽与圆角连接,线宽按网格单位计(默认 1.5,随尺寸缩放),颜色跟随文字颜色。
//! 改图标时先改 `glyphs.ts`,再改这里。
//!
//! Rust 里用 [`glyph`] / [`glyph_with`];TSX 里用 [`Icon`]。子树里的图标线宽可由
//! [`stroke_scope`] 统一控制(按钮悬停时变粗靠它)。

use nsh_core::SvgPaint;
use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::element::{CanvasView, Painter};
use nsh_core::prelude::*;

use crate::theme::sizes;

/// 图标网格的边长。
pub const GRID: f32 = 24.0;
/// 默认线宽,按网格单位计。
pub const STROKE_WIDTH: f32 = 1.5;

macro_rules! glyphs {
    ($($variant:ident [$($path:literal),+ $(,)?])+) => {
        /// 一个内部图标。名字是 `glyphs.ts` 里的名字(TSX 里写法相同)。
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
        pub enum Glyph {
            $($variant,)+
        }

        impl Glyph {
            /// 全部图标。
            pub const ALL: &[Glyph] = &[$(Glyph::$variant,)+];

            /// 网格坐标下的 SVG 路径。
            pub fn paths(self) -> &'static [&'static str] {
                match self {
                    $(Glyph::$variant => &[$($path),+],)+
                }
            }
        }
    };
}

glyphs! {
    Check ["M5 12.5l4.5 4.5L19 7.5"]
    ChevronDown ["M6 9l6 6 6-6"]
    ChevronRight ["M9 6l6 6-6 6"]
    ChevronLeft ["M15 6l-6 6 6 6"]
    ChevronUp ["M6 15l6-6 6 6"]
    ChevronsUpDown ["M8 9l4-4 4 4", "M8 15l4 4 4-4"]
    Close ["M6 6l12 12", "M18 6L6 18"]
    Plus ["M12 5v14", "M5 12h14"]
    Minus ["M5 12h14"]
    Search ["M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0z", "M15.2 15.2L20 20"]
    Copy [
        "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
        "M5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1",
    ]
    ArrowUp ["M12 19V5", "M6 11l6-6 6 6"]
    ArrowRight ["M5 12h14", "M13 6l6 6-6 6"]
    ArrowLeft ["M19 12H5", "M11 6l-6 6 6 6"]
    ArrowDown ["M12 5v14", "M6 13l6 6 6-6"]
    CornerDownLeft ["M9 10l-5 5 5 5", "M20 4v7a4 4 0 0 1-4 4H4"]
    CornerDownRight ["M15 10l5 5-5 5", "M4 4v7a4 4 0 0 0 4 4h12"]
    Stop [
        "M8 7h8a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1z",
        "M8.25 8.25h7.5v7.5h-7.5z",
        "M9.5 9.5h5v5h-5z",
        "M10.75 10.75h2.5v2.5h-2.5z",
        "M12 12h.01",
    ]
    Spinner ["M20 12a8 8 0 1 1-8-8"]
    Circle ["M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0z"]
    Dot [
        "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
        "M13.75 12a1.75 1.75 0 1 1-3.5 0 1.75 1.75 0 0 1 3.5 0z",
        "M12.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
    ]
    Dots [
        "M5.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M12.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M19.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
    ]
    Clock ["M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z", "M12 7v5l3 2"]
    Sliders ["M4 8h9", "M17 8h3", "M15 6v4", "M4 16h3", "M11 16h9", "M9 14v4"]
    Calendar [
        "M6 5h12a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z",
        "M4 10h16",
        "M8 3v4",
        "M16 3v4",
    ]
    Eyedropper [
        "M10.5 6.5l7 7",
        "M2 22s4.5-.5 7-3L21 7a2.83 2.83 0 1 0-4-4L5 15c-2.5 2.5-3 7-3 7z",
    ]
    Paperclip ["M19 11.5l-6.8 6.8a4.2 4.2 0 0 1-6-6L13 5.5a2.8 2.8 0 0 1 4 4l-6.8 6.8a1.4 1.4 0 0 1-2-2L14.5 8"]
    File ["M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5z", "M13.5 3v4.5H18"]
    Image [
        "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z",
        "M10.5 9a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0z",
        "M20 15l-4.5-4.5L6 20",
    ]
    Sidebar ["M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z", "M9.5 4v16"]
    ExternalLink [
        "M14 4h6v6",
        "M20 4l-9 9",
        "M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4",
    ]
    Trash [
        "M4 7h16",
        "M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2",
        "M6 7l.9 12.1a2 2 0 0 0 2 1.9h6.2a2 2 0 0 0 2-1.9L18 7",
        "M10 11v6",
        "M14 11v6",
    ]
    Pencil ["M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1z", "M13.5 6.5l3 3"]
    Grip [
        "M9.5 6a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M15.5 6a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M9.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M15.5 12a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M9.5 18a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
        "M15.5 18a0.5 0.5 0 1 1-1 0 0.5 0.5 0 0 1 1 0z",
    ]
    Pin ["M9 4h6", "M10 4v6l-3 3.5V15h10v-1.5L14 10V4", "M12 15v6"]
    Eye [
        "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6z",
        "M14.5 12a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z",
    ]
    EyeOff [
        "M9.9 6.3A9.4 9.4 0 0 1 12 6c5.5 0 9 6 9 6a17 17 0 0 1-2.4 3.1",
        "M6.1 7.7C4.1 9.4 3 12 3 12s3.5 6 9 6a9 9 0 0 0 4-.9",
        "M10.2 10.2a2.5 2.5 0 0 0 3.6 3.6",
        "M4 4l16 16",
    ]
    Filter ["M4 5h16l-6 7v6l-4 2v-8z"]
    Sort ["M8 5v14", "M4.5 15.5L8 19l3.5-3.5", "M16 19V5", "M12.5 8.5L16 5l3.5 3.5"]
    Columns [
        "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z",
        "M9.33 4v16",
        "M14.67 4v16",
    ]
    Info ["M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z", "M12 11v5", "M12 8h.01"]
    Alert [
        "M10.3 4.9a2 2 0 0 1 3.4 0l7 12.1a2 2 0 0 1-1.7 3H5a2 2 0 0 1-1.7-3z",
        "M12 9.5v4",
        "M12 16.5h.01",
    ]
    CircleAlert ["M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z", "M12 8v4", "M12 16h.01"]
    Success ["M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z", "M8 12.5l2.7 2.7L16 9.8"]
    Undo ["M8 5L4 9l4 4", "M4 9h10.5a5.5 5.5 0 0 1 0 11H11"]
}

#[derive(Clone, Copy)]
struct StrokeContext(AnimatedValue);

/// 给当前组件子树里没指定线宽的图标一个共用线宽(网格单位)。改返回的值,图标跟着变;
/// TSX 子节点里的 [`Icon`] 也读得到。
pub fn stroke_scope() -> AnimatedValue {
    let width = animated_value(STROKE_WIDTH);
    provide_context(StrokeContext(width));
    width
}

#[derive(Clone, Copy)]
struct SizeContext(Memo<f32>);

/// 给当前组件子树里没指定边长的图标一个共用边长;TSX 子节点里的 [`Icon`] 也读得到。
pub fn icon_size_scope(size: impl Fn() -> f32 + 'static) {
    provide_context(SizeContext(computed(size)));
}

/// 一个内部图标:边长是当前区域的图标尺寸,颜色跟随文字颜色。
pub fn glyph(glyph: Glyph) -> CanvasView {
    glyph_with(glyph, None, None)
}

/// 指定边长或线宽(网格单位)的图标;`None` 同 [`glyph`]。画面按这里的边长缩放,
/// 所以改大小要传 `size`,不要在返回值上用样式方法改。
pub fn glyph_with(glyph: Glyph, size: Option<f32>, stroke_width: Option<f32>) -> CanvasView {
    draw(move || glyph.paths(), move || size, move || stroke_width)
}

/// 边长随状态变的内部图标。
pub(crate) fn glyph_sized(
    glyph: Glyph,
    size: impl Fn() -> f32 + Copy + 'static,
    stroke_width: f32,
) -> CanvasView {
    draw(
        move || glyph.paths(),
        move || Some(size()),
        move || Some(stroke_width),
    )
}

/// 调用方给的 24 网格路径画成内部图标的样子。
pub(crate) fn path_glyph(d: impl Fn() -> SharedString + Copy + 'static) -> CanvasView {
    draw(move || [d()], || None, || None)
}

fn draw<P>(
    paths: impl Fn() -> P + 'static,
    size: impl Fn() -> Option<f32> + Copy + 'static,
    stroke_width: impl Fn() -> Option<f32> + 'static,
) -> CanvasView
where
    P: IntoIterator,
    P::Item: AsRef<str>,
{
    let scope = use_context::<StrokeContext>();
    let area = use_context::<SizeContext>();
    let side = move || {
        size().unwrap_or_else(|| area.map_or_else(|| sizes(None).icon, |area| area.0.get()))
    };
    canvas(move || {
        let scale = side() / GRID;
        let painter = Painter::new()
            .scale(scale, scale)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round);
        let painter = match (stroke_width(), scope) {
            (Some(width), _) => painter.line_width(width),
            (None, Some(StrokeContext(width))) => painter.line_width(&width),
            (None, None) => painter.line_width(STROKE_WIDTH),
        };
        paths()
            .into_iter()
            .fold(painter, |painter, d| painter.stroke_svg(d.as_ref()))
    })
    .size(move || -> Length { px(side()).into() })
    .flex_shrink_0()
}

/// The props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// A built-in glyph.
    #[prop(default)]
    pub name: Prop<Option<Glyph>>,
    /// SVG path data on a 24×24 grid, for a shape that is not built in.
    #[prop(default)]
    pub d: Prop<SharedString>,
    /// The side in points; unset follows the control size.
    #[prop(default)]
    pub size: Prop<Option<f32>>,
    /// The stroke width in grid units; unset is 1.5, thicker while a button is hovered.
    #[prop(default)]
    pub stroke_width: Prop<Option<f32>>,
}

/// A stroked icon in the text color.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let IconProps {
        name,
        d,
        size,
        stroke_width,
    } = props;
    draw(
        move || {
            let custom = d.get();
            let built_in = name.get().map_or(&[][..], Glyph::paths);
            built_in
                .iter()
                .map(|path| SharedString::from(*path))
                .chain((!custom.is_empty()).then_some(custom))
        },
        move || size.get(),
        move || stroke_width.get(),
    )
}
