//! `Slider`:两套设计的滑块。默认尺寸是带文字的步点条或拖动条,紧凑版是轨道加圆滑块。
//! 手感记录见 `components/slider/craft.md`;键盘步进与语义来自 `gpui_kit::base::slider`。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::{
    Escape, Input as BaseInput, InputAccessibility, InputMode, InputState,
};
use gpui_kit::base::slider::{
    Slider as BaseSlider, SliderEvent, SliderState, SliderValue as KeyValue,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Background, BorderStyle, Bounds, ContentMask, Context, Corners,
    CursorStyle, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Subscription, Task, TextAlign,
    Window, canvas, deferred, div, fill, outline, point, px, relative, size, transparent_black,
    white,
};

use crate::input::{TextHandler, TextSync, decimals_of, round_to, sync_text, use_text};
use crate::primitives::{Reveal, SANS, SpringValue, Tier, Weight, ease, spring_px, swap, timed};
use crate::selection::{Pointer, PointerPhase, child_id, pointer_area, tabular_nums, text_width};
use crate::theme::{ActiveZx as _, Radius, ZxSize, color, color_alpha, resolve_size};
use crate::tokens::{Timing, Z_TOOLTIP};

/// 紧凑版滑块占位盒的宽。
const THUMB: f32 = 20.0;
/// 两个滑块中心最近的距离。
const MIN_GAP: f32 = 10.0;
/// 气泡悬停多久才出现;步进气泡在指针离开后停留多久。
const BUBBLE_DELAY: Duration = Duration::from_millis(100);
const BUBBLE_LINGER: Duration = Duration::from_millis(150);
/// 步距达到它时一个气泡在各步之间滑动。
const GLIDE_GAP: f32 = 16.0;
/// `PageUp` / `PageDown` 与 `Shift+方向键` 变化的量。
const LARGE_STEP: f64 = 10.0;

type ChangeHandler = Rc<dyn Fn(SliderValue, &mut Window, &mut App)>;
type Format = Rc<dyn Fn(f64) -> String>;

/// 滑块的值:单个数,或两个滑块的范围。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
    Single(f64),
    Range(f64, f64),
}

impl SliderValue {
    /// 单值本身,或范围的起点。
    pub fn start(self) -> f64 {
        match self {
            Self::Single(value) | Self::Range(value, _) => value,
        }
    }

    /// 单值本身,或范围的终点。
    pub fn end(self) -> f64 {
        match self {
            Self::Single(value) | Self::Range(_, value) => value,
        }
    }

    fn list(self) -> Vec<f64> {
        match self {
            Self::Single(value) => vec![value],
            Self::Range(start, end) => vec![start, end],
        }
    }

    fn from_list(values: &[f64]) -> Self {
        match values {
            [start, end] => Self::Range(*start, *end),
            _ => Self::Single(values[0]),
        }
    }
}

impl From<f64> for SliderValue {
    fn from(value: f64) -> Self {
        Self::Single(value)
    }
}

impl From<[f64; 2]> for SliderValue {
    fn from([start, end]: [f64; 2]) -> Self {
        Self::Range(start, end)
    }
}

/// 默认版的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderVariant {
    /// 每一步一个点。
    #[default]
    Pips,
    /// 连续填充。
    Scrubber,
}

/// 紧凑版数值的位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderValuePosition {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
    /// 悬停或按住时显示在滑块上方。
    Tooltip,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Design {
    Compact,
    Row,
}

#[derive(Clone)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    /// 给了两个以上的允许值时。
    list: Option<Rc<[f64]>>,
}

impl Scale {
    fn new(min: f64, max: f64, step: f64, steps: Option<Vec<f64>>) -> Self {
        let list = steps.and_then(|mut list| {
            list.sort_by(f64::total_cmp);
            list.dedup();
            (list.len() >= 2).then(|| Rc::<[f64]>::from(list))
        });
        let (min, max) = list
            .as_ref()
            .map_or((min, max), |list| (list[0], list[list.len() - 1]));
        Self {
            min,
            max,
            step,
            list,
        }
    }

    fn percent(&self, value: f64) -> f32 {
        if self.max == self.min {
            return 0.0;
        }
        (((value - self.min) / (self.max - self.min)) as f32).clamp(0.0, 1.0)
    }

    fn at(&self, percent: f32) -> f64 {
        self.min + f64::from(percent) * (self.max - self.min)
    }

    fn snap(&self, raw: f64) -> f64 {
        if let Some(list) = &self.list {
            // 正中间时取较小的。
            return list
                .iter()
                .copied()
                .min_by(|a, b| (a - raw).abs().total_cmp(&(b - raw).abs()))
                .unwrap_or(self.min);
        }
        let stepped = if self.step > 0.0 {
            ((raw - self.min) / self.step).round() * self.step + self.min
        } else {
            raw
        };
        round_to(stepped.max(self.min).min(self.max), decimals_of(self.step))
    }

    /// 步值个数。
    fn count(&self) -> usize {
        match &self.list {
            Some(list) => list.len(),
            None if self.step > 0.0 => ((self.max - self.min) / self.step).round() as usize + 1,
            None => 2,
        }
    }

    fn stop(&self, index: usize) -> f64 {
        match &self.list {
            Some(list) => list[index.min(list.len() - 1)],
            None => self.snap(self.min + index as f64 * self.step),
        }
    }

    /// 键盘原语走的坐标:有 `steps` 时按序号,否则就是值本身。返回 (最小, 最大, 步长, 当前)。
    fn keys(&self, value: f64) -> (f32, f32, f32, f32) {
        match &self.list {
            Some(list) => {
                let index = list
                    .iter()
                    .position(|item| *item == self.snap(value))
                    .unwrap_or(0);
                (0.0, (list.len() - 1) as f32, 1.0, index as f32)
            }
            None => (
                self.min as f32,
                self.max as f32,
                self.step as f32,
                value as f32,
            ),
        }
    }

    fn from_key(&self, key: f32) -> f64 {
        match &self.list {
            Some(_) => self.stop(key.round().max(0.0) as usize),
            None => self.snap(f64::from(key)),
        }
    }

    fn large_step(&self, value: f64, direction: f64) -> f64 {
        match &self.list {
            Some(_) => {
                let (_, max, _, index) = self.keys(value);
                self.from_key((index + (direction * LARGE_STEP) as f32).clamp(0.0, max))
            }
            None => self.snap(value + direction * LARGE_STEP),
        }
    }
}

/// 一行或一条轨道的滑块。默认尺寸用带边框的一行;传了范围值、任一紧凑版专属属性,
/// 或尺寸为 `Compact` 时用轨道加圆滑块。
///
/// ```ignore
/// Slider::new("roundness").label("Roundness").max(4.0).default_value(2.0)
/// Slider::new("price").default_value([25.0, 75.0])
/// ```
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    min: f64,
    max: f64,
    step: f64,
    steps: Option<Vec<f64>>,
    size: Option<ZxSize>,
    variant: SliderVariant,
    label: Option<SharedString>,
    format_value: Option<Format>,
    disabled: bool,
    show_steps: Option<bool>,
    show_value: Option<bool>,
    value_position: Option<SliderValuePosition>,
    hide_fill: Option<bool>,
    track_background: Option<Background>,
    fill_background: Option<Background>,
    thumb_color: Option<Hsla>,
    thumb_border_color: Option<Hsla>,
    track_painter: Option<TrackPainter>,
    on_value_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            steps: None,
            size: None,
            variant: SliderVariant::Pips,
            label: None,
            format_value: None,
            disabled: false,
            show_steps: None,
            show_value: None,
            value_position: None,
            hide_fill: None,
            track_background: None,
            fill_background: None,
            thumb_color: None,
            thumb_border_color: None,
            track_painter: None,
            on_value_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// 受控值。
    pub fn value(mut self, value: impl Into<SliderValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 非受控时的初始值;不传为 `min`。
    pub fn default_value(mut self, value: impl Into<SliderValue>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// 拖动、点击、键盘或输入改变值时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// 只能取这些值,覆盖 `min` / `max` / `step`。仅紧凑版。
    pub fn steps(mut self, steps: impl IntoIterator<Item = f64>) -> Self {
        self.steps = Some(steps.into_iter().collect());
        self
    }

    /// 决定用哪套设计;不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 默认版的样式;紧凑版忽略。
    pub fn variant(mut self, variant: SliderVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 可访问名称,同时显示在数值旁。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 格式化显示的数值与提示气泡。
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Some(Rc::new(format));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 在每一步画一个点。紧凑版专属,传了(不论真假)就用紧凑版;以下同。
    pub fn show_steps(mut self, show: impl Into<Option<bool>>) -> Self {
        self.show_steps = show.into();
        self
    }

    pub fn show_value(mut self, show: impl Into<Option<bool>>) -> Self {
        self.show_value = show.into();
        self
    }

    pub fn value_position(mut self, position: impl Into<Option<SliderValuePosition>>) -> Self {
        self.value_position = position.into();
        self
    }

    pub fn hide_fill(mut self, hide: impl Into<Option<bool>>) -> Self {
        self.hide_fill = hide.into();
        self
    }

    pub fn track_background(mut self, background: impl Into<Background>) -> Self {
        self.track_background = Some(background.into());
        self
    }

    pub fn fill_background(mut self, background: impl Into<Background>) -> Self {
        self.fill_background = Some(background.into());
        self
    }

    pub fn thumb_color(mut self, color: Hsla) -> Self {
        self.thumb_color = Some(color);
        self
    }

    pub fn thumb_border_color(mut self, color: Hsla) -> Self {
        self.thumb_border_color = Some(color);
        self
    }

    /// 紧凑版只保留轨道与悬停气泡:轨道由 `painter`(外框、圆角)画,旁边不显示数值。
    /// 取色器的色相与透明度滑轨用它画多段渐变和棋盘格。
    pub(crate) fn color_track(
        mut self,
        painter: impl Fn(Bounds<Pixels>, Pixels, &mut Window) + 'static,
    ) -> Self {
        self.track_painter = Some(Rc::new(painter));
        self
    }

    fn design(&self, cx: &App) -> Design {
        let range = matches!(
            self.value.or(self.default_value),
            Some(SliderValue::Range(..))
        );
        let compact_only = self.steps.is_some()
            || self.show_steps.is_some()
            || self.show_value.is_some()
            || self.value_position.is_some()
            || self.hide_fill.is_some()
            || self.track_background.is_some()
            || self.fill_background.is_some()
            || self.thumb_color.is_some()
            || self.thumb_border_color.is_some()
            || self.track_painter.is_some();
        if range || compact_only || resolve_size(self.size, cx) == ZxSize::Compact {
            Design::Compact
        } else {
            Design::Row
        }
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 事件处理要读的本帧属性。
#[derive(Clone)]
struct Model {
    design: Design,
    variant: SliderVariant,
    scale: Scale,
    controlled: bool,
    rtl: bool,
    on_change: Option<ChangeHandler>,
}

struct Hold {
    /// 非受控值。
    value: Vec<f64>,
    /// 画面上的值。
    current: Vec<f64>,
    model: Model,
    /// 各滑块的位置(0..1)。
    thumbs: Vec<SpringValue>,
    /// 默认版在最小值处给标记线留的位置。
    offset: SpringValue,
    focus: [FocusHandle; 2],
    drag: Option<usize>,
    /// 悬停处的横坐标(轨道坐标,已按 RTL 镜像)。
    hover: Option<f32>,
    /// 上次指针事件时的轨道宽和命中盒顶部(窗口坐标)。
    width: f32,
    top: f32,
    /// 气泡延迟已过。
    ready: bool,
    delay: Option<Task<()>>,
    linger: Option<Task<()>>,
    bubble: Reveal,
    anchor: SpringValue,
    bubble_text: SharedString,
    preview: (f32, f32),
    /// 默认版当前点、上一个点和两者之间的过渡。
    dot: (usize, usize),
    dot_fade: SpringValue,
    editing: Option<(usize, u32)>,
    edits: u32,
}

impl Hold {
    fn gliding(&self) -> bool {
        let scale = &self.model.scale;
        let gap = match self.model.design {
            Design::Compact => (self.width - THUMB) / (scale.count().max(2) - 1) as f32,
            Design::Row => {
                let span = scale.max - scale.min;
                if span == 0.0 {
                    0.0
                } else {
                    (scale.step / span) as f32 * self.width
                }
            }
        };
        gap >= GLIDE_GAP
    }

    /// 默认版里 `x` 处的值。
    fn row_value(&self, x: f32) -> f64 {
        let scale = &self.model.scale;
        let percent = if self.width > 0.0 {
            x / self.width
        } else {
            0.0
        };
        match self.model.variant {
            SliderVariant::Pips => {
                let last = scale.count().max(1) - 1;
                scale.stop((percent * last as f32).round() as usize)
            }
            SliderVariant::Scrubber => scale.snap(scale.at(percent)),
        }
    }

    /// 紧凑版里指针在命中盒 `x` 处对应的值。
    fn compact_value(&self, x: f32) -> f64 {
        let track = self.width - THUMB;
        let scale = &self.model.scale;
        if track <= 0.0 {
            return scale.min;
        }
        scale.snap(scale.at((x - THUMB / 2.0).clamp(0.0, track) / track))
    }

    fn with(&self, index: usize, value: f64) -> Vec<f64> {
        let mut next = self.current.clone();
        next[index] = value;
        next
    }

    fn move_thumb(&mut self, index: usize, to: f32, direct: bool, cx: &App) {
        if direct {
            self.thumbs[index].snap(to);
        } else {
            self.thumbs[index].set_target(to, cx);
        }
    }

    /// 紧凑版按下或拖到 `x`:吸附、做两滑块之间的限制,返回新值。
    fn drag_compact(&mut self, index: usize, x: f32, direct: bool, cx: &App) -> Option<Vec<f64>> {
        let track = self.width - THUMB;
        if track <= 0.0 {
            return None;
        }
        let scale = self.model.scale.clone();
        let mut value = self.compact_value(x);
        let mut pixel = scale.percent(value) * track;
        if self.current.len() > 1 {
            let other = scale.percent(self.current[1 - index]) * track;
            let limit = if index == 0 {
                pixel.min(other - MIN_GAP)
            } else {
                pixel.max(other + MIN_GAP)
            }
            .clamp(0.0, track);
            if limit != pixel {
                pixel = limit;
                value = scale.snap(scale.at(pixel / track));
            }
        }
        self.move_thumb(index, pixel / track, direct, cx);
        Some(self.with(index, value))
    }

    fn drag_row(&mut self, x: f32, direct: bool, cx: &App) -> Option<Vec<f64>> {
        let value = self.row_value(x);
        let to = self.model.scale.percent(value);
        self.move_thumb(0, to, direct, cx);
        Some(self.with(0, value))
    }

    fn pointer(&mut self, pointer: Pointer, cx: &mut Context<Self>) -> Option<Vec<f64>> {
        let compact = self.model.design == Design::Compact;
        let full = f32::from(pointer.bounds.size.width);
        // 默认版的坐标从边框内沿量起。
        let (width, raw) = if compact {
            (full, pointer.x())
        } else {
            (full - 2.0, pointer.x() - 1.0)
        };
        let x = if self.model.rtl { width - raw } else { raw }.clamp(0.0, width.max(0.0));
        cx.notify();
        match pointer.phase {
            PointerPhase::Down => {
                self.width = width;
                self.hide_bubble(true, cx);
                if compact {
                    let track = width - THUMB;
                    let pixel = x - THUMB / 2.0;
                    // 等距取第一个。
                    let index = (0..self.thumbs.len())
                        .min_by(|a, b| {
                            let from =
                                |i: &usize| (self.thumbs[*i].target() * track - pixel).abs();
                            from(a).total_cmp(&from(b))
                        })
                        .unwrap_or(0);
                    self.drag = Some(index);
                    self.drag_compact(index, x, false, cx)
                } else {
                    // 在抓取条上按下,从第一下起就直接赋值。
                    let grip = self.thumbs[0].value() * width + self.offset.value();
                    let direct = self.model.variant == SliderVariant::Scrubber
                        && (grip - 8.0..=grip).contains(&x);
                    self.drag = Some(0);
                    self.drag_row(x, direct, cx)
                }
            }
            PointerPhase::Move => {
                let index = self.drag?;
                if compact {
                    self.drag_compact(index, x, true, cx)
                } else {
                    self.drag_row(x, self.model.variant == SliderVariant::Scrubber, cx)
                }
            }
            PointerPhase::Up | PointerPhase::Cancel => {
                self.drag = None;
                None
            }
            PointerPhase::Hover => {
                if self.drag.is_none() {
                    self.width = width;
                    self.top = f32::from(pointer.bounds.top());
                    self.hover = Some(x);
                    self.linger = None;
                    self.start_delay(cx);
                }
                None
            }
            PointerPhase::Leave => {
                self.hide_bubble(false, cx);
                None
            }
        }
    }

    fn start_delay(&mut self, cx: &mut Context<Self>) {
        if self.ready || self.delay.is_some() {
            return;
        }
        self.delay = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BUBBLE_DELAY).await;
            this.update(cx, |hold, cx| {
                hold.ready = true;
                cx.notify();
            })
            .ok();
        }));
    }

    /// 清掉悬停。步进气泡在指针离开后多停一会儿。
    fn hide_bubble(&mut self, immediate: bool, cx: &mut Context<Self>) {
        self.hover = None;
        self.delay = None;
        if immediate || !self.ready || !self.gliding() {
            self.ready = false;
            self.linger = None;
            return;
        }
        self.linger = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BUBBLE_LINGER).await;
            this.update(cx, |hold, cx| {
                hold.ready = false;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// 把新值交给状态和回调。
fn commit(hold: &Entity<Hold>, next: Vec<f64>, window: &mut Window, cx: &mut App) {
    let handler = hold.update(cx, |hold, cx| {
        if hold.current == next {
            return None;
        }
        if !hold.model.controlled {
            hold.value.clone_from(&next);
        }
        hold.current.clone_from(&next);
        cx.notify();
        hold.model.on_change.clone()
    });
    if let Some(handler) = handler {
        handler(SliderValue::from_list(&next), window, cx);
    }
}

/// 键盘与输入框改一个值:范围模式不越过另一个(可以相等)。
fn adjust(
    hold: &Entity<Hold>,
    index: usize,
    target: impl FnOnce(&Scale, f64) -> f64,
    window: &mut Window,
    cx: &mut App,
) {
    let state = hold.read(cx);
    let Some(&from) = state.current.get(index) else {
        return;
    };
    let mut value = target(&state.model.scale, from);
    if state.current.len() > 1 {
        let other = state.current[1 - index];
        value = if index == 0 {
            value.min(other)
        } else {
            value.max(other)
        };
    }
    let next = state.with(index, value);
    commit(hold, next, window, cx);
}

/// 结束编辑;`text` 为 `None` 表示取消。
fn finish_edit(
    hold: &Entity<Hold>,
    serial: u32,
    text: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) {
    let index = hold.update(cx, |hold, cx| {
        let (index, current) = hold.editing?;
        if current != serial {
            return None;
        }
        hold.editing = None;
        cx.notify();
        Some(index)
    });
    let parsed = text
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite());
    if let Some((index, value)) = index.zip(parsed) {
        adjust(hold, index, |scale, _| scale.snap(value), window, cx);
    }
}

/// 键盘原语的状态和它的订阅。
struct Thumb {
    slider: Entity<SliderState>,
    _subscription: Subscription,
}

/// 一帧里各部分共用的东西。
struct Frame {
    id: ElementId,
    model: Model,
    values: Vec<f64>,
    positions: Vec<f32>,
    label: Option<SharedString>,
    format: Format,
    disabled: bool,
    focused: Option<usize>,
    keyboard: bool,
}

impl Frame {
    fn text(&self, value: f64) -> SharedString {
        (self.format)(value).into()
    }

    fn name(&self, index: usize) -> SharedString {
        let end = if index == 0 { "minimum" } else { "maximum" };
        match (&self.label, self.values.len() > 1) {
            (Some(label), true) => format!("{label} {end}").into(),
            (Some(label), false) => label.clone(),
            (None, true) if index == 0 => "Minimum".into(),
            (None, true) => "Maximum".into(),
            (None, false) => SharedString::default(),
        }
    }

    /// 第 `index` 个值的键盘停靠点:零尺寸,指针事件不经过它。
    fn thumb_key(
        &self,
        hold: &Entity<Hold>,
        index: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let (min, max, step, key) = self.model.scale.keys(self.values[index]);
        let thumb = window.use_keyed_state(
            child_id(&self.id, format!("zx-thumb-{index}-{min}-{max}-{step}")),
            cx,
            |window, cx| {
                let slider = cx.new(|_| {
                    SliderState::new()
                        .max(max)
                        .min(min)
                        .step(step)
                        .default_value(key)
                });
                let hold = hold.clone();
                let subscription =
                    window.subscribe(&slider, cx, move |_, event: &SliderEvent, window, cx| {
                        if let SliderEvent::Change(value) = event {
                            let key = value.end();
                            adjust(&hold, index, |scale, _| scale.from_key(key), window, cx);
                        }
                    });
                Thumb {
                    slider,
                    _subscription: subscription,
                }
            },
        );
        let slider = thumb.read(cx).slider.clone();
        if slider.read(cx).value() != KeyValue::Single(key) {
            slider.update(cx, |slider, cx| slider.set_value(key, window, cx));
        }
        let focus = hold.read(cx).focus[index].clone().tab_stop(!self.disabled);
        let rtl = self.model.rtl;
        let hold = hold.clone();
        div()
            .absolute()
            .size(px(0.))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if modifiers.control || modifiers.alt || modifiers.platform {
                    return;
                }
                let forward = if rtl { -1.0 } else { 1.0 };
                let direction = match (event.keystroke.key.as_str(), modifiers.shift) {
                    ("pageup", false) | ("up", true) => 1.0,
                    ("pagedown", false) | ("down", true) => -1.0,
                    ("right", true) => forward,
                    ("left", true) => -forward,
                    _ => return,
                };
                window.prevent_default();
                cx.stop_propagation();
                adjust(
                    &hold,
                    index,
                    |scale, from| scale.large_step(from, direction),
                    window,
                    cx,
                );
            })
            .child(
                BaseSlider::new(&slider)
                    .disabled(self.disabled)
                    .accessibility_label(self.name(index))
                    .when(!self.disabled, |this| this.track_focus(&focus))
                    .size(px(0.)),
            )
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let design = self.design(cx);
        let Self {
            id,
            value,
            default_value,
            min,
            max,
            step,
            steps,
            variant,
            label,
            format_value,
            disabled,
            show_steps,
            show_value,
            value_position,
            hide_fill,
            track_background,
            fill_background,
            thumb_color,
            thumb_border_color,
            track_painter,
            on_value_change,
            style,
            ..
        } = self;
        let scale = Scale::new(min, max, step, steps);
        let model = Model {
            design,
            variant,
            scale: scale.clone(),
            controlled: value.is_some(),
            rtl: gpui_kit::base::LayoutDirection::global(cx).is_rtl(),
            on_change: on_value_change,
        };
        let initial = default_value.map_or_else(|| vec![scale.min], SliderValue::list);
        let hold = window.use_keyed_state(child_id(&id, "zx-slider"), cx, {
            let model = model.clone();
            |_, cx| Hold {
                value: initial,
                current: Vec::new(),
                model,
                thumbs: Vec::new(),
                offset: SpringValue::pixels(0.0, Tier::Fast, cx),
                focus: [cx.focus_handle(), cx.focus_handle()],
                drag: None,
                hover: None,
                width: 0.0,
                top: 0.0,
                ready: false,
                delay: None,
                linger: None,
                bubble: Reveal::new(false, Tier::Fast, cx),
                anchor: SpringValue::new(0.0, Tier::Fast, cx),
                bubble_text: SharedString::default(),
                preview: (0.0, 0.0),
                dot: (usize::MAX, usize::MAX),
                dot_fade: SpringValue::new(1.0, Tier::Fast, cx),
                editing: None,
                edits: 0,
            }
        });
        let values = value.map_or_else(|| hold.read(cx).value.clone(), SliderValue::list);
        let positions = hold.update(cx, |hold, cx| {
            let rebuild = hold.thumbs.len() != values.len() || hold.model.design != design;
            hold.current.clone_from(&values);
            hold.model = model.clone();
            if disabled {
                hold.drag = None;
                hold.hover = None;
                hold.ready = false;
                hold.delay = None;
                hold.linger = None;
                hold.editing = None;
            }
            if rebuild {
                let tier = match design {
                    Design::Compact => Tier::Moderate,
                    Design::Row => Tier::Fast,
                };
                hold.drag = None;
                hold.thumbs = values
                    .iter()
                    .map(|value| SpringValue::new(model.scale.percent(*value), tier, cx))
                    .collect();
                hold.offset.snap(offset_for(&model, values[0]));
            }
            let drag = hold.drag;
            hold.thumbs
                .iter_mut()
                .zip(&values)
                .enumerate()
                .map(|(index, (thumb, value))| {
                    // 拖动中位置归指针。
                    let target = if drag == Some(index) {
                        thumb.target()
                    } else {
                        model.scale.percent(*value)
                    };
                    thumb.tick(target, window, cx)
                })
                .collect::<Vec<_>>()
        });

        let focused = hold
            .read(cx)
            .focus
            .iter()
            .take(values.len())
            .position(|focus| focus.is_focused(window));
        let frame = Frame {
            id,
            model,
            values,
            positions,
            label,
            format: format_value.unwrap_or_else(|| Rc::new(|value| value.to_string())),
            disabled,
            focused,
            keyboard: window.last_input_was_keyboard(),
        };

        let body = match design {
            Design::Row => row(&frame, &hold, window, cx),
            Design::Compact => compact(
                &frame,
                &hold,
                Compact {
                    show_steps: show_steps.unwrap_or(false),
                    show_value: show_value.unwrap_or(true),
                    position: value_position.unwrap_or_default(),
                    hide_fill: hide_fill.unwrap_or(false),
                    track_background,
                    fill_background,
                    thumb_color,
                    thumb_border_color,
                    track_painter,
                },
                window,
                cx,
            ),
        };
        let mut root = div()
            .relative()
            .w_full()
            .font_family(SANS)
            .font_features(tabular_nums())
            .when(disabled, |this| this.opacity(0.5))
            .child(body);
        gpui_kit::Refineable::refine(root.style(), &style);
        root
    }
}

fn offset_for(model: &Model, value: f64) -> f32 {
    if value > model.scale.min {
        return 0.0;
    }
    match model.variant {
        SliderVariant::Pips => 8.0,
        SliderVariant::Scrubber => 17.0,
    }
}

/// 轨道坐标里的一段矩形,RTL 时左右镜像。
#[derive(Clone, Copy)]
struct Canvas {
    bounds: Bounds<Pixels>,
    rtl: bool,
}

impl Canvas {
    fn width(self) -> f32 {
        f32::from(self.bounds.size.width)
    }

    fn rect(self, from: f32, to: f32, top: f32, bottom: f32) -> Bounds<Pixels> {
        let (from, to) = if self.rtl {
            (self.width() - to, self.width() - from)
        } else {
            (from, to)
        };
        Bounds::new(
            self.bounds.origin + point(px(from), px(top)),
            size(px((to - from).max(0.0)), px(bottom - top)),
        )
    }

    /// 起点侧与终点侧各自的圆角。
    fn corners(self, start: f32, end: f32) -> Corners<Pixels> {
        let (left, right) = if self.rtl {
            (end, start)
        } else {
            (start, end)
        };
        Corners {
            top_left: px(left),
            bottom_left: px(left),
            top_right: px(right),
            bottom_right: px(right),
        }
    }
}

/// 只画 `clip` 里的部分。
fn clipped(window: &mut Window, clip: Bounds<Pixels>, paint: impl FnOnce(&mut Window)) {
    if clip.size.width > px(0.) {
        window.with_content_mask(Some(ContentMask { bounds: clip }), paint);
    }
}

/// 提示气泡:中心对准 `left..width-right` 这段里 `at` 比例处,`top` 相对定位父级。
#[allow(clippy::too_many_arguments)]
fn bubble(
    id: ElementId,
    text: SharedString,
    (left, right): (f32, f32),
    at: f32,
    top: f32,
    shown: f32,
    rtl: bool,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = cx.zx();
    let background = color(theme.colors().foreground);
    let foreground = color(theme.colors().background);
    let radius = px(theme.radii().item);
    let caption = ZxSize::Default.sizes().caption;
    let lift = if cx.reduce_motion() {
        0.0
    } else {
        4.0 * (1.0 - shown)
    };
    let body = div()
        .debug_selector(|| "zx-slider-bubble".into())
        .flex_shrink_0()
        .px(px(8.))
        .py(px(4.))
        .rounded(radius)
        .bg(background)
        .text_color(foreground)
        .text_size(px(caption.size))
        .line_height(px(caption.line_height))
        .font_weight(Weight::Normal.font_weight())
        .whitespace_nowrap()
        .opacity(shown.clamp(0.0, 1.0))
        .child(swap(id, text, |text| div().child(text.clone())));
    deferred(
        div()
            .absolute()
            .top(px(top + lift))
            .left(px(left))
            .right(px(right))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .map(|this| {
                        if rtl {
                            this.right(relative(at))
                        } else {
                            this.left(relative(at))
                        }
                    })
                    .w(px(0.))
                    .flex()
                    .justify_center()
                    .child(body),
            ),
    )
    .with_priority(Z_TOOLTIP as usize)
}

/// 单个提示气泡这一帧的状态;`target` 是该显示时的(锚点比例, 文字)。
fn hover_bubble(
    hold: &Entity<Hold>,
    target: Option<(f32, SharedString)>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(f32, SharedString, f32, bool)> {
    hold.update(cx, |hold, cx| {
        let glide = hold.gliding();
        let visible = hold.ready;
        if let Some((at, text)) = target {
            if !glide || hold.bubble.is_hidden() {
                hold.anchor.snap(at);
            } else if at != hold.anchor.target() {
                hold.anchor.set_target(at, cx);
            }
            hold.bubble_text = text;
        }
        let shown = hold.bubble.tick(visible, window, cx);
        let anchor = hold.anchor.target();
        let at = hold.anchor.tick(anchor, window, cx);
        (!hold.bubble.is_hidden()).then(|| (at, hold.bubble_text.clone(), shown, glide))
    })
}

fn pointer_handler(hold: &Entity<Hold>) -> impl Fn(Pointer, &mut Window, &mut App) + 'static {
    let hold = hold.clone();
    move |pointer, window, cx| {
        if let Some(next) = hold.update(cx, |hold, cx| hold.pointer(pointer, cx)) {
            commit(&hold, next, window, cx);
        }
    }
}

fn row(frame: &Frame, hold: &Entity<Hold>, window: &mut Window, cx: &mut App) -> Div {
    let id = &frame.id;
    let scale = frame.model.scale.clone();
    let variant = frame.model.variant;
    let rtl = frame.model.rtl;
    let pips = variant == SliderVariant::Pips;
    let value = frame.values[0];
    let position = frame.positions[0];
    let body = ZxSize::Default.sizes().body;

    let current_dot = (scale.percent(value) * (scale.count().max(1) - 1) as f32).round() as usize;
    let (offset, hover, width, top, dot, previous_dot, fade) = hold.update(cx, |hold, cx| {
        let target = offset_for(&frame.model, value);
        let offset = hold.offset.tick(target, window, cx);
        if hold.dot.0 != current_dot {
            if hold.dot.0 != usize::MAX {
                hold.dot_fade.snap(0.0);
            }
            hold.dot = (current_dot, hold.dot.0);
        }
        let fade = hold.dot_fade.tick(1.0, window, cx).clamp(0.0, 1.0);
        (
            offset,
            hold.hover,
            hold.width,
            hold.top,
            hold.dot.0,
            hold.dot.1,
            fade,
        )
    });

    // 悬停处会吸附到的值。
    let snapped = hover.map(|x| scale.percent(hold.read(cx).row_value(x)));
    let edge = move |percent: f32, offset: f32, width: f32| {
        if pips {
            percent * width + 20.0 - 20.0 * percent - 2.5 * offset
        } else {
            percent * width
        }
    };
    let preview = hold.update(cx, |hold, _| {
        if let Some(q) = snapped {
            let from = edge(position, offset, width);
            let to = if q <= 0.0 {
                0.0
            } else if q >= 1.0 {
                width
            } else {
                edge(q, 0.0, width)
            };
            hold.preview = (from.min(to), from.max(to));
        }
        hold.preview
    });
    let preview_opacity = timed(
        child_id(id, "zx-preview"),
        if snapped.is_some() { 1.0 } else { 0.0 },
        Timing::SLIDER_PREVIEW,
        window,
        cx,
    );

    let focus_ringed = frame.focused.is_some() && frame.keyboard;
    let engaged = hover.is_some() || hold.read(cx).drag.is_some();
    let lit = engaged || focus_ringed;
    let inset = spring_px(
        child_id(id, "zx-line-inset"),
        px(if lit { 7.0 } else { 8.0 }),
        Tier::Fast,
        window,
        cx,
    );
    let theme = cx.zx();
    let palette = theme.colors();
    let foreground = color(palette.foreground);
    let muted = color(palette.muted_foreground);
    let background = color(palette.background);
    let active = color(palette.active);
    let preview_color = color_alpha(palette.neutral, 0.4);
    let border = color(palette.border);
    let ring = color(palette.focus_ring);
    let radius = if theme.radius() == Radius::Sharp {
        theme.radii().item
    } else {
        theme.radii().item.min(16.0)
    };
    let line_alpha = if focus_ringed {
        1.0
    } else if engaged {
        0.5
    } else {
        0.25
    };
    let line = ease(
        child_id(id, "zx-line"),
        color_alpha(palette.foreground, line_alpha),
        Tier::Fast,
        window,
        cx,
    );
    let ink = ease(
        child_id(id, "zx-ink"),
        if lit { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );
    let ring = ease(
        child_id(id, "zx-outline"),
        if focus_ringed {
            ring
        } else {
            ring.opacity(0.0)
        },
        Tier::Fast,
        window,
        cx,
    );

    let text = frame.text(value);
    let label = frame.label.clone().unwrap_or_default();
    let measure = |text: &SharedString| text_width(text, body.size, Weight::Normal, window);
    // 数值宽度按两端里较长的预留(负号会让 `min` 更长)。
    let characters = (frame.format)(scale.min)
        .chars()
        .count()
        .max((frame.format)(scale.max).chars().count());
    let reserved = characters as f32 * measure(&"0".into());
    let value_box = reserved.max(measure(&text) + 16.0);
    let label_box = (!label.is_empty()).then(|| measure(&label) + 16.0);
    let count = scale.count();

    let paint = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let area = Canvas { bounds, rtl };
            let width = area.width();
            let height = f32::from(bounds.size.height);
            let whole = area.rect(0.0, width, 0.0, height);
            let radius = (radius - 1.0).max(0.0);
            let shape = |color: Hsla| fill(whole, color).corner_radii(px(radius));
            let filled = edge(position, offset, width).clamp(0.0, width);
            if pips {
                // 填充左侧的点藏掉。
                let visible = area.rect(filled + 1.0, width, 0.0, height);
                clipped(window, visible, |window| {
                    for index in 0..count {
                        let q = scale.percent(scale.stop(index));
                        let center = 14.5 + q * (width - 29.0);
                        let rest = muted.opacity(0.3);
                        let paint = if index == dot {
                            mix_colors(rest, foreground, fade)
                        } else if index == previous_dot {
                            mix_colors(foreground, rest, fade)
                        } else {
                            rest
                        };
                        window.paint_quad(
                            fill(
                                area.rect(
                                    center - 2.5,
                                    center + 2.5,
                                    height / 2.0 - 2.5,
                                    height / 2.0 + 2.5,
                                ),
                                paint,
                            )
                            .corner_radii(px(2.5)),
                        );
                    }
                });
                // 文字占位盖住下面的点。
                let value_from = width - 8.0 - value_box;
                window.paint_quad(fill(
                    area.rect(value_from, width - 8.0, 0.0, height),
                    background,
                ));
                if let Some(label_box) = label_box {
                    window.paint_quad(fill(
                        area.rect(8.0, 8.0 + label_box, 0.0, height),
                        background,
                    ));
                }
            }
            clipped(window, area.rect(0.0, filled, 0.0, height), |window| {
                window.paint_quad(shape(active));
            });
            if preview_opacity > 0.0 {
                clipped(
                    window,
                    area.rect(preview.0, preview.1, 0.0, height),
                    |window| {
                        let color = preview_color.opacity(preview_color.a * preview_opacity);
                        window.paint_quad(shape(color));
                    },
                );
            }
            let left = if pips {
                position * width + 11.0 - 24.0 * position
            } else {
                position * width - 9.0 + offset
            };
            let inset = f32::from(inset);
            window.paint_quad(
                fill(area.rect(left, left + 2.0, inset, height - inset), line).corner_radii(px(1.)),
            );
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();

    let row = div()
        .relative()
        .flex()
        .when(rtl, |this| this.flex_row_reverse())
        .items_center()
        .justify_between()
        .gap(px(if pips { 16.0 } else { 24.0 }))
        .h(px(32.))
        .px(px(16.))
        .border_1()
        .border_color(border)
        .rounded(px(radius))
        .text_size(px(body.size))
        .line_height(px(body.line_height))
        .text_color(ink)
        .whitespace_nowrap()
        .child(paint)
        .child(div().min_w_0().child(label))
        .child(
            div()
                .flex_shrink_0()
                .min_w(px(reserved))
                .text_right()
                .child(text),
        )
        .child(
            // 焦点描边:离边框 2px,不被行内容影响。
            div()
                .absolute()
                .top(px(-4.))
                .bottom(px(-4.))
                .left(px(-4.))
                .right(px(-4.))
                .border_1()
                .border_color(ring)
                .rounded(px(radius + 3.0)),
        );
    let hit = div()
        .debug_selector(|| "zx-slider-hit".into())
        .w_full()
        .when(!frame.disabled, |this| {
            this.cursor(CursorStyle::ResizeLeftRight)
        })
        .child(row);
    let area = pointer_area(
        child_id(id, "zx-hit"),
        hit,
        pointer_handler(hold),
        window,
        cx,
    )
    .outset(px(8.))
    .disabled(frame.disabled);

    let target = snapped.map(|q| (q, frame.text(hold.read(cx).row_value(hover.unwrap_or(0.0)))));
    let tip = hover_bubble(hold, target, window, cx).map(|(at, text, shown, glide)| {
        // 步进气泡默认在上方,放不下时翻到行下面。
        let top = if !glide {
            -30.0
        } else if top - 38.0 >= 0.0 {
            -38.0
        } else {
            46.0
        };
        let side = if pips { 13.0 } else { 1.0 };
        bubble(
            child_id(id, "zx-bubble"),
            text,
            (side, side),
            at,
            top,
            shown,
            rtl,
            cx,
        )
    });
    let key = frame.thumb_key(hold, 0, window, cx).top_0().left_0();

    div()
        .relative()
        .w_full()
        .child(area)
        .children(tip)
        .child(key)
}

fn mix_colors(from: Hsla, to: Hsla, t: f32) -> Hsla {
    use gpui_kit::base::motion::Interpolate as _;
    from.interpolate(&to, t)
}

struct Compact {
    show_steps: bool,
    show_value: bool,
    position: SliderValuePosition,
    hide_fill: bool,
    track_background: Option<Background>,
    fill_background: Option<Background>,
    thumb_color: Option<Hsla>,
    thumb_border_color: Option<Hsla>,
    track_painter: Option<TrackPainter>,
}

type TrackPainter = Rc<dyn Fn(Bounds<Pixels>, Pixels, &mut Window)>;

fn compact(
    frame: &Frame,
    hold: &Entity<Hold>,
    options: Compact,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let id = &frame.id;
    let scale = frame.model.scale.clone();
    let rtl = frame.model.rtl;
    let position = options.position;
    let tooltip = position == SliderValuePosition::Tooltip;
    let count = frame.values.len();

    let (hover, width, top, drag) = {
        let hold = hold.read(cx);
        (hold.hover, hold.width, hold.top, hold.drag)
    };
    let engaged = hover.is_some() || drag.is_some();
    // 悬停处会吸附到的值,它的滑块中心,以及预览条。
    let snapped = hover.map(|x| {
        let value = hold.read(cx).compact_value(x);
        (value, scale.percent(value))
    });
    let positions = frame.positions.clone();
    let preview = hold.update(cx, |hold, _| {
        if let Some((value, q)) = snapped {
            let center = |p: f32| THUMB / 2.0 + p * (width - THUMB);
            let at = center(q);
            let near = hold
                .thumbs
                .iter()
                .map(|thumb| center(thumb.target()))
                .min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
                .unwrap_or(at);
            // 两端直接铺到头,不留缝。
            let end = if value <= scale.min {
                0.0
            } else if value >= scale.max {
                width
            } else {
                at
            };
            hold.preview = (near, end);
        }
        hold.preview
    });
    let preview_opacity = timed(
        child_id(id, "zx-preview"),
        if snapped.is_some() { 1.0 } else { 0.0 },
        Timing::SLIDER_PREVIEW,
        window,
        cx,
    );
    let dot_size = f32::from(spring_px(
        child_id(id, "zx-dot"),
        px(if engaged { 5.0 } else { 4.0 }),
        Tier::Moderate,
        window,
        cx,
    ));

    let theme = cx.zx();
    let palette = theme.colors();
    let sharp = theme.radius() == Radius::Sharp;
    let border = color(palette.border);
    let muted = color(palette.muted_foreground);
    let foreground = color(palette.foreground);
    let ring = color(palette.focus_ring);
    let preview_color = color_alpha(palette.neutral, 0.4);
    let fill_color: Background = options.fill_background.unwrap_or_else(|| {
        if theme.is_dark() {
            color_alpha(palette.neutral, 0.4).into()
        } else {
            color_alpha(palette.selected, 0.5).into()
        }
    });
    let track_color = options
        .track_background
        .unwrap_or_else(|| transparent_black().into());
    let painter = options.track_painter.clone();

    let show_steps = options.show_steps;
    let hide_fill = options.hide_fill;
    let dots = scale.clone();
    let paint = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let area = Canvas { bounds, rtl };
            let width = area.width();
            let radius = |r: f32| if sharp { 0.0 } else { r };
            let outer = area.rect(1.0, width - 1.0, 9.0, 27.0);
            let inner = area.rect(2.0, width - 2.0, 10.0, 26.0);
            match &painter {
                Some(painter) => painter(outer, px(radius(9.0)), window),
                None => window.paint_quad(fill(outer, track_color).corner_radii(px(radius(9.0)))),
            }
            let thumb = |p: f32| p * (width - THUMB);
            if !hide_fill {
                // 从药丸起点到滑块;范围时在两个滑块之间。
                let (from, to) = match positions[..] {
                    [start, end] => (thumb(start) + 11.0, thumb(end) + 11.0),
                    _ => (2.0, thumb(positions[0]) + 11.0),
                };
                let corner = if count > 1 { 0.0 } else { radius(8.0) };
                window.paint_quad(
                    fill(area.rect(from, to, 10.0, 26.0), fill_color)
                        .corner_radii(area.corners(corner, 0.0)),
                );
            }
            if preview_opacity > 0.0 {
                let (near, end) = preview;
                // 只有远离滑块的一端是半圆。
                let round = radius(8.0);
                let corners = if end > near {
                    area.corners(0.0, round)
                } else {
                    area.corners(round, 0.0)
                };
                let from = near.min(end).max(2.0);
                let to = near.max(end).min(width - 2.0);
                clipped(window, inner, |window| {
                    window.paint_quad(
                        fill(
                            area.rect(from, to, 10.0, 26.0),
                            preview_color.opacity(preview_color.a * preview_opacity),
                        )
                        .corner_radii(corners),
                    );
                });
            }
            window.paint_quad(
                outline(outer, border, BorderStyle::Solid).corner_radii(px(radius(9.0))),
            );
            if show_steps {
                // 填充侧的点藏掉:单值藏滑块左边,范围藏两个滑块之间。
                let spans = match positions[..] {
                    [start, end] => [
                        (0.0, thumb(start) + 9.0),
                        (thumb(end) + 11.0, width),
                    ],
                    _ => [(thumb(positions[0]) + 11.0, width), (0.0, 0.0)],
                };
                for (from, to) in spans {
                    clipped(window, area.rect(from, to, 0.0, 36.0), |window| {
                        for index in 0..dots.count() {
                            let center = THUMB / 2.0 + thumb(dots.percent(dots.stop(index)));
                            let half = dot_size / 2.0;
                            window.paint_quad(
                                fill(
                                    area.rect(
                                        center - half,
                                        center + half,
                                        18.0 - half,
                                        18.0 + half,
                                    ),
                                    muted.opacity(0.3),
                                )
                                .corner_radii(px(half)),
                            );
                        }
                    });
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();

    let thumb_color = options.thumb_color.unwrap_or_else(white);
    let knob_radius = if sharp { px(0.) } else { px(8.) };
    let ring_radius = if sharp { px(0.) } else { px(12.) };
    let knobs: Vec<Div> = (0..count)
        .map(|index| {
            let p = frame.positions[index];
            let ringed = frame.focused == Some(index) && frame.keyboard;
            let ring = ease(
                child_id(id, format!("zx-ring-{index}")),
                if ringed { ring } else { ring.opacity(0.0) },
                Tier::Fast,
                window,
                cx,
            );
            let key = frame.thumb_key(hold, index, window, cx).top(px(10.)).left(px(10.));
            let knob = div()
                .debug_selector(move || format!("zx-slider-thumb-{index}"))
                .absolute()
                .top_0()
                .map(|this| {
                    if rtl {
                        this.right(relative(p))
                    } else {
                        this.left(relative(p))
                    }
                })
                .size(px(THUMB))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(16.))
                        .rounded(knob_radius)
                        .bg(thumb_color)
                        .when_some(options.thumb_border_color, |this, color| {
                            this.border_1().border_color(color)
                        })
                        .shadow(vec![gpui_kit::BoxShadow {
                            color: gpui_kit::black().opacity(0.1),
                            offset: point(px(0.), px(1.)),
                            blur_radius: px(2.),
                            spread_radius: px(0.),
                            inset: false,
                        }]),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .bottom(px(-2.))
                        .left(px(-2.))
                        .right(px(-2.))
                        .border_1()
                        .border_color(ring)
                        .rounded(ring_radius),
                )
                .child(key);
            // 左沿在 `p × (W − 20)`。
            div()
                .absolute()
                .top(px(8.))
                .h(px(THUMB))
                .map(|this| {
                    if rtl {
                        this.left(px(THUMB)).right_0()
                    } else {
                        this.left_0().right(px(THUMB))
                    }
                })
                .child(knob)
        })
        .collect();

    let hit = div()
        .debug_selector(|| "zx-slider-hit".into())
        .relative()
        .h(px(36.))
        .my(px(-8.))
        .when(!frame.disabled, |this| {
            this.cursor(CursorStyle::ResizeLeftRight)
        })
        .child(paint)
        .children(knobs);
    let hit = pointer_area(
        child_id(id, "zx-hit"),
        hit,
        pointer_handler(hold),
        window,
        cx,
    )
    .outset(px(8.))
    .disabled(frame.disabled);

    // 命中盒顶部相对轨道区的位置。
    let (area_top, area_bottom) = match position {
        SliderValuePosition::Left | SliderValuePosition::Right => (8.0, 8.0),
        SliderValuePosition::Top | SliderValuePosition::Bottom => (0.0, 0.0),
        SliderValuePosition::Tooltip => (16.0, 0.0),
    };
    let hit_top = area_top - 8.0;
    let sides = (THUMB / 2.0, THUMB / 2.0);
    let mut tips = Vec::new();
    if options.show_value && tooltip {
        let shown = hold.update(cx, |hold, cx| hold.bubble.tick(engaged, window, cx));
        if shown > 0.0 {
            for index in 0..count {
                tips.push(
                    bubble(
                        child_id(id, format!("zx-bubble-{index}")),
                        frame.text(frame.values[index]),
                        sides,
                        frame.positions[index],
                        -16.0,
                        shown,
                        rtl,
                        cx,
                    )
                    .into_element(),
                );
            }
        }
    } else if options.show_value {
        let target = snapped.map(|(value, q)| (q, frame.text(value)));
        if let Some((at, text, shown, glide)) = hover_bubble(hold, target, window, cx) {
            let bubble_top = if !glide {
                hit_top - 20.0
            } else if top - 28.0 >= 0.0 {
                hit_top - 28.0
            } else {
                hit_top + 40.0
            };
            tips.push(
                bubble(
                    child_id(id, "zx-bubble"),
                    text,
                    sides,
                    at,
                    bubble_top,
                    shown,
                    rtl,
                    cx,
                )
                .into_element(),
            );
        }
    }

    let track = div()
        .relative()
        .flex_auto()
        .min_w_0()
        .pt(px(area_top))
        .pb(px(area_bottom))
        .child(hit)
        .children(tips);

    // 取色器的滑轨只要悬停气泡,不要旁边的数值。
    let number = (options.show_value && !tooltip && options.track_painter.is_none())
        .then(|| value_text(frame, hold, engaged, foreground, muted, window, cx));
    let before = matches!(
        position,
        SliderValuePosition::Left | SliderValuePosition::Top
    );
    let (leading, trailing) = if before {
        (number, None)
    } else {
        (None, number)
    };
    let row = matches!(
        position,
        SliderValuePosition::Left | SliderValuePosition::Right
    );

    div()
        .flex()
        .map(|this| {
            if row {
                this.when(!rtl, |this| this.flex_row())
                    .when(rtl, |this| this.flex_row_reverse())
                    .items_center()
                    .gap(px(8.))
                    .when(options.track_painter.is_none(), |this| this.mb(px(8.)))
            } else {
                this.flex_col()
            }
        })
        .w_full()
        .children(leading)
        .child(track)
        .children(trailing)
}

/// 静态数值:按两端预留宽度,悬停或按住时变粗,点数字原地换成输入框。
fn value_text(
    frame: &Frame,
    hold: &Entity<Hold>,
    engaged: bool,
    foreground: Hsla,
    muted: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let id = &frame.id;
    let body = ZxSize::Default.sizes().body;
    let weight = if engaged {
        Weight::Semibold
    } else {
        Weight::Normal
    };
    let weight = timed(
        child_id(id, "zx-weight"),
        weight.font_weight().0,
        Timing::COLOR,
        window,
        cx,
    );
    let range = frame.values.len() > 1;
    let editing = hold.read(cx).editing;
    let digit = text_width(&"0".into(), body.size, Weight::Normal, window);
    let prefix = frame
        .label
        .as_ref()
        .map(|label| SharedString::from(format!("{label}:")));
    let cell = || div().col_start(1).row_start(1).flex().items_center();
    let separator = || div().mx(px(4.)).child("–");
    let labelled = |cell: Div| {
        cell.when_some(prefix.clone(), |this, prefix| {
            this.child(div().mr(px(4.)).child(prefix))
        })
    };
    let sizer = |value: f64| {
        labelled(cell())
            .invisible()
            .font_weight(Weight::Semibold.font_weight())
            .child(frame.text(value))
            .when(range, |this| {
                this.child(separator()).child(frame.text(value))
            })
    };

    let mut text = labelled(cell()).font_weight(FontWeight(weight));
    for (index, value) in frame.values.iter().copied().enumerate() {
        if index > 0 {
            text = text.child(separator());
        }
        match editing {
            Some((edited, serial)) if edited == index => {
                text = text.child(editor(
                    frame,
                    hold,
                    index,
                    serial,
                    digit * 5.0,
                    foreground,
                    window,
                    cx,
                ));
            }
            _ => {
                let hold = hold.clone();
                let disabled = frame.disabled;
                text = text.child(
                    div()
                        .id(child_id(id, format!("zx-number-{index}")))
                        .debug_selector(move || format!("zx-slider-number-{index}"))
                        .when(!disabled, |this| {
                            this.cursor_text().on_click(move |_, _, cx| {
                                hold.update(cx, |hold, cx| {
                                    hold.edits += 1;
                                    hold.editing = Some((index, hold.edits));
                                    cx.notify();
                                })
                            })
                        })
                        .child(frame.text(value)),
                );
            }
        }
    }

    div()
        .flex_shrink_0()
        .grid()
        .grid_cols(1)
        .text_size(px(body.size))
        .line_height(px(body.size))
        .text_color(muted)
        .whitespace_nowrap()
        .child(sizer(frame.model.scale.min))
        .child(sizer(frame.model.scale.max))
        .child(text)
}

#[allow(clippy::too_many_arguments)]
fn editor(
    frame: &Frame,
    hold: &Entity<Hold>,
    index: usize,
    serial: u32,
    width: f32,
    foreground: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let raw = SharedString::from(frame.values[index].to_string());
    let holder = use_text::<InputMode>(
        child_id(&frame.id, format!("zx-edit-{serial}")),
        window,
        cx,
        move |window, cx| {
            let entity = cx.entity();
            // 下一帧聚焦并全选。
            window.defer(cx, move |window, cx| {
                entity.update(cx, |input, cx| {
                    input.focus(window, cx);
                    input.select_all(window, cx);
                })
            });
            let mut state = InputState::new(window, cx)
                .default_value(raw)
                .autocorrect(false);
            state.set_text_align(TextAlign::Center, cx);
            state
        },
    );
    let commit: TextHandler = Rc::new({
        let hold = hold.clone();
        move |text, window, cx| finish_edit(&hold, serial, Some(text), window, cx)
    });
    let name: SharedString = if frame.values.len() > 1 {
        let end = if index == 0 { "start" } else { "end" };
        format!("Edit slider value ({end})").into()
    } else {
        "Edit slider value".into()
    };
    sync_text(
        &holder,
        TextSync {
            value: None,
            placeholder: SharedString::default(),
            disabled: false,
            read_only: false,
            accessibility: InputAccessibility::new(Some(Role::TextInput)).with_label(Some(name)),
            on_change: None,
            on_submit: Some(commit.clone()),
            on_blur: Some(commit),
        },
        window,
        cx,
    );
    let input = holder.read(cx).state.clone();
    let theme = cx.zx();
    let border = color(theme.colors().border);
    let radius = px(theme.radii().control);
    let hold = hold.clone();
    div()
        .debug_selector(|| "zx-slider-editor".into())
        .w(px(width))
        .border_b_1()
        .border_color(border)
        .rounded(radius)
        .text_color(foreground)
        .font_weight(Weight::Normal.font_weight())
        .capture_action(move |_: &Escape, window, cx| {
            cx.stop_propagation();
            finish_edit(&hold, serial, None, window, cx);
        })
        .child(BaseInput::new(&input))
}
