//! 取色器:饱和度/明度方块、色相与透明度滑轨、格式菜单、通道输入与色板,可内嵌也可弹出。
//! 手感记录见 `components/color-picker/craft.md`,换算在 [`crate::color`]。
//! 色板只接受 hex、`rgb()`、`hsl()`、`oklch()`;命名色无法解析。
//! 屏幕取色只在提供 `EyeDropper` 的浏览器(wasm)里出现。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::actions::{SelectDown, SelectUp};
use gpui_kit::base::input::{
    Escape, InputAccessibility, InputBase, InputMode, InputState, MoveDown, MoveEnd, MoveHome,
    MoveUp,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, Corners, CursorStyle, Div, ElementId, Entity,
    FocusHandle, Focusable as _, Hsla, KeyDownEvent, MouseButton, Pixels, Role, SharedString,
    StyleRefinement, TextAlign, Window, canvas, div, fill, linear_color_stop, linear_gradient,
    point, px, size,
};

use crate::color::{
    ChannelSpec, ColorChannel, ColorFormat, ColorState, Hsva, ParsedColor, channel_text,
    channel_value, color_channels, format_color, format_hex, hsv_to_rgb, limit_channel,
    normalize_color, parse_color, parse_hsva, parsed_color, set_channel, to_hsva,
};
use crate::dropdown::{DropdownContent, DropdownMenu, DropdownTrigger};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TextSync, sync_text, use_text};
use crate::menu::MenuItem;
use crate::popover::{PanelOptions, measure, use_popover};
use crate::primitives::{Group, Highlight, TextExt as _, TextRole, Tier, ease};
use crate::selection::{Pointer, PointerPhase, pointer_area, tabular_nums};
use crate::slider::Slider;
use crate::theme::{
    ActiveZx as _, Radius, SurfaceExt as _, ZxSize, color, resolve_size, scoped, surface_level,
};
use crate::tooltip::{Tooltip, TooltipGroup};

/// 不传值时的颜色。
const DEFAULT_COLOR: &str = "#6B97FF";
const WIDTH: f32 = 280.0;
const PAD: f32 = 12.0;
const GAP: f32 = 8.0;
const INNER: f32 = WIDTH - PAD * 2.0;
const SQUARE: f32 = 156.0;
const THUMB: f32 = 18.0;
/// 开始横向拖动改数的距离。
const SCRUB_START: f32 = 2.0;
const TOOLTIP_DELAY: Duration = Duration::from_millis(300);

/// 色板里的一格。
#[derive(Clone, Debug, PartialEq)]
pub struct ColorSwatchItem {
    pub color: SharedString,
    /// 有标签时悬停显示提示,也作为可访问名称。
    pub label: Option<SharedString>,
}

impl ColorSwatchItem {
    pub fn new(color: impl Into<SharedString>) -> Self {
        Self {
            color: color.into(),
            label: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl From<&'static str> for ColorSwatchItem {
    fn from(color: &'static str) -> Self {
        Self::new(color)
    }
}

impl From<String> for ColorSwatchItem {
    fn from(color: String) -> Self {
        Self::new(color)
    }
}

type ValueHandler = Rc<dyn Fn(&str, &ParsedColor, &mut Window, &mut App)>;
type FormatHandler = Rc<dyn Fn(ColorFormat, &mut Window, &mut App)>;
type BoolHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Action = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Default)]
struct Options {
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_value_change: Option<ValueHandler>,
    format: Option<ColorFormat>,
    default_format: ColorFormat,
    on_format_change: Option<FormatHandler>,
    swatches: Vec<ColorSwatchItem>,
    hide_eyedropper: bool,
    format_open: Option<bool>,
    default_format_open: bool,
    size: Option<ZxSize>,
}

macro_rules! picker_options {
    () => {
        /// 受控值:任意可解析的颜色写法。
        pub fn value(mut self, value: impl Into<SharedString>) -> Self {
            self.options.value = Some(value.into());
            self
        }

        pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
            self.options.default_value = Some(value.into());
            self
        }

        /// 值按当前格式写出。
        pub fn on_value_change(
            mut self,
            handler: impl Fn(&str, &ParsedColor, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.options.on_value_change = Some(Rc::new(handler));
            self
        }

        pub fn format(mut self, format: impl Into<Option<ColorFormat>>) -> Self {
            self.options.format = format.into();
            self
        }

        pub fn default_format(mut self, format: ColorFormat) -> Self {
            self.options.default_format = format;
            self
        }

        pub fn on_format_change(
            mut self,
            handler: impl Fn(ColorFormat, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.options.on_format_change = Some(Rc::new(handler));
            self
        }

        pub fn swatches<S: Into<ColorSwatchItem>>(
            mut self,
            swatches: impl IntoIterator<Item = S>,
        ) -> Self {
            self.options.swatches = swatches.into_iter().map(Into::into).collect();
            self
        }

        pub fn hide_eyedropper(mut self, hide: bool) -> Self {
            self.options.hide_eyedropper = hide;
            self
        }

        /// 受控的格式菜单开合。
        pub fn format_open(mut self, open: bool) -> Self {
            self.options.format_open = Some(open);
            self
        }

        pub fn default_format_open(mut self, open: bool) -> Self {
            self.options.default_format_open = open;
            self
        }

        pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
            self.options.size = size.into();
            self
        }
    };
}

/// 内嵌的取色面板。
///
/// ```ignore
/// ColorPicker::new("fill").default_value("#6B97FF").swatches(["#000000", "#FF3B30"])
/// ```
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    options: Options,
    style: StyleRefinement,
}

impl ColorPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            style: StyleRefinement::default(),
        }
    }

    picker_options!();
}

impl Styled for ColorPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 触发器上标签的位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorLabelPosition {
    #[default]
    Left,
    Right,
}

/// 点按钮弹出的取色面板。
#[derive(IntoElement)]
pub struct ColorPickerPopover {
    id: ElementId,
    options: Options,
    trigger_label: Option<SharedString>,
    label_position: ColorLabelPosition,
    show_value: bool,
    show_remove: bool,
    on_remove: Option<Action>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<BoolHandler>,
}

impl ColorPickerPopover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Options::default(),
            trigger_label: None,
            label_position: ColorLabelPosition::Left,
            show_value: true,
            show_remove: false,
            on_remove: None,
            open: None,
            default_open: false,
            on_open_change: None,
        }
    }

    picker_options!();

    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    pub fn trigger_label_position(mut self, position: ColorLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn trigger_show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn trigger_show_remove(mut self, show: bool) -> Self {
        self.show_remove = show;
        self
    }

    pub fn on_trigger_remove(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// 一次横向拖动改数。
#[derive(Clone, Copy)]
struct Scrub {
    field: u8,
    last: f32,
    total: f32,
    carry: f32,
    raw: f64,
    moved: bool,
}

struct Model {
    color: Hsva,
    ok_hue: Option<f64>,
    /// 已经看过的受控值。
    seen: Option<SharedString>,
    /// 面板自己刚发出的字符串。
    emitted: Option<SharedString>,
    format: ColorFormat,
    format_open: bool,
    open: bool,
    square: FocusHandle,
    dragging: bool,
    /// 指针悬停处的 `(s, 1 - v)`。
    ghost: Option<(f32, f32)>,
    /// 有草稿的字段(位)。
    dirty: u8,
    focused: Option<u8>,
    /// 本帧同步完文字后全选。
    reselect: Option<u8>,
    scrub: Option<Scrub>,
}

fn use_model(
    id: &ElementId,
    options: &Options,
    default_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Model> {
    let state = window.use_keyed_state(
        ElementId::NamedChild(std::sync::Arc::new(id.clone()), "zx-color".into()),
        cx,
        |_, cx| {
            let initial = options
                .value
                .as_ref()
                .or(options.default_value.as_ref())
                .map_or(DEFAULT_COLOR, |v| v.as_ref());
            Model {
                color: parse_hsva(initial, 0.0).unwrap_or(Hsva {
                    h: 0.0,
                    s: 1.0,
                    v: 1.0,
                    a: 1.0,
                }),
                ok_hue: None,
                seen: options.value.clone(),
                emitted: None,
                format: options.default_format,
                format_open: options.default_format_open,
                open: default_open,
                square: cx.focus_handle().tab_stop(true),
                dragging: false,
                ghost: None,
                dirty: 0,
                focused: None,
                reselect: None,
                scrub: None,
            }
        },
    );
    // 受控值变了才同步。自己发出的字符串回传时不重新解析(取整会让拇指跳动、色相丢失),
    // 解析不了的值忽略。
    if let Some(value) = &options.value
        && state.read(cx).seen.as_ref() != Some(value)
    {
        state.update(cx, |model, _| {
            if model.emitted.as_ref() != Some(value)
                && let Some(color) = parse_hsva(value, model.color.h)
            {
                model.color = color;
                model.ok_hue = None;
                model.emitted = None;
            }
            model.seen = Some(value.clone());
        });
    }
    state
}

/// 面板里事件处理共用的东西。
#[derive(Clone)]
struct Controller {
    state: Entity<Model>,
    format: ColorFormat,
    on_value_change: Option<ValueHandler>,
}

impl Controller {
    /// 拖动中一帧里可能连着改几次,下一次要接着上一次的结果算。
    fn latest(&self, cx: &App) -> ColorState {
        let model = self.state.read(cx);
        ColorState {
            color: model.color,
            ok_hue: model.ok_hue,
        }
    }

    fn change(&self, next: ColorState, window: &mut Window, cx: &mut App) {
        let value: SharedString = format_color(next.color, self.format, next.ok_hue).into();
        self.state.update(cx, |model, cx| {
            model.color = next.color;
            model.ok_hue = next.ok_hue;
            model.emitted = Some(value.clone());
            cx.notify();
        });
        if let Some(handler) = &self.on_value_change {
            handler(&value, &parsed_color(next.color, next.ok_hue), window, cx);
        }
    }

    /// 色板与屏幕取色:灰阶的 `hsl()` 自带色相 0,不能盖掉当前色相。
    fn pick(&self, input: &str, window: &mut Window, cx: &mut App) {
        if let Some(mut parsed) = parse_color(input) {
            parsed.hue = None;
            let keep = self.state.read(cx).color.h;
            self.change(
                ColorState {
                    color: to_hsva(parsed, keep),
                    ok_hue: None,
                },
                window,
                cx,
            );
        }
    }

    fn channel(&self, spec: &ChannelSpec, value: f64, window: &mut Window, cx: &mut App) {
        let next = set_channel(self.latest(cx), spec, value);
        self.change(next, window, cx);
    }
}

fn child_id(state: &Entity<Model>, name: &'static str, index: usize) -> ElementId {
    ElementId::NamedInteger(name.into(), state.entity_id().as_u64() << 10 | index as u64)
}

fn hsla_of(color: Hsva) -> Hsla {
    let rgb = hsv_to_rgb(color.h, color.s, color.v);
    Hsla::from(gpui_kit::Rgba {
        r: rgb.r as f32,
        g: rgb.g as f32,
        b: rgb.b as f32,
        a: color.a as f32,
    })
}

fn pure_hue(degrees: f64) -> Hsla {
    gpui_kit::hsla((degrees / 360.0) as f32, 1.0, 0.5, 1.0)
}

/// 与 CSS 一样在 sRGB 里过渡的横向色带。gpui 的渐变按线性光插值,
/// 中间色会偏,这里每两个色标之间切成 `steps` 段逼近。
fn paint_ramp(
    bounds: Bounds<Pixels>,
    radius: Pixels,
    stops: &[Hsla],
    steps: usize,
    window: &mut Window,
) {
    let segments = (stops.len() - 1) * steps;
    let width = f32::from(bounds.size.width);
    let edge = |index: usize| px((width * index as f32 / segments as f32).round());
    let at = |index: usize| {
        let pair = (index / steps).min(stops.len() - 2);
        let t = (index - pair * steps) as f32 / steps as f32;
        let (a, b) = (stops[pair].to_rgb(), stops[pair + 1].to_rgb());
        Hsla::from(gpui_kit::Rgba {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
            a: a.a + (b.a - a.a) * t,
        })
    };
    for index in 0..segments {
        let (from, to) = (edge(index), edge(index + 1));
        let segment = Bounds::new(
            bounds.origin + point(from, px(0.)),
            size(to - from, bounds.size.height),
        );
        let left = if index == 0 { radius } else { px(0.) };
        let right = if index + 1 == segments {
            radius
        } else {
            px(0.)
        };
        let background = linear_gradient(
            90.0,
            linear_color_stop(at(index), 0.0),
            linear_color_stop(at(index + 1), 1.0),
        );
        window.paint_quad(fill(segment, background).corner_radii(Corners {
            top_left: left,
            bottom_left: left,
            top_right: right,
            bottom_right: right,
        }));
    }
}

/// 8px 格子的棋盘格,按圆角逐列裁掉。
fn paint_checker(bounds: Bounds<Pixels>, radius: Pixels, a: Hsla, b: Hsla, window: &mut Window) {
    let radius = radius.min(bounds.size.height / 2.0).min(bounds.size.width / 2.0);
    window.paint_quad(fill(bounds, a).corner_radii(radius));
    const CELL: f32 = 4.0;
    let (width, height) = (
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    );
    let r = f32::from(radius);
    let inset = |x: f32| {
        let from_edge = x.min(width - x);
        if from_edge >= r {
            0.0
        } else {
            r - (r * r - (r - from_edge).powi(2)).max(0.0).sqrt()
        }
    };
    let mut quad = |x: f32, y: f32, w: f32, h: f32| {
        window.paint_quad(fill(
            Bounds::new(
                bounds.origin + point(px(x), px(y)),
                size(px(w), px(h)),
            ),
            b,
        ));
    };
    let columns = (width / CELL).ceil() as usize;
    let rows = (height / CELL).ceil() as usize;
    for column in 0..columns {
        let x = column as f32 * CELL;
        let w = CELL.min(width - x);
        for row in (0..rows).filter(|row| (row + column) % 2 == 0) {
            let y = row as f32 * CELL;
            let h = CELL.min(height - y);
            if x >= r && x + w <= width - r || y >= r && y + h <= height - r {
                quad(x, y, w, h);
                continue;
            }
            // 圆角里按 1px 列裁。
            let mut at = x;
            while at < x + w {
                let step = 1.0_f32.min(x + w - at);
                let cut = inset(at + step / 2.0);
                let (top, bottom) = (y.max(cut), (y + h).min(height - cut));
                if bottom > top {
                    quad(at, top, step, bottom - top);
                }
                at += step;
            }
        }
    }
}

/// 棋盘格上的一块颜色;半透明色才露出格子和内描边。
fn swatch_face(value: Option<Hsla>, radius: Pixels, cx: &App) -> Div {
    let palette = cx.zx().colors();
    let (a, b) = (color(palette.checker_a), color(palette.checker_b));
    let translucent = value.is_none_or(|value| value.a < 1.0);
    div()
        .relative()
        .flex_shrink_0()
        .rounded(radius)
        .when(translucent, |d| {
            d.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_checker(bounds, radius, a, b, window),
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(radius)
                    .border_1()
                    .border_color(gpui_kit::hsla(0.0, 0.0, 0.5, 0.25)),
            )
        })
        .when_some(value, |d, value| {
            d.child(div().absolute().size_full().rounded(radius).bg(value))
        })
}

fn parsed_hsla(input: &str) -> Option<Hsla> {
    parse_hsva(input, 0.0).map(hsla_of)
}

fn square(
    controller: &Controller,
    focused_ring: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = &controller.state;
    let model = state.read(cx);
    let (value, ghost, focus) = (model.color, model.ghost, model.square.clone());
    let theme = cx.zx();
    let radius = px(if theme.radius() == Radius::Pill {
        12.0
    } else {
        0.0
    });
    let dot = px(if theme.radius() == Radius::Sharp {
        0.0
    } else {
        THUMB / 2.0
    });
    let ring = color(theme.colors().focus_ring);
    let opaque = hsla_of(Hsva { a: 1.0, ..value });
    let white = gpui_kit::white();
    let black = gpui_kit::black();
    let pure = pure_hue(value.h);
    // 白到纯色相的横向色带,上面盖一层由透明到黑的纵向渐变。
    let field = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            paint_ramp(bounds, radius, &[white, pure], 8, window);
            let shade = linear_gradient(
                0.0,
                linear_color_stop(black, 0.0),
                linear_color_stop(black.opacity(0.0), 1.0),
            );
            window.paint_quad(fill(bounds, shade).corner_radii(radius));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let circle = |x: f32, y: f32| {
        div()
            .absolute()
            .left(px(x * INNER - THUMB / 2.0))
            .top(px(y * SQUARE - THUMB / 2.0))
            .size(px(THUMB))
            .rounded(dot)
    };
    let shadow = |alpha: f32| {
        vec![BoxShadow {
            color: black.opacity(alpha),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
            inset: false,
        }]
    };
    let surface = div()
        .id(child_id(state, "zx-color-square", 0))
        .debug_selector(|| "zx-color-square".into())
        .track_focus(&focus)
        .role(Role::Application)
        .aria_label("Saturation and brightness")
        .relative()
        .h(px(SQUARE))
        .w(px(INNER))
        .cursor(CursorStyle::Crosshair)
        .child(field)
        .when(focused_ring, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(-2.))
                    .bottom(px(-2.))
                    .left(px(-2.))
                    .right(px(-2.))
                    .border_2()
                    .border_color(ring)
                    .rounded(radius),
            )
        })
        .child(
            circle(value.s as f32, 1.0 - value.v as f32)
                .border_1()
                .border_color(white)
                .bg(opaque)
                .shadow(shadow(1.0)),
        )
        .children(ghost.map(|(x, y)| {
            circle(x, y)
                .border_2()
                .border_color(white.opacity(0.55))
                .shadow(shadow(0.2))
        }))
        .on_key_down({
            let controller = controller.clone();
            move |event: &KeyDownEvent, window, cx| {
                let step = if event.keystroke.modifiers.shift {
                    0.1
                } else {
                    0.01
                };
                let ColorState { mut color, ok_hue } = controller.latest(cx);
                match event.keystroke.key.as_str() {
                    "left" => color.s -= step,
                    "right" => color.s += step,
                    "up" => color.v += step,
                    "down" => color.v -= step,
                    _ => return,
                }
                cx.stop_propagation();
                window.prevent_default();
                color.s = color.s.clamp(0.0, 1.0);
                color.v = color.v.clamp(0.0, 1.0);
                controller.change(ColorState { color, ok_hue }, window, cx);
            }
        });
    let handler = {
        let controller = controller.clone();
        move |pointer: Pointer, window: &mut Window, cx: &mut App| {
            let x = (pointer.x() / f32::from(pointer.bounds.size.width)).clamp(0.0, 1.0);
            let y = (f32::from(pointer.position.y - pointer.bounds.top())
                / f32::from(pointer.bounds.size.height))
            .clamp(0.0, 1.0);
            let state = &controller.state;
            let set_drag = |cx: &mut App, dragging: bool, ghost: Option<(f32, f32)>| {
                state.update(cx, |model, cx| {
                    model.dragging = dragging;
                    model.ghost = ghost;
                    cx.notify();
                })
            };
            let drag = |window: &mut Window, cx: &mut App| {
                let ColorState { color, ok_hue } = controller.latest(cx);
                let color = Hsva {
                    s: f64::from(x),
                    v: f64::from(1.0 - y),
                    ..color
                };
                controller.change(ColorState { color, ok_hue }, window, cx);
            };
            match pointer.phase {
                PointerPhase::Down => {
                    let focus = state.read(cx).square.clone();
                    window.focus(&focus, cx);
                    window.prevent_default();
                    set_drag(cx, true, None);
                    drag(window, cx);
                }
                PointerPhase::Move if state.read(cx).dragging => drag(window, cx),
                PointerPhase::Hover => set_drag(cx, false, Some((x, y))),
                PointerPhase::Leave => set_drag(cx, false, None),
                PointerPhase::Up | PointerPhase::Cancel => set_drag(cx, false, None),
                PointerPhase::Move => {}
            }
        }
    };
    pointer_area(
        child_id(state, "zx-color-square-area", 0),
        surface,
        handler,
        window,
        cx,
    )
    .into_any_element()
}

fn sliders(controller: &Controller, cx: &mut App) -> [AnyElement; 2] {
    let state = &controller.state;
    let value = state.read(cx).color;
    let palette = cx.zx().colors();
    let (a, b) = (color(palette.checker_a), color(palette.checker_b));
    let border = gpui_kit::white().opacity(0.9);
    let opaque = hsla_of(Hsva { a: 1.0, ..value });

    let hue = Slider::new(child_id(state, "zx-color-hue", 0))
        .size(ZxSize::Compact)
        .label("Hue")
        .min(0.0)
        .max(360.0)
        .step(1.0)
        .hide_fill(true)
        .value(value.h.round())
        .color_track(|bounds, radius, window| {
            let stops: [Hsla; 7] = std::array::from_fn(|index| pure_hue(60.0 * index as f64));
            paint_ramp(bounds, radius, &stops, 4, window);
        })
        .thumb_color(pure_hue(value.h))
        .thumb_border_color(border)
        .on_value_change({
            let controller = controller.clone();
            move |next, window, cx| {
                let mut color = controller.latest(cx).color;
                color.h = next.start();
                controller.change(
                    ColorState {
                        color,
                        ok_hue: None,
                    },
                    window,
                    cx,
                );
            }
        });

    let alpha = Slider::new(child_id(state, "zx-color-alpha", 0))
        .size(ZxSize::Compact)
        .label("Alpha")
        .min(0.0)
        .max(100.0)
        .step(1.0)
        .hide_fill(true)
        .value((value.a * 100.0).round())
        .color_track(move |bounds, radius, window| {
            paint_checker(bounds, radius, a, b, window);
            let background = linear_gradient(
                90.0,
                linear_color_stop(opaque.opacity(0.0), 0.0),
                linear_color_stop(opaque, 0.98),
            );
            window.paint_quad(fill(bounds, background).corner_radii(radius));
        })
        .thumb_color(opaque)
        .thumb_border_color(border)
        .on_value_change({
            let controller = controller.clone();
            move |next, window, cx| {
                let ColorState { mut color, ok_hue } = controller.latest(cx);
                color.a = next.start() / 100.0;
                controller.change(ColorState { color, ok_hue }, window, cx);
            }
        });

    [hue.into_any_element(), alpha.into_any_element()]
}

#[cfg(target_family = "wasm")]
fn eyedropper_supported() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &"EyeDropper".into()).unwrap_or(false)
}

#[cfg(not(target_family = "wasm"))]
fn eyedropper_supported() -> bool {
    false
}

#[cfg(target_family = "wasm")]
fn pick_screen_color(controller: Controller, window: &mut Window, cx: &mut App) {
    use wasm_bindgen::JsCast as _;

    let open = || -> Result<js_sys::Promise, wasm_bindgen::JsValue> {
        let constructor = js_sys::Reflect::get(&js_sys::global(), &"EyeDropper".into())?;
        let dropper = js_sys::Reflect::construct(
            constructor.unchecked_ref::<js_sys::Function>(),
            &js_sys::Array::new(),
        )?;
        let open = js_sys::Reflect::get(&dropper, &"open".into())?;
        Ok(open
            .unchecked_ref::<js_sys::Function>()
            .call0(&dropper)?
            .unchecked_into())
    };
    let Ok(promise) = open() else { return };
    window
        .spawn(cx, async move |cx| {
            // 用户取消时 Promise 被拒绝。
            let Ok(result) = wasm_bindgen_futures::JsFuture::from(promise).await else {
                return;
            };
            let Some(hex) = js_sys::Reflect::get(&result, &"sRGBHex".into())
                .ok()
                .and_then(|value| value.as_string())
            else {
                return;
            };
            let _ = cx.update(|window, cx| controller.pick(&hex, window, cx));
        })
        .detach();
}

#[cfg(not(target_family = "wasm"))]
fn pick_screen_color(_: Controller, _: &mut Window, _: &mut App) {}

/// 格式按钮与屏幕取色按钮共用的外观。
fn row_button(state: &Entity<Model>, name: &'static str, open: bool, cx: &App) -> gpui_kit::Stateful<Div> {
    let theme = cx.zx();
    let palette = theme.colors();
    let (foreground, hover, active) = (
        color(palette.foreground),
        color(palette.hover),
        color(palette.active),
    );
    div()
        .id(child_id(state, name, 0))
        .flex()
        .flex_shrink_0()
        .items_center()
        .rounded(px(theme.radii().control))
        .cursor_pointer()
        .text_color(color(palette.muted_foreground))
        .when(!open, |d| {
            d.hover(move |s| s.bg(hover).text_color(foreground))
        })
        .when(open, |d| d.bg(active).text_color(foreground))
        .active(move |s| s.bg(active).text_color(foreground))
}

struct Panel {
    controller: Controller,
    swatches: Rc<[ColorSwatchItem]>,
    hide_eyedropper: bool,
    format_open: Option<bool>,
    on_format_change: Option<FormatHandler>,
    controlled_format: bool,
    size: ZxSize,
}

impl Panel {
    fn format_row(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let state = &self.controller.state;
        let format = self.controller.format;
        let open = self.format_open.unwrap_or(state.read(cx).format_open);
        let height = self.size.sizes().control;
        let pad = match self.size {
            ZxSize::Default => 12.0,
            ZxSize::Compact => 10.0,
        };
        let width = (INNER - GAP) / 2.0;
        let turn = ease(
            child_id(state, "zx-color-format-turn", 0),
            if open { 180.0_f32 } else { 0.0 },
            Tier::Moderate,
            window,
            cx,
        );
        let button = row_button(state, "zx-color-format", open, cx)
            .debug_selector(|| "zx-color-format".into())
            .aria_label("Color format")
            .w(px(width))
            .h(px(height))
            .px(px(pad))
            .justify_between()
            .child(format.name())
            .child(glyph(Glyph::ChevronDown).size(px(14.)).rotate(turn));
        let items = ColorFormat::ALL.map(|each| {
            let controller = self.controller.clone();
            let handler = self.on_format_change.clone();
            let controlled = self.controlled_format;
            MenuItem::new(each.name())
                .checked(each == format)
                .unmarked()
                .on_select(move |window, cx| {
                    if !controlled {
                        controller.state.update(cx, |model, cx| {
                            model.format = each;
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &handler {
                        handler(each, window, cx);
                    }
                    // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
                    let latest = controller.latest(cx);
                    Controller {
                        format: each,
                        ..controller.clone()
                    }
                    .change(latest, window, cx);
                })
        });
        let menu = DropdownMenu::new(child_id(state, "zx-color-format-menu", 0))
            .child(DropdownTrigger::element(button))
            .child(
                items
                    .into_iter()
                    .fold(DropdownContent::new().width(px(width)), |content, item| {
                        content.child(item)
                    }),
            )
            .open(open)
            .on_open_change({
                let state = state.clone();
                move |next, _, cx| {
                    state.update(cx, |model, cx| {
                        model.format_open = next;
                        cx.notify();
                    })
                }
            });

        let eyedropper = (!self.hide_eyedropper && eyedropper_supported()).then(|| {
            let controller = self.controller.clone();
            row_button(state, "zx-color-eyedropper", false, cx)
                .tab_index(0)
                .role(Role::Button)
                .aria_label("Pick color from screen")
                .w(px(width))
                .h(px(height))
                .justify_center()
                .child(glyph(Glyph::Eyedropper).size(px(self.size.sizes().icon)))
                .on_click(move |_, window, cx| pick_screen_color(controller.clone(), window, cx))
        });

        div()
            .flex()
            .gap(px(GAP))
            .child(div().w(px(width)).child(menu))
            .children(eyedropper)
            .into_any_element()
    }

    /// 通道输入框。`index` 0 是 HEX 文本,其余是数值字段。
    fn field(
        &self,
        index: u8,
        spec: Option<ChannelSpec>,
        width: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let state = &self.controller.state;
        let format = self.controller.format;
        let key = (format as usize) << 4 | usize::from(index);
        let model = state.read(cx);
        let value = model.color;
        let text: SharedString = match spec {
            None => format_hex(value, value.a < 1.0)[1..].to_uppercase().into(),
            Some(spec) => {
                let mut text = channel_text(
                    channel_value(value, spec.channel, model.ok_hue),
                    &spec,
                );
                if spec.channel == ColorChannel::A {
                    text.push('%');
                }
                text.into()
            }
        };
        let label = spec.map_or("Hex", |spec| spec.label);
        let holder = use_text::<InputMode>(
            child_id(state, "zx-color-input", key),
            window,
            cx,
            |window, cx| {
                let mut input = InputState::new(window, cx).autocorrect(false);
                if spec.is_some() {
                    input.set_text_align(TextAlign::Center, cx);
                }
                input
            },
        );
        let input = holder.read(cx).state.clone();
        let focused = input.focus_handle(cx).is_focused(window);
        let bit = 1u8 << index;

        // 聚焦即全选。
        let was = state.read(cx).focused == Some(index);
        if focused != was {
            state.update(cx, |model, _| {
                if focused {
                    model.focused = Some(index);
                    model.reselect = Some(index);
                } else if model.focused == Some(index) {
                    model.focused = None;
                }
            });
        }

        let commit: Rc<dyn Fn(&str, &mut Window, &mut App)> = {
            let controller = self.controller.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                if controller.state.read(cx).dirty & bit == 0 {
                    return;
                }
                controller.state.update(cx, |model, cx| {
                    model.dirty &= !bit;
                    cx.notify();
                });
                match spec {
                    None => {
                        let text = text.trim();
                        // 只认 hex,不认 `rgb()` 之类的写法。
                        if !text.contains('(') {
                            controller.pick(text, window, cx);
                        }
                    }
                    Some(spec) => {
                        if let Some(number) = leading_number(&text.replacen('%', "", 1)) {
                            controller.channel(&spec, number, window, cx);
                        }
                    }
                }
            })
        };
        let on_submit = {
            let commit = commit.clone();
            let state = state.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                commit(text, window, cx);
                state.update(cx, |model, _| model.reselect = Some(index));
            })
        };
        let on_change = {
            let state = state.clone();
            Rc::new(move |_: &str, _: &mut Window, cx: &mut App| {
                state.update(cx, |model, cx| {
                    model.dirty |= bit;
                    cx.notify();
                })
            })
        };
        let dirty = state.read(cx).dirty & bit != 0;
        sync_text(
            &holder,
            TextSync {
                value: (!dirty).then(|| text.clone()),
                placeholder: SharedString::default(),
                disabled: false,
                read_only: false,
                accessibility: InputAccessibility::new(Some(Role::TextInput))
                    .with_label(Some(label.into())),
                on_change: Some(on_change),
                on_submit: Some(on_submit),
                on_blur: Some(commit),
            },
            window,
            cx,
        );
        if state.read(cx).reselect == Some(index) {
            state.update(cx, |model, _| model.reselect = None);
            input.update(cx, |input, cx| input.select_all(window, cx));
        }

        // 方向键与 Home/End:按步改数。
        let step = {
            let controller = self.controller.clone();
            let input = input.clone();
            Rc::new(
                move |to: Step, window: &mut Window, cx: &mut App| -> bool {
                    let Some(spec) = spec else { return false };
                    let model = controller.state.read(cx);
                    let shown = channel_value(model.color, spec.channel, model.ok_hue);
                    let current = if model.dirty & bit == 0 {
                        shown
                    } else {
                        leading_number(&input.read(cx).value()).unwrap_or(shown)
                    };
                    let next = match to {
                        Step::By(direction, big) => {
                            current + direction * if big { spec.big } else { spec.step }
                        }
                        Step::Min | Step::Max if spec.wrap => return false,
                        Step::Min => 0.0,
                        Step::Max => spec.max,
                    };
                    controller.state.update(cx, |model, _| {
                        model.dirty &= !bit;
                        model.reselect = Some(index);
                    });
                    controller.channel(&spec, limit_channel(next, &spec), window, cx);
                    true
                },
            )
        };
        macro_rules! stepping {
            ($base:ident, $action:ty, $to:expr) => {{
                let step = step.clone();
                $base = $base.capture_action(move |_: &$action, window, cx| {
                    if step($to, window, cx) {
                        cx.stop_propagation();
                    }
                });
            }};
        }

        let theme = cx.zx();
        let palette = theme.colors();
        let ring = color(palette.focus_ring);
        let hover = color(palette.hover);
        let muted = color(palette.muted_foreground);
        let radius = px(theme.radii().control);
        let mut base = InputBase::new(child_id(state, "zx-color-base", key))
            .semantic_owner(input.entity_id())
            .focused(focused)
            .flex_1()
            .min_w_0();
        stepping!(base, MoveUp, Step::By(1.0, false));
        stepping!(base, MoveDown, Step::By(-1.0, false));
        stepping!(base, SelectUp, Step::By(1.0, true));
        stepping!(base, SelectDown, Step::By(-1.0, true));
        stepping!(base, MoveHome, Step::Min);
        stepping!(base, MoveEnd, Step::Max);
        let base = base
            .capture_action({
                let state = state.clone();
                move |_: &Escape, window, cx| {
                    cx.stop_propagation();
                    state.update(cx, |model, cx| {
                        model.dirty &= !bit;
                        cx.notify();
                    });
                    window.blur(cx);
                }
            })
            .child(input.clone());

        // 静止时按住横向拖改数,不拖就松开进入编辑;聚焦后指针交给输入框。
        let scrubber = spec.filter(|_| !focused).map(|spec| {
            let controller = self.controller.clone();
            let input = input.clone();
            let handler = move |pointer: Pointer, window: &mut Window, cx: &mut App| {
                let at = f32::from(pointer.position.x);
                let state = &controller.state;
                match pointer.phase {
                    PointerPhase::Down => {
                        window.prevent_default();
                        state.update(cx, |model, _| {
                            model.scrub = Some(Scrub {
                                field: index,
                                last: at,
                                total: 0.0,
                                carry: 0.0,
                                raw: channel_value(model.color, spec.channel, model.ok_hue),
                                moved: false,
                            });
                        });
                    }
                    PointerPhase::Move => {
                        let Some(mut scrub) =
                            state.read(cx).scrub.filter(|scrub| scrub.field == index)
                        else {
                            return;
                        };
                        let delta = at - scrub.last;
                        scrub.last = at;
                        scrub.total += delta;
                        let mut next = None;
                        if scrub.moved || scrub.total.abs() >= SCRUB_START {
                            scrub.moved = true;
                            scrub.carry += delta;
                            let pixels = scrub.carry.trunc();
                            scrub.carry -= pixels;
                            let step = if window.modifiers().shift {
                                spec.big
                            } else {
                                spec.step
                            };
                            scrub.raw += f64::from(pixels) * step;
                            if !spec.wrap {
                                scrub.raw = scrub.raw.clamp(0.0, spec.max);
                            }
                            next = Some(limit_channel(scrub.raw, &spec));
                        }
                        state.update(cx, |model, _| {
                            model.scrub = Some(scrub);
                            model.dirty &= !bit;
                        });
                        if let Some(next) = next {
                            controller.channel(&spec, next, window, cx);
                        }
                    }
                    PointerPhase::Up => {
                        let scrub = state.update(cx, |model, _| model.scrub.take());
                        if scrub.is_some_and(|scrub| !scrub.moved) {
                            input.update(cx, |input, cx| input.focus(window, cx));
                        }
                    }
                    PointerPhase::Cancel => {
                        state.update(cx, |model, _| model.scrub = None);
                    }
                    PointerPhase::Hover | PointerPhase::Leave => {}
                }
            };
            let cover = div()
                .debug_selector(move || format!("zx-color-scrub-{index}"))
                .size_full()
                .cursor(CursorStyle::ResizeLeftRight);
            // 遮住下面的输入框;遮挡要放在外层,放在手势区的子元素上会把手势区自己也挡掉。
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .child(pointer_area(
                    child_id(state, "zx-color-scrub", key),
                    cover,
                    handler,
                    window,
                    cx,
                ))
        });

        let body = div()
            .id(child_id(state, "zx-color-box", key))
            .debug_selector(move || format!("zx-color-field-{index}"))
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .w(px(width))
            .h(px(self.size.sizes().control))
            .rounded(radius)
            .border_1()
            .border_color(if focused {
                ring
            } else {
                gpui_kit::transparent_black()
            })
            .hover(move |s| s.bg(hover))
            .px(px(7.0))
            .when(spec.is_none(), |d| {
                d.child(
                    div()
                        .mr(px(4.0))
                        .text_color(muted)
                        .zx_text(TextRole::Caption, self.size)
                        .child("#"),
                )
            })
            .child(base)
            .children(scrubber);
        Tooltip::new(child_id(state, "zx-color-tip", key))
            .content(label)
            .side_offset(px(8.))
            .delay_duration(TOOLTIP_DELAY)
            .child(body)
            .into_any_element()
    }

    fn fields(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let format = self.controller.format;
        let hex = format == ColorFormat::Hex;
        let (gap, columns) = if hex { (GAP, 2.0) } else { (4.0, 4.0) };
        let width = (INNER - gap * (columns - 1.0)) / columns;
        let mut fields = Vec::with_capacity(4);
        if hex {
            fields.push(self.field(0, None, width, window, cx));
        }
        for (at, spec) in color_channels(format).iter().enumerate() {
            fields.push(self.field(at as u8 + 1, Some(*spec), width, window, cx));
        }
        TooltipGroup::new(child_id(&self.controller.state, "zx-color-tips", 0))
            .delay_duration(TOOLTIP_DELAY)
            .flex()
            .gap(px(gap))
            .children(fields)
            .into_any_element()
    }

    fn swatch_grid(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let state = &self.controller.state;
        let current = format_hex(state.read(cx).color, true);
        let theme = cx.zx();
        let palette = theme.colors();
        let foreground = color(palette.foreground);
        let control = px(theme.radii().control);
        let outer = match theme.radius() {
            Radius::Pill => 24.0,
            Radius::Sharp => 1.0,
            Radius::Rounded => 12.0,
        };
        let ring = px((outer - 2.0_f32).max(0.0));
        let group = Group::new(child_id(state, "zx-color-swatches", 0), window, cx);
        let cells: Vec<AnyElement> = self
            .swatches
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = normalize_color(&item.color).as_deref() == Some(&current);
                let label = item.label.clone().unwrap_or_else(|| {
                    SharedString::from(format!("Select color {}", item.color))
                });
                let pick = {
                    let controller = self.controller.clone();
                    let value = item.color.clone();
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        controller.pick(&value, window, cx)
                    })
                };
                let key = pick.clone();
                let name = SharedString::from(format!("zx-swatch-{index}"));
                let cell = div()
                    .id(child_id(state, "zx-color-swatch", index))
                    .debug_selector(move || format!("zx-color-swatch-{index}"))
                    .group(name.clone())
                    .relative()
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .tab_index(0)
                    .role(Role::Button)
                    .aria_label(label)
                    .aria_selected(selected)
                    .cursor_pointer()
                    .when(selected, |d| {
                        d.child(
                            div()
                                .id("zx-color-swatch-ring")
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .rounded(ring)
                                .bg(foreground)
                                .group_active(name, |s| {
                                    s.top(px(1.)).left(px(1.)).right(px(1.)).bottom(px(1.))
                                }),
                        )
                    })
                    .child(swatch_face(parsed_hsla(&item.color), control, cx).size(px(28.)))
                    .on_click(move |_, window, cx| pick(window, cx))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            cx.stop_propagation();
                            window.prevent_default();
                            key(window, cx);
                        }
                    });
                let cell = group.item(index, cell).into_any_element();
                let cell = match &item.label {
                    Some(label) => Tooltip::new(child_id(state, "zx-color-swatch-tip", index))
                        .content(label.clone())
                        .side_offset(px(2.))
                        .delay_duration(TOOLTIP_DELAY)
                        .child(cell)
                        .into_any_element(),
                    None => cell,
                };
                div().p(px(2.)).child(cell).into_any_element()
            })
            .collect();
        group
            .container()
            .highlight(Highlight::new().radius(ring))
            .flex()
            .flex_wrap()
            .m(px(-4.))
            .w(px(INNER + 8.0))
            .children(cells)
            .into_any_element()
    }

    fn render(&self, popover: bool, window: &mut Window, cx: &mut App) -> Div {
        let state = self.controller.state.clone();
        let focus = state.read(cx).square.clone();
        let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
        let square = square(&self.controller, ringed, window, cx);
        let [hue, alpha] = sliders(&self.controller, cx);
        let row = self.format_row(window, cx);
        let fields = self.fields(window, cx);
        let swatches = (!self.swatches.is_empty()).then(|| self.swatch_grid(window, cx));
        let theme = cx.zx();
        let radius = px(match theme.radius() {
            Radius::Pill => 24.0,
            Radius::Sharp => 1.0,
            Radius::Rounded => 12.0,
        });
        let foreground = color(theme.colors().foreground);
        let level = surface_level().max(3);
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(GAP))
            .w(px(WIDTH))
            .p(px(PAD))
            .rounded(radius)
            .when(!popover, |d| d.zx_surface(level, 1, cx))
            .text_color(foreground)
            .zx_text(TextRole::Body, self.size)
            .font_features(tabular_nums())
            .child(square)
            .child(hue)
            // 两条滑轨之间不隔面板间距,第二条再上移 1px。
            .child(div().mt(px(-GAP - 1.0)).child(alpha))
            .child(row)
            .child(fields)
            .children(swatches)
    }
}

/// 数值字段的按键:加减一步(大步),或跳到两端。
#[derive(Clone, Copy)]
enum Step {
    By(f64, bool),
    Min,
    Max,
}

/// 与 JS `parseFloat` 一致:取开头能解析成数的最长一段。
fn leading_number(text: &str) -> Option<f64> {
    let text = text.trim_start();
    let end = text
        .char_indices()
        .find(|&(_, c)| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E')))
        .map_or(text.len(), |(at, _)| at);
    (1..=end)
        .rev()
        .find_map(|end| text[..end].parse::<f64>().ok())
}

fn build_panel(
    state: Entity<Model>,
    options: &mut Options,
    window_size: ZxSize,
    cx: &App,
) -> Panel {
    let format = options.format.unwrap_or(state.read(cx).format);
    Panel {
        controller: Controller {
            state,
            format,
            on_value_change: options.on_value_change.take(),
        },
        swatches: std::mem::take(&mut options.swatches).into(),
        hide_eyedropper: options.hide_eyedropper,
        format_open: options.format_open,
        on_format_change: options.on_format_change.take(),
        controlled_format: options.format.is_some(),
        size: window_size,
    }
}

impl RenderOnce for ColorPicker {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_model(&self.id, &self.options, false, window, cx);
        let size = resolve_size(self.options.size, cx);
        let explicit = self.options.size;
        let panel = build_panel(state, &mut self.options, size, cx);
        let id = self.id;
        let level = surface_level().max(3);
        // 嵌在页面里时面板自己抬了一层,里面的弹层要在它之上。
        let mut root = panel.render(false, window, cx);
        root.style().refine(&self.style);
        scoped(div().id(id).child(root))
            .size(explicit)
            .surface(level)
    }
}

impl RenderOnce for ColorPickerPopover {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_model(&self.id, &self.options, self.default_open, window, cx);
        let size = resolve_size(self.options.size, cx);
        let explicit = self.options.size;
        let controlled_value = self.options.value.clone();
        let panel = build_panel(state.clone(), &mut self.options, size, cx);
        let open = self.open.unwrap_or(state.read(cx).open);
        let set_open: BoolHandler = {
            let state = state.clone();
            let handler = self.on_open_change.clone();
            let controlled = self.open.is_some();
            Rc::new(move |next: bool, window: &mut Window, cx: &mut App| {
                if !controlled {
                    state.update(cx, |model, cx| {
                        model.open = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            })
        };
        let popover = use_popover(
            child_id(&state, "zx-color-popover", 0),
            open,
            None,
            Rc::new({
                let set_open = set_open.clone();
                move |window: &mut Window, cx: &mut App| set_open(false, window, cx)
            }),
            window,
            cx,
        );
        if popover.opening {
            let square = state.read(cx).square.clone();
            window.focus(&square, cx);
        }

        let theme = cx.zx();
        let palette = theme.colors();
        let (foreground, muted, border, hover, active) = (
            color(palette.foreground),
            color(palette.muted_foreground),
            color(palette.border),
            color(palette.hover),
            color(palette.active),
        );
        let radius = px(theme.radii().control);
        let segment = px(match theme.radius() {
            Radius::Pill => 17.0,
            Radius::Sharp => 0.0,
            Radius::Rounded => 5.0,
        });
        let (tile, pad, gap, remove_width) = match size {
            ZxSize::Default => (20.0, 8.0, 8.0, 28.0),
            ZxSize::Compact => (16.0, 6.0, 4.0, 24.0),
        };
        let sizes = size.sizes();
        let value = state.read(cx).color;
        let hex = format_hex(value, false)[1..].to_uppercase();
        let shown: SharedString = match controlled_value {
            Some(value) if parse_color(&value).is_none() => value,
            _ => hex.into(),
        };
        let label = self.trigger_label.clone().map(|label| {
            div()
                .px(px(4.0))
                .text_color(muted)
                .child(label)
                .into_any_element()
        });
        let (before, after) = match self.label_position {
            ColorLabelPosition::Left => (label, None),
            ColorLabelPosition::Right => (None, label),
        };
        let toggle = {
            let set_open = set_open.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| set_open(!open, window, cx))
        };
        let key = toggle.clone();
        let remove_shown = self.show_remove;
        let button = div()
            .id(child_id(&state, "zx-color-trigger", 0))
            .debug_selector(|| "zx-color-trigger".into())
            .track_focus(&popover.trigger)
            .role(Role::Button)
            .aria_expanded(open)
            .aria_label(
                self.trigger_label
                    .clone()
                    .unwrap_or_else(|| "Color".into()),
            )
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(gap))
            .cursor_pointer()
            .map(|d| {
                if remove_shown {
                    d.h_full().px(px(pad - 2.0)).rounded(segment)
                } else {
                    d.h(px(sizes.control))
                        .px(px(pad))
                        .border_1()
                        .border_color(border)
                        .rounded(radius)
                        .when(!open, |d| d.hover(move |s| s.bg(hover)))
                }
            })
            .when(open, |d| d.bg(active))
            .children(before)
            .child(swatch_face(Some(hsla_of(value)), radius, cx).size(px(tile)))
            .children(self.show_value.then_some(shown))
            .children(after)
            .on_click(move |_, window, cx| toggle(window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    window.prevent_default();
                    key(window, cx);
                }
            });

        let trigger = if self.show_remove {
            let group = Group::new(child_id(&state, "zx-color-field-group", 0), window, cx);
            let on_remove = self.on_remove.clone();
            let key = self.on_remove.clone();
            let remove = div()
                .id(child_id(&state, "zx-color-remove", 0))
                .debug_selector(|| "zx-color-remove".into())
                .tab_index(0)
                .role(Role::Button)
                .aria_label("Remove color")
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .h_full()
                .w(px(remove_width))
                .rounded(segment)
                .cursor_pointer()
                .text_color(muted)
                .hover(move |s| s.text_color(foreground))
                .child(glyph(Glyph::Close).size(px(14.)))
                .on_click(move |_, window, cx| {
                    if let Some(handler) = &on_remove {
                        handler(window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        window.prevent_default();
                        if let Some(handler) = &key {
                            handler(window, cx);
                        }
                    }
                });
            group
                .container()
                .highlight(Highlight::new().radius(segment))
                .flex()
                .flex_shrink_0()
                .h(px(sizes.control))
                .p(px(2.0))
                .border_1()
                .border_color(border)
                .rounded(radius)
                .child(group.item(0, button))
                .child(group.item(1, remove))
                .into_any_element()
        } else {
            button.into_any_element()
        };

        let layer = popover.layer(
            PanelOptions {
                label: "Color picker".into(),
                hole: None,
            },
            move |_, window, cx| {
                scoped(div().child(panel.render(true, window, cx)))
                    .size(explicit)
                    .into_any_element()
            },
            window,
            cx,
        );

        scoped(
            div()
                .id(self.id)
                .relative()
                .flex_shrink_0()
                .zx_text(TextRole::Body, size)
                .font_features(tabular_nums())
                .text_color(foreground)
                .child(measure(popover.anchor.clone()))
                .child(trigger)
                .children(layer),
        )
        .size(explicit)
    }
}

/// 棋盘格上的一块颜色。
#[derive(IntoElement)]
pub struct ColorTile {
    color: SharedString,
    size: f32,
    style: StyleRefinement,
}

impl ColorTile {
    pub fn new(color: impl Into<SharedString>) -> Self {
        Self {
            color: color.into(),
            size: 24.0,
            style: StyleRefinement::default(),
        }
    }

    /// 边长。
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = f32::from(size);
        self
    }
}

impl Styled for ColorTile {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorTile {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = px(cx.zx().radii().control);
        let mut face = swatch_face(parsed_hsla(&self.color), radius, cx).size(px(self.size));
        face.style().refine(&self.style);
        face
    }
}

/// 可点的色板块;`selected` 时套一圈强调色描边。
#[derive(IntoElement)]
pub struct ColorSwatch {
    id: ElementId,
    color: SharedString,
    size: f32,
    selected: bool,
    on_click: Option<Action>,
}

impl ColorSwatch {
    pub fn new(id: impl Into<ElementId>, color: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            color: color.into(),
            size: 28.0,
            selected: false,
            on_click: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = f32::from(size);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorSwatch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.zx();
        let palette = theme.colors();
        let (background, accent) = (color(palette.background), color(palette.accent));
        let radius = theme.radii().control;
        let ring = |spread: f32, ink: Hsla| BoxShadow {
            color: ink,
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(spread),
            inset: false,
        };
        let outline = |ink: Hsla| vec![ring(4.0, ink), ring(2.0, background)];
        let label = SharedString::from(format!("Select color {}", self.color));
        let face = swatch_face(parsed_hsla(&self.color), px(radius), cx).size(px(self.size));
        let handler = self.on_click;
        let key = handler.clone();
        div()
            .id(self.id)
            .flex_shrink_0()
            .rounded(px(radius))
            .tab_index(0)
            .role(Role::Button)
            .aria_label(label)
            .aria_selected(self.selected)
            .cursor_pointer()
            .map(|d| {
                if self.selected {
                    d.shadow(outline(accent))
                } else {
                    let hover = outline(gpui_kit::hsla(0.0, 0.0, 0.5, 0.4));
                    d.hover(move |s| s.shadow(hover))
                }
            })
            .child(face)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| {
                if let Some(handler) = &handler {
                    handler(window, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space")
                    && let Some(handler) = &key
                {
                    cx.stop_propagation();
                    window.prevent_default();
                    handler(window, cx);
                }
            })
    }
}
