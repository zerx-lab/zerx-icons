//! 日期选择器:分段字段(日期、时间、清除)加弹层里的日历、预设和时间列表。
//! 行为见 `components/date-picker/craft.md`,对应 `packages/ui-core/src/components/date-picker.ts`。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::{
    Escape, InputAccessibility, InputBase, InputMode, InputState, MoveDown, MoveUp,
};
use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, Focusable as _, Hsla, KeyDownEvent,
    MouseButton, Pixels, Role, ScrollHandle, SharedString, Stateful, Task, Window, div, point, px,
};

use crate::calendar::{Calendar, CalendarMode, CalendarOrientation, DayDetail};
use crate::date::{
    Availability, CalendarValue, Date, DateLocale, DateMatchers, DateRange, HourCycle, Time,
    TimeRange, TimeSlot, date_label_slots, end_slots, format_date_label, format_duration,
    nearest_slot, parse_date_input, parse_range_input, set_time_range, time_slots,
};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TOUCH_FONT, TextSync, sync_text, use_text};
use crate::popover::{PanelOptions, Popover, measure, use_popover};
use crate::primitives::{
    Group, Highlight, TextExt as _, TextRole, Tier, Weight, ease, presence,
};
use crate::selection::{tabular_nums, text_width};
use crate::theme::{ActiveZx as _, Radius, ZxSize, color, color_alpha, resolve_size};

/// 选完后停这么久再关,让人看到落点。
const CLOSE_HOLD: Duration = Duration::from_millis(200);
/// 预设列宽。
const PRESETS_WIDTH: f32 = 152.0;
/// 时间列表最高。
const LIST_HEIGHT: f32 = 240.0;
/// 范围弹层最高(堆叠时滚动)。
const STACKED_HEIGHT: f32 = 560.0;

const CLOCK: Glyph = Glyph::Custom(&["M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z", "M12 7v5l3 2"]);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerVariant {
    #[default]
    Outline,
    Ghost,
}

/// 范围模式下和日历一起显示的快捷范围。
#[derive(Clone, Debug)]
pub struct DatePreset {
    pub label: SharedString,
    pub range: DateRange,
}

impl DatePreset {
    pub fn new(label: impl Into<SharedString>, from: Date, to: Date) -> Self {
        Self {
            label: label.into(),
            range: DateRange::new(from, to),
        }
    }
}

type Handler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// 日期选择器。传了 `time`/`default_time` 显示时间框,传了 `time_range`/`default_time_range`
/// 显示开始与结束时间(只用于单日)。
///
/// ```ignore
/// DatePicker::new("due").on_value_change(|value, _, _| println!("{value:?}"))
/// ```
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    mode: CalendarMode,
    value: Option<Option<CalendarValue>>,
    default_value: Option<CalendarValue>,
    on_value_change: Option<Handler<Option<CalendarValue>>>,
    presets: Vec<DatePreset>,
    variant: DatePickerVariant,
    size: Option<ZxSize>,
    placeholder: Option<SharedString>,
    disabled: bool,
    clearable: bool,
    fit_label: bool,
    typeable: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<Handler<bool>>,
    time: Option<Option<Time>>,
    default_time: Option<Option<Time>>,
    on_time_change: Option<Handler<Option<Time>>>,
    time_range: Option<Option<TimeRange>>,
    default_time_range: Option<Option<TimeRange>>,
    on_time_range_change: Option<Handler<Option<TimeRange>>>,
    step: u32,
    hour_cycle: Option<HourCycle>,
    locale: Option<SharedString>,
    months: Option<u8>,
    orientation: CalendarOrientation,
    availability: Availability,
    min: u32,
    max: u32,
    day_detail: Option<Rc<dyn Fn(Date) -> Option<DayDetail>>>,
    cell_size: Option<Pixels>,
    week_numbers: bool,
    week_starts_on: Option<u8>,
    aria_label: Option<SharedString>,
}

impl DatePicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            mode: CalendarMode::Single,
            value: None,
            default_value: None,
            on_value_change: None,
            presets: Vec::new(),
            variant: DatePickerVariant::Outline,
            size: None,
            placeholder: None,
            disabled: false,
            clearable: true,
            fit_label: false,
            typeable: false,
            open: None,
            default_open: false,
            on_open_change: None,
            time: None,
            default_time: None,
            on_time_change: None,
            time_range: None,
            default_time_range: None,
            on_time_range_change: None,
            step: 15,
            hour_cycle: None,
            locale: None,
            months: None,
            orientation: CalendarOrientation::Auto,
            availability: Availability::default(),
            min: 0,
            max: 0,
            day_detail: None,
            cell_size: None,
            week_numbers: false,
            week_starts_on: None,
            aria_label: None,
        }
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = mode;
        self
    }

    /// 受控的日期或范围。
    pub fn value(mut self, value: impl Into<Option<CalendarValue>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<Option<CalendarValue>>) -> Self {
        self.default_value = value.into();
        self
    }

    /// 选定日期、选完整个范围或清除时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(Option<CalendarValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn presets(mut self, presets: impl IntoIterator<Item = DatePreset>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    pub fn variant(mut self, variant: DatePickerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `Outline` 样式下,有值时显示清除按钮。
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// 日期部分按当前文字定宽,而不是预留最宽的宽度。
    pub fn fit_label(mut self, fit: bool) -> Self {
        self.fit_label = fit;
        self
    }

    /// 允许键入日期。
    pub fn typeable(mut self, typeable: bool) -> Self {
        self.typeable = typeable;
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

    pub fn time(mut self, time: impl Into<Option<Time>>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn default_time(mut self, time: impl Into<Option<Time>>) -> Self {
        self.default_time = Some(time.into());
        self
    }

    pub fn on_time_change(
        mut self,
        handler: impl Fn(Option<Time>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_time_change = Some(Rc::new(handler));
        self
    }

    pub fn time_range(mut self, range: impl Into<Option<TimeRange>>) -> Self {
        self.time_range = Some(range.into());
        self
    }

    pub fn default_time_range(mut self, range: impl Into<Option<TimeRange>>) -> Self {
        self.default_time_range = Some(range.into());
        self
    }

    pub fn on_time_range_change(
        mut self,
        handler: impl Fn(Option<TimeRange>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_time_range_change = Some(Rc::new(handler));
        self
    }

    /// 时间列表的间隔分钟数。
    pub fn step(mut self, minutes: u32) -> Self {
        self.step = minutes.max(1);
        self
    }

    pub fn hour_cycle(mut self, cycle: impl Into<Option<HourCycle>>) -> Self {
        self.hour_cycle = cycle.into();
        self
    }

    /// BCP 47 标签;不传时标签与时间用系统 locale,日历用 `en-US`。
    pub fn locale(mut self, tag: impl Into<SharedString>) -> Self {
        self.locale = Some(tag.into());
        self
    }

    pub fn number_of_months(mut self, months: u8) -> Self {
        self.months = Some(months.clamp(1, 2));
        self
    }

    pub fn orientation(mut self, orientation: CalendarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn booked(mut self, booked: impl Into<DateMatchers>) -> Self {
        self.availability.booked = booked.into();
        self
    }

    pub fn available(mut self, available: impl Into<DateMatchers>) -> Self {
        self.availability.available = available.into();
        self
    }

    /// 日历中不可选的日期(整个选择器禁用用 [`Self::disabled`])。
    pub fn disabled_days(mut self, days: impl Into<DateMatchers>) -> Self {
        self.availability.disabled = days.into();
        self
    }

    pub fn min(mut self, nights: u32) -> Self {
        self.min = nights;
        self
    }

    pub fn max(mut self, nights: u32) -> Self {
        self.max = nights;
        self
    }

    pub fn day_detail(mut self, detail: impl Fn(Date) -> Option<DayDetail> + 'static) -> Self {
        self.day_detail = Some(Rc::new(detail));
        self
    }

    pub fn cell_size(mut self, size: impl Into<Option<Pixels>>) -> Self {
        self.cell_size = size.into();
        self
    }

    pub fn show_week_number(mut self, show: bool) -> Self {
        self.week_numbers = show;
        self
    }

    pub fn week_starts_on(mut self, day: impl Into<Option<u8>>) -> Self {
        self.week_starts_on = day.into();
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeKind {
    Single,
    Start,
    End,
}

impl TimeKind {
    fn index(self) -> usize {
        match self {
            Self::Single => 0,
            Self::Start => 1,
            Self::End => 2,
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Self::Single => "Time",
            Self::Start => "Start",
            Self::End => "End",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Single => "Time",
            Self::Start => "Start time",
            Self::End => "End time",
        }
    }

    fn selector(self) -> &'static str {
        match self {
            Self::Single => "zx-date-picker-time",
            Self::Start => "zx-date-picker-start",
            Self::End => "zx-date-picker-end",
        }
    }
}

/// 一个时间框跨帧保留的状态。
#[derive(Clone, Default)]
struct TimeField {
    /// 输入框里有还没提交的文字。
    dirty: bool,
    focused: bool,
    /// 键盘高亮的行。
    active: Option<usize>,
    scroll: ScrollHandle,
}

#[derive(Default)]
struct PickerState {
    value: Option<CalendarValue>,
    time: Option<Time>,
    time_range: Option<TimeRange>,
    open: bool,
    was_open: bool,
    /// 范围只定了起点时的草稿(不回调)。
    draft: Option<DateRange>,
    /// 键入中解析出的值,给日历预览。
    typed: Option<CalendarValue>,
    month: Option<Date>,
    vertical: bool,
    /// 打开着时间列表的框。
    time_open: Option<usize>,
    fields: [TimeField; 3],
    close: Option<Task<()>>,
    /// 日期输入框有还没提交的文字。
    dirty: bool,
    input_focused: bool,
    /// 紧接着的聚焦是程序还焦点,不打开日历。
    silent_focus: bool,
}

/// 写回选择器时用到的受控标记与回调。
#[derive(Clone)]
struct Actions {
    state: Entity<PickerState>,
    value: Option<Option<CalendarValue>>,
    on_value: Option<Handler<Option<CalendarValue>>>,
    open: Option<bool>,
    on_open: Option<Handler<bool>>,
    time: Option<Option<Time>>,
    on_time: Option<Handler<Option<Time>>>,
    time_range: Option<Option<TimeRange>>,
    on_time_range: Option<Handler<Option<TimeRange>>>,
}

impl Actions {
    fn value(&self, cx: &App) -> Option<CalendarValue> {
        self.value.unwrap_or(self.state.read(cx).value)
    }

    fn is_open(&self, cx: &App) -> bool {
        self.open.unwrap_or(self.state.read(cx).open)
    }

    fn time(&self, cx: &App) -> Option<Time> {
        self.time.unwrap_or(self.state.read(cx).time)
    }

    fn time_range(&self, cx: &App) -> Option<TimeRange> {
        self.time_range.unwrap_or(self.state.read(cx).time_range)
    }

    fn set_value(&self, value: Option<CalendarValue>, window: &mut Window, cx: &mut App) {
        let controlled = self.value.is_some();
        self.state.update(cx, |state, cx| {
            if !controlled {
                state.value = value;
            }
            cx.notify();
        });
        if let Some(handler) = &self.on_value {
            handler(value, window, cx);
        }
    }

    fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        // 任何开合操作都取消停顿后的关闭。
        self.state.update(cx, |state, _| state.close = None);
        if self.is_open(cx) == open {
            return;
        }
        let controlled = self.open.is_some();
        self.state.update(cx, |state, cx| {
            if !controlled {
                state.open = open;
            }
            cx.notify();
        });
        if let Some(handler) = &self.on_open {
            handler(open, window, cx);
        }
    }

    /// 选完后停一下再关。
    fn close_soon(&self, window: &mut Window, cx: &mut App) {
        let actions = self.clone();
        let task = window.spawn(cx, async move |cx| {
            cx.background_executor().timer(CLOSE_HOLD).await;
            cx.update(|window, cx| actions.set_open(false, window, cx)).ok();
        });
        self.state.update(cx, |state, _| state.close = Some(task));
    }

    fn set_time(&self, kind: TimeKind, time: Time, window: &mut Window, cx: &mut App) {
        if kind == TimeKind::Single {
            let controlled = self.time.is_some();
            self.state.update(cx, |state, cx| {
                if !controlled {
                    state.time = Some(time);
                }
                cx.notify();
            });
            if let Some(handler) = &self.on_time {
                handler(Some(time), window, cx);
            }
            return;
        }
        let current = self.time_range(cx);
        let next = set_time_range(current, kind == TimeKind::Start, time);
        if next == current {
            return;
        }
        let controlled = self.time_range.is_some();
        self.state.update(cx, |state, cx| {
            if !controlled {
                state.time_range = next;
            }
            cx.notify();
        });
        if let Some(handler) = &self.on_time_range {
            handler(next, window, cx);
        }
    }

    fn clear(&self, has_time: bool, has_range: bool, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| {
            state.draft = None;
            state.typed = None;
            state.dirty = false;
            state.close = None;
        });
        self.set_value(None, window, cx);
        if has_time {
            let controlled = self.time.is_some();
            self.state.update(cx, |state, _| {
                if !controlled {
                    state.time = None;
                }
            });
            if let Some(handler) = &self.on_time {
                handler(None, window, cx);
            }
        }
        if has_range {
            let controlled = self.time_range.is_some();
            self.state.update(cx, |state, _| {
                if !controlled {
                    state.time_range = None;
                }
            });
            if let Some(handler) = &self.on_time_range {
                handler(None, window, cx);
            }
        }
    }
}

/// 分段的共同外观。
struct Look {
    size: ZxSize,
    pad: f32,
    gap: f32,
    icon: f32,
    inner: f32,
    height: f32,
    touch: bool,
    foreground: Hsla,
    muted: Hsla,
}

impl Look {
    fn segment(&self) -> Div {
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(self.gap))
            .px(px(self.pad))
            .h(px(self.height))
            .rounded(px(self.inner))
    }

    fn icon(&self, icon: Glyph) -> Div {
        div()
            .flex()
            .text_color(self.muted)
            .child(glyph(icon).size(px(self.icon)))
    }

    fn font_size(&self) -> f32 {
        TextRole::Body.metrics(self.size).size
    }

    fn input_font_size(&self) -> f32 {
        if self.touch {
            TOUCH_FONT
        } else {
            self.font_size()
        }
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = Date::today();
        let range_mode = self.mode == CalendarMode::Range;
        let has_time = !range_mode && (self.time.is_some() || self.default_time.is_some());
        let has_range = !range_mode
            && !has_time
            && (self.time_range.is_some() || self.default_time_range.is_some());
        let locale = self
            .locale
            .as_deref()
            .map_or_else(DateLocale::system, DateLocale::from_tag);
        let size = resolve_size(self.size, cx);
        let months = self.months.unwrap_or(if range_mode { 2 } else { 1 });

        let default_value = self.default_value;
        let default_time = self.default_time.flatten();
        let default_range = self.default_time_range.flatten();
        let default_open = self.default_open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| PickerState {
            value: default_value,
            time: default_time,
            time_range: default_range,
            open: default_open,
            ..Default::default()
        });
        let entity = state.entity_id().as_u64();
        let id = |name: &'static str| ElementId::NamedInteger(name.into(), entity);
        let actions = Actions {
            state: state.clone(),
            value: self.value,
            on_value: self.on_value_change.clone(),
            open: self.open,
            on_open: self.on_open_change.clone(),
            time: self.time,
            on_time: self.on_time_change.clone(),
            time_range: self.time_range,
            on_time_range: self.on_time_range_change.clone(),
        };
        let value = actions.value(cx);
        let time = actions.time(cx);
        let time_range = actions.time_range(cx);
        let open = actions.is_open(cx) && !self.disabled;

        // 打开时翻到选中月、决定并排还是堆叠;关上丢掉草稿。
        let cell = self.cell_size.map_or(
            if size == ZxSize::Compact { 32.0 } else { 36.0 },
            f32::from,
        );
        let viewport = window.viewport_size();
        let vertical_fit = months == 2 && {
            let needed = (7.0 + if self.week_numbers { 0.75 } else { 0.0 }) * cell * 2.0
                + 48.0
                + if self.presets.is_empty() {
                    0.0
                } else {
                    PRESETS_WIDTH
                };
            f32::from(viewport.width) - 16.0 < needed
        };
        let vertical = match self.orientation {
            CalendarOrientation::Vertical => months == 2,
            CalendarOrientation::Horizontal => false,
            CalendarOrientation::Auto => vertical_fit,
        };
        state.update(cx, |state, _| {
            if open != state.was_open {
                state.was_open = open;
                if open {
                    let shown = state.typed.or(value).map_or(today, |v| v.range().from);
                    state.month = Some(shown.start_of_month());
                    state.vertical = vertical;
                } else {
                    state.draft = None;
                    state.typed = None;
                }
            }
        });

        let disabled = self.disabled;
        let group_focus_bounds = window
            .use_keyed_state(id("zx-date-picker-bounds"), cx, |_, _| {
                Rc::<std::cell::Cell<gpui_kit::Bounds<Pixels>>>::default()
            })
            .read(cx)
            .clone();

        // 日期弹层。
        let typeable = self.typeable;
        let input = typeable.then(|| {
            let holder = use_text::<InputMode>(id("zx-date-picker-input"), window, cx, |window, cx| {
                InputState::new(window, cx).autocorrect(false)
            });
            (holder.read(cx).state.clone(), holder)
        });
        let input_focus = input.as_ref().map(|(input, _)| input.focus_handle(cx));
        let calendar_focus = window
            .use_keyed_state(id("zx-date-picker-calendar-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let dismiss = {
            let actions = actions.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| actions.set_open(false, window, cx))
        };
        let popover = use_popover(
            id("zx-date-picker-popover"),
            open,
            input_focus.clone(),
            dismiss,
            window,
            cx,
        );
        // 可键入时焦点留在输入框。
        if popover.opening && input.is_none() {
            window.focus(&calendar_focus, cx);
        }

        let theme = cx.zx();
        let palette = *theme.colors();
        let radius_mode = theme.radius();
        let radii = theme.radii();
        let outline = self.variant == DatePickerVariant::Outline;
        let inner = match (radius_mode, outline) {
            (Radius::Pill, true) => 17.0,
            (Radius::Sharp, true) => 0.0,
            (_, true) => 5.0,
            (_, false) => radii.control,
        };
        let sizes = size.sizes();
        let (mut pad, gap, clear_width, min_width) = match size {
            ZxSize::Default => (8.0, 6.0, 28.0, 160.0),
            ZxSize::Compact => (6.0, 4.0, 24.0, 128.0),
        };
        let touch = window.last_input_was_touch();
        let foreground = color(palette.foreground);
        let muted = color(palette.muted_foreground);
        let ring = color(palette.focus_ring);
        let frame = if outline { 6.0 } else { 0.0 };
        let mut look = Look {
            size,
            pad,
            gap,
            icon: sizes.icon,
            inner,
            height: sizes.control - frame,
            touch,
            foreground,
            muted,
        };

        let label = format_date_label(value, today, locale);
        let hint: SharedString = self.placeholder.clone().unwrap_or_else(|| {
            if range_mode {
                "Pick dates"
            } else {
                "Pick a date"
            }
            .into()
        });
        let has_value = value.is_some()
            || (has_time && time.is_some())
            || (has_range && time_range.is_some());
        let show_clear = outline && self.clearable && !disabled && has_value;

        // 日期文字的宽度:固定为可能的最宽标签,或贴合当前文字。
        let font = look.font_size();
        let width_of = |text: &SharedString| text_width(text, font, Weight::Normal, window);
        let shown_label: SharedString = label.clone().map_or_else(|| hint.clone(), Into::into);
        let label_width = if self.fit_label {
            width_of(&shown_label)
        } else {
            let slots: f32 = date_label_slots(value, today, locale, range_mode)
                .iter()
                .map(|stack| stack.iter().map(&width_of).fold(0.0, f32::max))
                .sum();
            slots.max(width_of(&hint)).max(width_of(&shown_label))
        }
        .ceil()
            + 1.0;

        // 时间框的文字与宽度。
        let kinds: &[TimeKind] = if has_time {
            &[TimeKind::Single]
        } else if has_range {
            &[TimeKind::Start, TimeKind::End]
        } else {
            &[]
        };
        let cycle = self.hour_cycle;
        let samples: Vec<SharedString> = if kinds.is_empty() {
            Vec::new()
        } else {
            [(10, 0), (22, 0), (12, 0), (0, 0)]
                .iter()
                .filter_map(|&(h, m)| Time::new(h, m))
                .map(|t| t.format(locale, cycle).into())
                .collect()
        };
        let input_font = look.input_font_size();
        let sample_width = samples
            .iter()
            .map(|s| text_width(s, input_font, Weight::Normal, window))
            .fold(0.0, f32::max);
        let value_of = |kind: TimeKind| match kind {
            TimeKind::Single => time,
            TimeKind::Start => time_range.map(|r| r.start),
            TimeKind::End => time_range.map(|r| r.end),
        };
        let duration: Option<SharedString> = time_range
            .filter(|_| has_range)
            .map(|r| format_duration(r.end.minutes().saturating_sub(r.start.minutes())).into());
        let time_widths: Vec<f32> = kinds
            .iter()
            .map(|&kind| {
                let text: SharedString = value_of(kind)
                    .map(|t| t.format(locale, cycle))
                    .unwrap_or_else(|| kind.placeholder().to_owned())
                    .into();
                sample_width
                    .max(text_width(&text, input_font, Weight::Normal, window))
                    .ceil()
                    + 2.0
            })
            .collect();

        // 单行放不下时时间换到第二行。
        let rows = !kinds.is_empty() && {
            let date = pad * 2.0
                + label_width
                + if outline { look.icon + gap } else { 0.0 };
            let times: f32 = time_widths
                .iter()
                .zip(kinds)
                .map(|(width, &kind)| {
                    let extra = if kind == TimeKind::End {
                        duration.as_ref().map_or(0.0, |d| {
                            gap + text_width(d, font, Weight::Normal, window)
                        })
                    } else {
                        0.0
                    };
                    pad * 2.0 + look.icon + gap + width + extra
                })
                .sum();
            let total = date + 5.0 + times + if show_clear { clear_width } else { 0.0 } + frame;
            total > f32::from(viewport.width) - 32.0
        };
        if rows {
            pad = 6.0;
            look.pad = pad;
            look.height = sizes.control - if outline { 6.0 } else { 0.0 };
        }

        let group = Group::new(id("zx-date-picker-group"), window, cx);
        let mut index = 0usize;
        let mut next_index = || {
            index += 1;
            index - 1
        };

        // 日期分段。
        let date_index = next_index();
        let open_date = open;
        let date_segment: AnyElement = if let Some((input, holder)) = &input {
            self.date_input(
                &actions,
                input,
                holder,
                &look,
                &popover,
                label.clone().unwrap_or_default().into(),
                hint.clone(),
                label_width,
                open_date,
                locale,
                today,
                window,
                cx,
            )
        } else {
            let keyboard_ring =
                popover.trigger.is_focused(window) && window.last_input_was_keyboard();
            let name: SharedString = match &self.aria_label {
                Some(group) => format!("{group}: {shown_label}").into(),
                None => shown_label.clone(),
            };
            let toggle = {
                let actions = actions.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| {
                    let open = actions.is_open(cx);
                    actions.set_open(!open, window, cx);
                })
            };
            let key_toggle = toggle.clone();
            look.segment()
                .id(id("zx-date-picker-date"))
                .debug_selector(|| "zx-date-picker-date".into())
                .track_focus(&popover.trigger)
                .role(Role::Button)
                .aria_label(name)
                .aria_expanded(open_date)
                .cursor_pointer()
                .border_1()
                .border_color(if keyboard_ring {
                    ring
                } else {
                    gpui_kit::transparent_black()
                })
                // 边框占 1px,内距相应减 1,尺寸与无环时一致。
                .px(px(pad - 1.0))
                .when(open_date, |d| d.bg(color(palette.active)))
                .when(!disabled, |d| {
                    d.on_click(move |_, window, cx| toggle(window, cx))
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                                window.prevent_default();
                                key_toggle(window, cx);
                            }
                        })
                })
                .when(outline, |d| d.child(look.icon(Glyph::Calendar)))
                .child(
                    div()
                        .w(px(label_width))
                        .flex()
                        .text_color(if label.is_none() && !open_date {
                            muted
                        } else {
                            foreground
                        })
                        .child(shown_label.clone()),
                )
                .into_any_element()
        };
        let date_item = group.item(date_index, date_segment).disabled(disabled);

        // 时间分段。
        let time_items: Vec<AnyElement> = kinds
            .iter()
            .zip(&time_widths)
            .map(|(&kind, &width)| {
                let item = next_index();
                let segment = self.time_segment(
                    &actions,
                    kind,
                    &look,
                    width,
                    value_of(kind),
                    time_range.map(|r| r.start),
                    duration.clone().filter(|_| kind == TimeKind::End),
                    sample_width,
                    group_focus_bounds.clone(),
                    locale,
                    window,
                    cx,
                );
                group.item(item, segment).disabled(disabled).into_any_element()
            })
            .collect();

        // 清除按钮。
        let clear_index = next_index();
        let initial_clear = *window
            .use_keyed_state(id("zx-date-picker-initial-clear"), cx, |_, _| show_clear)
            .read(cx);
        let toggled = window.use_keyed_state(id("zx-date-picker-toggled"), cx, |_, _| false);
        if show_clear != initial_clear {
            toggled.update(cx, |t, _| *t = true);
        }
        let clear_sample = if initial_clear && !*toggled.read(cx) {
            None
        } else {
            Some(presence(
                id("zx-date-picker-clear-presence"),
                show_clear,
                Tier::Fast,
                window,
                cx,
            ))
        };
        let clear_mounted = clear_sample.map_or(show_clear, |s| s.mounted);
        let clear = clear_mounted.then(|| {
            let actions = actions.clone();
            let back = popover.trigger.clone();
            let state = state.clone();
            let clear = move |window: &mut Window, cx: &mut App| {
                // 按钮随后卸载,焦点先交回日期触发器。
                state.update(cx, |state, _| state.silent_focus = true);
                window.focus(&back, cx);
                actions.clear(has_time, has_range, window, cx);
            };
            let key_clear = clear.clone();
            let hovered = group.active(cx) == Some(clear_index);
            let button = div()
                .id(id("zx-date-picker-clear"))
                .debug_selector(|| "zx-date-picker-clear".into())
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w(px(clear_width))
                .h(px(look.height))
                .rounded(px(inner))
                .role(Role::Button)
                .aria_label("Clear")
                .tab_stop(true)
                .focus_visible(|s| s.border_1().border_color(ring))
                .cursor_pointer()
                .text_color(if hovered { foreground } else { muted })
                .opacity(clear_sample.map_or(1.0, |s| s.opacity()))
                .on_click(move |_, window, cx| clear(window, cx))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        window.prevent_default();
                        key_clear(window, cx);
                    }
                })
                .child(glyph(Glyph::Close).size(px(look.icon)));
            div()
                .ml_auto()
                .flex()
                .child(group.item(clear_index, button))
                .into_any_element()
        });

        // 弹层:日历与预设。
        let layer = {
            let actions = actions.clone();
            let presets = self.presets.clone();
            let label = self.aria_label.clone().unwrap_or_else(|| "Choose date".into());
            let calendar = CalendarSetup {
                mode: self.mode,
                availability: self.availability.clone(),
                min: self.min,
                max: self.max,
                day_detail: self.day_detail.clone(),
                months,
                cell_size: self.cell_size,
                week_numbers: self.week_numbers,
                week_starts_on: self.week_starts_on,
                locale: self.locale.clone(),
                size: self.size,
                focus: calendar_focus.clone(),
            };
            popover.layer(
                PanelOptions {
                    label,
                    hole: Some(group_focus_bounds.get()),
                },
                move |room, window, cx| {
                    calendar.popup(actions, presets, range_mode, value, today, room, window, cx)
                },
                window,
                cx,
            )
        };

        let separator = (!kinds.is_empty()).then(|| {
            let line = div().bg(color(palette.border));
            if rows {
                line.w_full().h(px(1.0)).my(px(4.0))
            } else {
                line.flex_shrink_0().w(px(1.0)).h(px(16.0)).mx(px(2.0))
            }
        });

        let container = group
            .container()
            .highlight(Highlight::new().radius(px(inner)))
            .relative()
            .flex()
            .items_center()
            .map(|d| {
                if rows {
                    d.flex_col().items_start()
                } else {
                    d.h_full()
                }
            });
        let container = if rows {
            container
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .child(date_item)
                        .children(clear),
                )
                .children(separator)
                .child(div().flex().items_center().children(time_items))
        } else {
            container
                .child(date_item)
                .children(separator)
                .children(time_items)
                .children(clear)
        };

        div()
            .id(self.id.clone())
            .debug_selector(|| "zx-date-picker".into())
            .role(Role::Group)
            .when_some(self.aria_label.clone(), |d, label| d.aria_label(label))
            .relative()
            .flex()
            .flex_shrink_0()
            .max_w_full()
            .items_center()
            .when(outline, |d| {
                d.min_w(px(min_width))
                    .p(px(if rows { 4.0 } else { 2.0 }))
                    .border_1()
                    .border_color(color(palette.border))
                    .rounded(px(radii.control))
            })
            .when(!rows, |d| d.h(px(sizes.control)))
            .when(disabled, |d| d.opacity(0.5))
            .zx_text(TextRole::Body, size)
            .font_features(tabular_nums())
            .text_color(foreground)
            .whitespace_nowrap()
            .child(measure(group_focus_bounds.clone()))
            .child(measure(popover.anchor.clone()))
            .child(container.w_full())
            .children(layer)
            .a11y_disabled(disabled)
    }
}

/// 弹层里日历的设置。
struct CalendarSetup {
    mode: CalendarMode,
    availability: Availability,
    min: u32,
    max: u32,
    day_detail: Option<Rc<dyn Fn(Date) -> Option<DayDetail>>>,
    months: u8,
    cell_size: Option<Pixels>,
    week_numbers: bool,
    week_starts_on: Option<u8>,
    locale: Option<SharedString>,
    size: Option<ZxSize>,
    focus: FocusHandle,
}

impl CalendarSetup {
    #[allow(clippy::too_many_arguments)]
    fn popup(
        self,
        actions: Actions,
        presets: Vec<DatePreset>,
        range_mode: bool,
        value: Option<CalendarValue>,
        today: Date,
        room: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let state = actions.state.read(cx);
        let shown = state
            .typed
            .or(state.draft.map(CalendarValue::Range))
            .or(value);
        let month = state.month.unwrap_or(today);
        let vertical = state.vertical;
        let presets = range_mode.then_some(presets).filter(|p| !p.is_empty());

        let pick = {
            let actions = actions.clone();
            move |next: Option<CalendarValue>, window: &mut Window, cx: &mut App| {
                actions.state.update(cx, |state, cx| {
                    state.dirty = false;
                    state.typed = None;
                    state.draft = None;
                    cx.notify();
                });
                match next {
                    Some(CalendarValue::Range(range)) if range.to.is_none() => {
                        actions.state.update(cx, |state, _| {
                            state.draft = Some(range);
                            state.close = None;
                        });
                    }
                    Some(_) => {
                        actions.set_value(next, window, cx);
                        actions.close_soon(window, cx);
                    }
                    None => actions.set_value(None, window, cx),
                }
            }
        };
        let restore = {
            let state = actions.state.clone();
            Rc::new(move |_: Option<CalendarValue>, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.draft = None;
                    state.typed = None;
                    cx.notify();
                })
            })
        };
        let months_state = actions.state.clone();
        let mut calendar = Calendar::new("zx-date-picker-calendar")
            .mode(self.mode)
            .required(!range_mode)
            .value(shown)
            .on_value_change(pick)
            .on_restore(restore)
            .month(month)
            .on_month_change(move |month, _, cx| {
                months_state.update(cx, |state, cx| {
                    state.month = Some(month);
                    cx.notify();
                })
            })
            .number_of_months(self.months)
            .orientation(if vertical {
                CalendarOrientation::Vertical
            } else {
                CalendarOrientation::Horizontal
            })
            .availability(self.availability)
            .min(self.min)
            .max(self.max)
            .day_detail_rc(self.day_detail)
            .cell_size(self.cell_size)
            .show_week_number(self.week_numbers)
            .week_starts_on(self.week_starts_on)
            .size(self.size)
            .track_focus(&self.focus);
        if let Some(locale) = &self.locale {
            calendar = calendar.locale(locale);
        }

        let stacked = range_mode && vertical;
        let size = resolve_size(self.size, cx);
        let presets = presets.map(|presets| {
            preset_list(&actions, presets, value, size, stacked, window, cx)
        });
        let body = div()
            .id("zx-date-picker-body")
            .p(px(4.0))
            .flex()
            .map(|d| {
                if stacked {
                    d.flex_col()
                        .max_h(px(STACKED_HEIGHT.min(f32::from(room))))
                        .overflow_y_scroll()
                } else {
                    // 预设列在左,日历在阅读与 Tab 顺序上靠前。
                    d.flex_row_reverse()
                }
            })
            .child(calendar)
            .children(presets);
        body.into_any_element()
    }
}

/// 预设行。
fn preset_list(
    actions: &Actions,
    presets: Vec<DatePreset>,
    value: Option<CalendarValue>,
    size: ZxSize,
    stacked: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let entity = actions.state.entity_id().as_u64();
    let group = Group::new(
        ElementId::NamedInteger("zx-date-picker-presets-group".into(), entity),
        window,
        cx,
    );
    let theme = cx.zx();
    let palette = *theme.colors();
    let radius = theme.radii().item.min(8.0);
    let (row, pad) = match size {
        ZxSize::Default => (36.0, 8.0),
        ZxSize::Compact => (28.0, 6.0),
    };
    let foreground = color(palette.foreground);
    let muted = color(palette.muted_foreground);
    let ring = color(palette.focus_ring);
    let active = group.active(cx);
    let rows: Vec<AnyElement> = presets
        .into_iter()
        .enumerate()
        .map(|(index, preset)| {
            let selected = value == Some(CalendarValue::Range(preset.range));
            let actions = actions.clone();
            let range = preset.range;
            let pick = move |window: &mut Window, cx: &mut App| {
                actions.state.update(cx, |state, cx| {
                    state.draft = None;
                    state.typed = None;
                    state.month = Some(range.from.start_of_month());
                    cx.notify();
                });
                actions.set_value(Some(CalendarValue::Range(range)), window, cx);
            };
            let key_pick = pick.clone();
            let ink = ease(
                ElementId::NamedInteger("zx-preset-ink".into(), entity << 16 | index as u64),
                if selected || active == Some(index) {
                    foreground
                } else {
                    muted
                },
                Tier::Fast,
                window,
                cx,
            );
            let item = div()
                .id(("zx-date-picker-preset", index))
                .debug_selector(|| format!("zx-date-picker-preset-{index}"))
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(px(row))
                .px(px(pad))
                .rounded(px(radius))
                .role(Role::Button)
                .aria_label(preset.label.clone())
                .aria_selected(selected)
                .tab_stop(true)
                .focus_visible(|s| s.border_1().border_color(ring))
                .cursor_pointer()
                .zx_text(TextRole::Body, size)
                .zx_weight(if selected {
                    Weight::Semibold
                } else {
                    Weight::Normal
                })
                .text_color(ink)
                .on_click(move |_, window, cx| pick(window, cx))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        cx.stop_propagation();
                        window.prevent_default();
                        key_pick(window, cx);
                    }
                })
                .child(preset.label);
            group.item(index, item).into_any_element()
        })
        .collect();
    let list = group
        .container()
        .highlight(Highlight::new().radius(px(radius)))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(4.0))
        .children(rows);
    div()
        .id("zx-date-picker-presets")
        .role(Role::Group)
        .aria_label("Presets")
        .flex_shrink_0()
        .border_color(color(palette.border))
        .map(|d| {
            if stacked {
                d.mt(px(4.0)).pt(px(4.0)).border_t_1()
            } else {
                d.w(px(PRESETS_WIDTH)).border_r_1()
            }
        })
        .child(list)
}

impl DatePicker {
    #[allow(clippy::too_many_arguments)]
    fn date_input(
        &self,
        actions: &Actions,
        input: &Entity<gpui_kit::base::input::InputBaseState<InputMode>>,
        holder: &Entity<crate::input::TextHolder<InputMode>>,
        look: &Look,
        popover: &Popover,
        text: SharedString,
        hint: SharedString,
        width: f32,
        open: bool,
        locale: DateLocale,
        today: Date,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let range_mode = self.mode == CalendarMode::Range;
        let focused = popover.trigger.is_focused(window);
        let state = actions.state.clone();
        // 聚焦即全选并打开日历。
        let was_focused = state.read(cx).input_focused;
        if focused != was_focused {
            let silent = state.update(cx, |state, _| {
                state.input_focused = focused;
                std::mem::take(&mut state.silent_focus)
            });
            if focused {
                input.update(cx, |input, cx| input.select_all(window, cx));
                if !silent && !self.disabled {
                    actions.set_open(true, window, cx);
                }
            }
        }
        // 弹层关上才提交焦点在日历里时留下的草稿。
        let parse = move |text: &str| -> Option<CalendarValue> {
            if range_mode {
                parse_range_input(text, today, locale).map(CalendarValue::Range)
            } else {
                parse_date_input(text, today, locale).map(CalendarValue::Day)
            }
        };
        let commit: Rc<dyn Fn(&str, &mut Window, &mut App)> = {
            let actions = actions.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                if !actions.state.read(cx).dirty {
                    return;
                }
                actions.state.update(cx, |state, cx| {
                    state.dirty = false;
                    state.typed = None;
                    state.draft = None;
                    cx.notify();
                });
                let text = text.trim();
                let parsed = (!text.is_empty()).then(|| parse(text)).flatten();
                if text.is_empty() || parsed.is_some() {
                    actions.set_value(parsed, window, cx);
                }
            })
        };
        let dirty = state.read(cx).dirty;
        if dirty && !open && !focused {
            let value = input.read(cx).value();
            commit(&value, window, cx);
        }
        let dirty = state.read(cx).dirty;
        let on_change = {
            let actions = actions.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                let parsed = parse(text);
                actions.state.update(cx, |state, cx| {
                    state.dirty = true;
                    state.typed = parsed;
                    if let Some(parsed) = parsed {
                        state.month = Some(parsed.range().from.start_of_month());
                    }
                    cx.notify();
                });
                actions.set_open(true, window, cx);
            })
        };
        let on_submit = {
            let commit = commit.clone();
            let actions = actions.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                commit(text, window, cx);
                actions.set_open(false, window, cx);
            })
        };
        let on_blur = {
            let commit = commit.clone();
            let panel = popover.panel.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                // 焦点进了日历时草稿保留。
                if !panel.contains_focused(window, cx) {
                    commit(text, window, cx);
                }
            })
        };
        sync_text(
            holder,
            TextSync {
                value: (!dirty).then_some(text),
                placeholder: hint,
                disabled: self.disabled,
                read_only: false,
                accessibility: InputAccessibility::new(Some(Role::ComboBox))
                    .with_label(Some(self.aria_label.clone().unwrap_or_else(|| "Date".into()))),
                on_change: Some(on_change),
                on_submit: Some(on_submit),
                on_blur: Some(on_blur),
            },
            window,
            cx,
        );
        let escape = {
            let actions = actions.clone();
            move |_: &Escape, window: &mut Window, cx: &mut App| {
                if !actions.is_open(cx) && !actions.state.read(cx).dirty {
                    return;
                }
                cx.stop_propagation();
                actions.state.update(cx, |state, cx| {
                    state.dirty = false;
                    state.typed = None;
                    cx.notify();
                });
                actions.set_open(false, window, cx);
            }
        };
        let ringed = focused && window.last_input_was_keyboard();
        let ring = color(cx.zx().colors().focus_ring);
        let open_click = actions.clone();
        let focus = input.clone();
        look.segment()
            .id("zx-date-picker-date")
            .debug_selector(|| "zx-date-picker-date".into())
            .border_1()
            .border_color(if ringed {
                ring
            } else {
                gpui_kit::transparent_black()
            })
            .px(px(look.pad - 1.0))
            .cursor_text()
            .when(!self.disabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    focus.update(cx, |input, cx| input.focus(window, cx));
                    window.prevent_default();
                    open_click.set_open(true, window, cx);
                })
            })
            .when(self.variant == DatePickerVariant::Outline, |d| {
                d.child(look.icon(Glyph::Calendar))
            })
            .child(
                InputBase::new("zx-date-picker-input")
                    .semantic_owner(input.entity_id())
                    .focused(focused)
                    .disabled(self.disabled)
                    .w(px(width))
                    .text_size(px(look.input_font_size()))
                    .text_color(look.foreground)
                    .capture_action(escape)
                    .child(input.clone()),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn time_segment(
        &self,
        actions: &Actions,
        kind: TimeKind,
        look: &Look,
        width: f32,
        value: Option<Time>,
        start: Option<Time>,
        duration: Option<SharedString>,
        sample_width: f32,
        group_bounds: Rc<std::cell::Cell<gpui_kit::Bounds<Pixels>>>,
        locale: DateLocale,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let i = kind.index();
        let state = actions.state.clone();
        let entity = state.entity_id().as_u64();
        let id = |name: &'static str| {
            ElementId::NamedInteger(name.into(), entity << 4 | i as u64)
        };
        let cycle = self.hour_cycle;
        let step = self.step;
        let text: SharedString = value.map(|t| t.format(locale, cycle)).unwrap_or_default().into();
        let holder = use_text::<InputMode>(id("zx-time-input"), window, cx, |window, cx| {
            InputState::new(window, cx).autocorrect(false)
        });
        let input = holder.read(cx).state.clone();
        let focus = input.focus_handle(cx);
        let focused = focus.is_focused(window) && !self.disabled;
        let now = Time::now();
        let after = start.filter(|_| kind == TimeKind::End);
        let slots: Rc<Vec<TimeSlot>> = Rc::new(if kind == TimeKind::End {
            end_slots(start, step, now)
        } else {
            time_slots(step)
        });
        // 打开时居中的那一行。
        let target = value.unwrap_or_else(|| match kind {
            TimeKind::End => {
                Time::from_minutes(i32::from(start.unwrap_or(now).minutes()) + 60)
            }
            _ => now,
        });

        let close = {
            let state = state.clone();
            move |cx: &mut App| {
                state.update(cx, |state, cx| {
                    if state.time_open == Some(i) {
                        state.time_open = None;
                    }
                    state.fields[i].active = None;
                    cx.notify();
                })
            }
        };
        let commit: Rc<dyn Fn(Option<Time>, &mut Window, &mut App)> = {
            let actions = actions.clone();
            Rc::new(move |time: Option<Time>, window: &mut Window, cx: &mut App| {
                actions.state.update(cx, |state, cx| {
                    state.fields[i].dirty = false;
                    cx.notify();
                });
                if let Some(time) = time
                    && !after.is_some_and(|after| time <= after)
                {
                    actions.set_time(kind, time, window, cx);
                }
            })
        };
        let open_list = {
            let actions = actions.clone();
            let slots = slots.clone();
            move |window: &mut Window, cx: &mut App| {
                if actions.state.read(cx).time_open == Some(i) {
                    return;
                }
                actions.set_open(false, window, cx);
                actions.state.update(cx, |state, cx| {
                    state.time_open = Some(i);
                    state.fields[i].active = Some(nearest_slot(&slots, target));
                    cx.notify();
                });
            }
        };

        // 聚焦即全选并打开列表。
        let was_focused = state.read(cx).fields[i].focused;
        if focused != was_focused {
            state.update(cx, |state, _| state.fields[i].focused = focused);
            if focused {
                input.update(cx, |input, cx| input.select_all(window, cx));
                open_list(window, cx);
            }
        }

        let field = state.read(cx).fields[i].clone();
        let open = state.read(cx).time_open == Some(i);
        let dirty = field.dirty;

        let on_change = {
            let actions = actions.clone();
            let open_list = open_list.clone();
            let slots = slots.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                actions.state.update(cx, |state, _| state.fields[i].dirty = true);
                open_list(window, cx);
                if let Some(time) = Time::parse(text) {
                    let row = nearest_slot(&slots, time);
                    actions.state.update(cx, |state, cx| {
                        state.fields[i].active = Some(row);
                        center_row(&state.fields[i].scroll, row, size_row(cx));
                        cx.notify();
                    });
                }
            })
        };
        let on_submit = {
            let commit = commit.clone();
            let close = close.clone();
            let slots = slots.clone();
            let state = state.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                let field = &state.read(cx).fields[i];
                let time = field
                    .dirty
                    .then(|| Time::parse(text))
                    .flatten()
                    .or_else(|| field.active.and_then(|row| slots.get(row)).map(|s| s.time));
                commit(time, window, cx);
                close(cx);
            })
        };
        let on_blur = {
            let commit = commit.clone();
            let close = close.clone();
            let state = state.clone();
            Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
                let time = state.read(cx).fields[i]
                    .dirty
                    .then(|| Time::parse(text))
                    .flatten();
                commit(time, window, cx);
                close(cx);
            })
        };
        sync_text(
            &holder,
            TextSync {
                value: (!dirty).then(|| text.clone()),
                placeholder: kind.placeholder().into(),
                disabled: self.disabled,
                read_only: false,
                accessibility: InputAccessibility::new(Some(Role::ComboBox))
                    .with_label(Some(SharedString::from(kind.name()))),
                on_change: Some(on_change),
                on_submit: Some(on_submit),
                on_blur: Some(on_blur),
            },
            window,
            cx,
        );

        let arrow = |delta: isize| {
            let state = state.clone();
            let input = input.clone();
            let open_list = open_list.clone();
            let slots = slots.clone();
            move |window: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                if state.read(cx).time_open != Some(i) {
                    open_list(window, cx);
                    return;
                }
                let from = state.read(cx).fields[i]
                    .active
                    .unwrap_or_else(|| nearest_slot(&slots, target));
                let next = from
                    .saturating_add_signed(delta)
                    .min(slots.len().saturating_sub(1));
                let Some(slot) = slots.get(next) else { return };
                let text = slot.time.format(locale, cycle);
                state.update(cx, |state, cx| {
                    state.fields[i].active = Some(next);
                    state.fields[i].dirty = true;
                    reveal_row(&state.fields[i].scroll, next, size_row(cx));
                    cx.notify();
                });
                input.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                    input.select_all(window, cx);
                });
            }
        };
        let up = arrow(-1);
        let down = arrow(1);
        let escape = {
            let state = state.clone();
            let close = close.clone();
            let input = input.clone();
            let text = text.clone();
            move |_: &Escape, window: &mut Window, cx: &mut App| {
                if state.read(cx).time_open != Some(i) && !state.read(cx).fields[i].dirty {
                    return;
                }
                cx.stop_propagation();
                state.update(cx, |state, _| state.fields[i].dirty = false);
                input.update(cx, |input, cx| input.set_value(text.clone(), window, cx));
                close(cx);
            }
        };

        // 时间列表弹层。
        let dismiss = {
            let commit = commit.clone();
            let close = close.clone();
            let state = state.clone();
            let input = input.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let time = state.read(cx).fields[i]
                    .dirty
                    .then(|| Time::parse(&input.read(cx).value()))
                    .flatten();
                commit(time, window, cx);
                close(cx);
            })
        };
        let popover = use_popover(
            id("zx-time-popover"),
            open,
            Some(focus.clone()),
            dismiss,
            window,
            cx,
        );
        if popover.opening {
            center_row(&field.scroll, nearest_slot(&slots, target), size_row(cx));
        }
        let size = look.size;
        let list_commit = commit.clone();
        let list_close = close.clone();
        let list_slots = slots.clone();
        let scroll = field.scroll.clone();
        let with_duration = kind == TimeKind::End && start.is_some();
        let active = field.active;
        let layer = popover.layer(
            PanelOptions {
                label: kind.name().into(),
                hole: Some(group_bounds.get()),
            },
            move |room, window, cx| {
                time_list(
                    TimeListSpec {
                        slots: list_slots,
                        current: value,
                        active,
                        with_duration,
                        time_width: sample_width,
                        scroll,
                        size,
                        locale,
                        cycle,
                        entity: entity << 4 | i as u64,
                        max_height: LIST_HEIGHT.min(f32::from(room)),
                        name: kind.name(),
                    },
                    Rc::new(move |time, window: &mut Window, cx: &mut App| {
                        list_commit(Some(time), window, cx);
                        list_close(cx);
                    }),
                    window,
                    cx,
                )
            },
            window,
            cx,
        );

        let ringed = focused && window.last_input_was_keyboard();
        let ring = color(cx.zx().colors().focus_ring);
        let press = input.clone();
        let reopen = open_list.clone();
        let show_duration = !(open || dirty);
        look.segment()
            .id(id("zx-time-segment"))
            .debug_selector(|| kind.selector().into())
            .relative()
            .cursor_text()
            .border_1()
            .border_color(if ringed {
                ring
            } else {
                gpui_kit::transparent_black()
            })
            .px(px(look.pad - 1.0))
            .when(!self.disabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    press.update(cx, |input, cx| input.focus(window, cx));
                    window.prevent_default();
                    reopen(window, cx);
                })
            })
            .child(measure(popover.anchor.clone()))
            .child(look.icon(if kind == TimeKind::End {
                Glyph::ArrowRight
            } else {
                CLOCK
            }))
            .child(
                InputBase::new(id("zx-time-field"))
                    .semantic_owner(input.entity_id())
                    .focused(focused)
                    .disabled(self.disabled)
                    .w(px(width))
                    .text_size(px(look.input_font_size()))
                    .text_color(look.foreground)
                    .capture_action(escape)
                    .capture_action(move |_: &MoveUp, window, cx| up(window, cx))
                    .capture_action(move |_: &MoveDown, window, cx| down(window, cx))
                    .child(input.clone()),
            )
            .children(duration.map(|duration| {
                div()
                    .text_color(look.muted)
                    .opacity(if show_duration { 1.0 } else { 0.0 })
                    .child(duration)
            }))
            .children(layer)
            .into_any_element()
    }
}

/// 时间行高与间隙。
const ROW_GAP: f32 = 2.0;

fn size_row(cx: &App) -> f32 {
    match resolve_size(None, cx) {
        ZxSize::Default => 36.0,
        ZxSize::Compact => 28.0,
    }
}

/// 把一行滚到正中。
fn center_row(scroll: &ScrollHandle, row: usize, height: f32) {
    let viewport = f32::from(scroll.bounds().size.height);
    let viewport = if viewport > 0.0 { viewport } else { LIST_HEIGHT };
    let top = 4.0 + row as f32 * (height + ROW_GAP);
    let offset = (top - (viewport - height) / 2.0).max(0.0);
    scroll.set_offset(point(px(0.), px(-offset)));
}

/// 键盘移动时保证行可见(留 4px)。
fn reveal_row(scroll: &ScrollHandle, row: usize, height: f32) {
    let viewport = f32::from(scroll.bounds().size.height);
    if viewport <= 0.0 {
        return;
    }
    let top = 4.0 + row as f32 * (height + ROW_GAP);
    let current = -f32::from(scroll.offset().y);
    let next = current.min(top - 4.0).max(top + height + 4.0 - viewport);
    if next != current {
        scroll.set_offset(point(px(0.), px(-next)));
    }
}

struct TimeListSpec {
    slots: Rc<Vec<TimeSlot>>,
    current: Option<Time>,
    active: Option<usize>,
    with_duration: bool,
    time_width: f32,
    scroll: ScrollHandle,
    size: ZxSize,
    locale: DateLocale,
    cycle: Option<HourCycle>,
    entity: u64,
    max_height: f32,
    name: &'static str,
}

fn time_list(
    spec: TimeListSpec,
    pick: Rc<dyn Fn(Time, &mut Window, &mut App)>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let group = Group::new(
        ElementId::NamedInteger("zx-time-group".into(), spec.entity),
        window,
        cx,
    );
    if spec.active.is_some() && window.last_input_was_keyboard() {
        group.set_active(spec.active, cx);
    }
    let lit = group.active(cx);
    let theme = cx.zx();
    let palette = *theme.colors();
    let radius = theme.radii().item.min(8.0);
    let (row, pad) = match spec.size {
        ZxSize::Default => (36.0, 8.0),
        ZxSize::Compact => (28.0, 6.0),
    };
    let foreground = color(palette.foreground);
    let muted = color(palette.muted_foreground);
    let duration_ink = color_alpha(palette.muted_foreground, 0.6);
    // 组里只画看得见附近的行会打乱高亮下标,时间列表最多一千多行,整列都建。
    let rows: Vec<AnyElement> = spec
        .slots
        .iter()
        .enumerate()
        .map(|(index, slot)| {
            let current = spec.current == Some(slot.time);
            let time = slot.time;
            let text = time.format(spec.locale, spec.cycle);
            let pick = pick.clone();
            let item = div()
                .id(("zx-time-option", usize::from(time.minutes())))
                .debug_selector(|| format!("zx-time-option-{time}"))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.0))
                .h(px(row))
                .px(px(pad))
                .role(Role::ListBoxOption)
                .aria_label(SharedString::from(text.clone()))
                .aria_selected(current)
                .cursor_pointer()
                // 焦点留在输入框。
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| pick(time, window, cx))
                .child(
                    div()
                        .w(px(spec.time_width.ceil() + 1.0))
                        .zx_weight(if current {
                            Weight::Semibold
                        } else {
                            Weight::Normal
                        })
                        .text_color(if current || lit == Some(index) {
                            foreground
                        } else {
                            muted
                        })
                        .child(text),
                )
                .children(slot.duration.filter(|_| spec.with_duration).map(|minutes| {
                    div()
                        .text_color(duration_ink)
                        .child(format_duration(minutes))
                }));
            group.item(index, item).into_any_element()
        })
        .collect();
    let list = group
        .container()
        .highlight(Highlight::new().radius(px(radius)))
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .p(px(4.0))
        .min_w(px(if spec.with_duration { 180.0 } else { 112.0 }))
        .children(rows);
    div()
        .id("zx-time-list")
        .debug_selector(|| "zx-time-list".into())
        .role(Role::ListBox)
        .aria_label(spec.name)
        .max_h(px(spec.max_height))
        .overflow_y_scroll()
        .track_scroll(&spec.scroll)
        .zx_text(TextRole::Body, spec.size)
        .font_features(tabular_nums())
        .text_color(foreground)
        .child(list)
        .into_any_element()
}
