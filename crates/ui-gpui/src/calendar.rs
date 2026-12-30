//! 日历:单日与范围选择、1–2 个月、换月滑动。行为与几何见 `components/calendar/craft.md`,
//! 对应 `packages/ui-core/src/components/calendar.ts`。
//!
//! 版面全部按格子尺寸算出来(格子、范围带、高亮、焦点环共用一套坐标),`fill` 时格宽取实测宽度。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Div, Element, ElementId, Entity, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, KeyDownEvent, LayoutId, MouseButton, Pixels, Role, SharedString, Window,
    canvas, div, point, px,
};
use web_time::Instant;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::date::{
    Availability, CalendarValue, Date, DateLocale, DateMatchers, DateRange, MoveDateOptions,
    PickRules, month_grid, move_date, pick_range, pick_single,
};
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{
    Follower, Rect, Reveal, SpringValue, TextExt as _, TextRole, Tier, Weight, ease,
};
use crate::theme::{
    ActiveZx as _, PAGE_SURFACE, Radius, ZxSize, color, color_alpha, resolve_size, surface_level,
};
use crate::tooltip::{Tooltip, TooltipGroup};

/// 根元素内边距。
const PAD: f32 = 8.0;
/// 并排两个月的间距。
const COLUMN_GAP: f32 = 24.0;
/// 堆叠两个月的间距。
const ROW_GAP: f32 = 16.0;
/// 标题行下面的外边距。
const CAPTION_GAP: f32 = 4.0;
/// 换月时长(`moderate` 档),减少动态效果时按它交叉淡化。
const FADE: Duration = Duration::from_millis(160);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

/// 双月的排列方向;`Auto` 放得下就并排。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarOrientation {
    #[default]
    Auto,
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DayTone {
    #[default]
    Muted,
    Success,
    Destructive,
}

/// 日期下方的一行短内容(价格、余量)。
#[derive(Clone, Debug)]
pub struct DayDetail {
    pub text: SharedString,
    pub tone: DayTone,
}

impl DayDetail {
    pub fn new(text: impl Into<SharedString>, tone: DayTone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

impl From<SharedString> for DayDetail {
    fn from(text: SharedString) -> Self {
        Self::new(text, DayTone::Muted)
    }
}

type ValueHandler = Rc<dyn Fn(Option<CalendarValue>, &mut Window, &mut App)>;
type MonthHandler = Rc<dyn Fn(Date, &mut Window, &mut App)>;
type DetailFn = Rc<dyn Fn(Date) -> Option<DayDetail>>;

/// 日历。
///
/// ```ignore
/// Calendar::new("trip").mode(CalendarMode::Range).number_of_months(2)
///     .on_value_change(|value, _, _| println!("{value:?}"))
/// ```
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    mode: CalendarMode,
    value: Option<Option<CalendarValue>>,
    default_value: Option<CalendarValue>,
    on_value_change: Option<ValueHandler>,
    /// 设置后,Esc 放弃拾取时调用它而不是 `on_value_change`(选择器用)。
    on_restore: Option<ValueHandler>,
    rules: PickRules,
    day_detail: Option<DetailFn>,
    months: u8,
    orientation: CalendarOrientation,
    cell_size: Option<Pixels>,
    fill: bool,
    week_numbers: bool,
    outside_days: Option<bool>,
    week_starts_on: Option<u8>,
    locale: DateLocale,
    today: Option<Date>,
    month: Option<Date>,
    default_month: Option<Date>,
    on_month_change: Option<MonthHandler>,
    start_month: Option<Date>,
    end_month: Option<Date>,
    auto_focus: bool,
    hide_navigation: bool,
    size: Option<ZxSize>,
    focus: Option<FocusHandle>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            mode: CalendarMode::Single,
            value: None,
            default_value: None,
            on_value_change: None,
            on_restore: None,
            rules: PickRules::default(),
            day_detail: None,
            months: 1,
            orientation: CalendarOrientation::Auto,
            cell_size: None,
            fill: false,
            week_numbers: false,
            outside_days: None,
            week_starts_on: None,
            locale: DateLocale::EnUs,
            today: None,
            month: None,
            default_month: None,
            on_month_change: None,
            start_month: None,
            end_month: None,
            auto_focus: false,
            hide_navigation: false,
            size: None,
            focus: None,
        }
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = mode;
        self
    }

    /// 受控值;`None` 表示什么都没选。
    pub fn value(mut self, value: impl Into<Option<CalendarValue>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<Option<CalendarValue>>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(Option<CalendarValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_restore(mut self, handler: ValueHandler) -> Self {
        self.on_restore = Some(handler);
        self
    }

    /// 为 `true` 时再点选中的日子不会清空。
    pub fn required(mut self, required: bool) -> Self {
        self.rules.required = required;
        self
    }

    /// 范围最少晚数。
    pub fn min(mut self, nights: u32) -> Self {
        self.rules.min = nights;
        self
    }

    /// 范围最多晚数。
    pub fn max(mut self, nights: u32) -> Self {
        self.rules.max = nights;
        self
    }

    /// 已订日期:不可选并加删除线。
    pub fn booked(mut self, booked: impl Into<DateMatchers>) -> Self {
        self.rules.availability.booked = booked.into();
        self
    }

    /// 只开放匹配的日期。
    pub fn available(mut self, available: impl Into<DateMatchers>) -> Self {
        self.rules.availability.available = available.into();
        self
    }

    /// 不可选的日期。
    pub fn disabled(mut self, disabled: impl Into<DateMatchers>) -> Self {
        self.rules.availability.disabled = disabled.into();
        self
    }

    pub(crate) fn availability(mut self, availability: Availability) -> Self {
        self.rules.availability = availability;
        self
    }

    pub fn day_detail(mut self, detail: impl Fn(Date) -> Option<DayDetail> + 'static) -> Self {
        self.day_detail = Some(Rc::new(detail));
        self
    }

    pub(crate) fn day_detail_rc(mut self, detail: Option<DetailFn>) -> Self {
        self.day_detail = detail;
        self
    }

    /// 1 或 2。
    pub fn number_of_months(mut self, months: u8) -> Self {
        self.months = months.clamp(1, 2);
        self
    }

    pub fn orientation(mut self, orientation: CalendarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 日期格边长,默认 36(compact 32)。
    pub fn cell_size(mut self, size: impl Into<Option<Pixels>>) -> Self {
        self.cell_size = size.into();
        self
    }

    /// 日列等分容器宽度。
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn show_week_number(mut self, show: bool) -> Self {
        self.week_numbers = show;
        self
    }

    /// 邻月日期;两个月时一律隐藏。
    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.outside_days = Some(show);
        self
    }

    /// 0 是周日;不传时取 locale 的周起始。
    pub fn week_starts_on(mut self, day: impl Into<Option<u8>>) -> Self {
        self.week_starts_on = day.into().map(|day| day % 7);
        self
    }

    /// BCP 47 标签,默认 `en-US`。
    pub fn locale(mut self, tag: &str) -> Self {
        self.locale = DateLocale::from_tag(tag);
        self
    }

    /// 覆盖“今天”。
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// 受控的首个显示月(取所在月)。
    pub fn month(mut self, month: Date) -> Self {
        self.month = Some(month);
        self
    }

    pub fn default_month(mut self, month: Date) -> Self {
        self.default_month = Some(month);
        self
    }

    pub fn on_month_change(
        mut self,
        handler: impl Fn(Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    pub fn start_month(mut self, month: Date) -> Self {
        self.start_month = Some(month);
        self
    }

    pub fn end_month(mut self, month: Date) -> Self {
        self.end_month = Some(month);
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    pub fn hide_navigation(mut self, hide: bool) -> Self {
        self.hide_navigation = hide;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 日期网格使用外部的焦点句柄。
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    fn week_start(&self) -> u8 {
        self.week_starts_on.unwrap_or(if self.week_numbers {
            1
        } else {
            self.locale.week_start()
        })
    }

    /// 首个显示月,夹在 `start_month`/`end_month` 内。
    fn clamp_month(&self, month: Date) -> Date {
        let mut result = month.start_of_month();
        if let Some(end) = self.end_month {
            let last = end.start_of_month().add_months(1 - i32::from(self.months));
            result = result.min(last);
        }
        if let Some(start) = self.start_month {
            result = result.max(start.start_of_month());
        }
        result
    }
}

/// 换月动画。
struct Slide {
    from: Date,
    /// 向后翻 1,向前翻 -1。
    sign: f32,
    /// 旧月份起步时的偏移(连续翻页时从当前位置接着走)。
    carried: f32,
    /// 进场月份起步时的总偏移。
    distance: f32,
    progress: SpringValue,
    started: Instant,
}

impl Slide {
    fn progress(&self, cx: &App) -> (f32, bool) {
        if cx.reduce_motion() {
            let elapsed = cx.background_executor().now() - self.started;
            let t = (elapsed.as_secs_f32() / FADE.as_secs_f32()).min(1.0);
            (1.0 - (1.0 - t) * (1.0 - t), t < 1.0)
        } else {
            (self.progress.value(), !self.progress.is_resting())
        }
    }

    /// 进场月份当前的偏移。
    fn offset(&self, progress: f32) -> f32 {
        (self.carried + self.sign * self.distance) * (1.0 - progress)
    }
}

struct CalendarState {
    grid: FocusHandle,
    value: Option<CalendarValue>,
    /// 上一次渲染看到的值,变化时决定拾取状态与淡出。
    seen: Option<CalendarValue>,
    month: Option<Date>,
    shown: Option<(Date, u8)>,
    picking: bool,
    /// 拾取开始前的值,Esc 恢复它。
    previous: Option<CalendarValue>,
    restoring: bool,
    /// 键盘移动到的日期。
    focus: Option<Date>,
    keyboard: bool,
    hovered: Option<Date>,
    pressed: Option<Date>,
    nav_hovered: Option<usize>,
    ghost: Option<(DateRange, Reveal)>,
    highlight: Follower,
    ring: Follower,
    nav: Follower,
    slide: Option<Slide>,
    height: SpringValue,
    /// `fill` 时实测的内容宽度。
    width: Rc<Cell<f32>>,
    auto_focused: bool,
}

#[derive(Clone, Copy)]
struct Grid {
    month: Date,
    first: Date,
    rows: usize,
}

/// 一套版面尺寸与各月槽的位置。
#[derive(Clone, Copy)]
struct Metrics {
    cell_w: f32,
    cell_h: f32,
    /// 周数列宽,不显示时为 0。
    wn: f32,
    month_w: f32,
    caption: f32,
    weekdays: f32,
    vertical: bool,
    two: bool,
    rows: [usize; 2],
}

impl Metrics {
    /// 月槽左上角。
    fn slot(&self, index: usize) -> (f32, f32) {
        if index == 0 {
            (0.0, 0.0)
        } else if self.vertical {
            (
                0.0,
                self.grid_top(0) + self.rows[0] as f32 * self.cell_h + ROW_GAP,
            )
        } else {
            (self.month_w + COLUMN_GAP, 0.0)
        }
    }

    /// 周网格顶部;堆叠时只有第一个月带星期行。
    fn grid_top(&self, index: usize) -> f32 {
        let head = self.caption + CAPTION_GAP;
        if index == 0 {
            head + self.weekdays
        } else if self.vertical {
            self.slot(index).1 + head
        } else {
            head + self.weekdays
        }
    }

    fn width(&self) -> f32 {
        if self.two && !self.vertical {
            self.month_w * 2.0 + COLUMN_GAP
        } else {
            self.month_w
        }
    }

    fn height(&self) -> f32 {
        if !self.two {
            self.grid_top(0) + self.rows[0] as f32 * self.cell_h
        } else if self.vertical {
            self.grid_top(1) + self.rows[1] as f32 * self.cell_h
        } else {
            self.grid_top(0) + self.rows[0].max(self.rows[1]) as f32 * self.cell_h
        }
    }

    fn cell(&self, slot: usize, column: usize, row: usize) -> Rect {
        let (x, _) = self.slot(slot);
        Rect {
            x: x + self.wn + column as f32 * self.cell_w,
            y: self.grid_top(slot) + row as f32 * self.cell_h,
            width: self.cell_w,
            height: self.cell_h,
        }
    }
}

/// 一格相对网格的位置;邻月日期只在 `outside` 时算数。
fn locate(grids: &[Grid], date: Date, outside: bool) -> Option<(usize, usize, usize)> {
    grids.iter().enumerate().find_map(|(slot, grid)| {
        if !outside && !date.same_month(grid.month) {
            return None;
        }
        let index = date.ordinal() - grid.first.ordinal();
        (index >= 0 && index < (grid.rows * 7) as i64)
            .then(|| (slot, index as usize % 7, index as usize / 7))
    })
}

fn key_of(date: Date) -> usize {
    (date.ordinal() + 1_000_000) as usize
}

fn absolute(rect: Rect) -> Div {
    div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
}

fn inset(rect: Rect, by: f32) -> Rect {
    Rect {
        x: rect.x + by,
        y: rect.y + by,
        width: (rect.width - by * 2.0).max(0.0),
        height: (rect.height - by * 2.0).max(0.0),
    }
}

/// 范围带:一格里的色块。`span` 是带子的两端,`visible` 判断某天是否画在同一网格里。
fn band(
    date: Date,
    column: usize,
    rect: Rect,
    (from, to): (Date, Date),
    visible: impl Fn(Date) -> bool,
    background: Hsla,
) -> Option<Div> {
    if date < from || date > to {
        return None;
    }
    let start_edge = date > from;
    let end_edge = date < to;
    let cut_start = start_edge && (column == 0 || !visible(date.add_days(-1)));
    let cut_end = end_edge && (column == 6 || !visible(date.add_days(1)));
    let touches_start = |other: Date| visible(other) && other > from && other <= to;
    let touches_end = |other: Date| visible(other) && other >= from && other < to;
    let (above, below) = (date.add_days(-7), date.add_days(7));
    let half = rect.width / 2.0;
    let x = rect.x + if start_edge { 0.0 } else { half };
    let right = rect.x + rect.width - if end_edge { 0.0 } else { half };
    let corner = |cut: bool| px(if cut { 2.0 } else { 0.0 });
    Some(
        absolute(Rect {
            x,
            width: (right - x).max(0.0),
            ..rect
        })
        .bg(background)
        .rounded_tl(corner(cut_start && !touches_start(above)))
        .rounded_bl(corner(cut_start && !touches_start(below)))
        .rounded_tr(corner(cut_end && !touches_end(above)))
        .rounded_br(corner(cut_end && !touches_end(below))),
    )
}

/// 粘在裁剪区顶部的星期行(堆叠双月在滚动容器里时用)。
struct Sticky {
    child: AnyElement,
    travel: f32,
}

impl Element for Sticky {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let top = window.content_mask().bounds.origin.y;
        let dy = (top - bounds.origin.y).clamp(px(0.), px(self.travel));
        window.with_element_offset(point(px(0.), dy), |window| {
            self.child.prepaint(window, cx)
        });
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
        self.child.paint(window, cx);
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = self.today.unwrap_or_else(Date::today);
        let default_value = self.default_value;
        let default_month = self.default_month;
        let state: Entity<CalendarState> =
            window.use_keyed_state(self.id.clone(), cx, |_, cx| CalendarState {
                grid: cx.focus_handle().tab_stop(true),
                value: default_value,
                seen: None,
                month: default_month,
                shown: None,
                picking: false,
                previous: None,
                restoring: false,
                focus: None,
                keyboard: false,
                hovered: None,
                pressed: None,
                nav_hovered: None,
                ghost: None,
                highlight: Follower::new(Tier::Fast, Tier::Fast, cx),
                ring: Follower::new(Tier::Fast, Tier::Fast, cx),
                nav: Follower::new(Tier::Fast, Tier::Fast, cx),
                slide: None,
                height: SpringValue::pixels(0.0, Tier::Moderate, cx),
                width: Rc::default(),
                auto_focused: false,
            });
        let entity = state.entity_id().as_u64();
        let grid_focus = self
            .focus
            .clone()
            .unwrap_or_else(|| state.read(cx).grid.clone());
        if self.auto_focus && !state.read(cx).auto_focused {
            state.update(cx, |state, _| state.auto_focused = true);
            window.focus(&grid_focus, cx);
        }

        let value = self.value.unwrap_or(state.read(cx).value);
        let range_mode = self.mode == CalendarMode::Range;
        let week_start = self.week_start();
        let size = resolve_size(self.size, cx);
        let cell = self.cell_size.map_or(
            match size {
                ZxSize::Default => 36.0,
                ZxSize::Compact => 32.0,
            },
            f32::from,
        );
        let first = self.clamp_month(
            self.month
                .or(state.read(cx).month)
                .unwrap_or(today),
        );
        let count = usize::from(self.months);
        let two = count == 2;
        let show_outside = !two && self.outside_days.unwrap_or(true);
        let wn = if self.week_numbers { cell * 0.75 } else { 0.0 };

        // 排列方向:放得下两个月才并排。
        let viewport = f32::from(window.viewport_size().width);
        let vertical = two
            && match self.orientation {
                CalendarOrientation::Vertical => true,
                CalendarOrientation::Horizontal => false,
                CalendarOrientation::Auto => {
                    let needed = (cell * 7.0 + wn) * 2.0 + COLUMN_GAP + PAD * 2.0;
                    viewport - 32.0 < needed
                }
            };
        let (cell_w, cell_h) = if self.fill {
            let measured = state.read(cx).width.get();
            if measured > 0.0 {
                let months_wide = if two && !vertical { 2.0 } else { 1.0 };
                let month_w = (measured - (months_wide - 1.0) * COLUMN_GAP) / months_wide;
                let column = ((month_w - wn) / 7.0).max(0.0);
                (column, column.min(cell))
            } else {
                (cell, cell)
            }
        } else {
            (cell, cell)
        };

        let grid_of = |month: Date| {
            let (first, rows) = month_grid(month, week_start);
            Grid { month, first, rows }
        };
        let grids: Vec<Grid> = (0..count)
            .map(|i| grid_of(first.add_months(i as i32)))
            .collect();
        let metrics = Metrics {
            cell_w,
            cell_h,
            wn,
            month_w: wn + cell_w * 7.0,
            caption: cell,
            weekdays: (cell * 0.8).floor(),
            vertical,
            two,
            rows: [grids[0].rows, grids.last().map_or(0, |g| g.rows)],
        };

        // 同步值:拾取状态与被替换范围的淡出。
        let initial = state.read(cx).shown.is_none();
        state.update(cx, |state, cx| {
            if initial {
                state.seen = value;
                state.picking = range_mode && value.is_some_and(|v| v.range().to.is_none());
            } else if state.seen != value {
                if !state.restoring
                    && let Some(old) = state.seen.and_then(|v| match v {
                        CalendarValue::Range(range) if range.to.is_some() => Some(range),
                        _ => None,
                    })
                {
                    let mut reveal = Reveal::new(true, Tier::Moderate, cx);
                    reveal.set(false, cx);
                    state.ghost = Some((old, reveal));
                }
                state.restoring = false;
                state.seen = value;
                let picking = range_mode && value.is_some_and(|v| v.range().to.is_none());
                if state.picking != picking {
                    state.picking = picking;
                }
            }
        });

        // 换月:滑动、高度过渡,高亮直接跳到新格子。
        let shown = (first, self.months);
        state.update(cx, |state, cx| {
            let height = metrics.height();
            match state.shown {
                Some((old, months)) if months == self.months && old != first => {
                    let sign = if old.months_until(first) > 0 { 1.0 } else { -1.0 };
                    let distance = if metrics.vertical {
                        metrics.slot(1).1
                    } else if metrics.two {
                        metrics.month_w + COLUMN_GAP
                    } else {
                        (metrics.month_w + COLUMN_GAP) / 3.0
                    };
                    let carried = state
                        .slide
                        .as_ref()
                        .map_or(0.0, |slide| slide.offset(slide.progress(cx).0));
                    let mut progress = SpringValue::new(0.0, Tier::Moderate, cx);
                    progress.set_target(1.0, cx);
                    state.slide = Some(Slide {
                        from: old,
                        sign,
                        carried,
                        distance,
                        progress,
                        started: cx.background_executor().now(),
                    });
                    state.highlight = Follower::new(Tier::Fast, Tier::Fast, cx);
                    state.ring = Follower::new(Tier::Fast, Tier::Fast, cx);
                    state.hovered = None;
                    state.height.set_target(height, cx);
                }
                _ => {
                    if state.slide.is_none() {
                        state.height.snap(height);
                    }
                }
            }
            state.shown = Some(shown);
        });

        let grid_focused = grid_focus.is_focused(window);
        let read = state.read(cx);
        let picking = read.picking;
        let range = value
            .filter(|_| range_mode)
            .map(CalendarValue::range);
        let selected_day = value.filter(|_| !range_mode).and_then(CalendarValue::day);

        let availability = &self.rules.availability;
        let focusable = |date: Date| {
            locate(&grids, date, false).is_some() && !availability.is_unavailable(date)
        };
        // 漫游焦点:焦点日 > 选中日 > 今天 > 第一个可用日。
        let tab_date = [read.focus, selected_day.or(range.map(|r| r.from)), Some(today)]
            .into_iter()
            .flatten()
            .find(|&date| focusable(date))
            .or_else(|| {
                grids.iter().find_map(|grid| {
                    (0..grid.rows * 7)
                        .map(|i| grid.first.add_days(i as i64))
                        .find(|&date| focusable(date))
                })
            });

        let keyboard = read.keyboard && grid_focused && window.last_input_was_keyboard();
        let touch = window.last_input_was_touch();
        let active = if keyboard {
            tab_date
        } else {
            read.hovered.filter(|_| !touch)
        }
        .filter(|&date| focusable(date));

        // 要画范围带的区间;拾取中跟着候选终点走,跨过不可用日时不画。
        let span = range.and_then(|range| {
            if !picking {
                return range.to.filter(|&to| to != range.from).map(|to| (range.from, to));
            }
            let end = active.filter(|&end| end != range.from)?;
            let span = (end.min(range.from), end.max(range.from));
            (!availability.range_has_unavailable(span.0, span.1)).then_some(span)
        });
        let candidate = active.filter(|_| picking && span.is_some());
        let is_selected = |date: Date| {
            selected_day == Some(date)
                || range.is_some_and(|r| r.from == date || (!picking && r.to == Some(date)))
        };
        let solid = active.is_some_and(|date| candidate == Some(date) || is_selected(date));

        // 高亮与焦点环。
        let locate_rect = |date: Date| {
            locate(&grids, date, false)
                .map(|(slot, column, row)| (key_of(date), metrics.cell(slot, column, row)))
        };
        let active_rect = active.and_then(locate_rect);
        let start_rect = range.filter(|_| picking).and_then(|r| locate_rect(r.from));
        let ring_rect = tab_date
            .filter(|_| keyboard)
            .and_then(locate_rect);
        let (highlight, ring, moving) = state.update(cx, |state, cx| {
            // 拾取中重新进入:实心块在起点原位出现,再滑到指针下。
            if state.highlight.is_idle()
                && let (Some((key, rect)), Some(_)) = (start_rect, active_rect)
            {
                state.highlight.seat(key, rect, cx);
            }
            let (highlight, a) = state.highlight.follow(
                active_rect.map(|(key, rect)| (key, rect, true)),
                false,
                cx,
            );
            let (ring, b) = state.ring.follow(
                ring_rect.map(|(key, rect)| (key, inset(rect, -2.0), true)),
                false,
                cx,
            );
            (highlight, ring, a || b)
        });
        if moving {
            window.request_animation_frame();
        }

        // 换月进度与高度。
        let (slide, height, sliding) = state.update(cx, |state, cx| {
            let slide = state.slide.as_mut().map(|slide| {
                if !cx.reduce_motion() {
                    slide.progress.advance(cx);
                }
                let (progress, moving) = slide.progress(cx);
                (slide.from, slide.sign, slide.carried, slide.distance, progress, moving)
            });
            let height = state.height.advance(cx);
            let sliding = slide.is_some_and(|s| s.5) || !state.height.is_resting();
            if !sliding {
                state.slide = None;
            }
            (slide, height, sliding)
        });
        if sliding {
            window.request_animation_frame();
        }
        let ghost = state.update(cx, |state, cx| {
            let (old, reveal) = state.ghost.as_mut()?;
            let old = *old;
            let opacity = reveal.advance(cx);
            if reveal.is_hidden() {
                state.ghost = None;
                return None;
            }
            Some((old, opacity))
        });
        if ghost.is_some() {
            window.request_animation_frame();
        }

        let palette = *cx.zx().colors();
        let radius_mode = cx.zx().radius();
        let radii = cx.zx().radii();
        let (day_radius, ring_radius) = match radius_mode {
            Radius::Pill => (9999.0, 9999.0),
            _ => (radii.item, radii.focus),
        };
        let foreground = color(palette.foreground);
        let background = color(palette.background);
        let muted = color(palette.muted_foreground);
        let hover_bg = color(palette.hover);
        let surface = match surface_level() {
            PAGE_SURFACE => background,
            level => color(palette.surface(level)),
        };

        let pick: Rc<dyn Fn(Date, &mut Window, &mut App)> = {
            let state = state.clone();
            let grid_focus = grid_focus.clone();
            let rules = self.rules.clone();
            let handler = self.on_value_change.clone();
            let controlled = self.value;
            Rc::new(move |date: Date, window: &mut Window, cx: &mut App| {
                let next = state.update(cx, |state, cx| {
                    let value = controlled.unwrap_or(state.value);
                    let next = if range_mode {
                        let (next, picking) = pick_range(
                            value.map(CalendarValue::range),
                            state.picking,
                            date,
                            &rules,
                        );
                        if picking && !state.picking {
                            state.previous = value;
                        }
                        state.picking = picking;
                        next.map(CalendarValue::Range)
                    } else {
                        pick_single(value.and_then(CalendarValue::day), date, rules.required)
                            .map(CalendarValue::Day)
                    };
                    state.focus = Some(date);
                    if controlled.is_none() {
                        state.value = next;
                    }
                    cx.notify();
                    next
                });
                // 与浏览器里点按钮一样,焦点留在日历内,Esc 与方向键可用。
                window.focus(&grid_focus, cx);
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            })
        };

        let page: Rc<dyn Fn(Date, &mut Window, &mut App)> = {
            let state = state.clone();
            let handler = self.on_month_change.clone();
            let controlled = self.month.is_some();
            Rc::new(move |month: Date, window: &mut Window, cx: &mut App| {
                if month == first {
                    return;
                }
                state.update(cx, |state, cx| {
                    if !controlled {
                        state.month = Some(month);
                    }
                    cx.notify();
                });
                if let Some(handler) = &handler {
                    handler(month, window, cx);
                }
            })
        };

        // 一个月槽:标题、星期行、周数与日期。`ghost` 是正在退场的那份,不接事件。
        let month_panel = |grid: Grid,
                           slot: usize,
                           offset: (f32, f32),
                           opacity: f32,
                           ghost_panel: bool,
                           window: &mut Window,
                           cx: &mut App|
         -> Vec<AnyElement> {
            let (slot_x, slot_y) = metrics.slot(slot);
            let grid_top = metrics.grid_top(slot);
            let mut out: Vec<AnyElement> = Vec::with_capacity(grid.rows * 7 + 10);
            let title = self.locale.month_title(grid.month);
            // 标题:滑动时裁掉箭头占的两端。
            let centered = metrics.two && !metrics.vertical;
            let (mut left, mut right) = (0.0, 0.0);
            if sliding && !self.hide_navigation {
                if centered {
                    if slot == 0 {
                        left = cell + wn;
                    } else {
                        right = cell;
                    }
                } else if slot == 0 {
                    right = cell * 2.0;
                }
            }
            let pad = if centered {
                wn
            } else if self.week_numbers {
                wn + 8.0
            } else {
                8.0
            };
            let text = div()
                .absolute()
                .top_0()
                .left(px(offset.0 - left))
                .w(px(metrics.month_w))
                .h(px(metrics.caption))
                .flex()
                .items_center()
                .when(centered, |d| d.justify_center())
                .pl(px(pad))
                .opacity(opacity)
                .zx_text(TextRole::Body, size)
                .zx_weight(Weight::Semibold)
                .whitespace_nowrap()
                .child(title.clone());
            out.push(
                absolute(Rect {
                    x: slot_x + left,
                    y: slot_y + offset.1,
                    width: (metrics.month_w - left - right).max(0.0),
                    height: metrics.caption,
                })
                .when(sliding, |d| d.overflow_hidden())
                .child(text)
                .into_any_element(),
            );
            let weekday_row = !metrics.vertical;
            if weekday_row {
                out.push(
                    weekdays_row(
                        &metrics,
                        week_start,
                        self.locale,
                        size,
                        muted,
                        ghost_panel,
                    )
                    .left(px(slot_x + offset.0))
                    .top(px(metrics.caption + CAPTION_GAP))
                    .opacity(opacity)
                    .into_any_element(),
                );
            }
            for row in 0..grid.rows {
                let week_first = grid.first.add_days(row as i64 * 7);
                let y = grid_top + row as f32 * metrics.cell_h + offset.1;
                if self.week_numbers {
                    let number = self.locale.week_number(week_first, week_start);
                    out.push(
                        absolute(Rect {
                            x: slot_x + offset.0,
                            y,
                            width: wn,
                            height: metrics.cell_h,
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .zx_text(TextRole::Caption, size)
                        .text_color(muted)
                        .opacity(0.6 * opacity)
                        .child(number.to_string())
                        .into_any_element(),
                    );
                }
                for column in 0..7 {
                    let date = week_first.add_days(column as i64);
                    let outside = !date.same_month(grid.month);
                    if outside && !show_outside {
                        continue;
                    }
                    let booked = availability.booked.matches(date);
                    let unavailable = availability.is_unavailable(date);
                    let selected = is_selected(date);
                    let is_candidate = candidate == Some(date) && !outside;
                    let detail = self
                        .day_detail
                        .as_ref()
                        .filter(|_| !outside)
                        .and_then(|detail| detail(date));
                    let is_today = date == today;
                    let ink = if selected || is_candidate {
                        background
                    } else if unavailable {
                        color_alpha(palette.muted_foreground, 0.5)
                    } else if outside {
                        color_alpha(palette.muted_foreground, 0.6)
                    } else {
                        foreground
                    };
                    let ink = if ghost_panel {
                        ink
                    } else {
                        ease(
                            ElementId::NamedInteger(
                                "zx-calendar-ink".into(),
                                entity << 32 | (slot as u64) << 24 | key_of(date) as u64,
                            ),
                            ink,
                            Tier::Fast,
                            window,
                            cx,
                        )
                    };
                    let detail_color = match detail.as_ref().map(|d| d.tone) {
                        _ if selected || is_candidate || unavailable => ink,
                        Some(DayTone::Success) => color(palette.success),
                        Some(DayTone::Destructive) => color(palette.destructive),
                        _ => muted,
                    };
                    let rect = metrics.cell(slot, column, row);
                    let face = absolute(Rect {
                        x: rect.x + offset.0,
                        y: rect.y + offset.1,
                        ..rect
                    })
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .rounded(px(day_radius))
                    .opacity(opacity)
                    .zx_text(TextRole::Body, size)
                    .zx_weight(if is_today {
                        Weight::Semibold
                    } else {
                        Weight::Normal
                    })
                    .text_color(ink)
                    .when(selected, |d| d.bg(foreground))
                    .child(
                        div()
                            .when(booked, |d| d.line_through())
                            .child(date.day().to_string()),
                    )
                    .children(detail.as_ref().map(|detail| {
                        div()
                            .zx_text(TextRole::Caption, size)
                            .zx_weight(Weight::Normal)
                            .text_color(detail_color)
                            .whitespace_nowrap()
                            .child(detail.text.clone())
                    }))
                    .when(is_today && detail.is_none(), |d| {
                        d.child(
                            div()
                                .absolute()
                                .bottom(px(metrics.cell_h * 0.14))
                                .left(px(metrics.cell_w / 2.0 - 2.0))
                                .size(px(4.0))
                                .rounded_full()
                                .bg(ink),
                        )
                    });
                    if ghost_panel {
                        out.push(face.into_any_element());
                        continue;
                    }
                    let mut name = self.locale.full_date_name(date);
                    if is_today {
                        name.insert_str(0, "Today, ");
                    }
                    if selected || (!picking && span.is_some_and(|(a, b)| date > a && date < b)) {
                        name.push_str(", selected");
                    }
                    if booked {
                        name.push_str(", booked");
                    }
                    if let Some(detail) = &detail {
                        name.push_str(", ");
                        name.push_str(&detail.text);
                    }
                    let hoverable = !outside && !unavailable;
                    let mut face = face
                        .id(ElementId::NamedInteger(
                            "zx-calendar-day".into(),
                            (slot as u64) << 32 | key_of(date) as u64,
                        ))
                        .debug_selector(|| format!("zx-calendar-day-{date}"))
                        .role(Role::Button)
                        .aria_label(SharedString::from(name))
                        .block_mouse_except_scroll()
                        .on_hover({
                            let state = state.clone();
                            move |&over, _, cx| {
                                state.update(cx, |state, cx| {
                                    if over {
                                        state.hovered = hoverable.then_some(date);
                                    } else if state.hovered == Some(date) {
                                        state.hovered = None;
                                    }
                                    cx.notify();
                                })
                            }
                        })
                        .on_mouse_move({
                            let state = state.clone();
                            move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    let next = hoverable.then_some(date);
                                    if state.keyboard || state.hovered != next {
                                        state.keyboard = false;
                                        state.hovered = next;
                                        cx.notify();
                                    }
                                })
                            }
                        });
                    if unavailable {
                        face = face.on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.prevent_default()
                        });
                    } else {
                        let pick = pick.clone();
                        face = face
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, {
                                let state = state.clone();
                                move |_, _, cx| {
                                    state.update(cx, |state, cx| {
                                        state.keyboard = false;
                                        state.pressed = Some(date);
                                        if !outside {
                                            state.focus = Some(date);
                                        }
                                        cx.notify();
                                    })
                                }
                            })
                            .on_click(move |_, window, cx| pick(date, window, cx));
                    }
                    out.push(face.into_any_element());
                }
            }
            out
        };

        // 当前月与退场月各自的偏移、透明度。
        let mut panels: Vec<(Grid, usize, (f32, f32), f32, bool)> = Vec::with_capacity(4);
        let axis = |v: f32| {
            if metrics.vertical {
                (0.0, v)
            } else {
                (v, 0.0)
            }
        };
        let fade = !two || cx.reduce_motion();
        let (enter_offset, enter_opacity) = match slide {
            Some((_, sign, carried, distance, progress, _)) => {
                let distance = if cx.reduce_motion() { 0.0 } else { distance };
                (
                    (carried + sign * distance) * (1.0 - progress),
                    if fade { progress } else { 1.0 },
                )
            }
            None => (0.0, 1.0),
        };
        if let Some((from, sign, carried, distance, progress, _)) = slide {
            let distance = if cx.reduce_motion() { 0.0 } else { distance };
            let offset = carried + (-sign * distance - carried) * progress;
            for slot in 0..count {
                let month = from.add_months(slot as i32);
                // 仍在屏幕上的月份只保留进场的那一份。
                if two && !cx.reduce_motion() && grids.iter().any(|g| g.month == month) {
                    continue;
                }
                let opacity = if fade { 1.0 - progress } else { 1.0 };
                panels.push((grid_of(month), slot, axis(offset), opacity, true));
            }
        }
        for (slot, grid) in grids.iter().enumerate() {
            panels.push((*grid, slot, axis(enter_offset), enter_opacity, false));
        }

        let mut bands: Vec<AnyElement> = Vec::new();
        for &(grid, slot, offset, opacity, ghost_panel) in &panels {
            let last = grid.first.add_days(grid.rows as i64 * 7 - 1);
            let visible = |date: Date| {
                (show_outside || date.same_month(grid.month)) && date >= grid.first && date <= last
            };
            for row in 0..grid.rows {
                for column in 0..7 {
                    let date = grid.first.add_days((row * 7 + column) as i64);
                    if !visible(date) {
                        continue;
                    }
                    let base = metrics.cell(slot, column, row);
                    let rect = Rect {
                        x: base.x + offset.0,
                        y: base.y + offset.1,
                        ..base
                    };
                    if let (Some((old, fading)), false) = (ghost, ghost_panel)
                        && let Some(to) = old.to
                        && date >= old.from
                        && date <= to
                    {
                        if old.from != to
                            && let Some(slice) =
                                band(date, column, rect, (old.from, to), visible, hover_bg)
                        {
                            bands.push(slice.opacity(fading * opacity).into_any_element());
                        }
                        if date == old.from || date == to {
                            bands.push(
                                absolute(rect)
                                    .rounded(px(day_radius))
                                    .bg(foreground)
                                    .opacity(fading * opacity)
                                    .into_any_element(),
                            );
                        }
                    }
                    if !ghost_panel
                        && let Some(span) = span
                        && let Some(slice) = band(date, column, rect, span, visible, hover_bg)
                    {
                        bands.push(slice.opacity(opacity).into_any_element());
                    }
                }
            }
        }

        // 高亮:按住空格子时换按下色并向内收 1px。
        let pressed = read_pressed(&state, cx).is_some_and(|date| active == Some(date));
        let press = ease(
            ElementId::NamedInteger("zx-calendar-press".into(), entity),
            if pressed { 1.0 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let ring_on = ease(
            ElementId::NamedInteger("zx-calendar-inner".into(), entity),
            if solid { 1.0 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let highlight_layer = highlight.map(|(rect, opacity)| {
            let fill = if candidate.is_some() {
                foreground
            } else if pressed {
                color(palette.active)
            } else {
                hover_bg
            };
            absolute(inset(rect, press))
                .debug_selector(|| "zx-calendar-highlight".into())
                .rounded(px(day_radius))
                .bg(fill)
                .opacity(opacity)
        });
        let inner_layer = highlight
            .filter(|_| ring_on > 0.0)
            .map(|(rect, opacity)| {
                absolute(inset(rect, 1.0))
                    .rounded(px((day_radius - 1.0).max(0.0)))
                    .border_1()
                    .border_color(background)
                    .opacity(opacity * ring_on * (0.4 + 0.6 * press))
            });
        let ring_layer = ring.map(|(rect, opacity)| {
            absolute(rect)
                .debug_selector(|| "zx-calendar-focus-ring".into())
                .rounded(px(ring_radius))
                .border_1()
                .border_color(color(palette.focus_ring))
                .opacity(opacity)
        });

        let mut days: Vec<AnyElement> = Vec::new();
        for (grid, slot, offset, opacity, ghost_panel) in panels {
            days.extend(month_panel(grid, slot, offset, opacity, ghost_panel, window, cx));
        }

        let sticky = metrics.vertical.then(|| {
            let travel = (height - metrics.caption - CAPTION_GAP - metrics.weekdays * 2.0).max(0.0);
            let row = weekdays_row(&metrics, week_start, self.locale, size, muted, false)
                .relative()
                .bg(surface);
            div()
                .absolute()
                .left_0()
                .top(px(metrics.caption + CAPTION_GAP))
                .child(Sticky {
                    child: row.into_any_element(),
                    travel,
                })
        });

        let width = state.read(cx).width.clone();
        let measure = self.fill.then(|| {
            canvas(
                move |bounds: Bounds<Pixels>, window, _| {
                    let next = f32::from(bounds.size.width);
                    if width.replace(next) != next {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(0.))
        });

        let title = grids
            .iter()
            .map(|g| self.locale.month_title(g.month))
            .collect::<Vec<_>>()
            .join(", ");
        let months_box = div()
            .id("zx-calendar-grid")
            .debug_selector(|| "zx-calendar-grid".into())
            .track_focus(&grid_focus)
            .role(Role::Grid)
            .aria_label(SharedString::from(title))
            .relative()
            .h(px(height))
            .map(|d| {
                if self.fill {
                    d.w_full()
                } else {
                    d.w(px(metrics.width()))
                }
            })
            .on_key_down({
                let state = state.clone();
                let pick = pick.clone();
                let page = page.clone();
                let options = MoveDateOptions {
                    availability: self.rules.availability.clone(),
                    week_starts_on: week_start,
                    shift: false,
                    rtl: false,
                    start_month: self.start_month,
                    end_month: self.end_month,
                };
                let clamp_start = self.start_month;
                let clamp_end = self.end_month;
                let months = self.months;
                let shown_months: Vec<Date> = grids.iter().map(|g| g.month).collect();
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let stroke = &event.keystroke;
                    let modifiers = stroke.modifiers;
                    if modifiers.alt || modifiers.platform || modifiers.control {
                        return;
                    }
                    let Some(date) = tab_date else { return };
                    match stroke.key.as_str() {
                        "enter" | "space" => {
                            cx.stop_propagation();
                            window.prevent_default();
                            state.update(cx, |state, _| state.keyboard = true);
                            pick(date, window, cx);
                        }
                        key => {
                            let options = MoveDateOptions {
                                shift: modifiers.shift,
                                ..options.clone()
                            };
                            let Some(target) = move_date(date, key, &options) else {
                                return;
                            };
                            cx.stop_propagation();
                            window.prevent_default();
                            state.update(cx, |state, cx| {
                                state.keyboard = true;
                                state.focus = Some(target);
                                cx.notify();
                            });
                            if !shown_months.iter().any(|m| m.same_month(target)) {
                                let mut next = target.start_of_month();
                                if let Some(end) = clamp_end {
                                    next = next.min(
                                        end.start_of_month().add_months(1 - i32::from(months)),
                                    );
                                }
                                if let Some(start) = clamp_start {
                                    next = next.max(start.start_of_month());
                                }
                                page(next, window, cx);
                            }
                        }
                    }
                }
            })
            .children(measure)
            .children(bands)
            .children(highlight_layer)
            .children(days)
            .children(sticky)
            .children(inner_layer)
            .children(ring_layer);

        let nav = (!self.hide_navigation).then(|| {
            let previous_disabled = self
                .start_month
                .is_some_and(|start| first <= start.start_of_month());
            let next_disabled = self.end_month.is_some_and(|end| {
                first.add_months(i32::from(self.months) - 1) >= end.start_of_month()
            });
            let button = cell_w.min(cell);
            let slack = (cell_w - button).max(0.0) / 2.0;
            let spread = metrics.two && !metrics.vertical;
            let left = if spread { PAD + wn } else { PAD };
            let months_width = if self.fill {
                let measured = state.read(cx).width.get();
                if measured > 0.0 { measured } else { metrics.width() }
            } else {
                metrics.width()
            };
            let nav_width = months_width - (left - PAD);
            let x_of = |index: usize| {
                if spread {
                    if index == 0 {
                        slack
                    } else {
                        nav_width - cell_w + slack
                    }
                } else {
                    nav_width - cell_w * (2 - index) as f32 + slack
                }
            };
            let hovered = state.read(cx).nav_hovered;
            let (lit, moving) = state.update(cx, |state, cx| {
                state.nav.follow(
                    hovered.map(|index| {
                        (
                            index,
                            Rect {
                                x: x_of(index),
                                y: 0.0,
                                width: button,
                                height: cell,
                            },
                            true,
                        )
                    }),
                    false,
                    cx,
                )
            });
            if moving {
                window.request_animation_frame();
            }
            let mut group = TooltipGroup::new(ElementId::NamedInteger(
                "zx-calendar-tips".into(),
                entity,
            ))
            .absolute()
            .top(px(PAD))
            .left(px(left))
            .w(px(nav_width))
            .h(px(cell))
            .children(lit.map(|(rect, opacity)| {
                absolute(rect)
                    .rounded(px(radii.item))
                    .bg(hover_bg)
                    .opacity(opacity)
            }));
            for index in 0..2usize {
                let (label, tip, icon, disabled, delta) = if index == 0 {
                    (
                        "Go to the Previous Month",
                        "Previous month",
                        if metrics.vertical {
                            Glyph::ChevronUp
                        } else {
                            Glyph::ChevronLeft
                        },
                        previous_disabled,
                        -1,
                    )
                } else {
                    (
                        "Go to the Next Month",
                        "Next month",
                        if metrics.vertical {
                            Glyph::ChevronDown
                        } else {
                            Glyph::ChevronRight
                        },
                        next_disabled,
                        1,
                    )
                };
                let page = page.clone();
                let target = self.clamp_month(first.add_months(delta));
                let over = hovered == Some(index) && !disabled;
                let control = Button::new(ElementId::NamedInteger(
                    "zx-calendar-nav".into(),
                    index as u64,
                ))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconCompact)
                .label(label)
                .disabled(disabled)
                .lit(over)
                .w(px(button))
                .h(px(cell))
                .rounded(px(radii.item))
                .child(glyph(icon).size(px(14.)))
                .on_click(move |_, window, cx| page(target, window, cx));
                let state = state.clone();
                group = group.child(
                    div()
                        .id(ElementId::NamedInteger("zx-calendar-nav-hover".into(), index as u64))
                        .debug_selector(|| {
                            format!(
                                "zx-calendar-{}",
                                if index == 0 { "previous" } else { "next" }
                            )
                        })
                        .absolute()
                        .left(px(x_of(index)))
                        .top_0()
                        .occlude()
                        .on_hover(move |&over, window, cx| {
                            let next = (over && !window.last_input_was_touch()).then_some(index);
                            state.update(cx, |state, cx| {
                                if next.is_some() || state.nav_hovered == Some(index) {
                                    state.nav_hovered = next;
                                    cx.notify();
                                }
                            })
                        })
                        .child(Tooltip::new(label).content(tip).child(control)),
                );
            }
            group
        });

        let release = state.clone();
        let restore = {
            let state = state.clone();
            let handler = self
                .on_restore
                .clone()
                .or_else(|| self.on_value_change.clone());
            let controlled = self.value.is_some();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if event.keystroke.key != "escape" || !state.read(cx).picking {
                    return;
                }
                cx.stop_propagation();
                window.prevent_default();
                let previous = state.update(cx, |state, cx| {
                    state.picking = false;
                    state.restoring = true;
                    if !controlled {
                        state.value = state.previous;
                    }
                    cx.notify();
                    state.previous
                });
                if let Some(handler) = &handler {
                    handler(previous, window, cx);
                }
            }
        };

        div()
            .id(self.id)
            .debug_selector(|| "zx-calendar".into())
            .relative()
            .p(px(PAD))
            .map(|d| {
                if self.fill {
                    d.w_full()
                } else {
                    d.flex_shrink_0().w(px(metrics.width() + PAD * 2.0))
                }
            })
            .when(sliding, |d| d.overflow_hidden())
            .text_color(foreground)
            .on_key_down(restore)
            .capture_any_mouse_up(move |_, _, cx| {
                release.update(cx, |state, cx| {
                    if state.pressed.take().is_some() {
                        cx.notify();
                    }
                })
            })
            .child(months_box)
            .children(nav)
    }
}

fn read_pressed(state: &Entity<CalendarState>, cx: &App) -> Option<Date> {
    state.read(cx).pressed
}

/// 星期缩写行;调用处给定位置。
fn weekdays_row(
    metrics: &Metrics,
    week_start: u8,
    locale: DateLocale,
    size: ZxSize,
    ink: Hsla,
    ghost: bool,
) -> Div {
    div()
        .absolute()
        .w(px(metrics.month_w))
        .h(px(metrics.weekdays))
        .flex()
        .items_center()
        .zx_text(TextRole::Caption, size)
        .text_color(ink)
        .when(metrics.wn > 0.0, |d| d.child(div().w(px(metrics.wn))))
        .children((0..7u8).map(|i| {
            let day = (week_start + i) % 7;
            let name = locale.weekday_header(day);
            let cell = div().w(px(metrics.cell_w)).flex().justify_center().child(name);
            if ghost {
                cell.into_any_element()
            } else {
                cell.id(("zx-calendar-weekday", usize::from(day)))
                    .role(Role::ColumnHeader)
                    .aria_label(locale.weekday_long(day))
                    .into_any_element()
            }
        }))
}
