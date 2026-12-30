//! 滑块。两套设计:默认版(带边框的一行,步点或拖动条)与紧凑版(轨道加圆钮)。
//! 语义与键盘来自 `nsh_base::slider`(不画任何东西,只在圆钮位置给焦点环),
//! 指针与画面是自己的。手感记录见 `components/slider/craft.md`。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_base::{SliderThumbContext, SliderValue, slider as base_slider};
use nsh_core::element::{input, layout_rtl, set_timeout};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{Color, TransformKind};

use crate::field::faded;
use crate::primitives::{Scrub, ScrubPhase, Tier, color_transition, fade, scrub, travel};
use crate::theme::{
    RadiusStyle, Size, color, config, palette, radius, reduced_motion, scope_size,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 紧凑版圆钮占位与可见圆钮。
const BOX: f32 = 20.0;
const KNOB: f32 = 16.0;
/// 紧凑版命中盒高度。
const HIT: f32 = 36.0;
/// 两端外扩的命中区。
const EDGE: f32 = 8.0;
/// 默认版行高,含上下边框。
const ROW: f32 = 32.0;
/// 默认版首末步点中心距边框内沿。
const PIP_INSET: f32 = 14.5;
const PIP: f32 = 5.0;
const TICK: f32 = 4.0;
/// 气泡出现前的悬停时间。
const BUBBLE_DELAY: Duration = Duration::from_millis(100);
/// 步距不小于它时气泡滑到下一步,否则直接跟随。
const GLIDE_GAP: f32 = 16.0;
/// 装气泡的定位盒宽度,气泡在里面居中。
const BUBBLE_BOX: f32 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum SliderVariant {
    #[default]
    Pips,
    Scrubber,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum SliderValuePosition {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
    Tooltip,
}

/// 取值范围与吸附。
#[derive(Debug, Clone, PartialEq)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    /// 至少两个、升序的取值列表;有它时 `step` 失效。
    stops: Option<Vec<f64>>,
}

impl Scale {
    fn new(min: f64, max: f64, step: f64, steps: Option<Vec<f64>>) -> Self {
        let stops = steps.and_then(|mut stops| {
            stops.retain(|stop| stop.is_finite());
            stops.sort_by(f64::total_cmp);
            stops.dedup();
            (stops.len() >= 2).then_some(stops)
        });
        let (min, max) = match &stops {
            Some(stops) => (stops[0], stops[stops.len() - 1]),
            None => (min, max.max(min)),
        };
        let step = if step > 0.0 { step } else { 1.0 };
        Self {
            min,
            max,
            step,
            stops,
        }
    }

    fn percent(&self, value: f64) -> f32 {
        if self.max == self.min {
            0.0
        } else {
            ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0) as f32
        }
    }

    fn at(&self, percent: f32) -> f64 {
        self.snap(self.min + f64::from(percent) * (self.max - self.min))
    }

    fn snap(&self, raw: f64) -> f64 {
        if let Some(stops) = &self.stops {
            // 正中间时取较小的
            return stops.iter().copied().fold(stops[0], |best, stop| {
                if (stop - raw).abs() < (best - raw).abs() {
                    stop
                } else {
                    best
                }
            });
        }
        let snapped = ((raw - self.min) / self.step).round() * self.step + self.min;
        // 按步长的小数位舍入,去掉浮点尾巴
        let decimals = plain(self.step)
            .split_once('.')
            .map_or(0, |(_, rest)| rest.len() as i32);
        let factor = 10_f64.powi(decimals);
        ((snapped.clamp(self.min, self.max) * factor).round()) / factor
    }

    /// 全部步值,画步点用。
    fn marks(&self) -> Vec<f64> {
        if let Some(stops) = &self.stops {
            return stops.clone();
        }
        let count = ((self.max - self.min) / self.step).round().max(0.0) as usize;
        (0..=count)
            .map(|i| self.snap(self.min + i as f64 * self.step))
            .collect()
    }

    fn intervals(&self) -> usize {
        match &self.stops {
            Some(stops) => stops.len() - 1,
            None => ((self.max - self.min) / self.step).round().max(1.0) as usize,
        }
    }

    /// `nsh_base` 的滑块里用的值:有取值列表时是序号。
    fn index(&self, value: f64) -> f64 {
        match &self.stops {
            Some(stops) => stops.iter().position(|&stop| stop == value).unwrap_or(0) as f64,
            None => value,
        }
    }

    fn from_index(&self, index: f64) -> f64 {
        match &self.stops {
            Some(stops) => stops[(index.round().max(0.0) as usize).min(stops.len() - 1)],
            None => self.snap(index),
        }
    }

    fn normalize(&self, value: SliderValue) -> SliderValue {
        match value {
            SliderValue::Single(v) => SliderValue::Single(self.snap(v)),
            SliderValue::Range(a, b) => {
                let (a, b) = (self.snap(a), self.snap(b));
                SliderValue::Range(a.min(b), a.max(b))
            }
        }
    }
}

/// 同 JS 的 `String(number)`。
fn plain(value: f64) -> String {
    format!("{value}")
}

/// The props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled value. A pair gives a range with two thumbs.
    pub value: Prop<Option<SliderValue>>,
    /// Initial value when uncontrolled; unset is `min`.
    pub default_value: Prop<Option<SliderValue>>,
    /// Smallest value.
    #[prop(default)]
    pub min: Prop<f64>,
    /// Largest value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Increment the value snaps to.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Allowed values; overrides min, max and step. Compact design only.
    pub steps: Prop<Option<Vec<f64>>>,
    /// Picks the design. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Layout of the default design.
    #[prop(default)]
    pub variant: Prop<SliderVariant>,
    /// Accessible name, also shown beside the value.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Formats the shown value and the tooltip.
    pub format_value: Prop<Option<Renderer<f64>>>,
    /// Dims the slider and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws a dot at each step. Passing it selects the compact design.
    pub show_steps: Prop<Option<bool>>,
    /// Shows the value label or tooltip. Passing it selects the compact design.
    pub show_value: Prop<Option<bool>>,
    /// Where the value sits. Passing it selects the compact design.
    pub value_position: Prop<Option<SliderValuePosition>>,
    /// Draws no filled range. Passing it selects the compact design.
    pub hide_fill: Prop<Option<bool>>,
    /// Track background color. Passing it selects the compact design.
    pub track_background: Prop<Option<SharedString>>,
    /// Fill background color. Passing it selects the compact design.
    pub fill_background: Prop<Option<SharedString>>,
    /// Thumb color. Passing it selects the compact design.
    pub thumb_color: Prop<Option<SharedString>>,
    /// 1px thumb border color. Passing it selects the compact design.
    pub thumb_border_color: Prop<Option<SharedString>>,
}

/// The events of a [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Every change by drag, click, keyboard or typing.
    #[args(value)]
    ValueChange(SliderValue),
}

/// 两套设计共用的状态,都是可复制的句柄。
#[derive(Clone, Copy)]
struct State {
    scale: Memo<Scale>,
    value: Memo<SliderValue>,
    own: Signal<Option<SliderValue>>,
    controlled: Prop<Option<SliderValue>>,
    cx: Scope<SliderEvent>,
    disabled: Prop<bool>,
    label: Prop<SharedString>,
    format: Prop<Option<Renderer<f64>>>,
    /// 指针下的吸附值。
    hover: Signal<Option<f64>>,
    hovered: Signal<bool>,
    pressed: Signal<bool>,
    dragging: Signal<bool>,
    /// 悬停够久,气泡可以出现。
    settled: Signal<bool>,
    /// 轨道(默认版是行内容)的布局宽度。
    width: Signal<f32>,
}

impl State {
    fn set(self, next: SliderValue) {
        if next == self.value.get_untracked() {
            return;
        }
        if self.controlled.get_untracked().is_none() {
            self.own.set(Some(next));
        }
        self.cx.emit(SliderEvent::ValueChange(next));
    }

    /// 只换一个滑块的值,不越过另一个。
    fn set_thumb(self, thumb: usize, value: f64) {
        self.set(match self.value.get_untracked() {
            SliderValue::Single(_) => SliderValue::Single(value),
            SliderValue::Range(_, b) if thumb == 0 => SliderValue::Range(value.min(b), b),
            SliderValue::Range(a, _) => SliderValue::Range(a, value.max(a)),
        });
    }

    fn thumb_value(self, thumb: usize) -> f64 {
        let value = self.value.get();
        if thumb == 0 {
            value.start()
        } else {
            value.end()
        }
    }

    fn percent(self, value: f64) -> f32 {
        self.scale.with(|scale| scale.percent(value))
    }

    /// 进入与移动:记下指针下的值,并开始气泡的延迟。
    fn point(self, value: f64) {
        if self.hover.get_untracked().is_none() {
            let settled = self.settled;
            let hover = self.hover;
            set_timeout(BUBBLE_DELAY, move || {
                if hover.try_get().flatten().is_some() {
                    settled.set(true);
                }
            });
        }
        self.hover.set(Some(value));
    }

    fn leave(self) {
        self.hovered.set(false);
        self.hover.set(None);
        self.settled.set(false);
    }

    fn release(self) {
        self.pressed.set(false);
        self.dragging.set(false);
        self.hover.set(None);
        self.settled.set(false);
    }
}

/// A slider with a labelled row design and a compact track design.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let scale = computed(move || {
        Scale::new(
            props.min.get(),
            props.max.get(),
            props.step.get(),
            props.steps.get(),
        )
    });
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || {
        scale.with(|scale| {
            scale.normalize(
                props
                    .value
                    .get()
                    .or_else(|| own.get())
                    .unwrap_or(SliderValue::Single(scale.min)),
            )
        })
    });
    let state = State {
        scale,
        value,
        own,
        controlled: props.value,
        cx,
        disabled: props.disabled,
        label: props.label,
        format: props.format_value,
        hover: signal(None),
        hovered: signal(false),
        pressed: signal(false),
        dragging: signal(false),
        settled: signal(false),
        width: signal(0.0),
    };
    let range = computed(move || value.with(SliderValue::is_range));
    let compact = computed(move || {
        size() == Size::Compact
            || range.get()
            || props.steps.get().is_some()
            || props.show_steps.get().is_some()
            || props.show_value.get().is_some()
            || props.value_position.get().is_some()
            || props.hide_fill.get().is_some()
            || props.track_background.get().is_some()
            || props.fill_background.get().is_some()
            || props.thumb_color.get().is_some()
            || props.thumb_border_color.get().is_some()
    });
    view()
        .w_full()
        .font_family(crate::typography::SANS.family)
        .opacity(move || if props.disabled.get() { 0.5_f32 } else { 1.0 })
        .pointer_events(move || {
            if props.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(dynamic(move || {
            // 只在换设计时重建:数值变化重建会丢掉手势和焦点
            let (compact, range) = (compact.get(), range.get());
            untracked(|| {
                if compact {
                    compact_design(state, props.clone(), range).into_element()
                } else {
                    row_design(state, props.variant).into_element()
                }
            })
        }))
}

/// 数值的文字:`formatValue` 或原样。`key` 区分同一个渲染函数的各处。
fn figure(
    state: State,
    key: &'static str,
    value: impl Fn() -> f64 + 'static,
) -> impl IntoElement {
    let format = state.format;
    text("")
        .whitespace_nowrap()
        .tabular_nums()
        .child(dynamic(move || {
            let value = value();
            match format.get() {
                Some(render) => render.__render_inline(key, value).into_element(),
                None => text(plain(value)).into_element(),
            }
        }))
}

/// `nsh_base` 的滑块:只提供语义、Tab 停靠点与键盘。`ring` 是圆钮处焦点环的直径;
/// 行设计给 `None`,焦点环画在整行上。
fn semantics(state: State, range: bool, ring: Option<f32>) -> View {
    // `PageUp` / `PageDown` 同 `Shift+方向键` 变化 10;`nsh_base` 按量程的十分之一走,
    // 焦点进来后再绑一次盖掉它。范围模式分不出焦点在哪个滑块上,保持原样。
    let node = element_ref();
    let within = signal(false);
    // 晚一帧:同一键位后绑的生效,要排在 `nsh_base` 聚焦时的绑定之后
    let inside = stored(false);
    node.on_focus_in(move || {
        inside.replace(true);
        request_animation_frame(move |_| {
            if let Some(now) = inside.try_with(|inside| *inside) {
                within.try_set(now);
            }
        });
    });
    node.on_focus_out(move || {
        inside.replace(false);
        within.set(false);
    });
    effect(move || {
        if range || !within.get() {
            return;
        }
        for (key, delta) in [("pageup", 10.0), ("pagedown", -10.0)] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| nudge(state, delta),
            );
        }
    });
    let label = state.label;
    let named = move |end: &'static str, alone: &'static str| -> Option<SharedString> {
        let label = label.get();
        Some(match (range, label.is_empty()) {
            (false, _) => label,
            (true, true) => alone.into(),
            (true, false) => format!("{label} {end}").into(),
        })
        .filter(|name: &SharedString| !name.is_empty())
    };
    let slider = base_slider()
        .value(move || {
            let value = state.value.get();
            Some(state.scale.with(|scale| match value {
                SliderValue::Single(v) => SliderValue::Single(scale.index(v)),
                SliderValue::Range(a, b) => SliderValue::Range(scale.index(a), scale.index(b)),
            }))
        })
        .min(move || {
            state
                .scale
                .with(|scale| if scale.stops.is_some() { 0.0 } else { scale.min })
        })
        .max(move || {
            state.scale.with(|scale| match &scale.stops {
                Some(stops) => (stops.len() - 1) as f64,
                None => scale.max,
            })
        })
        .step(move || {
            state.scale.with(|scale| {
                if scale.stops.is_some() {
                    1.0
                } else {
                    scale.step
                }
            })
        })
        .disabled(state.disabled)
        .accessibility_label(move || named("maximum", "Maximum"))
        .start_accessibility_label(move || named("minimum", "Minimum"))
        .on_change(move |next: &SliderValue| {
            let next = state.scale.with(|scale| match *next {
                SliderValue::Single(v) => SliderValue::Single(scale.from_index(v)),
                SliderValue::Range(a, b) => {
                    SliderValue::Range(scale.from_index(a), scale.from_index(b))
                }
            });
            state.set(next);
        })
        // 轨道不撑高的话指示条高度是 0,圆钮(和焦点环)会挂在盒子顶边
        .track_style(|style| style.h_full())
        .thumb_style(move |style| {
            let side = px(ring.unwrap_or(2.0));
            style.w(side).h(side).rounded(corner)
        })
        // 滑块本身不画东西,焦点环画在它的内容里
        .render_thumb(move |_: &SliderThumbContext| {
            view()
                .w_full()
                .h_full()
                .rounded(corner)
                .group_focus_visible(move |style| {
                    if ring.is_none() {
                        return style;
                    }
                    style
                        .outline(px(1.0))
                        .outline_color(color(|p| p.focus_ring))
                        .outline_offset(px(0.0))
                })
        })
        .pointer_events(PointerEvents::None)
        .w_full()
        .h_full();
    view().element_ref(&node).child(slider)
}

/// 圆角是全圆,sharp 时为直角。
fn corner() -> Length {
    px(if config().radius == RadiusStyle::Sharp {
        0.0
    } else {
        9999.0
    })
    .into()
}

/// 可覆盖的颜色;认不出的写法(如渐变)退回默认色。
fn custom(value: Prop<Option<SharedString>>, fallback: impl Fn() -> u32) -> AdaptiveColor {
    let parsed = value.get().and_then(|value| Color::parse(&value));
    rgba(parsed.map_or_else(fallback, |color| color.0)).into()
}

/// 气泡。`center` 是它水平中心在父元素里的位置,`glide` 为真时换位置带动画。
fn bubble(
    state: State,
    key: &'static str,
    value: impl Fn() -> f64 + Copy + 'static,
    visible: impl Fn() -> bool + 'static,
    center: impl Fn() -> f32 + 'static,
    top: f32,
    glide: impl Fn() -> bool + 'static,
) -> impl IntoElement {
    let visible = computed(visible);
    let x = animated_value(0.0);
    let y = animated_value(4.0);
    let opacity = animated_value(0.0);
    let shown = Cell::new(false);
    effect(move || {
        let (visible, left) = (visible.get(), center() - BUBBLE_BOX / 2.0);
        untracked(|| {
            if visible {
                if shown.replace(true) && glide() {
                    travel(&x, left, Tier::Fast);
                } else {
                    x.set(left);
                }
                travel(&y, 0.0, Tier::Fast);
                fade(&opacity, 1.0, Tier::Fast);
            } else if shown.replace(false) {
                if !reduced_motion() {
                    fade(&y, 4.0, Tier::Fast);
                }
                fade(&opacity, 0.0, Tier::Fast);
            }
        });
    });
    when(visible, move || {
        view()
            .absolute()
            .left(px(0.0))
            .top(px(top))
            .w(px(BUBBLE_BOX))
            .items_center()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .bind_opacity(&opacity)
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .child(
                typed(view(), TextRole::Caption, Weight::NORMAL)
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(radius(|r| r.item))
                    .bg(color(|p| p.foreground))
                    .text_color(color(|p| p.background))
                    .child(figure(state, key, value)),
            )
    })
}

/// 静态数值:两端的值叠在下面占宽,数值变化时轨道不挪动。
fn readout(state: State, range: bool) -> impl IntoElement {
    let editing = signal(None::<usize>);
    let draft = signal(String::new());
    let active = move || state.hovered.get() || state.pressed.get();
    let weight = move || {
        let weight = if active() {
            Weight::SEMIBOLD
        } else {
            Weight::NORMAL
        };
        SharedString::from(format!(
            "\"wght\" {}, \"opsz\" {}",
            weight.wght, weight.opsz
        ))
    };
    let prefix = move || {
        let label = state.label.get();
        (!label.is_empty()).then(|| {
            text(format!("{label}: "))
                .whitespace_nowrap()
                .font_variation_settings(weight)
        })
    };
    let dash = move || {
        range.then(|| {
            text("–")
                .px(px(4.0))
                .font_variation_settings(weight)
        })
    };
    let sizer = move |key: &'static str, second: &'static str, low: bool| {
        let end = move || {
            state
                .scale
                .with(|scale| if low { scale.min } else { scale.max })
        };
        view()
            .col_start(1)
            .row_start(1)
            .flex_row()
            .invisible()
            .accessibility_elements_hidden(true)
            .font_weight(FontWeight(Weight::SEMIBOLD.wght as u16))
            .child(dynamic(prefix))
            .child(figure(state, key, end))
            .child(dash())
            .child(range.then(|| figure(state, second, end)))
    };
    let commit = move || {
        let Some(thumb) = editing.get_untracked() else {
            return;
        };
        editing.set(None);
        if let Ok(typed) = draft.get_untracked().trim().parse::<f64>()
            && typed.is_finite()
        {
            let value = state
                .scale
                .with(|scale| scale.snap(typed.clamp(scale.min, scale.max)));
            state.set_thumb(thumb, value);
        }
    };
    let number = move |thumb: usize, key: &'static str| {
        let name = match (range, thumb) {
            (false, _) => "Edit slider value",
            (true, 0) => "Edit slider value (start)",
            (true, _) => "Edit slider value (end)",
        };
        when(
            move || editing.get() == Some(thumb),
            move || {
                input()
                    .value(move || draft.get())
                    .on_change(move |text: &str| draft.set(text.to_owned()))
                    .auto_focus(true)
                    .select_text_on_focus(true)
                    .label(name)
                    .on_submit(move |_: &str| commit())
                    .on_blur(move |_: &()| commit())
                    .on_key_down(move |event: &KeyEvent| {
                        if &*event.key == "Escape" {
                            editing.set(None);
                        }
                    })
                    .w(px(40.0))
                    .text_center()
                    .border_b(px(1.0))
                    .border_color(color(|p| p.border))
                    .rounded(radius(|r| r.control))
                    .text_color(color(|p| p.foreground))
            },
        )
        .otherwise(move || {
            view()
                .cursor(Cursor::Text)
                .on_press(move |_: &PressEvent| {
                    draft.set(plain(untracked(|| state.thumb_value(thumb))));
                    editing.set(Some(thumb));
                })
                .focusable(false)
                .font_variation_settings(weight)
                .child(figure(state, key, move || state.thumb_value(thumb)))
        })
    };
    typed(view(), TextRole::Body, Weight::NORMAL)
        .grid()
        .flex_shrink_0()
        .text_size(px(13.0))
        .text_color(color(|p| p.muted_foreground))
        .child(sizer("min", "min-end", true))
        .child(sizer("max", "max-end", false))
        .child(
            view()
                .col_start(1)
                .row_start(1)
                .flex_row()
                .items_center()
                .child(dynamic(prefix))
                .child(number(0, "start"))
                .child(dash())
                .child(range.then(|| number(1, "end"))),
        )
}

/// 紧凑版画面里随指针和数值移动的量,单位是轨道坐标。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Placement {
    /// 两个圆钮占位盒的左边。
    thumbs: [f32; 2],
    fill: (f32, f32),
}

/// 放进 context 后,紧凑版只剩轨道和悬停气泡:轨道底换成它画的内容(铺在轨道之下,轨道
/// 本身不描边),没有旁边的静态数值和外距。取色器的色相轨和透明度轨用。
#[derive(Clone)]
pub(crate) struct RailSkin(pub Rc<dyn Fn() -> AnyElement>);

fn compact_design(state: State, props: SliderProps, range: bool) -> impl IntoElement {
    let skin = use_context::<RailSkin>();
    let skinned = skin.is_some();
    let position = computed(move || props.value_position.get().unwrap_or_default());
    let show_value = computed(move || props.show_value.get().unwrap_or(true));
    let rtl = computed(layout_rtl);
    // 圆钮占位盒左边:percent × (W − 20),RTL 镜像
    let place = move |value: f64| {
        let travel = (state.width.get() - BOX).max(0.0);
        let x = state.percent(value) * travel;
        if rtl.get() { travel - x } else { x }
    };
    let placement = computed(move || {
        let value = state.value.get();
        let thumbs = [place(value.start()), place(value.end())];
        let pill = (state.width.get() - 2.0).max(0.0);
        let (mut left, width) = if range {
            (
                thumbs[0].min(thumbs[1]) + 9.0,
                (thumbs[1] - thumbs[0]).abs(),
            )
        } else if rtl.get() {
            (thumbs[0] + 9.0, pill - (thumbs[0] + 9.0))
        } else {
            (0.0, thumbs[0] + 9.0)
        };
        left = left.max(0.0);
        Placement {
            thumbs,
            fill: (left, width.max(0.0)),
        }
    });
    let shown = signal(placement.get_untracked());
    let nodes = [element_ref(), element_ref()];
    let fill_node = element_ref();
    let measured = Cell::new(false);
    effect(move || {
        let next = placement.get();
        let ready = state.width.get() > 0.0;
        untracked(|| {
            if measured.replace(ready)
                && !state.dragging.get_untracked()
                && !reduced_motion()
                && next != shown.get_untracked()
            {
                for node in [nodes[0], nodes[1], fill_node] {
                    node.animate_layout(Tier::Moderate.layout());
                }
            }
            shown.set(next);
        });
    });

    // 指针:hit 盒两端比轨道各宽 8px
    let thumb = stored(0_usize);
    let pointed = move |x: f32| {
        let travel = state.width.get_untracked() - BOX;
        let px = (x - EDGE - BOX / 2.0).clamp(0.0, travel.max(0.0));
        let px = if untracked(layout_rtl) {
            travel - px
        } else {
            px
        };
        (px, travel)
    };
    let apply = move |x: f32| {
        let (mut px, travel) = pointed(x);
        if travel <= 0.0 {
            return;
        }
        let which = thumb.with(|thumb| *thumb);
        let current = state.value.get_untracked();
        if let SliderValue::Range(a, b) = current {
            // 两滑块中心最近 10px,不能互换
            let at = |v: f64| untracked(|| state.percent(v)) * travel;
            px = if which == 0 {
                px.min(at(b) - BOX / 2.0).max(0.0)
            } else {
                px.max(at(a) + BOX / 2.0).min(travel)
            };
        }
        let value = state.scale.with(|scale| scale.at(px / travel));
        state.set_thumb(which, value);
    };
    let drag = move |step: Scrub| match step.phase {
        ScrubPhase::Down => {
            let (px, travel) = pointed(step.x);
            if let SliderValue::Range(a, b) = state.value.get_untracked() {
                let at = |v: f64| untracked(|| state.percent(v)) * travel;
                let nearer_end = (px - at(b)).abs() < (px - at(a)).abs();
                thumb.with(|thumb| *thumb = usize::from(nearer_end));
            }
            state.pressed.set(true);
            apply(step.x);
        }
        ScrubPhase::Move => {
            if state.pressed.get_untracked() {
                state.dragging.set(true);
                apply(step.x);
            }
        }
        ScrubPhase::Up | ScrubPhase::Cancel => state.release(),
    };

    // 轨道区高度与命中盒相对它的顶边
    let tooltip = move || position.get() == SliderValuePosition::Tooltip;
    let stacked = move || {
        matches!(
            position.get(),
            SliderValuePosition::Top | SliderValuePosition::Bottom
        )
    };
    let area_height = move || if stacked() { 20.0 } else { 36.0 };
    let hit_top = move || {
        if tooltip() {
            8.0
        } else if stacked() {
            -8.0
        } else {
            0.0
        }
    };

    // 圆钮中心(轨道坐标)
    let centre = move |i: usize| shown.get().thumbs[i] + BOX / 2.0;
    // 指针下的值对应的圆钮中心
    let anchor = move || state.hover.get().map_or(0.0, |v| place(v) + BOX / 2.0);
    // 离指针最近的滑块到指针下那一步的预览条
    let preview = computed(move || {
        let value = state.hover.get()?;
        if state.pressed.get() {
            return None;
        }
        let width = state.width.get();
        let (lo, hi) = state.scale.with(|scale| (scale.min, scale.max));
        let to = anchor();
        let from = if range && (centre(1) - to).abs() < (centre(0) - to).abs() {
            centre(1)
        } else {
            centre(0)
        };
        let end = if value == lo || value == hi {
            if (value == lo) != rtl.get() { 0.0 } else { width }
        } else {
            to
        };
        Some((from.min(end) - 1.0, (end - from).abs()))
    });
    let preview_opacity = animated_value(0.0);
    effect(move || {
        let on = preview.get().is_some();
        untracked(|| fade(&preview_opacity, if on { 1.0 } else { 0.0 }, Tier::Moderate));
    });

    let fill_color = props.fill_background;
    let fill = move || view()
        .element_ref(&fill_node)
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(move || -> Length { px(shown.get().fill.0).into() })
        .w(move || -> Length { px(shown.get().fill.1).into() })
        .bg(move || {
            custom(fill_color, || {
                let palette = palette();
                if crate::theme::is_dark() {
                    faded(palette.neutral, 0.4)
                } else {
                    faded(palette.selected, 0.5)
                }
            })
        });
    let track = view()
        .absolute()
        .left(px(1.0))
        .right(px(1.0))
        .top(px(9.0))
        .h(px(18.0))
        .overflow_hidden()
        .rounded(corner)
        .border(px(1.0))
        .border_color(move || -> AdaptiveColor {
            rgba(if skinned { 0 } else { palette().border }).into()
        })
        .bg(move || custom(props.track_background, || 0))
        .child(when(
            move || !props.hide_fill.get().unwrap_or(false),
            fill,
        ))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || -> Length { px(preview.get().map_or(0.0, |p| p.0)).into() })
                .w(move || -> Length { px(preview.get().map_or(0.0, |p| p.1)).into() })
                .rounded(corner)
                .bg(move || -> AdaptiveColor { rgba(faded(palette().neutral, 0.4)).into() })
                .bind_opacity(&preview_opacity),
        );
    let dots = when(
        move || props.show_steps.get().unwrap_or(false),
        move || {
            dynamic(move || {
                let marks = state.scale.with(Scale::marks);
                view().absolute().inset(px(0.0)).children(marks.into_iter().map(move |mark| {
                    let side = move || {
                        if state.hovered.get() {
                            PIP
                        } else {
                            TICK
                        }
                    };
                    let center = move || place(mark) + BOX / 2.0;
                    let covered = move || {
                        let x = center();
                        if range {
                            x > centre(0).min(centre(1)) - 2.0 && x < centre(0).max(centre(1)) + 2.0
                        } else if rtl.get() {
                            x > centre(0) - 2.0
                        } else {
                            x < centre(0) + 2.0
                        }
                    };
                    view()
                        .absolute()
                        .left(move || -> Length { px(center() - side() / 2.0).into() })
                        .top(move || -> Length { px(HIT / 2.0 - side() / 2.0).into() })
                        .w(move || -> Length { px(side()).into() })
                        .h(move || -> Length { px(side()).into() })
                        .rounded_full()
                        .bg(color(|p| p.muted_foreground))
                        .opacity(move || if covered() { 0.0_f32 } else { 0.3 })
                }))
            })
        },
    );
    let knob = move |i: usize| {
        view()
            .element_ref(&nodes[i])
            .absolute()
            .top(px((HIT - BOX) / 2.0))
            .left(move || -> Length { px(shown.get().thumbs[i]).into() })
            .w(px(BOX))
            .h(px(BOX))
            .items_center()
            .justify_center()
            .child(
                view()
                    .w(px(KNOB))
                    .h(px(KNOB))
                    .rounded(corner)
                    .bg(move || custom(props.thumb_color, || 0xFFFF_FFFF))
                    .border(move || -> AbsoluteLength {
                        px(if props.thumb_border_color.get().is_some() {
                            1.0
                        } else {
                            0.0
                        })
                        .into()
                    })
                    .border_color(move || custom(props.thumb_border_color, || 0))
                    .shadow([BoxShadow {
                        offset_x: px(0.0),
                        offset_y: px(1.0),
                        blur: px(2.0),
                        spread: px(0.0),
                        color: rgba(0x0000_001A).into(),
                        inset: false,
                    }]),
            )
    };

    let hit = view()
        .test_id("zx-slider-track")
        .absolute()
        .left(px(-EDGE))
        .right(px(-EDGE))
        .top(move || -> Length { px(hit_top()).into() })
        .h(px(HIT))
        .px(px(EDGE))
        .cursor(Cursor::EwResize)
        .on_mouse_enter(move |_: &MouseEvent| state.hovered.set(true))
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch || state.dragging.get_untracked() {
                return;
            }
            let (px, travel) = pointed(event.position.x.0);
            if travel > 0.0 {
                state.hovered.set(true);
                state.point(state.scale.with(|scale| scale.at(px / travel)));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| state.leave());
    // 画面整层不接收指针,触摸坐标才相对命中盒
    let paint = view()
        .flex_1()
        .pointer_events(PointerEvents::None)
        .on_layout(move |bounds: &Bounds<Points>| state.width.set(bounds.size.width.0))
        .opacity(move || if state.width.get() > 0.0 { 1.0_f32 } else { 0.0 })
        .child(skin.map(|skin| (skin.0)()))
        .child(track)
        .child(dots)
        .child(knob(0))
        .child(range.then(|| knob(1)));
    let hit = scrub(hit, None, move || state.disabled.get_untracked(), drag)
        .child(paint);

    let keys = view()
        .absolute()
        .left(px(BOX / 2.0))
        .right(px(BOX / 2.0))
        .top(move || -> Length { px(hit_top()).into() })
        .h(px(HIT))
        .pointer_events(PointerEvents::BoxNone)
        .on_key_down(move |event: &KeyEvent| shift_step(state, event))
        .child(semantics(state, range, Some(24.0)).w_full().h(px(HIT)));

    let glide = move || {
        let intervals = state.scale.with(Scale::intervals) as f32;
        (state.width.get_untracked() - BOX) / intervals >= GLIDE_GAP
    };
    let bubbles = dynamic(move || {
        if !show_value.get() {
            return None;
        }
        Some(if tooltip() {
            view()
                .child(bubble(
                    state,
                    "bubble-start",
                    move || state.thumb_value(0),
                    move || state.hovered.get() || state.pressed.get(),
                    move || centre(0),
                    -16.0,
                    || false,
                ))
                .child(range.then(|| {
                    bubble(
                        state,
                        "bubble-end",
                        move || state.thumb_value(1),
                        move || state.hovered.get() || state.pressed.get(),
                        move || centre(1),
                        -16.0,
                        || false,
                    )
                }))
        } else {
            view().child(bubble(
                state,
                "bubble",
                move || state.hover.get().unwrap_or_default(),
                move || {
                    state.settled.get() && state.hover.get().is_some() && !state.pressed.get()
                },
                anchor,
                hit_top() - 20.0,
                glide,
            ))
        })
    });
    // 气泡层铺在轨道区上沿,不占布局
    let area = view()
        .h(move || -> Length { px(area_height()).into() })
        .min_w(px(0.0))
        .style_when(
            move || !stacked(),
            |style| style.flex_1(),
        )
        .child(hit)
        .child(keys)
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .right(px(0.0))
                .pointer_events(PointerEvents::None)
                .child(bubbles),
        );

    let row = move || {
        matches!(
            position.get(),
            SliderValuePosition::Left | SliderValuePosition::Right
        )
    };
    let before = computed(move || {
        matches!(
            position.get(),
            SliderValuePosition::Left | SliderValuePosition::Top
        )
    });
    let value = move |wanted: bool| {
        when(
            move || !skinned && show_value.get() && !tooltip() && before.get() == wanted,
            move || readout(state, range),
        )
    };
    view()
        .w_full()
        .style_when(row, move |style| {
            style
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .mb(px(if skinned { 0.0 } else { 8.0 }))
        })
        .child(value(true))
        .child(area)
        .child(value(false))
}

/// `Shift+方向键` 变化 10;`nsh_base` 不接这组键。
fn shift_step(state: State, event: &KeyEvent) {
    if !event.modifiers.shift {
        return;
    }
    match &*event.key {
        "ArrowRight" | "ArrowUp" => nudge(state, 10.0),
        "ArrowLeft" | "ArrowDown" => nudge(state, -10.0),
        _ => {}
    }
}

/// 单值滑块移动 `delta`(有停靠点时按停靠点数)。范围模式分不出焦点在哪个滑块上。
fn nudge(state: State, delta: f64) {
    if let SliderValue::Single(value) = state.value.get_untracked() {
        let next = state.scale.with(|scale| match &scale.stops {
            Some(_) => scale.from_index(scale.index(value) + delta),
            None => scale.snap((value + delta).clamp(scale.min, scale.max)),
        });
        state.set(SliderValue::Single(next));
    }
}

fn row_design(state: State, variant: Prop<SliderVariant>) -> impl IntoElement {
    let pips = computed(move || variant.get() == SliderVariant::Pips);
    let rtl = computed(layout_rtl);
    let value = move || state.value.get().start();
    // 边框内从起始侧量起的位置换到画面坐标
    let mirror = move |x: f32, width: f32| {
        if rtl.get() {
            state.width.get() - x - width
        } else {
            x
        }
    };
    let pip_center = move |percent: f32| {
        PIP_INSET + percent * (state.width.get() - PIP_INSET * 2.0).max(0.0)
    };
    // 处于最小值时的补偿,保证标记线看得见
    let zero = computed(move || {
        let min = state.scale.with(|scale| scale.min);
        if value() == min {
            if pips.get() { 8.0 } else { 17.0 }
        } else {
            0.0
        }
    });
    let fill_width = move |percent: f32, z: f32| {
        let width = state.width.get();
        if pips.get() {
            percent * width + 20.0 - 20.0 * percent - 2.5 * z
        } else {
            percent * width
        }
    };
    let line_left = move |percent: f32, z: f32| {
        let width = state.width.get();
        if pips.get() {
            percent * width + 11.0 - 24.0 * percent
        } else {
            percent * width - 9.0 + z
        }
    };
    // (填充宽, 标记线左边)
    let target = computed(move || {
        let percent = state.percent(value());
        let z = zero.get();
        (
            fill_width(percent, z).max(0.0),
            line_left(percent, z),
        )
    });
    let shown = signal(target.get_untracked());
    let fill_node = element_ref();
    let line_node = element_ref();
    let measured = Cell::new(false);
    // 抓取条上按下的拖动从第一下起直接赋值
    let direct = stored(false);
    effect(move || {
        let next = target.get();
        let ready = state.width.get() > 0.0;
        untracked(|| {
            let following =
                direct.with(|direct| *direct) || (!pips.get() && state.dragging.get_untracked());
            if measured.replace(ready)
                && !following
                && !reduced_motion()
                && next != shown.get_untracked()
            {
                fill_node.animate_layout(Tier::Fast.layout());
                line_node.animate_layout(Tier::Fast.layout());
            }
            shown.set(next);
        });
    });

    // 指针在行内容里的位置:命中盒两端外扩 8px,再减去边框
    let pointed = move |x: f32| {
        let width = state.width.get_untracked();
        if width <= 0.0 {
            return None;
        }
        let px = (x - EDGE - 1.0).clamp(0.0, width);
        let px = if untracked(layout_rtl) {
            width - px
        } else {
            px
        };
        Some((px, px / width))
    };
    let at = move |percent: f32| {
        state.scale.with(|scale| {
            if untracked(|| pips.get()) {
                let count = scale.intervals() as f32;
                scale.snap(scale.min + f64::from((percent * count).round()) * scale.step)
            } else {
                scale.at(percent)
            }
        })
    };
    let apply = move |x: f32| {
        if let Some((_, percent)) = pointed(x) {
            state.set(SliderValue::Single(at(percent)));
        }
    };
    let drag = move |step: Scrub| match step.phase {
        ScrubPhase::Down => {
            state.pressed.set(true);
            if let Some((px, _)) = pointed(step.x) {
                let (_, line) = shown.get_untracked();
                let grip = !pips.get_untracked() && (line + 1.0..line + 9.0).contains(&px);
                direct.with(|direct| *direct = grip);
            }
            apply(step.x);
        }
        ScrubPhase::Move => {
            if state.pressed.get_untracked() {
                state.dragging.set(true);
                apply(step.x);
            }
        }
        ScrubPhase::Up | ScrubPhase::Cancel => {
            direct.with(|direct| *direct = false);
            state.release();
        }
    };

    // 悬停预览:当前填充边缘到指针下那一步的填充边缘
    let preview = computed(move || {
        let hovered = state.hover.get()?;
        if state.pressed.get() {
            return None;
        }
        let width = state.width.get();
        let (lo, hi) = state.scale.with(|scale| (scale.min, scale.max));
        let from = fill_width(state.percent(value()), zero.get()).max(0.0);
        let q = state.percent(hovered);
        let to = if hovered == lo {
            0.0
        } else if hovered == hi {
            width
        } else {
            fill_width(q, 0.0)
        };
        let span = (to - from).abs();
        Some((mirror(from.min(to), span), span))
    });
    let preview_opacity = animated_value(0.0);
    effect(move || {
        let on = preview.get().is_some();
        untracked(|| fade(&preview_opacity, if on { 1.0 } else { 0.0 }, Tier::Moderate));
    });
    let lit = move || state.hovered.get() || state.pressed.get();

    let dots = when(pips, move || {
        dynamic(move || {
            let marks = state.scale.with(Scale::marks);
            view().absolute().inset(px(0.0)).children(marks.into_iter().map(move |mark| {
                let current = move || value() == mark;
                let center = move || pip_center(state.percent(mark));
                view()
                    .absolute()
                    .left(move || -> Length { px(mirror(center() - PIP / 2.0, PIP)).into() })
                    .top(px((ROW - 2.0 - PIP) / 2.0))
                    .w(px(PIP))
                    .h(px(PIP))
                    .rounded_full()
                    .bg(move || -> AdaptiveColor {
                        let palette = palette();
                        rgba(if current() {
                            palette.foreground
                        } else {
                            faded(palette.muted_foreground, 0.3)
                        })
                        .into()
                    })
                    .opacity(move || if center() < shown.get().0 { 0.0_f32 } else { 1.0 })
            }))
        })
    });
    let number = move |key: &'static str| {
        // 至少有两端格式化结果那么宽
        let end = move |low: bool| {
            move || {
                state
                    .scale
                    .with(|scale| if low { scale.min } else { scale.max })
            }
        };
        let layer = move |child: AnyElement, seen: bool| {
            view()
                .col_start(1)
                .row_start(1)
                .items_end()
                .style_when(move || !seen, |style| style.invisible())
                .accessibility_elements_hidden(!seen)
                .child(child)
        };
        let keys = match key {
            "value" => ["value-min", "value-max"],
            _ => ["mask-min", "mask-max"],
        };
        view()
            .grid()
            .child(layer(figure(state, keys[0], end(true)).into_element(), false))
            .child(layer(figure(state, keys[1], end(false)).into_element(), false))
            .child(layer(figure(state, key, value).into_element(), true))
    };
    let name = move || text(state.label).whitespace_nowrap();
    let texts = |inset: f32, gap: f32| {
        view()
            .absolute()
            .inset(px(0.0))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(gap))
            .px(px(inset))
    };
    // 步点与填充之间垫一层背景色,文字不被步点穿过
    let mask = when(pips, move || {
        let plate = || {
            view()
                .h_full()
                .justify_center()
                .px(px(8.0))
                .bg(color(|p| p.background))
        };
        texts(8.0, 0.0)
            .accessibility_elements_hidden(true)
            .child(when(
                move || !state.label.get().is_empty(),
                move || plate().child(name().text_color(rgba(0))),
            ))
            .child(view().flex_1())
            .child(plate().text_color(rgba(0)).child(number("mask")))
    });
    let line = view()
        .element_ref(&line_node)
        .absolute()
        .left(move || -> Length { px(mirror(shown.get().1, 2.0)).into() })
        .top(move || -> Length { px(if lit() { 7.0 } else { 8.0 }).into() })
        .bottom(move || -> Length { px(if lit() { 7.0 } else { 8.0 }).into() })
        .w(px(2.0))
        .rounded_full()
        .bg(move || -> AdaptiveColor {
            rgba(faded(palette().foreground, if lit() { 0.5 } else { 0.25 })).into()
        });

    let row = color_transition(view())
        .h(px(ROW))
        .overflow_hidden()
        .rounded(radius(|r| r.item))
        .border(px(1.0))
        .border_color(color(|p| p.border))
        .pointer_events(PointerEvents::None)
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if lit() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .focus_within(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(2.0))
        });
    let row = typed(row, TextRole::Body, Weight::NORMAL)
        .child(
            view()
                .h_full()
                .on_layout(move |bounds: &Bounds<Points>| state.width.set(bounds.size.width.0))
                .child(dots)
                .child(mask)
                .child(
                    view()
                        .element_ref(&fill_node)
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(move || -> Length { px(mirror(0.0, shown.get().0)).into() })
                        .w(move || -> Length { px(shown.get().0).into() })
                        .bg(color(|p| p.active)),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(move || -> Length { px(preview.get().map_or(0.0, |p| p.0)).into() })
                        .w(move || -> Length { px(preview.get().map_or(0.0, |p| p.1)).into() })
                        .bg(move || -> AdaptiveColor {
                            rgba(faded(palette().neutral, 0.4)).into()
                        })
                        .bind_opacity(&preview_opacity),
                )
                .child(line)
                .child(
                    texts(16.0, 16.0)
                        .child(name())
                        .child(view().flex_1())
                        .child(number("value")),
                )
                .child(
                    view()
                        .absolute()
                        .left(px(0.0))
                        .right(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .pointer_events(PointerEvents::BoxNone)
                        .on_key_down(move |event: &KeyEvent| shift_step(state, event))
                        .child(semantics(state, false, None).w_full().h_full()),
                ),
        );

    let hit = view()
        .test_id("zx-slider-track")
        .mx(px(-EDGE))
        .px(px(EDGE))
        .cursor(Cursor::EwResize)
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch {
                return;
            }
            state.hovered.set(true);
            if !state.dragging.get_untracked()
                && let Some((_, percent)) = pointed(event.position.x.0)
            {
                state.point(at(percent));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| state.leave());
    let hit = scrub(hit, None, move || state.disabled.get_untracked(), drag).child(row);

    // 气泡锚在指针下那一步的标记线上
    let anchor = move || {
        let q = state.hover.get().map_or(0.0, |v| state.percent(v));
        let width = state.width.get();
        let x = if pips.get() {
            q * width + 12.0 - 24.0 * q
        } else {
            q * width
        };
        mirror(x, 0.0) + 1.0
    };
    view().child(hit).child(
        view()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .right(px(0.0))
            .pointer_events(PointerEvents::None)
            .child(bubble(
                state,
                "bubble",
                move || state.hover.get().unwrap_or_default(),
                move || {
                    state.settled.get() && state.hover.get().is_some() && !state.pressed.get()
                },
                anchor,
                -30.0,
                move || {
                    let intervals = state.scale.with(Scale::intervals) as f32;
                    state.width.get_untracked() / intervals >= GLIDE_GAP
                },
            )),
    )
}
