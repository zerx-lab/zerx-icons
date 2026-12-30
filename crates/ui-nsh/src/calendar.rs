//! 日历。手感记录见 `components/calendar/craft.md`。
//!
//! 单元格的位置按格宽、行高算出来,不逐格测量:悬停高亮、内描边和焦点环是整个日历
//! 共用的三块,画在月份下面(高亮)和上面(描边、焦点环)。

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use nsh_core::element::{Callback, CallbackRet, layout_rtl};
use nsh_core::prelude::*;
use nsh_core::{LineHeight, LiveRegion, TransformKind};

use crate::date::{
    self, Availability, Day, Matcher, Moving, PickRules, Range, full_date_name,
    locale_week_number, month_title, month_weeks, move_date, pick_range, pick_single,
    week_start_of, weekday_name,
};
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph_with};
use crate::primitives::{
    Follower, Rect, Tier, color_transition, fade, group, highlight, travel,
};
use crate::theme::{
    Size, color, current_size, palette, radii, radius, reduced_motion, scope_size,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, type_role, typed};

mod types;
pub use types::{
    CalendarMode, CalendarOrientation, CalendarValue, DateMatcher, DateMatchers, DateRange,
    DayDetail, DayDetailValue, DayDetails, DayTone,
};
pub(crate) use types::Selection;

#[cfg(test)]
mod tests;

/// 月份之间的横向、纵向间距,以及整块的内边距。
const GAP_X: f32 = 24.0;
const GAP_Y: f32 = 16.0;
const PADDING: f32 = 8.0;
/// 标题行下面的间距。
const CAPTION_GAP: f32 = 4.0;

/// 外层选择器和日历之间的约定。
#[derive(Clone, Default)]
pub(crate) struct CalendarSlot {
    /// 日历正在因为 `Esc` 放弃拾取而报回原值。
    pub restoring: Rc<Cell<bool>>,
    /// 放弃拾取;返回是否真的在拾取。
    pub cancel: Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>,
    /// 打开时是否由键盘触发,决定自动聚焦后画不画焦点环。
    pub keyboard: bool,
}

/// The props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Pick one day or a range.
    #[prop(default)]
    pub mode: Prop<CalendarMode>,
    /// Controlled selection.
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// Initial selection when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<CalendarValue>,
    /// Clicking the selected day does not clear it.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Fewest nights of a range.
    pub min: Prop<Option<u32>>,
    /// Most nights of a range.
    pub max: Prop<Option<u32>>,
    /// Taken days, struck through.
    #[prop(default)]
    pub booked: Prop<DateMatchers>,
    /// When set, only these days can be picked.
    pub available: Prop<Option<DateMatchers>>,
    /// Days that cannot be picked.
    #[prop(default)]
    pub disabled: Prop<DateMatchers>,
    /// Second line under each day.
    #[prop(default)]
    pub day_detail: Prop<DayDetails>,
    /// 1 or 2 months.
    #[prop(default = 1)]
    pub number_of_months: Prop<u32>,
    /// How two months are laid out.
    #[prop(default)]
    pub orientation: Prop<CalendarOrientation>,
    /// Day cell size in px: 36, or 32 when compact.
    pub cell_size: Prop<Option<f32>>,
    /// Stretches to the parent's width.
    #[prop(default)]
    pub fill: Prop<bool>,
    /// Shows a column of week numbers; weeks then start on Monday.
    #[prop(default)]
    pub show_week_number: Prop<bool>,
    /// Days of neighbouring months; off with two months.
    pub show_outside_days: Prop<Option<bool>>,
    /// 0 is Sunday. Defaults to the locale's.
    pub week_starts_on: Prop<Option<u32>>,
    /// English and Chinese names are built in.
    #[prop(default = SharedString::from("en-US"))]
    pub locale: Prop<SharedString>,
    /// Overrides today (`YYYY-MM-DD`).
    pub today: Prop<Option<SharedString>>,
    /// Controlled first shown month (any date in it).
    pub month: Prop<Option<SharedString>>,
    /// Initial month when uncontrolled.
    pub default_month: Prop<Option<SharedString>>,
    /// Months before this cannot be reached.
    pub start_month: Prop<Option<SharedString>>,
    /// Months after this cannot be reached.
    pub end_month: Prop<Option<SharedString>>,
    /// Focuses the current day when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Leaves the previous and next buttons out.
    #[prop(default)]
    pub hide_navigation: Prop<bool>,
    /// Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// The selection changed; a range with no `to` is half picked.
    #[args(value)]
    ValueChange(CalendarValue),
    /// The first shown month changed.
    #[args(value)]
    MonthChange(SharedString),
}

/// 规则比较按指针:重建一次就算变了。
#[derive(Clone, Default)]
struct Rules(Rc<Availability>);

impl PartialEq for Rules {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// JS 函数按日期给出的回答。
type Answers<R> = Signal<HashMap<Day, R>>;

/// 把 JS 函数的回答按日期记下来:只问没问过的、正在显示的日子。
fn ask<R>(f: Callback<SharedString, R>, days: Memo<Rc<Vec<Day>>>) -> Answers<R>
where
    R: CallbackRet + Clone + PartialEq + 'static,
{
    let answers: Answers<R> = signal(HashMap::new());
    let asked = stored(HashSet::<Day>::new());
    let owner = Owner::current();
    effect(move || {
        let fresh: Vec<Day> = days.with(|days| {
            asked.with(|asked| {
                days.iter()
                    .copied()
                    .filter(|day| asked.insert(*day))
                    .collect()
            })
        });
        if fresh.is_empty() {
            return;
        }
        let pending: Vec<_> = fresh
            .iter()
            .map(|day| f.call_async(day.iso().into()))
            .collect();
        owner.run(|| {
            spawn(async move {
                let mut all = Vec::with_capacity(fresh.len());
                for (day, answer) in fresh.into_iter().zip(pending) {
                    if let Ok(value) = answer.await {
                        all.push((day, value));
                    }
                }
                if answers.try_get().is_some() {
                    answers.update(|answers| answers.extend(all));
                }
            });
        });
    });
    answers
}

fn matchers(list: &DateMatchers, days: Memo<Rc<Vec<Day>>>) -> Vec<Matcher> {
    let text = |date: &SharedString| Day::parse(date);
    list.0
        .iter()
        .filter_map(|matcher| match matcher {
            DateMatcher::Date(date) => text(date).map(Matcher::On),
            DateMatcher::Range { from, to } => {
                Some(Matcher::Between(text(from)?, text(to)?))
            }
            DateMatcher::Outside { before, after } => Some(Matcher::Outside {
                before: before.as_ref().and_then(text),
                after: after.as_ref().and_then(text),
            }),
            DateMatcher::DayOfWeek(all) => Some(Matcher::Weekdays(all.clone())),
            DateMatcher::Js(f) => {
                let answers = ask(f.clone(), days);
                Some(Matcher::Custom(Rc::new(move |day| {
                    answers.with(|all| all.get(&day).copied().unwrap_or(false))
                })))
            }
            DateMatcher::Rust(f) => {
                let f = f.clone();
                Some(Matcher::Custom(Rc::new(move |day: Day| f(&day.iso()))))
            }
        })
        .collect()
}

/// 一个月在月份容器里的位置和宽度。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Panel {
    x: f32,
    y: f32,
    width: f32,
}

/// 一格的尺寸。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Metrics {
    /// 格宽、格高。
    width: f32,
    height: f32,
    /// 星期行高。
    head: f32,
    /// 周数列宽,没有时为 0。
    weeks: f32,
}

#[derive(Clone, Copy)]
struct Cal {
    mode: Prop<CalendarMode>,
    required: Prop<bool>,
    min: Prop<Option<u32>>,
    max: Prop<Option<u32>>,
    locale: Prop<SharedString>,
    fill: Prop<bool>,
    week_numbers: Prop<bool>,
    cell_size: Prop<Option<f32>>,
    orientation: Prop<CalendarOrientation>,
    start_month: Prop<Option<SharedString>>,
    end_month: Prop<Option<SharedString>>,
    today: Memo<Day>,
    week_start: Memo<u8>,
    count: Memo<u32>,
    outside: Memo<bool>,
    value: Memo<Option<Selection>>,
    own: Signal<Option<Selection>>,
    controlled: Memo<bool>,
    month: Memo<Day>,
    own_month: Signal<Day>,
    month_controlled: Memo<bool>,
    rules: Memo<Rules>,
    booked: Memo<Rules>,
    picking: Signal<bool>,
    hovered: Signal<Option<Day>>,
    focused: Signal<Option<Day>>,
    /// 键盘移到过的日期,决定 Tab 停靠点。
    stop: Signal<Option<Day>>,
    keyboard: Signal<bool>,
    pressed: Signal<Option<Day>>,
    panels: Signal<[Panel; 2]>,
    nodes: Stored<HashMap<Day, ElementRef>>,
    /// 节点建出来后要聚焦的日期。
    pending: Stored<Option<Day>>,
    previous: Stored<Option<Selection>>,
}

impl Cal {
    fn range_mode(self) -> bool {
        self.mode.get() == CalendarMode::Range
    }

    fn metrics(self) -> Metrics {
        let cell = self.cell();
        let weeks = if self.week_numbers.get() {
            cell * 0.75
        } else {
            0.0
        };
        let head = (cell * 0.8).floor();
        if !self.fill.get() {
            return Metrics {
                width: cell,
                height: cell,
                head,
                weeks,
            };
        }
        let panel = self.panels.with(|panels| panels[0].width);
        let width = if panel > 0.0 {
            (panel - weeks) / 7.0
        } else {
            cell
        };
        Metrics {
            width,
            height: width.min(cell),
            head,
            weeks,
        }
    }

    /// 两个月是否上下排列。
    fn stacked(self) -> bool {
        self.count.get() == 2
            && match self.orientation.get() {
                CalendarOrientation::Vertical => true,
                CalendarOrientation::Horizontal => false,
                CalendarOrientation::Auto => self
                    .panels
                    .with(|panels| panels[1].width > 0.0 && panels[1].y > panels[0].y + 1.0),
            }
    }

    fn month_at(self, slot: u32) -> Day {
        self.month.get().add_months(slot as i32)
    }

    /// 在哪个月里;不在显示的月份里是 `None`。
    fn slot_of(self, day: Day) -> Option<u32> {
        (0..self.count.get()).find(|&slot| self.month_at(slot).same_month(day))
    }

    fn unavailable(self, day: Day) -> bool {
        self.rules.with(|rules| rules.0.unavailable(day))
    }

    fn selectable(self, day: Day) -> bool {
        self.slot_of(day).is_some() && !self.unavailable(day)
    }

    /// 首周第一天:用来算行列。
    fn grid_start(self, month: Day) -> Day {
        month.start_of_month().start_of_week(self.week_start.get())
    }

    /// `day` 在月份容器里的矩形。
    fn rect(self, day: Day) -> Option<Rect> {
        let slot = self.slot_of(day)?;
        let panel = self.panels.with(|panels| panels[slot as usize]);
        if panel.width <= 0.0 {
            return None;
        }
        let m = self.metrics();
        let index = day.0 - self.grid_start(self.month_at(slot)).0;
        let (row, column) = (index / 7, index % 7);
        Some(Rect {
            x: panel.x + self.column_x(column, m),
            y: panel.y + self.body_top(slot, m) + row as f32 * m.height,
            width: m.width,
            height: m.height,
        })
    }

    /// 第 `column` 列相对月份左边的位置。
    fn column_x(self, column: i32, m: Metrics) -> f32 {
        if layout_rtl() {
            (6 - column) as f32 * m.width
        } else {
            m.weeks + column as f32 * m.width
        }
    }

    /// 上下排列时只有第一个月带星期行。
    fn has_weekdays(self, slot: u32) -> bool {
        slot == 0 || !self.stacked()
    }

    /// 不拉伸时的格边长,也是标题行和翻页按钮的高度。
    fn cell(self) -> f32 {
        self.cell_size.get().unwrap_or(match current_size() {
            Size::Default => 36.0,
            Size::Compact => 32.0,
        })
    }

    fn body_top(self, slot: u32, m: Metrics) -> f32 {
        self.cell() + CAPTION_GAP + if self.has_weekdays(slot) { m.head } else { 0.0 }
    }

    /// 指针下的日期(只算本月可选的)。
    fn hit(self, x: f32, y: f32) -> Option<Day> {
        let m = self.metrics();
        (0..self.count.get()).find_map(|slot| {
            let panel = self.panels.with(|panels| panels[slot as usize]);
            let (left, top) = (
                panel.x + if layout_rtl() { 0.0 } else { m.weeks },
                panel.y + self.body_top(slot, m),
            );
            if x < left || y < top || x >= left + 7.0 * m.width {
                return None;
            }
            let visual = ((x - left) / m.width).floor() as i32;
            let column = if layout_rtl() { 6 - visual } else { visual };
            let row = ((y - top) / m.height).floor() as i32;
            let month = self.month_at(slot);
            let day = self.grid_start(month).add_days(row * 7 + column);
            (day.same_month(month) && !self.unavailable(day)).then_some(day)
        })
    }

    /// 首个显示月:夹在 `startMonth`/`endMonth` 内。
    fn clamp_month(self, month: Day) -> Day {
        let parse = |prop: Prop<Option<SharedString>>| {
            prop.get_untracked()
                .as_deref()
                .and_then(Day::parse)
                .map(Day::start_of_month)
        };
        let mut result = month.start_of_month();
        if let Some(end) = parse(self.end_month) {
            let last = end.add_months(1 - self.count.get_untracked() as i32);
            result = result.min(last);
        }
        if let Some(start) = parse(self.start_month) {
            result = result.max(start);
        }
        result
    }

    /// 拾取中的起点。
    fn start(self) -> Option<Day> {
        self.picking
            .get()
            .then(|| self.value.get().map(|value| value.range().from))
            .flatten()
    }

    fn picking_rules(self) -> PickRules {
        PickRules {
            required: self.required.get(),
            min: self.min.get().unwrap_or(0) as i32,
            max: self.max.get().unwrap_or(0) as i32,
        }
    }
}

/// The month grid for picking a day or a range.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let slot = use_context::<CalendarSlot>();
    if slot.is_some() {
        provide_context(CalendarSlot::default());
    }
    let slot = slot.unwrap_or_default();
    let _ = scope_size(move || props.size.get());

    let today = computed(move || {
        props
            .today
            .get()
            .as_deref()
            .and_then(Day::parse)
            .unwrap_or_else(date::today)
    });
    let count = computed(move || props.number_of_months.get().clamp(1, 2));
    let initial_value = match props.value.get_untracked() {
        CalendarValue::Uncontrolled => props.default_value.get_untracked(),
        value => value,
    }
    .selection();
    let own = signal(initial_value);
    let controlled = computed(move || props.value.get() != CalendarValue::Uncontrolled);
    let value = computed(move || match props.value.get() {
        CalendarValue::Uncontrolled => own.get(),
        value => value.selection(),
    });
    let initial_month = props
        .month
        .get_untracked()
        .or_else(|| props.default_month.get_untracked())
        .as_deref()
        .and_then(Day::parse)
        .unwrap_or_else(|| today.get_untracked());
    let own_month = signal(initial_month.start_of_month());
    let month_controlled = computed(move || props.month.get().is_some());
    let week_start = computed(move || {
        props.week_starts_on.get().map_or_else(
            || {
                if props.show_week_number.get() {
                    1
                } else {
                    week_start_of(&props.locale.get())
                }
            },
            |day| (day % 7) as u8,
        )
    });

    // 第一个显示月要先夹进范围里,问 JS 匹配器的日期列表跟着它走。
    let month_of = move || {
        let chosen = props
            .month
            .get()
            .as_deref()
            .and_then(Day::parse)
            .unwrap_or_else(|| own_month.get());
        let parse = |date: Option<SharedString>| {
            date.as_deref().and_then(Day::parse).map(Day::start_of_month)
        };
        let mut result = chosen.start_of_month();
        if let Some(end) = parse(props.end_month.get()) {
            result = result.min(end.add_months(1 - count.get() as i32));
        }
        if let Some(start) = parse(props.start_month.get()) {
            result = result.max(start);
        }
        result
    };
    let month = computed(month_of);
    let shown = computed(move || {
        let first = month.get();
        let start = week_start.get();
        Rc::new(
            (0..count.get())
                .flat_map(|slot| month_weeks(first.add_months(slot as i32), start))
                .flatten()
                .collect::<Vec<_>>(),
        )
    });

    // 规则里的 JS 函数按正在显示的日期提问,属性变了整组重建。
    let availability = computed(move || {
        let disabled = matchers(&props.disabled.get(), shown);
        let booked = matchers(&props.booked.get(), shown);
        let available = props.available.get().map(|list| matchers(&list, shown));
        Rules(Rc::new(Availability {
            disabled,
            booked,
            available,
        }))
    });
    let booked = computed(move || {
        Rules(Rc::new(Availability {
            disabled: matchers(&props.booked.get(), shown),
            ..Availability::default()
        }))
    });
    let details = computed(move || {
        let source = props.day_detail.get();
        match source {
            DayDetails::None => DetailSource::None,
            DayDetails::Rust(f) => DetailSource::Rust(f),
            DayDetails::Js(f) => DetailSource::Js(ask(f, shown)),
        }
    });

    let cal = Cal {
        mode: props.mode,
        required: props.required,
        min: props.min,
        max: props.max,
        locale: props.locale,
        fill: props.fill,
        week_numbers: props.show_week_number,
        cell_size: props.cell_size,
        orientation: props.orientation,
        start_month: props.start_month,
        end_month: props.end_month,
        today,
        week_start,
        count,
        outside: computed(move || {
            count.get() == 1 && props.show_outside_days.get().unwrap_or(true)
        }),
        value,
        own,
        controlled,
        month,
        own_month,
        month_controlled,
        rules: availability,
        booked,
        picking: signal(
            props.mode.get_untracked() == CalendarMode::Range
                && initial_value.is_some_and(|value| value.range().to.is_none()),
        ),
        hovered: signal(None),
        focused: signal(None),
        stop: signal(None),
        keyboard: signal(true),
        pressed: signal(None),
        panels: signal([Panel::default(); 2]),
        nodes: stored(HashMap::new()),
        pending: stored(None),
        previous: stored(initial_value),
    };

    // 值变了:只有起点就是在拾取中,完整范围或清空退出拾取;旧的完整范围淡出。
    let ghost = signal(None::<(Day, Day)>);
    let ghost_opacity = Rc::new(animated_value(0.0));
    {
        let ghost_opacity = ghost_opacity.clone();
        let last = stored(initial_value);
        let restoring = slot.restoring.clone();
        effect(move || {
            let next = cal.value.get();
            untracked(|| {
                let before = last.replace(next);
                if before == next {
                    return;
                }
                if let Some(Selection::Span(Range { from, to: Some(to) })) = before
                    && !restoring.get()
                    && from != to
                {
                    ghost.set(Some((from, to)));
                    ghost_opacity.set(1.0);
                    let end = fade(&ghost_opacity, 0.0, Tier::Moderate);
                    spawn(async move {
                        if end.await {
                            ghost.set(None);
                        }
                    });
                }
                let picking = cal.mode.get() == CalendarMode::Range
                    && next.is_some_and(|value| value.range().to.is_none());
                if cal.picking.get() != picking {
                    cal.picking.set(picking);
                }
            });
        });
    }

    let emit_value = Rc::new(move |next: Option<Selection>| {
        if !cal.controlled.get_untracked() {
            cal.own.set(next);
        }
        cx.emit(CalendarEvent::ValueChange(Selection::value(next)));
    });
    let go_month: Rc<dyn Fn(Day)> = Rc::new(move |next: Day| {
        let next = cal.clamp_month(next);
        if next == cal.month.get_untracked() {
            return;
        }
        if !cal.month_controlled.get_untracked() {
            cal.own_month.set(next);
        }
        cx.emit(CalendarEvent::MonthChange(next.iso().into()));
    });
    let pick: Rc<dyn Fn(Day)> = {
        let emit = emit_value.clone();
        Rc::new(move |day: Day| {
            untracked(|| {
                if cal.unavailable(day) {
                    return;
                }
                let value = cal.value.get();
                if !cal.range_mode() {
                    let next = pick_single(
                        value.and_then(Selection::one),
                        day,
                        cal.required.get(),
                    );
                    emit(next.map(Selection::One));
                    return;
                }
                let picking = cal.picking.get();
                let (next, now) = cal.rules.with(|rules| {
                    pick_range(
                        value.map(Selection::range),
                        picking,
                        day,
                        cal.picking_rules(),
                        &rules.0,
                    )
                });
                if now && !picking {
                    cal.previous.replace(value);
                }
                cal.picking.set(now);
                emit(next.map(Selection::Span));
            });
        })
    };
    let cancel: Rc<dyn Fn() -> bool> = {
        let emit = emit_value.clone();
        let restoring = slot.restoring.clone();
        Rc::new(move || {
            if !cal.picking.get_untracked() {
                return false;
            }
            restoring.set(true);
            cal.picking.set(false);
            emit(cal.previous.get());
            // 值的订阅在本次提交里跑完才能放开。
            let restoring = restoring.clone();
            request_animation_frame(move |_| restoring.set(false));
            true
        })
    };
    *slot.cancel.borrow_mut() = Some(cancel.clone());

    let actions = Actions {
        pick,
        page: {
            let go = go_month.clone();
            Rc::new(move |direction| {
                go(cal.month.get_untracked().add_months(direction));
            })
        },
        go: go_month,
        cancel,
    };

    let preview = computed(move || {
        if !cal.picking.get() {
            return None;
        }
        active(cal)
    });
    // 范围带的区间;拾取中跟随指针,跨过不可用日时不画。
    let span = computed(move || {
        if !cal.range_mode() {
            return None;
        }
        let range = cal.value.get()?.range();
        if !cal.picking.get() {
            return range
                .to
                .filter(|&to| to != range.from)
                .map(|to| (range.from, to));
        }
        let end = preview.get().filter(|&end| end != range.from)?;
        let (from, to) = (end.min(range.from), end.max(range.from));
        (!cal.rules.with(|rules| rules.0.range_blocked(from, to))).then_some((from, to))
    });
    // 漫游停靠点:焦点日 > 选中日 > 今天 > 第一个可用日。
    let tab_stop = computed(move || {
        let selected = if cal.range_mode() {
            cal.value.get().map(|value| value.range().from)
        } else {
            cal.value.get().and_then(Selection::one)
        };
        [cal.stop.get(), selected, Some(cal.today.get())]
            .into_iter()
            .flatten()
            .find(|&day| cal.selectable(day))
            .or_else(|| {
                shown.with(|days| days.iter().copied().find(|&day| cal.selectable(day)))
            })
    });

    let frame = Frame {
        span,
        preview,
        tab_stop,
        ghost,
        ghost_opacity,
        details,
        actions: actions.clone(),
    };

    if props.auto_focus.get_untracked() {
        cal.keyboard.set(slot.keyboard);
        // 节点挂上、浮层就位后才能聚焦。
        request_animation_frame(move |_| {
            request_animation_frame(move |_| {
                if let Some(day) = tab_stop.try_get().flatten()
                    && let Some(node) = cal.nodes.with(|nodes| nodes.get(&day).copied())
                {
                    node.focus();
                }
            });
        });
    }

    let months = months(cal, frame);
    typed(view(), TextRole::Body, Weight::NORMAL)
        .relative()
        .flex_col()
        .max_w_full()
        .p(px(PADDING))
        .style_when(move || props.fill.get(), |style| style.w_full())
        .text_color(color(|p| p.foreground))
        .tabular_nums()
        .test_id("zx-calendar")
        .child(months)
        .child(when(
            move || !props.hide_navigation.get(),
            move || nav(cal, actions.clone()),
        ))
}

#[derive(Clone)]
enum DetailSource {
    None,
    Js(Answers<DayDetailValue>),
    Rust(Rc<dyn Fn(&str) -> Option<DayDetail>>),
}

impl PartialEq for DetailSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Js(a), Self::Js(b)) => a == b,
            (Self::Rust(a), Self::Rust(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl DetailSource {
    fn of(&self, day: Day) -> Option<DayDetail> {
        match self {
            DetailSource::None => None,
            DetailSource::Js(answers) => {
                answers.with(|all| all.get(&day).and_then(|value| value.0.clone()))
            }
            DetailSource::Rust(f) => f(&day.iso()),
        }
    }
}

#[derive(Clone)]
struct Actions {
    pick: Rc<dyn Fn(Day)>,
    page: Rc<dyn Fn(i32)>,
    go: Rc<dyn Fn(Day)>,
    cancel: Rc<dyn Fn() -> bool>,
}

#[derive(Clone)]
struct Frame {
    span: Memo<Option<(Day, Day)>>,
    preview: Memo<Option<Day>>,
    tab_stop: Memo<Option<Day>>,
    ghost: Signal<Option<(Day, Day)>>,
    ghost_opacity: Rc<AnimatedValue>,
    details: Memo<DetailSource>,
    actions: Actions,
}

/// 高亮所在的日期:键盘焦点或指针。
fn active(cal: Cal) -> Option<Day> {
    if cal.keyboard.get() {
        cal.focused.get()
    } else {
        cal.hovered.get()
    }
    .filter(|&day| cal.selectable(day))
}

/// 拾取中能否在 `day` 结束范围。
fn candidate(cal: Cal, day: Day) -> bool {
    cal.start().is_some_and(|start| {
        start != day
            && !cal
                .rules
                .with(|rules| rules.0.range_blocked(start.min(day), start.max(day)))
    })
}

fn selected(cal: Cal, day: Day) -> bool {
    let Some(value) = cal.value.get() else {
        return false;
    };
    if !cal.range_mode() {
        return value.one() == Some(day);
    }
    let range = value.range();
    range.from == day || (!cal.picking.get() && range.to == Some(day))
}

fn item_radius() -> f32 {
    let r = radii();
    if r.item >= 20.0 { 9999.0 } else { r.item }
}

/// 月份容器:悬停高亮、各月、内描边和焦点环。
fn months(cal: Cal, frame: Frame) -> View {
    let hover = Follower::new();
    let inner = Follower::new();
    let ring = Follower::new();
    let solid = signal(false);
    let inner_shown = signal(false);
    let ring_shown = signal(false);

    // 高亮和内描边跟着同一个矩形走。
    {
        let (hover, inner) = (hover.clone(), inner.clone());
        let preview = frame.preview;
        let last = Cell::new(None::<Day>);
        effect(move || {
            let day = active(cal);
            let rect = day.and_then(|day| cal.rect(day));
            let is_candidate = day.is_some_and(|day| candidate(cal, day));
            let is_selected = day.is_some_and(|day| selected(cal, day));
            let start = preview.get().and_then(|_| cal.start());
            untracked(|| {
                solid.set(is_candidate);
                inner_shown.set(is_candidate || is_selected);
                let Some((day, rect)) = day.zip(rect) else {
                    last.set(None);
                    hover.hide();
                    inner.hide();
                    return;
                };
                let previous = last.replace(Some(day));
                // 拾取中重新进入:实心块在起点原位出现,再滑到指针下。
                if previous.is_none()
                    && let Some(from) = start.and_then(|start| cal.rect(start))
                {
                    hover.go(from, None);
                    inner.go(from, None);
                }
                let tier = (previous != Some(day)).then_some(Tier::Fast);
                hover.go(rect, tier);
                inner.go(rect, tier);
            });
        });
    }
    // 焦点环跟着键盘焦点。
    {
        let ring = ring.clone();
        let last = Cell::new(None::<Day>);
        effect(move || {
            let day = cal.focused.get().filter(|_| cal.keyboard.get());
            let rect = day.and_then(|day| cal.rect(day));
            untracked(|| match day.zip(rect) {
                Some((day, rect)) => {
                    let previous = last.replace(Some(day));
                    ring_shown.set(true);
                    ring.go(
                        Rect {
                            x: rect.x - 2.0,
                            y: rect.y - 2.0,
                            width: rect.width + 4.0,
                            height: rect.height + 4.0,
                        },
                        (previous != Some(day)).then_some(Tier::Fast),
                    );
                }
                None => {
                    last.set(None);
                    ring_shown.set(false);
                    ring.hide();
                }
            });
        });
    }

    let pressed_any = computed(move || cal.pressed.get().is_some() && cal.pressed.get() == active(cal));
    let highlight = hover.view().child(
        color_transition(view())
            .absolute()
            .inset(move || -> Length { px(if pressed_any.get() { 1.0 } else { 0.0 }).into() })
            .rounded(move || -> Length { px(item_radius()).into() })
            .bg(move || -> AdaptiveColor {
                let p = palette();
                rgba(if solid.get() {
                    p.foreground
                } else if pressed_any.get() {
                    p.active
                } else {
                    p.hover
                })
                .into()
            }),
    );
    let inner = inner.view().child(
        view()
            .absolute()
            .inset(px(1.0))
            .border(px(1.0))
            .border_color(color(|p| p.background))
            .rounded(move || -> Length { px((item_radius() - 1.0).max(0.0)).into() })
            .opacity(move || {
                if !inner_shown.get() {
                    0.0_f32
                } else if pressed_any.get() {
                    1.0
                } else {
                    0.4
                }
            }),
    );
    let ring = ring.view().child(
        view()
            .absolute()
            .inset(px(0.0))
            .border(px(1.0))
            .border_color(color(|p| p.focus_ring))
            .rounded(move || -> Length {
                let r = radii();
                px(if r.item >= 20.0 { 9999.0 } else { r.focus }).into()
            })
            .opacity(move || if ring_shown.get() { 1.0_f32 } else { 0.0 }),
    );

    let slide = Slide::new(cal);
    let first = panel(cal, frame.clone(), slide.slot(0), 0);
    view()
        .relative()
        .flex_row()
        .items_start()
        .gap_x(px(GAP_X))
        .gap_y(px(GAP_Y))
        .style_when(
            move || cal.orientation.get() == CalendarOrientation::Auto,
            |style| style.flex_wrap(),
        )
        .style_when(
            move || cal.count.get() == 2 && cal.orientation.get() == CalendarOrientation::Vertical,
            |style| style.flex_col(),
        )
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch {
                return;
            }
            cal.keyboard.set(false);
            let day = cal.hit(event.position.x.0, event.position.y.0);
            if cal.hovered.get_untracked() != day {
                cal.hovered.set(day);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| cal.hovered.set(None))
        .child(highlight)
        .child(first)
        .child(when(
            move || cal.count.get() == 2,
            move || panel(cal, frame.clone(), slide.slot(1), 1),
        ))
        .child(inner)
        .child(ring)
}

/// 一个月份槽位的换月动画:当前内容滑入,旧内容的副本滑出。
#[derive(Clone)]
struct SlideSlot {
    x: Rc<AnimatedValue>,
    y: Rc<AnimatedValue>,
    opacity: Rc<AnimatedValue>,
    old_x: Rc<AnimatedValue>,
    old_y: Rc<AnimatedValue>,
    old_opacity: Rc<AnimatedValue>,
    old: Signal<Option<Day>>,
}

#[derive(Clone)]
struct Slide {
    slots: Rc<[SlideSlot; 2]>,
    sliding: Signal<bool>,
}

impl Slide {
    fn new(cal: Cal) -> Self {
        let slot = || SlideSlot {
            x: Rc::new(animated_value(0.0)),
            y: Rc::new(animated_value(0.0)),
            opacity: Rc::new(animated_value(1.0)),
            old_x: Rc::new(animated_value(0.0)),
            old_y: Rc::new(animated_value(0.0)),
            old_opacity: Rc::new(animated_value(0.0)),
            old: signal(None),
        };
        let slide = Slide {
            slots: Rc::new([slot(), slot()]),
            sliding: signal(false),
        };
        let this = slide.clone();
        let last = Cell::new(cal.month.get_untracked());
        effect(move || {
            let month = cal.month.get();
            untracked(|| this.turn(cal, last.replace(month), month));
        });
        slide
    }

    fn turn(&self, cal: Cal, before: Day, after: Day) {
        if before == after {
            return;
        }
        let two = cal.count.get_untracked() == 2;
        let vertical = untracked(|| cal.stacked());
        let sign = if before.months_to(after) > 0 { 1.0 } else { -1.0 };
        let forward = if vertical || !layout_rtl() { sign } else { -sign };
        let panels = cal.panels.get_untracked();
        let width = panels[0].width;
        let distance = if vertical {
            (panels[1].y - panels[0].y).max(width)
        } else if two {
            width + GAP_X
        } else {
            (width + GAP_X) / 3.0
        };
        let still = reduced_motion();
        let fades = !two || still;
        self.sliding.set(true);
        for (index, slot) in self.slots.iter().enumerate().take(if two { 2 } else { 1 }) {
            let old_month = before.add_months(index as i32);
            // 仍在屏幕上的月份只保留进场的那一份。
            let kept = two
                && !still
                && (0..2).any(|i| after.add_months(i).same_month(old_month));
            let start = if still { 0.0 } else { forward * distance };
            let (from, other, old, old_other) = if vertical {
                (&slot.y, &slot.x, &slot.old_y, &slot.old_x)
            } else {
                (&slot.x, &slot.y, &slot.old_x, &slot.old_y)
            };
            other.set(0.0);
            old_other.set(0.0);
            from.set(start);
            travel(from, 0.0, Tier::Moderate);
            if fades {
                slot.opacity.set(0.0);
                fade(&slot.opacity, 1.0, Tier::Moderate);
            }
            slot.old.set((!kept).then_some(old_month));
            old.set(0.0);
            slot.old_opacity.set(1.0);
            if !still {
                travel(old, -forward * distance, Tier::Moderate);
            }
            let end = if fades {
                fade(&slot.old_opacity, 0.0, Tier::Moderate)
            } else {
                old.spring(-forward * distance, Tier::Moderate.spring())
            };
            let (ghost, sliding) = (slot.old, self.sliding);
            spawn(async move {
                if end.await {
                    ghost.set(None);
                    sliding.set(false);
                }
            });
        }
    }

    fn slot(&self, index: usize) -> SlideSlot {
        self.slots[index].clone()
    }
}

/// 一个月:标题和周网格,换月时旧内容盖在上面滑出。
fn panel(cal: Cal, frame: Frame, slide: SlideSlot, index: u32) -> View {
    let month = computed(move || cal.month_at(index));
    let body = move |frame: Frame, month: Day, live: bool| {
        view()
            .flex_col()
            .child(caption(cal, month))
            .child(grid(cal, frame, month, index, live))
    };
    let current = view()
        .flex_col()
        .bind_opacity(&*slide.opacity)
        .bind_transform(TransformKind::TranslateX, &*slide.x)
        .bind_transform(TransformKind::TranslateY, &*slide.y)
        .child({
            let frame = frame.clone();
            dynamic(move || {
                let month = month.get();
                untracked(|| body(frame.clone(), month, true))
            })
        });
    let (old_x, old_y, old_opacity) = (slide.old_x, slide.old_y, slide.old_opacity);
    let old = slide.old;
    let ghost = view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .top(px(0.0))
        .flex_col()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .bind_opacity(&*old_opacity)
        .bind_transform(TransformKind::TranslateX, &*old_x)
        .bind_transform(TransformKind::TranslateY, &*old_y)
        .child(dynamic(move || {
            old.get()
                .map(|month| untracked(|| body(frame.clone(), month, false)))
        }));
    view()
        .relative()
        .flex_col()
        .flex_shrink_0()
        .style_when(move || cal.fill.get(), |style| {
            style.flex_1().min_w(px(0.0))
        })
        .w(move || -> Length {
            if cal.fill.get() {
                Length::Auto
            } else {
                let m = cal.metrics();
                px(m.weeks + 7.0 * m.width).into()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            let next = Panel {
                x: bounds.origin.x.0,
                y: bounds.origin.y.0,
                width: bounds.size.width.0,
            };
            if cal.panels.get_untracked()[index as usize] != next {
                cal.panels.update(|panels| panels[index as usize] = next);
            }
        })
        .child(current)
        .child(ghost)
}

fn caption(cal: Cal, month: Day) -> View {
    let centered = move || cal.count.get() == 2 && !cal.stacked();
    let start = move || -> Length {
        let m = cal.metrics();
        px(match (centered(), m.weeks > 0.0) {
            (true, true) => m.weeks,
            (true, false) => 0.0,
            (false, true) => m.weeks + 8.0,
            (false, false) => 8.0,
        })
        .into()
    };
    view()
        .h(move || -> Length { px(cal.cell()).into() })
        .mb(px(CAPTION_GAP))
        .ps(start)
        .flex_row()
        .items_center()
        .style_when(centered, |style| style.justify_center())
        .child(
            typed(text(move || month_title(month, &cal.locale.get())), TextRole::Body, Weight::SEMIBOLD)
                .whitespace_nowrap()
                .role(AccessibilityRole::Status)
                .accessibility_live_region(|| LiveRegion::Polite),
        )
}

fn grid(cal: Cal, frame: Frame, month: Day, index: u32, live: bool) -> View {
    let start = cal.week_start.get();
    let weeks = month_weeks(month, start);
    let head = {
        let weekdays = (0..7)
            .map(|column| {
                let (short, long) = weekday_name((start + column) % 7, &cal.locale.get_untracked());
                typed(text(short), TextRole::Caption, Weight::NORMAL)
                    .w(move || -> Length { px(cal.metrics().width).into() })
                    .text_center()
                    .whitespace_nowrap()
                    .text_color(color(|p| p.muted_foreground))
                    .role(AccessibilityRole::ColumnHeader)
                    .label(long)
            })
            .collect::<Vec<_>>();
        view()
            .role(AccessibilityRole::Row)
            .flex_row()
            .items_center()
            .h(move || -> Length { px(cal.metrics().head).into() })
            .child(when(
                move || cal.week_numbers.get(),
                move || {
                    view()
                        .w(move || -> Length { px(cal.metrics().weeks).into() })
                        .label("Week Number")
                },
            ))
            .children(weekdays)
    };
    let rows = weeks
        .into_iter()
        .map(|week| {
            let number = locale_week_number(week[0], start);
            let cells = week
                .into_iter()
                .enumerate()
                .map(|(column, day)| cell(cal, frame.clone(), month, day, column, live))
                .collect::<Vec<_>>();
            view()
                .role(AccessibilityRole::Row)
                .flex_row()
                .child(when(
                    move || cal.week_numbers.get(),
                    move || {
                        view()
                            .w(move || -> Length { px(cal.metrics().weeks).into() })
                            .items_center()
                            .justify_center()
                            .opacity(0.6_f32)
                            .child(
                                typed(text(number.to_string()), TextRole::Caption, Weight::NORMAL)
                                    .text_color(color(|p| p.muted_foreground)),
                            )
                    },
                ))
                .children(cells)
        })
        .collect::<Vec<_>>();
    let title = month_title(month, &cal.locale.get_untracked());
    view()
        .flex_col()
        .role(AccessibilityRole::Grid)
        .label(title)
        .child(when(move || cal.has_weekdays(index), {
            let head = RefCell::new(Some(head));
            move || head.borrow_mut().take()
        }))
        .child(view().flex_col().children(rows))
}

/// 一格的状态。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Flags {
    selected: bool,
    candidate: bool,
    disabled: bool,
    booked: bool,
    today: bool,
    in_range: bool,
}

/// 一格范围带要画成什么样:起侧、止侧贴边还是到中线,换行处的 2px 圆角(按逻辑方向)。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Band {
    start_edge: bool,
    end_edge: bool,
    round: [bool; 4],
}

fn band(day: Day, column: usize, span: (Day, Day), visible: impl Fn(Day) -> bool) -> Option<Band> {
    let (from, to) = span;
    if day < from || day > to {
        return None;
    }
    let start_edge = day > from;
    let end_edge = day < to;
    let cut_start = start_edge && (column == 0 || !visible(day.add_days(-1)));
    let cut_end = end_edge && (column == 6 || !visible(day.add_days(1)));
    let touches_start = |other: Day| visible(other) && other > from && other <= to;
    let touches_end = |other: Day| visible(other) && other >= from && other < to;
    let (above, below) = (day.add_days(-7), day.add_days(7));
    Some(Band {
        start_edge,
        end_edge,
        round: [
            cut_start && !touches_start(above),
            cut_start && !touches_start(below),
            cut_end && !touches_end(above),
            cut_end && !touches_end(below),
        ],
    })
}

/// 范围带或淡出中的旧范围。
fn band_view(shape: Band, background: impl Fn() -> AdaptiveColor + 'static) -> View {
    let [top_start, bottom_start, top_end, bottom_end] = shape.round;
    let corner = |on: bool| px(if on { 2.0 } else { 0.0 });
    let rtl = layout_rtl();
    let (left_in, right_in) = if rtl {
        (!shape.end_edge, !shape.start_edge)
    } else {
        (!shape.start_edge, !shape.end_edge)
    };
    let (top_left, bottom_left, top_right, bottom_right) = if rtl {
        (top_end, bottom_end, top_start, bottom_start)
    } else {
        (top_start, bottom_start, top_end, bottom_end)
    };
    let side = |half: bool| -> Length {
        if half {
            relative(0.5).into()
        } else {
            px(0.0).into()
        }
    };
    view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(side(left_in))
        .right(side(right_in))
        .rounded_tl(corner(top_left))
        .rounded_bl(corner(bottom_left))
        .rounded_tr(corner(top_right))
        .rounded_br(corner(bottom_right))
        .bg(background)
        .pointer_events(PointerEvents::None)
}

fn cell(
    cal: Cal,
    frame: Frame,
    month: Day,
    day: Day,
    column: usize,
    live: bool,
) -> View {
    let outside = !day.same_month(month);
    let base = view()
        .relative()
        .w(move || -> Length { px(cal.metrics().width).into() })
        .h(move || -> Length { px(cal.metrics().height).into() })
        .flex_shrink_0();
    if outside && !cal.outside.get() {
        return base;
    }
    let start = cal.week_start.get_untracked();
    let grid_first = month.start_of_month().start_of_week(start);
    let grid_last = month.end_of_month().end_of_week(start);
    let show_outside = cal.outside;
    let visible = move |other: Day| {
        (show_outside.get() || other.same_month(month)) && other >= grid_first && other <= grid_last
    };
    let span = frame.span;
    let preview = frame.preview;
    let shape = computed(move || {
        let span = span.get()?;
        // 实心的候选格盖住自己的色带。
        (preview.get() != Some(day)).then_some(())?;
        band(day, column, span, visible)
    });
    let ghost = frame.ghost;
    let ghost_shape = computed(move || {
        let (from, to) = ghost.get()?;
        band(day, column, (from, to), visible).map(|shape| (shape, day == from || day == to))
    });

    let flags = computed(move || {
        let (chosen, in_range) = (
            selected(cal, day),
            span.get()
                .is_some_and(|(from, to)| day > from && day < to),
        );
        Flags {
            selected: chosen,
            candidate: cal.picking.get() && span.get().is_some() && preview.get() == Some(day),
            disabled: cal.unavailable(day),
            booked: cal.booked.with(|rules| rules.0.unavailable(day)),
            today: day == cal.today.get(),
            in_range,
        }
    });
    let details = frame.details;
    let detail = computed(move || {
        if outside {
            None
        } else {
            details.with(|source| source.of(day))
        }
    });

    let filled = move || flags.get().selected;
    let ink = move || -> AdaptiveColor {
        let p = palette();
        let flags = flags.get();
        rgba(if flags.selected || flags.candidate {
            p.background
        } else if flags.disabled {
            crate::field::faded(p.muted_foreground, 0.5)
        } else if outside {
            crate::field::faded(p.muted_foreground, 0.6)
        } else {
            p.foreground
        })
        .into()
    };
    // 数字贴着字形高度排,两行之间才是 8px。
    let line = |role: TextRole| {
        move || -> LineHeight { px((type_role(role).size * 0.8).round()).into() }
    };
    let number = typed(
        text(day.day_of_month().to_string()),
        TextRole::Body,
        Weight::NORMAL,
    )
    .line_height(line(TextRole::Body))
    .style_when(move || flags.get().today, |style| {
        style
            .font_weight(FontWeight(Weight::SEMIBOLD.wght as u16))
            .font_variation_settings(SharedString::from(format!(
                "\"opsz\" {}",
                Weight::SEMIBOLD.opsz
            )))
    })
    .style_when(move || flags.get().booked, |style| style.line_through());
    let second = dynamic(move || {
        detail.get().map(|detail| {
            typed(text(detail.text), TextRole::Caption, Weight::NORMAL)
                .line_height(line(TextRole::Caption))
                .whitespace_nowrap()
                .text_color(move || -> AdaptiveColor {
                    let p = palette();
                    let flags = flags.get();
                    rgba(if flags.selected || flags.candidate {
                        p.background
                    } else if flags.disabled {
                        crate::field::faded(p.muted_foreground, 0.5)
                    } else {
                        match detail.tone {
                            DayTone::Muted => p.muted_foreground,
                            DayTone::Success => p.success,
                            DayTone::Destructive => p.destructive,
                        }
                    })
                    .into()
                })
        })
    });
    let dot = when(
        move || flags.get().today && detail.with(Option::is_none),
        move || {
            view()
                .absolute()
                .bottom(relative(0.14))
                .left(px(0.0))
                .right(px(0.0))
                .items_center()
                .child(view().size(px(4.0)).rounded_full().bg(ink))
        },
    );

    let mut button = view()
        .absolute()
        .inset(px(0.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .rounded(move || -> Length { px(item_radius()).into() })
        .bg(move || -> AdaptiveColor {
            rgba(if filled() { palette().foreground } else { 0 }).into()
        })
        .text_color(ink)
        .style_when(move || !cal.range_mode(), |style| color_transition(style))
        .child(number)
        .child(second)
        .child(dot);

    if live {
        let locale = cal.locale;
        button = button
            .role(AccessibilityRole::Button)
            .label(move || -> SharedString {
                let flags = flags.get();
                let mut name = full_date_name(day, &locale.get());
                if flags.today {
                    name = format!("Today, {name}");
                }
                if flags.selected || (flags.in_range && !cal.picking.get()) {
                    name.push_str(", selected");
                }
                if flags.booked {
                    name.push_str(", booked");
                }
                name.into()
            })
            .accessibility_state(move || {
                let flags = flags.get();
                AccessibilityState {
                    selected: flags.selected || flags.in_range,
                    disabled: flags.disabled,
                    ..AccessibilityState::default()
                }
            });
        if let Some(text) = Some(day.iso()) {
            button = button.test_id(&format!("zx-day-{text}"));
        }
        button = button.style_when(move || !flags.get().disabled, |style| {
            style.cursor(Cursor::Pointer)
        });
        if !outside {
            let node = element_ref();
            cal.nodes.with(|nodes| nodes.insert(day, node));
            cleanup(move || {
                cal.nodes.try_with(|nodes| {
                    if nodes.get(&day) == Some(&node) {
                        nodes.remove(&day);
                    }
                });
            });
            button = button.element_ref(&node);
            if cal.pending.get() == Some(day) {
                cal.pending.replace(None);
                request_animation_frame(move |_| node.focus());
            }
            // 点过的日子拿到焦点,成为 Tab 停靠点。
            button = button.on_press(move |_: &PressEvent| {
                if untracked(|| !cal.unavailable(day)) {
                    cal.stop.set(Some(day));
                    node.focus();
                }
            });
        }
        let tab_stop = frame.tab_stop;
        let actions = frame.actions.clone();
        let keys = actions.clone();
        button = button
            .focusable(move || !outside && tab_stop.get() == Some(day))
            .on_press(move |_: &PressEvent| (actions.pick)(day))
            .on_press_down(move |_: &PressEvent| {
                cal.keyboard.set(false);
                cal.pressed.set(Some(day));
            })
            .on_press_up(move |_: &PressEvent| cal.pressed.set(None))
            .on_focus(move |_: &()| {
                if !flags.get_untracked().disabled && !outside {
                    cal.stop.set(Some(day));
                }
                cal.focused.set(Some(day));
            })
            .on_blur(move |_: &()| {
                if cal.focused.try_get() == Some(Some(day)) {
                    cal.focused.set(None);
                }
            })
            .on_key_down(move |event: &KeyEvent| key_down(cal, &keys, day, event));
    }

    let ghost_opacity = frame.ghost_opacity;
    base.child(dynamic(move || {
        ghost_shape.get().map(|(shape, end)| {
            let mut layer = view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .bind_opacity(&*ghost_opacity)
                .child(band_view(shape, move || rgba(palette().hover).into()));
            if end {
                layer = layer.child(
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .rounded(move || -> Length { px(item_radius()).into() })
                        .bg(color(|p| p.foreground)),
                );
            }
            layer
        })
    }))
    .child(dynamic(move || {
        shape
            .get()
            .map(|shape| band_view(shape, move || rgba(palette().hover).into()))
    }))
    .child(button)
}

fn key_down(cal: Cal, actions: &Actions, day: Day, event: &KeyEvent) {
    let key: &str = &event.key;
    if key == "Escape" {
        (actions.cancel)();
        return;
    }
    let navigation = matches!(
        key,
        "ArrowLeft"
            | "ArrowRight"
            | "ArrowUp"
            | "ArrowDown"
            | "PageUp"
            | "PageDown"
            | "Home"
            | "End"
            | "Tab"
            | "Enter"
            | " "
    );
    if navigation {
        cal.keyboard.set(true);
    }
    let modifiers = event.modifiers;
    if modifiers.alt || modifiers.cmd || modifiers.ctrl {
        return;
    }
    let month = |prop: Prop<Option<SharedString>>| prop.get_untracked().as_deref().and_then(Day::parse);
    let target = untracked(|| {
        cal.rules.with(|rules| {
            move_date(
                day,
                key,
                Moving {
                    week_start: cal.week_start.get(),
                    shift: modifiers.shift,
                    rtl: layout_rtl(),
                    start_month: month(cal.start_month),
                    end_month: month(cal.end_month),
                },
                &rules.0,
            )
        })
    });
    let Some(target) = target.filter(|&target| target != day) else {
        return;
    };
    cal.stop.set(Some(target));
    let node = cal.nodes.with(|nodes| nodes.get(&target).copied());
    match node.filter(|_| untracked(|| cal.slot_of(target)).is_some()) {
        Some(node) => node.focus(),
        None => {
            cal.pending.replace(Some(target));
            (actions.go)(target);
        }
    }
}

/// 两个翻页按钮,共用一块悬停底。
fn nav(cal: Cal, actions: Actions) -> impl IntoElement {
    let items = group();
    let hover = highlight(items.clone());
    let previous = computed(move || {
        cal.start_month
            .get()
            .as_deref()
            .and_then(Day::parse)
            .is_some_and(|start| cal.month.get() <= start.start_of_month())
    });
    let next = computed(move || {
        cal.end_month
            .get()
            .as_deref()
            .and_then(Day::parse)
            .is_some_and(|end| {
                cal.month.get().add_months(cal.count.get() as i32 - 1) >= end.start_of_month()
            })
    });
    let button = |index: usize, disabled: Memo<bool>| {
        let direction: i32 = if index == 0 { -1 } else { 1 };
        let hovered = signal(false);
        let page = actions.page.clone();
        let label = if direction < 0 {
            "Previous month"
        } else {
            "Next month"
        };
        let icon = dynamic(move || {
            let glyph = match (cal.stacked(), direction < 0, layout_rtl()) {
                (true, true, _) => Glyph::ChevronUp,
                (true, false, _) => Glyph::ChevronDown,
                (false, back, rtl) if back != rtl => Glyph::ChevronLeft,
                _ => Glyph::ChevronRight,
            };
            let stroke = if hovered.get() && !disabled.get() {
                2.0
            } else {
                STROKE_WIDTH
            };
            glyph_with(glyph, Some(14.0), Some(stroke))
        });
        let item = items.item(index, move || disabled.get(), || false);
        let view = view()
            .role(AccessibilityRole::Button)
            .label(label)
            // 铺满时每个箭头占一个日列并居中。
            .w(move || -> Length { px(cal.metrics().width.min(cal.cell())).into() })
            .mx(move || -> Length {
                px(((cal.metrics().width - cal.cell()) / 2.0).max(0.0)).into()
            })
            .h(move || -> Length { px(cal.cell()).into() })
            .items_center()
            .justify_center()
            .rounded(radius(|r| r.item))
            .focusable(move || !disabled.get())
            .disabled(move || disabled.get())
            .opacity(move || if disabled.get() { 0.5_f32 } else { 1.0 })
            .style_when(move || !disabled.get(), |style| style.cursor(Cursor::Pointer))
            .text_color(move || -> AdaptiveColor {
                let p = palette();
                rgba(if hovered.get() && !disabled.get() {
                    p.foreground
                } else {
                    p.muted_foreground
                })
                .into()
            })
            .focus_visible(|style| {
                style
                    .outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(0.0))
            })
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .on_press(move |_: &PressEvent| {
                if !disabled.get_untracked() {
                    page(direction);
                }
            })
            .child(icon);
        crate::tooltip::tooltip()
            .content(label)
            .delay_duration(Some(200.0))
            .child(item.attach(view))
    };
    let (back, forward) = (button(0, previous), button(1, next));
    let buttons = hover
        .attach(view().flex_row(), |_| {})
        .relative()
        .w_full()
        .pointer_events(PointerEvents::BoxNone)
        .style_when(move || cal.count.get() == 2 && !cal.stacked(), |style| {
            style.justify_between()
        })
        .style_when(move || cal.count.get() != 2 || cal.stacked(), |style| {
            style.justify_end()
        })
        .child(hover.layer())
        .child(back)
        .child(forward);
    view()
        .absolute()
        .top(px(PADDING))
        .left(move || -> Length {
            let weeks = if cal.count.get() == 2 && !cal.stacked() {
                cal.metrics().weeks
            } else {
                0.0
            };
            px(PADDING + weeks).into()
        })
        .right(px(PADDING))
        .pointer_events(PointerEvents::BoxNone)
        .child(crate::tooltip::tooltip_group().delay_duration(200.0).child(buttons))
}
