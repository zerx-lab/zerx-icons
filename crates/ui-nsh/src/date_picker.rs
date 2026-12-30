//! DatePicker:日期分段加可选的时间分段,日历和时间列表在弹层里。手感记录见
//! `components/date-picker/craft.md`。
//!
//! NSH 没有原生表单,所以没有 `name`。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{Spawned, layout_rtl, on_key_with, set_timeout};
use nsh_core::keymap::When;
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use crate::calendar::{
    CalendarMode, CalendarOrientation, CalendarSlot, CalendarValue, DateMatchers, DayDetails,
    Selection, calendar,
};
use crate::date::{self, Day, Range};
use crate::field::field_control;
use crate::glyphs::{Glyph, glyph};
use crate::input::{DIMMED, editor_text};
use crate::popover::{EscapeClaim, Popover, popover};
use crate::primitives::{
    Item, PresenceMotion, Tier, color_transition, group, highlight, presence_into,
};
use crate::theme::{
    Size, color, current_size, palette, radii, radius, scope_size, sizes,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

mod format;
mod time;
mod types;

#[cfg(test)]
mod tests;

use format::{Dates, Style};
use time::{Field, TimeContext, field_text, measure};
pub use types::{
    DatePickerVariant, DatePreset, DatePresets, TimeRange, TimeRangeValue, TimeValue,
};

/// 选完后停一下让人看到落点再关(craft.md S1)。
const CLOSE_HOLD: Duration = Duration::from_millis(200);
/// 弹层内距、预设列宽、堆叠时的高度上限。
const POPUP_PAD: f32 = 4.0;
const PRESETS_WIDTH: f32 = 152.0;
const STACKED_MAX: f32 = 560.0;

/// The props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// One date, or a start and an end.
    #[prop(default)]
    pub mode: Prop<CalendarMode>,
    /// Controlled date or range; `null` when empty.
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<CalendarValue>,
    /// Range mode: named shortcuts shown with the calendar.
    #[prop(default)]
    pub presets: Prop<DatePresets>,
    /// A bordered field like Select, or inline text.
    #[prop(default)]
    pub variant: Prop<DatePickerVariant>,
    /// Pins the trigger and popovers to one size step.
    pub size: Prop<Option<Size>>,
    /// Shown while nothing is picked.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Disables the whole picker.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Outline variant: a clear button once there is a value.
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Sizes the date to the current label instead of the widest one.
    #[prop(default)]
    pub fit_label: Prop<bool>,
    /// Lets the date be typed.
    #[prop(default)]
    pub typeable: Prop<bool>,
    /// Controlled state of the date popover.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// One time as `HH:mm`; passing it, even `null`, shows the time field.
    #[prop(default)]
    pub time: Prop<TimeValue>,
    /// Initial time when uncontrolled; also shows the time field.
    #[prop(default)]
    pub default_time: Prop<TimeValue>,
    /// Start and end time on the same day.
    #[prop(default)]
    pub time_range: Prop<TimeRangeValue>,
    /// Initial time range when uncontrolled.
    #[prop(default)]
    pub default_time_range: Prop<TimeRangeValue>,
    /// Minutes between time slots.
    #[prop(default = 15)]
    pub step: Prop<u32>,
    /// 12 or 24; defaults to the locale's.
    pub hour_cycle: Prop<Option<u32>>,
    /// Locale of labels, times and the calendar.
    #[prop(default)]
    pub locale: Prop<SharedString>,
    /// Months in the popover: 1, or 2 for ranges.
    pub number_of_months: Prop<Option<u32>>,
    /// Two months side by side or stacked.
    #[prop(default)]
    pub orientation: Prop<CalendarOrientation>,
    /// Taken days, struck through.
    #[prop(default)]
    pub booked: Prop<DateMatchers>,
    /// When set, only these days are open.
    pub available: Prop<Option<DateMatchers>>,
    /// Days that can't be picked.
    #[prop(default)]
    pub disabled_days: Prop<DateMatchers>,
    /// A short line under each day number.
    #[prop(default)]
    pub day_detail: Prop<DayDetails>,
    /// Fewest nights of a range.
    pub min: Prop<Option<u32>>,
    /// Most nights of a range.
    pub max: Prop<Option<u32>>,
    /// Day cell size in px.
    pub cell_size: Prop<Option<f32>>,
    /// Calendar week number column.
    #[prop(default)]
    pub show_week_number: Prop<bool>,
    /// First day of the week, 0 is Sunday.
    pub week_starts_on: Prop<Option<u32>>,
    /// Id of the date trigger, for a label.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Names the group and is read before the date.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
}

/// The events of a [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// A pick, a complete range, or a clear.
    #[args(value)]
    ValueChange(CalendarValue),
    /// The date popover opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// A time was picked, typed or cleared.
    #[args(time)]
    TimeChange(Option<SharedString>),
    /// Either time of the range changed.
    #[args(range)]
    TimeRangeChange(Option<TimeRange>),
}

fn dates_of(selection: Option<Selection>) -> Option<Dates> {
    selection.map(|selection| match selection {
        Selection::One(day) => Dates::One(day),
        Selection::Span(range) => Dates::Span(range.from, range.to),
    })
}

fn span(from: Day, to: Option<Day>) -> Selection {
    Selection::Span(Range { from, to })
}

/// 弹层里的挑选、预设、清除和键入都改这些。
#[derive(Clone)]
struct Picker {
    value: Memo<Option<Selection>>,
    range_time: Memo<Option<(u32, u32)>>,
    has_time: Memo<bool>,
    has_range: Memo<bool>,
    open: Memo<bool>,
    /// 范围只定了起点时的草稿。
    draft: Signal<Option<Day>>,
    /// 键入时给日历的预览。
    typed: Signal<Option<Selection>>,
    month: Signal<Day>,
    /// 还没停够的自动关闭。
    timer: Stored<Option<Spawned<()>>>,
    set_open: Rc<dyn Fn(bool)>,
    emit_value: Rc<dyn Fn(Option<Selection>)>,
    set_time: Rc<dyn Fn(Option<u32>)>,
    set_range: Rc<dyn Fn(Option<(u32, u32)>)>,
}

impl Picker {
    fn hold_off(&self) {
        if let Some(timer) = self.timer.with(Option::take) {
            timer.cancel();
        }
    }

    fn close_soon(&self) {
        self.hold_off();
        let set_open = self.set_open.clone();
        let timer = set_timeout(CLOSE_HOLD, move || set_open(false));
        self.timer.with(|slot| *slot = Some(timer));
    }

    fn toggle(&self) {
        self.hold_off();
        (self.set_open)(!self.open.get_untracked());
    }

    /// 日历报上来的新值在选择器里意味着什么。
    fn pick(&self, next: Option<Selection>, restoring: bool) {
        self.typed.set(None);
        if restoring {
            self.draft.set(None);
            return;
        }
        match next {
            Some(Selection::Span(Range { from, to: None })) => self.draft.set(Some(from)),
            next => {
                self.draft.set(None);
                (self.emit_value)(next);
                if next.is_some() {
                    self.close_soon();
                }
            }
        }
    }

    fn preset(&self, from: Day, to: Day) {
        self.draft.set(None);
        self.typed.set(None);
        (self.emit_value)(Some(span(from, Some(to))));
        self.month.set(from.start_of_month());
    }

    fn clear(&self) {
        self.hold_off();
        self.draft.set(None);
        self.typed.set(None);
        (self.emit_value)(None);
        if self.has_time.get_untracked() {
            (self.set_time)(None);
        }
        if self.has_range.get_untracked() {
            (self.set_range)(None);
        }
    }

    fn commit_time(&self, field: Field, time: u32) {
        match field {
            Field::Single => (self.set_time)(Some(time)),
            _ => (self.set_range)(format::set_time_range(
                self.range_time.get_untracked(),
                field == Field::Start,
                time,
            )),
        }
    }
}

/// 可键入的日期框:草稿、提交和丢弃。
#[derive(Clone)]
struct Typing {
    shown: Signal<String>,
    dirty: Signal<bool>,
    label: Memo<SharedString>,
    picker: Picker,
    parse: Rc<dyn Fn(&str) -> Option<Selection>>,
}

impl Typing {
    fn reset(&self) {
        self.dirty.set(false);
        self.shown.set(self.label.get_untracked().to_string());
        self.picker.typed.set(None);
    }

    /// 空串清空;认不出的丢弃。
    fn commit(&self) {
        if !self.dirty.get_untracked() {
            return;
        }
        let text = self.shown.get_untracked();
        let text = text.trim();
        let next = (self.parse)(text);
        self.dirty.set(false);
        self.picker.typed.set(None);
        if text.is_empty() || next.is_some() {
            self.picker.draft.set(None);
            (self.picker.emit_value)(next);
        }
        self.shown.set(self.label.get_untracked().to_string());
    }

    fn edit(&self, text: &str) {
        self.dirty.set(true);
        self.shown.set(text.to_owned());
        let parsed = (self.parse)(text);
        self.picker.typed.set(parsed);
        if let Some(parsed) = parsed {
            self.picker.month.set(parsed.range().from.start_of_month());
        }
        (self.picker.set_open)(true);
    }
}

/// 尺寸档决定的几个量。
#[derive(Clone, Copy)]
struct Look {
    variant: Memo<DatePickerVariant>,
    pad: Memo<f32>,
    gap: Memo<f32>,
    inner_radius: Memo<f32>,
    /// 两行时分段高;单行时随字段。
    row_height: Memo<Option<f32>>,
}

/// A date, range or date-and-time field with a calendar popover.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let today = date::today();
    let range_mode = computed(move || props.mode.get() == CalendarMode::Range);
    let disabled = computed(move || props.disabled.get());
    let typeable = computed(move || props.typeable.get());

    // 值
    let own_value = signal(
        match props.value.get_untracked() {
            CalendarValue::Uncontrolled => props.default_value.get_untracked(),
            value => value,
        }
        .selection(),
    );
    let value = computed(move || match props.value.get() {
        CalendarValue::Uncontrolled => own_value.get(),
        value => value.selection(),
    });
    let has_time = computed(move || {
        !range_mode.get()
            && (props.time.get() != TimeValue::Unset
                || props.default_time.get() != TimeValue::Unset)
    });
    let has_range = computed(move || {
        !range_mode.get()
            && !has_time.get()
            && (props.time_range.get() != TimeRangeValue::Unset
                || props.default_time_range.get() != TimeRangeValue::Unset)
    });
    let own_time = signal(match props.default_time.get_untracked() {
        TimeValue::At(time) => format::minutes_of(&time),
        _ => None,
    });
    let time = computed(move || match props.time.get() {
        TimeValue::Unset => own_time.get(),
        TimeValue::Empty => None,
        TimeValue::At(time) => format::minutes_of(&time),
    });
    let parse_range_time = |range: &TimeRange| {
        Some((
            format::minutes_of(&range.start)?,
            format::minutes_of(&range.end)?,
        ))
    };
    let own_range = signal(match props.default_time_range.get_untracked() {
        TimeRangeValue::Range(range) => parse_range_time(&range),
        _ => None,
    });
    let range_time = computed(move || match props.time_range.get() {
        TimeRangeValue::Unset => own_range.get(),
        TimeRangeValue::Empty => None,
        TimeRangeValue::Range(range) => parse_range_time(&range),
    });

    // 开合
    let own_open = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()) && !disabled.get());
    let set_open: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if next == open.get_untracked() {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(DatePickerEvent::OpenChange(next));
    });
    let emit_value: Rc<dyn Fn(Option<Selection>)> = Rc::new(move |next| {
        if next == value.get_untracked() {
            return;
        }
        if props.value.get_untracked() == CalendarValue::Uncontrolled {
            own_value.set(next);
        }
        cx.emit(DatePickerEvent::ValueChange(Selection::value(next)));
    });
    let set_time: Rc<dyn Fn(Option<u32>)> = Rc::new(move |next: Option<u32>| {
        if next == time.get_untracked() {
            return;
        }
        if props.time.get_untracked() == TimeValue::Unset {
            own_time.set(next);
        }
        cx.emit(DatePickerEvent::TimeChange(
            next.map(|time| format::time_of(time).into()),
        ));
    });
    let set_range: Rc<dyn Fn(Option<(u32, u32)>)> = Rc::new(move |next: Option<(u32, u32)>| {
        if next == range_time.get_untracked() {
            return;
        }
        if props.time_range.get_untracked() == TimeRangeValue::Unset {
            own_range.set(next);
        }
        cx.emit(DatePickerEvent::TimeRangeChange(next.map(|(start, end)| {
            TimeRange {
                start: format::time_of(start).into(),
                end: format::time_of(end).into(),
            }
        })));
    });

    // locale
    let tag = computed(move || {
        let own = props.locale.get();
        if own.is_empty() {
            SharedString::from(nsh_core::element::locale().as_str().to_owned())
        } else {
            own
        }
    });
    let style = computed(move || Style::of(&tag.get()));
    let twelve = computed(move || match props.hour_cycle.get() {
        Some(12) => true,
        Some(24) => false,
        _ if props.locale.get().is_empty() => matches!(
            nsh_core::element::locale_settings().hour_cycle,
            nsh_core::platform::HourCycle::H11 | nsh_core::platform::HourCycle::H12
        ),
        _ => style.get().twelve_hour(),
    });

    let picker = Picker {
        value,
        range_time,
        has_time,
        has_range,
        open,
        draft: signal(None),
        typed: signal(None),
        month: signal(
            value
                .get_untracked()
                .map_or(today, |value| value.range().from)
                .start_of_month(),
        ),
        timer: stored(None),
        set_open,
        emit_value,
        set_time,
        set_range,
    };
    let timer = picker.timer;
    cleanup(move || {
        if let Some(timer) = timer.try_with(Option::take).flatten() {
            timer.cancel();
        }
    });

    let presets = computed(move || {
        if range_mode.get() {
            props.presets.get()
        } else {
            DatePresets::default()
        }
    });
    let months = computed(move || {
        props
            .number_of_months
            .get()
            .unwrap_or(if range_mode.get() { 2 } else { 1 })
            .clamp(1, 2)
    });
    // 范围弹层在打开时决定并排还是堆叠
    let resolve_layout = move || {
        let chosen = props.orientation.get_untracked();
        let count = months.get_untracked();
        let has_presets = presets.with_untracked(|presets| !presets.0.is_empty());
        if chosen != CalendarOrientation::Auto || (count == 1 && !has_presets) {
            return chosen;
        }
        let cell = props.cell_size.get_untracked().unwrap_or(
            if untracked(size) == Size::Compact {
                32.0
            } else {
                36.0
            },
        );
        let columns = if props.show_week_number.get_untracked() {
            7.75
        } else {
            7.0
        };
        let needed = columns * cell * count as f32
            + 48.0
            + if has_presets { PRESETS_WIDTH } else { 0.0 };
        if untracked(|| nsh_core::element::window().width.0) - 16.0 >= needed {
            CalendarOrientation::Horizontal
        } else {
            CalendarOrientation::Vertical
        }
    };
    let layout = signal(untracked(resolve_layout));
    // 每打开一次重建日历,焦点才会重新落到选中日
    let generation = signal(0_u32);

    let parse: Rc<dyn Fn(&str) -> Option<Selection>> = Rc::new(move |text: &str| {
        let style = style.get_untracked();
        if range_mode.get_untracked() {
            format::parse_range_input(text, today, style).map(|(from, to)| span(from, Some(to)))
        } else {
            format::parse_date_input(text, today, style).map(Selection::One)
        }
    });
    let label = computed(move || {
        SharedString::from(
            format::date_label(dates_of(value.get()), today, style.get()).unwrap_or_default(),
        )
    });
    let typing = Typing {
        shown: signal(label.get_untracked().to_string()),
        dirty: signal(false),
        label,
        picker: picker.clone(),
        parse,
    };
    let (shown, dirty) = (typing.shown, typing.dirty);
    effect(move || {
        let label = label.get();
        untracked(|| {
            if !dirty.get_untracked() {
                shown.set(label.to_string());
            }
        });
    });

    // 焦点:弹层里、整个字段里;`Tab` 刚按过
    let panel = element_ref();
    let root = element_ref();
    let in_panel = stored(false);
    let tabbed = Rc::new(Cell::new(false));
    panel.on_focus_in(move || in_panel.with(|inside| *inside = true));
    panel.on_focus_out(move || {
        in_panel.try_with(|inside| *inside = false);
    });
    {
        let (tabbed, typing, set_open) = (tabbed.clone(), typing.clone(), picker.set_open.clone());
        root.on_focus_out(move || {
            typing.commit();
            if tabbed.get() {
                set_open(false);
            }
        });
    }

    // 关掉时归还焦点这一次聚焦不再打开日历
    let silent = stored(false);
    let group = group();
    let date_item = group.item(0, move || disabled.get(), || false);
    let date_input = element_ref();
    let date_node = date_item.node();
    let focus_date = move || {
        if typeable.get_untracked() {
            silent.with(|silent| *silent = true);
            date_input.focus();
            request_animation_frame(move |_| {
                request_animation_frame(move |_| {
                    silent.try_with(|silent| *silent = false);
                });
            });
        } else {
            date_node.focus();
        }
    };
    {
        let (picker, typing, tabbed) = (picker.clone(), typing.clone(), tabbed.clone());
        let was = Cell::new(open.get_untracked());
        effect(move || {
            let now = open.get();
            if was.replace(now) == now {
                return;
            }
            untracked(|| {
                picker.hold_off();
                if now {
                    let from = picker
                        .typed
                        .get_untracked()
                        .or_else(|| picker.value.get_untracked())
                        .map_or(today, |value| value.range().from);
                    picker.month.set(from.start_of_month());
                    layout.set(resolve_layout());
                    generation.update(|generation| *generation += 1);
                } else {
                    typing.commit();
                    picker.draft.set(None);
                    picker.typed.set(None);
                    if in_panel.with(|inside| *inside) && !tabbed.get() {
                        focus_date();
                    }
                }
            });
        });
    }

    let restoring = Rc::new(Cell::new(false));
    let cancel: Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>> = Rc::new(RefCell::new(None));

    let control = field_control(
        move || props.id.get(),
        move || {
            if !disabled.get_untracked() {
                focus_date();
            }
        },
    );

    // 时间列表
    let time_open = signal(None::<Field>);
    let variant = computed(move || props.variant.get());
    let ghost = move || variant.get() == DatePickerVariant::Ghost;
    let compact = move || size() == Size::Compact;
    let has_fields = computed(move || has_time.get() || has_range.get());
    // 单行内容宽(放不下时记住它)与实际可用宽
    let natural = signal(0.0_f32);
    let available_width = signal(0.0_f32);
    // 同网页端下一帧再判:两个宽度来自同一次排版的不同回调,当场比较会拿新旧混着比
    let rows = signal(false);
    effect(move || {
        let (fields, single, available) =
            (has_fields.get(), natural.get(), available_width.get());
        request_animation_frame(move |_| {
            let next = fields && single > 0.0 && single - available > 0.5;
            rows.try_set(next);
        });
    });
    let look = Look {
        variant,
        pad: computed(move || if compact() || rows.get() { 6.0 } else { 8.0 }),
        gap: computed(move || if compact() { 4.0 } else { 6.0 }),
        inner_radius: computed(move || {
            // 分段嵌在 outline 字段内 3px;ghost 用控件圆角
            let radii = radii();
            match () {
                _ if ghost() => radii.control,
                _ if radii.control >= 20.0 => 17.0,
                _ if radii.control <= 1.0 => 0.0,
                _ => 5.0,
            }
        }),
        row_height: computed(move || {
            rows.get().then(|| {
                let control = sizes(Some(size())).control;
                if ghost() { control } else { control - 6.0 }
            })
        }),
    };

    let has_value = computed(move || {
        value.get().is_some()
            || (has_time.get() && time.get().is_some())
            || (has_range.get() && range_time.get().is_some())
    });
    let show_clear = computed(move || {
        !ghost() && props.clearable.get() && !disabled.get() && has_value.get()
    });
    let clear_width = move || if size() == Size::Compact { 24.0 } else { 28.0 };

    let lit = highlight(group.clone());

    let date = date_segment(DateSegment {
        placeholder: props.placeholder,
        aria_label: props.aria_label,
        fit_label: props.fit_label,
        item: date_item,
        input: date_input,
        look,
        picker: picker.clone(),
        typing: typing.clone(),
        control,
        silent,
        style,
        range_mode,
        disabled,
        today,
        time_open,
    });
    // 可键入与否决定分段的元素
    let date = dynamic(move || {
        let typeable = typeable.get();
        untracked(|| date(typeable))
    });

    let commit = {
        let picker = picker.clone();
        Rc::new(move |field: Field, time: u32| picker.commit_time(field, time))
    };
    let context = TimeContext {
        time,
        range: range_time,
        step: props.step,
        style,
        twelve,
        disabled,
        open: time_open,
        hole: root,
        pad: look.pad,
        gap: look.gap,
        inner_radius: look.inner_radius,
        row_height: look.row_height,
        commit,
    };
    let fields = {
        let group = group.clone();
        dynamic(move || {
            let kinds: &[(Field, usize)] = if has_time.get() {
                &[(Field::Single, 1)]
            } else if has_range.get() {
                &[(Field::Start, 1), (Field::End, 2)]
            } else {
                return Vec::new();
            };
            untracked(|| {
                let separator = view()
                    .flex_shrink_0()
                    .self_center()
                    .style_when(move || rows.get(), |style| style.w_full())
                    .style_when(move || !rows.get(), |style| style.w(px(1.0)))
                    .h(move || -> Length { px(if rows.get() { 1.0 } else { 16.0 }).into() })
                    .mx(move || -> Length { px(if rows.get() { 0.0 } else { 2.0 }).into() })
                    .my(move || -> Length { px(if rows.get() { 4.0 } else { 0.0 }).into() })
                    .bg(color(|p| p.border));
                let segments = kinds
                    .iter()
                    .map(|&(kind, index)| {
                        let item = group.item(index, move || disabled.get(), || false);
                        time::segment(context.clone(), kind, item).into_element()
                    })
                    .collect::<Vec<_>>();
                vec![
                    separator.into_element(),
                    view()
                        .flex_row()
                        .items_stretch()
                        .flex_shrink_0()
                        .children(segments)
                        .into_element(),
                ]
            })
        })
    };

    // 清除按钮:首次挂载就有值时不淡入
    let initially = show_clear.get_untracked();
    let toggled = stored(false);
    effect(move || {
        if show_clear.get() != initially {
            toggled.with(|toggled| *toggled = true);
        }
    });
    let clear = {
        let (picker, group) = (picker.clone(), group.clone());
        let clear_mounted = signal(false);
        presence_into(
            clear_mounted,
            move || show_clear.get(),
            PresenceMotion {
                tier: Tier::Fast,
                x: 0.0,
                y: 0.0,
            },
            move || initially && !toggled.with(|toggled| *toggled),
            move || {
                let item = group.item(3, || false, || false);
                let picker = picker.clone();
                let hovered = signal(false);
                let button = view()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .h_full()
                    .w(move || -> Length { px(clear_width()).into() })
                    .rounded(move || -> Length { px(look.inner_radius.get()).into() })
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .role(AccessibilityRole::Button)
                    .label("Clear")
                    .test_id("zx-date-picker-clear")
                    .text_color(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if hovered.get() {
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
                            .outline_offset(px(-1.0))
                    })
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                    .on_press(move |_: &PressEvent| {
                        // 按钮随后卸载,焦点先交回日期触发器
                        focus_date();
                        time_open.set(None);
                        picker.clear();
                    })
                    .child(glyph(Glyph::Close));
                color_transition(item.attach(button))
            },
        )
    };
    let clear = view()
        .flex_row()
        .flex_shrink_0()
        .items_stretch()
        .style_when(
            move || rows.get(),
            move |style| style.absolute().top(px(4.0)).right(px(4.0)),
        )
        .style_when(move || !rows.get(), |style| style.flex_auto().justify_end())
        // `style_when` 的样式只算一次:随状态变的尺寸一律绑闭包
        .h(move || -> Length {
            look.row_height
                .get()
                .map_or(Length::Auto, |height| px(height).into())
        })
        .child(clear);

    let inner = lit
        .attach(view(), |_| {})
        .focusable(false)
        .relative()
        // 基准宽取内容宽:`flex_1` 的 0 基准让整组量出 0 宽
        .flex_auto()
        .items_stretch()
        .style_when(move || !rows.get(), |style| style.flex_row().items_stretch())
        .style_when(move || rows.get(), |style| style.flex_col().items_start())
        .pr(move || -> Length {
            px(if rows.get() && show_clear.get() {
                clear_width()
            } else {
                0.0
            })
            .into()
        })
        .child(
            lit.follower_view()
                .bg(color(|p| p.hover))
                .rounded(move || -> Length { px(look.inner_radius.get()).into() }),
        )
        .child(date)
        .child(fields)
        .child(clear);

    let field = view()
        .flex_row()
        .items_stretch()
        .flex_shrink_0()
        .whitespace_nowrap()
        .tabular_nums()
        .rounded(radius(|r| r.control))
        .border_color(color(|p| p.border))
        .border(move || -> AbsoluteLength { px(if ghost() { 0.0 } else { 1.0 }).into() })
        .p(move || -> Length {
            px(match (ghost(), rows.get()) {
                (true, _) => 0.0,
                (false, true) => 4.0,
                (false, false) => 2.0,
            })
            .into()
        })
        .h(move || -> Length {
            if rows.get() {
                Length::Auto
            } else {
                px(sizes(Some(size())).control).into()
            }
        })
        .min_w(move || -> Length {
            px(match () {
                _ if ghost() => 0.0,
                _ if compact() => 128.0,
                _ => 160.0,
            })
            .into()
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            if !rows.get_untracked() {
                natural.set(bounds.size.width.0);
            }
        })
        .child(inner);

    let popup = date_popover(DatePopover {
        range_mode,
        explicit_locale: props.locale,
        size: props.size,
        months,
        layout,
        generation,
        presets,
        booked: props.booked,
        available: props.available,
        disabled_days: props.disabled_days,
        day_detail: props.day_detail,
        min: props.min,
        max: props.max,
        cell_size: props.cell_size,
        show_week_number: props.show_week_number,
        week_starts_on: props.week_starts_on,
        typeable,
        picker: picker.clone(),
        anchor: root,
        panel,
        restoring,
        cancel,
        typing,
    });

    let tab = tabbed;
    view()
        .element_ref(&root)
        .flex_col()
        .items_start()
        .min_w(px(0.0))
        .max_w_full()
        // 两行时仍按单行宽占位(受父宽限制),父级变宽才量得出
        .w(move || -> Length {
            if has_fields.get() && natural.get() > 0.0 {
                px(natural.get()).into()
            } else {
                Length::Auto
            }
        })
        .opacity(move || if disabled.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .text_color(color(|p| p.foreground))
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(props.aria_label.get()).filter(|label| !label.is_empty()))
        .test_id("zx-date-picker")
        .on_layout(move |bounds: &Bounds<Points>| available_width.set(bounds.size.width.0))
        .focusable(false)
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == "Tab" {
                tab.set(true);
                let tab = tab.clone();
                request_animation_frame(move |_| tab.set(false));
            }
        })
        .child(field)
        .child(popup)
}

struct DateSegment {
    placeholder: Prop<SharedString>,
    aria_label: Prop<SharedString>,
    fit_label: Prop<bool>,
    item: Item,
    input: ElementRef,
    look: Look,
    picker: Picker,
    typing: Typing,
    control: crate::field::FieldControl,
    silent: Stored<bool>,
    style: Memo<Style>,
    range_mode: Memo<bool>,
    disabled: Memo<bool>,
    today: Day,
    time_open: Signal<Option<Field>>,
}

/// 日期分段:按钮,或可键入时的输入框。
fn date_segment(args: DateSegment) -> impl Fn(bool) -> AnyElement {
    let DateSegment {
        placeholder,
        aria_label,
        fit_label,
        item,
        input,
        look,
        picker,
        typing,
        control,
        silent,
        style,
        range_mode,
        disabled,
        today,
        time_open,
    } = args;
    let item = Rc::new(item);
    let hint = computed(move || {
        let own = placeholder.get();
        if !own.is_empty() {
            own
        } else if range_mode.get() {
            "Pick dates".into()
        } else {
            "Pick a date".into()
        }
    });
    let label = typing.label;
    let value = picker.value;
    let open = picker.open;

    move |typeable: bool| {
        // 固定宽度:所有候选叠着撑开
        let sizing = dynamic(move || {
            if fit_label.get() {
                return Vec::new();
            }
            let slots = format::label_slots(
                dates_of(value.get()),
                today,
                style.get(),
                range_mode.get(),
            );
            vec![
                view()
                    .flex_row()
                    .h(px(0.0))
                    .overflow_hidden()
                    .opacity(0.0)
                    .accessibility_elements_hidden(true)
                    .children(slots.into_iter().map(|slot| {
                        view().flex_col().items_start().children(
                            // 空格槽也要占宽:单独的空格会被折叠掉,换成不间断空格
                            slot.into_iter().map(|text| {
                                let text = text.replace(' ', "\u{a0}");
                                measure(field_text(SharedString::from(text)))
                            }),
                        )
                    }))
                    .into_element(),
                measure(field_text(Prop::bind(move || hint.get()))).into_element(),
            ]
        });
        let mut sizer = view()
            .relative()
            .flex_col()
            .justify_center()
            .flex_shrink_0()
            .child(sizing);
        let icon = dynamic(move || {
            if look.variant.get() == DatePickerVariant::Ghost {
                return Vec::new();
            }
            vec![
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .text_color(color(|p| p.muted_foreground))
                    .child(glyph(Glyph::Calendar))
                    .into_element(),
            ]
        });
        let ring = signal(false);
        let body = view()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .gap(move || -> Length { px(look.gap.get()).into() })
            .px(move || -> Length { px(look.pad.get()).into() })
            .h(move || -> Length {
                look.row_height
                    .get()
                    .map_or(Length::Auto, |height| px(height).into())
            })
            .rounded(move || -> Length { px(look.inner_radius.get()).into() })
            .bg(move || -> AdaptiveColor {
                rgba(if open.get() { palette().active } else { 0 }).into()
            })
            .child(icon);

        if !typeable {
            sizer = sizer.child(
                typed(
                    text(move || {
                        let label = label.get();
                        if label.is_empty() { hint.get() } else { label }
                    }),
                    TextRole::Body,
                    Weight::NORMAL,
                )
                .whitespace_nowrap()
                .tabular_nums()
                .text_color(move || -> AdaptiveColor {
                    let p = palette();
                    rgba(if value.get().is_none() {
                        p.muted_foreground
                    } else {
                        p.foreground
                    })
                    .into()
                }),
            );
            let picker = picker.clone();
            let (focused, stated) = (control, disabled);
            let button = body
                .cursor(Cursor::Pointer)
                .focusable(move || !disabled.get())
                .disabled(move || stated.get())
                .role(AccessibilityRole::Button)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    has_popup: true,
                    disabled: disabled.get(),
                    ..AccessibilityState::default()
                })
                .optional_label(move || {
                    let text = label.get();
                    let text = if text.is_empty() { hint.get() } else { text };
                    let own = aria_label.get();
                    if own.is_empty() {
                        control.name(SharedString::default())
                    } else {
                        Some(format!("{own}: {text}").into())
                    }
                })
                .optional_accessibility_description(move || control.description())
                .focus_visible(|style| {
                    style
                        .outline(px(1.0))
                        .outline_color(color(|p| p.focus_ring))
                        .outline_offset(px(-1.0))
                })
                .on_focus(move || focused.set_focused(true))
                .on_blur(move || focused.set_focused(false))
                .test_id("zx-date-picker-date")
                .on_press(move |_: &PressEvent| {
                    time_open.set(None);
                    picker.toggle();
                })
                .child(sizer);
            return color_transition(item.attach(button)).into_element();
        }

        let shown = typing.shown;
        let (changed, submitted, pressed, escaped) = (
            typing.clone(),
            typing.clone(),
            picker.clone(),
            typing.clone(),
        );
        let focusing = picker.clone();
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            if open.get() || escaped.dirty.get() {
                let typing = escaped.clone();
                on_key_with(
                    "escape",
                    KeyOptions {
                        when: When::Always,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        typing.reset();
                        (typing.picker.set_open)(false);
                    },
                );
            }
        });
        let field = editor_text(nsh_core::element::input())
            .element_ref(&input)
            .absolute()
            .inset(px(0.0))
            .tabular_nums()
            .value(move || shown.get())
            .placeholder(move || hint.get().to_string())
            .select_text_on_focus(true)
            .auto_correct(false)
            .auto_capitalize(AutoCapitalize::None)
            .submit_behavior(SubmitBehavior::Submit)
            .disabled(move || disabled.get())
            .test_id("zx-date-picker-date")
            .role(AccessibilityRole::Combobox)
            .optional_label(move || {
                let own = aria_label.get();
                control
                    .name(own)
                    .or_else(|| Some(SharedString::from("Date")))
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open.get()),
                has_popup: true,
                disabled: disabled.get(),
                ..AccessibilityState::default()
            })
            .on_change(move |text: &str| changed.edit(text))
            .on_submit(move |_: &str| {
                submitted.commit();
                (submitted.picker.set_open)(false);
            })
            .on_focus(move || {
                focused.set(true);
                control.set_focused(true);
                ring.set(input_modality() == Some(InputModality::Keyboard));
                if !silent.with(|silent| *silent) {
                    time_open.set(None);
                    (focusing.set_open)(true);
                }
            })
            .on_blur(move || {
                focused.set(false);
                control.set_focused(false);
                ring.set(false);
            })
            .on_press(move |_: &PressEvent| (pressed.set_open)(true));
        sizer = sizer
            .child(measure(field_text(Prop::bind(move || {
                SharedString::from(shown.get())
            }))))
            .child(measure(field_text(Prop::bind(move || hint.get()))))
            .child(view().opacity(0.0).child(field_text(SharedString::from(" "))))
            .child(field);
        let body = body
            .cursor(Cursor::Text)
            .outline(px(1.0))
            .outline_offset(px(-1.0))
            .outline_color(move || -> AdaptiveColor {
                rgba(if ring.get() { palette().focus_ring } else { 0 }).into()
            })
            .focusable(false)
            .on_press(move |_: &PressEvent| input.focus())
            .child(sizer);
        color_transition(item.attach(body)).into_element()
    }
}

struct DatePopover {
    range_mode: Memo<bool>,
    explicit_locale: Prop<SharedString>,
    size: Prop<Option<Size>>,
    months: Memo<u32>,
    layout: Signal<CalendarOrientation>,
    generation: Signal<u32>,
    presets: Memo<DatePresets>,
    booked: Prop<DateMatchers>,
    available: Prop<Option<DateMatchers>>,
    disabled_days: Prop<DateMatchers>,
    day_detail: Prop<DayDetails>,
    min: Prop<Option<u32>>,
    max: Prop<Option<u32>>,
    cell_size: Prop<Option<f32>>,
    show_week_number: Prop<bool>,
    week_starts_on: Prop<Option<u32>>,
    typeable: Memo<bool>,
    picker: Picker,
    anchor: ElementRef,
    panel: ElementRef,
    restoring: Rc<Cell<bool>>,
    cancel: Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>,
    typing: Typing,
}

fn date_popover(args: DatePopover) -> impl IntoElement {
    let available_height = signal(STACKED_MAX);
    let open = args.picker.open;
    let anchor = args.anchor;
    let close = {
        let set_open = args.picker.set_open.clone();
        Rc::new(move || set_open(false))
    };
    let DatePopover {
        range_mode,
        explicit_locale,
        size,
        months,
        layout,
        generation,
        presets,
        booked,
        available,
        disabled_days,
        day_detail,
        min,
        max,
        cell_size,
        show_week_number,
        week_starts_on,
        typeable,
        picker,
        panel,
        restoring,
        cancel,
        typing,
        ..
    } = args;
    let shown = {
        let (typed, draft, value) = (picker.typed, picker.draft, picker.value);
        computed(move || {
            typed
                .get()
                .or_else(|| draft.get().map(|from| span(from, None)))
                .or_else(|| value.get())
        })
    };

    popover(
        Popover {
            open,
            close,
            anchor,
            hole: anchor,
            available: available_height,
            initial_focus: element_ref(),
            trigger: element_ref(),
        },
        radius(|r| r.container.min(12.0)),
        move || {
            let stacked = computed(move || {
                months.get() == 2 && layout.get() == CalendarOrientation::Vertical
            });
            let slot = CalendarSlot {
                restoring: restoring.clone(),
                cancel: cancel.clone(),
                keyboard: input_modality() == Some(InputModality::Keyboard),
            };
            // `Escape` 先给内容:范围拾取中只撤销,键入的草稿丢弃而不是提交
            if let Some(claim) = use_context::<EscapeClaim>() {
                let (draft, cancel, typing) = (picker.draft, cancel.clone(), typing.clone());
                *claim.0.borrow_mut() = Some(Rc::new(move || {
                    if draft.get_untracked().is_some() {
                        let cancel = cancel.borrow().clone();
                        return cancel.is_some_and(|cancel| cancel());
                    }
                    if !typing.dirty.get_untracked() {
                        return false;
                    }
                    typing.reset();
                    (typing.picker.set_open)(false);
                    true
                }));
            }
            let (month, picking) = (picker.month, picker.clone());
            let restoring = restoring.clone();
            let grid = dynamic(move || {
                generation.get();
                let picking = picking.clone();
                let restoring = restoring.clone();
                let slot = slot.clone();
                untracked(|| {
                    provide_context(slot);
                    calendar()
                        .mode(if range_mode.get_untracked() {
                            CalendarMode::Range
                        } else {
                            CalendarMode::Single
                        })
                        .required(!range_mode.get_untracked())
                        .value(Prop::bind(move || Selection::value(shown.get())))
                        .month(Prop::bind(move || Some(month.get().iso().into())))
                        .on_month_change(move |next: &SharedString| {
                            if let Some(next) = Day::parse(next) {
                                month.set(next);
                            }
                        })
                        .number_of_months(Prop::bind(move || months.get()))
                        .orientation(Prop::bind(move || layout.get()))
                        .booked(booked)
                        .available(available)
                        .disabled(disabled_days)
                        .day_detail(day_detail)
                        .min(min)
                        .max(max)
                        .cell_size(cell_size)
                        .show_week_number(show_week_number)
                        .week_starts_on(week_starts_on)
                        .locale(Prop::bind(move || {
                            let own = explicit_locale.get();
                            if own.is_empty() {
                                SharedString::from("en-US")
                            } else {
                                own
                            }
                        }))
                        .size(size)
                        .auto_focus(!typeable.get_untracked())
                        .on_value_change(move |next: &CalendarValue| {
                            picking.pick(next.selection(), restoring.get())
                        })
                        .into_element()
                })
            });
            let picked = picker.clone();
            let shortcuts = dynamic(move || {
                let presets = presets.get();
                if presets.0.is_empty() {
                    return Vec::new();
                }
                let picked = picked.clone();
                untracked(|| {
                    vec![preset_column(presets.0, picked, stacked).into_element()]
                })
            });
            let content = view()
                .element_ref(&panel)
                .p(px(POPUP_PAD))
                .items_stretch()
                .style_when(move || !stacked.get(), |style| style.flex_row_reverse())
                .style_when(move || stacked.get(), |style| style.flex_col())
                .child(grid)
                .child(shortcuts);
            scroll()
                .max_h(move || -> Length {
                    px(if stacked.get() {
                        STACKED_MAX.min(available_height.get())
                    } else {
                        4096.0
                    })
                    .into()
                })
                .child(content)
        },
    )
}

/// 预设列:并排时在日历起始侧,堆叠时在下方。
fn preset_column(
    presets: Vec<DatePreset>,
    picker: Picker,
    stacked: Memo<bool>,
) -> impl IntoElement {
    let group = group();
    let lit = highlight(group.clone());
    let value = picker.value;
    let buttons = presets
        .into_iter()
        .enumerate()
        .map(|(index, preset)| {
            let from = Day::parse(&preset.range.from);
            let to = preset.range.to.as_deref().and_then(Day::parse);
            let selected = computed(move || {
                value.get().is_some_and(|value| {
                    matches!(value, Selection::Span(range) if Some(range.from) == from && range.to == to)
                })
            });
            let item = group.item(index, || false, || false);
            let picker = picker.clone();
            let (focusing, blurring) = (lit.clone(), lit.clone());
            let lit = lit.clone();
            let highlighted = computed(move || lit.active() == Some(index));
            let weight = move || {
                if selected.get() {
                    Weight::SEMIBOLD
                } else {
                    Weight::NORMAL
                }
            };
            let label = preset.label.clone();
            let caption = dynamic(move || {
                typed(text(label.clone()), TextRole::Body, weight())
                    .whitespace_nowrap()
                    .text_color(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if selected.get() || highlighted.get() {
                            p.foreground
                        } else {
                            p.muted_foreground
                        })
                        .into()
                    })
                    .into_element()
            });
            let button = view()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .h(move || -> Length { px(sizes(None).control).into() })
                .px(move || -> Length {
                    px(if current_size() == Size::Compact { 6.0 } else { 8.0 }).into()
                })
                .rounded(move || -> Length { px(radii().item.min(8.0)).into() })
                .cursor(Cursor::Pointer)
                .focusable(true)
                .role(AccessibilityRole::Button)
                .accessibility_state(move || AccessibilityState {
                    selected: selected.get(),
                    ..AccessibilityState::default()
                })
                .focus_visible(|style| {
                    style
                        .outline(px(1.0))
                        .outline_color(color(|p| p.focus_ring))
                        .outline_offset(px(-1.0))
                })
                .on_focus(move || {
                    if input_modality() == Some(InputModality::Keyboard) {
                        focusing.set(Some(index));
                    }
                })
                .on_blur(move || blurring.set(None))
                .on_press(move |_: &PressEvent| {
                    if let (Some(from), Some(to)) = (from, to) {
                        picker.preset(from, to);
                    }
                })
                .child(caption);
            color_transition(item.attach(button))
        })
        .collect::<Vec<_>>();
    lit.attach(view(), |_| {})
        .focusable(false)
        .relative()
        .flex_col()
        .flex_shrink_0()
        .gap(px(2.0))
        .p(px(POPUP_PAD))
        .border_color(color(|p| p.border))
        .style_when(
            move || !stacked.get(),
            |style| {
                let style = style.w(px(PRESETS_WIDTH));
                if layout_rtl() {
                    style.border_l_1()
                } else {
                    style.border_r_1()
                }
            },
        )
        .style_when(
            move || stacked.get(),
            |style| style.mt(px(4.0)).border_t_1(),
        )
        .role(AccessibilityRole::Group)
        .label("Presets")
        .child(
            lit.follower_view()
                .bg(color(|p| p.hover))
                .rounded(move || -> Length { px(radii().item.min(8.0)).into() }),
        )
        .children(buttons)
}
