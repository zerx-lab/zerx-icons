//! DatePicker:日期分段加可选的时间分段,日历和时间列表在弹层里;行为见
//! `components/date-picker/craft.md`。
//!
//! ```ignore
//! let picker = DatePicker::new()
//!     .mode(CalendarMode::Range)
//!     .presets([DatePreset::new("Next 7 days", today, date::add_days(today, 6))])
//!     .on_value_change(|_, value| println!("{value:?}"))
//!     .mount(doc, parent);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	sheet,
	ui::{Document, Event, EventKind, Key, NodeId, Sheet, Tag, TimerId},
};
pub use jiff::civil::Time;

use crate::{
	calendar::{self, Calendar, CalendarMode, CalendarOrientation, DayDetail, Detail},
	date::{self, Availability, CalendarValue, Date, DateMatchers, HourCycle, LabelPart, Locale},
	glyphs::Glyph,
	popover::Popover,
	primitives::{Highlight, PresenceKind, Tier, presence, press, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("date_picker.css");

/// 选完后停一下让人看到落点再关。
const CLOSE_HOLD_MS: f64 = 200.0;
const LAST_MINUTE: u16 = 23 * 60 + 59;

/* ── 公开类型 ── */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerVariant {
	#[default]
	Outline,
	Ghost,
}

/// 起止时间。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeRange {
	pub start: Time,
	pub end:   Time,
}

impl TimeRange {
	pub fn new(start: Time, end: Time) -> Self {
		Self { start, end }
	}
}

/// 范围弹层左侧的快捷项。
#[derive(Clone, Debug)]
pub struct DatePreset {
	pub label: String,
	pub from:  Date,
	pub to:    Date,
}

impl DatePreset {
	pub fn new(label: impl Into<String>, from: Date, to: Date) -> Self {
		Self { label: label.into(), from, to }
	}
}

/// 下一个周六到周日;今天是周六就从今天起。
pub fn weekend_range(today: Date) -> (Date, Date) {
	let from = date::add_days(today, i32::from((6 + 7 - date::weekday(today)) % 7));
	(from, date::add_days(from, 1))
}

/* ── 时间 ── */

fn minutes_of(time: Time) -> u16 {
	time.hour() as u16 * 60 + time.minute() as u16
}

fn time_of(minutes: i32) -> Time {
	let minutes = minutes.clamp(0, i32::from(LAST_MINUTE));
	Time::constant((minutes / 60) as i8, (minutes % 60) as i8, 0, 0)
}

/// `930`、`11:30am`、`9pm`、`9h` 等;认不出返回 `None`。
pub fn parse_time(text: &str) -> Option<Time> {
	let text: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
	let (body, suffix) = ["am", "pm", "a", "p"]
		.iter()
		.find_map(|s| text.strip_suffix(s).map(|body| (body, Some(s.as_bytes()[0]))))
		.unwrap_or((text.as_str(), None));
	let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
	let (hour, minute) = match body.find([':', '.', 'h']) {
		Some(at) => {
			let (hour, minute) = (&body[..at], &body[at + 1..]);
			if !digits(hour) || hour.len() > 2 || !(minute.is_empty() || digits(minute) && minute.len() == 2)
			{
				return None;
			}
			(hour, minute)
		},
		None if digits(body) && body.len() <= 4 => {
			body.split_at(if body.len() > 2 { body.len() - 2 } else { body.len() })
		},
		None => return None,
	};
	let mut hour: i32 = hour.parse().ok()?;
	let minute: i32 = if minute.is_empty() { 0 } else { minute.parse().ok()? };
	if minute > 59 {
		return None;
	}
	match suffix {
		Some(suffix) => {
			if !(1..=12).contains(&hour) {
				return None;
			}
			hour = hour % 12 + if suffix == b'p' { 12 } else { 0 };
		},
		None if hour > 23 => return None,
		None => {},
	}
	Some(time_of(hour * 60 + minute))
}

pub fn format_duration(minutes: u16) -> String {
	match (minutes / 60, minutes % 60) {
		(0, rest) => format!("{rest}min"),
		(hours, 0) => format!("{hours}h"),
		(hours, rest) => format!("{hours}h {rest}min"),
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
	minutes:  u16,
	/// 结束时间列表里相对开始的分钟数。
	duration: Option<u16>,
}

fn time_slots(step: u16) -> Vec<Slot> {
	(0..=LAST_MINUTE)
		.step_by(usize::from(step))
		.map(|minutes| Slot { minutes, duration: None })
		.collect()
}

/// 结束时间:从 `start + step` 起到 23:59;没有开始时间时以向下取整到 step 的当前时间为基准。
fn end_slots(start: Option<Time>, step: u16, now: Time) -> Vec<Slot> {
	let base = start.map_or_else(|| minutes_of(now) / step * step, minutes_of);
	let mut slots: Vec<Slot> = (base.saturating_add(step)..=LAST_MINUTE)
		.step_by(usize::from(step))
		.map(|minutes| Slot { minutes, duration: Some(minutes - base) })
		.collect();
	if slots.is_empty() {
		slots.push(Slot { minutes: LAST_MINUTE, duration: Some(LAST_MINUTE - base) });
	}
	slots
}

fn nearest_slot(slots: impl Iterator<Item = u16>, target: u16) -> Option<usize> {
	// 距离相同时取靠前的一行。
	slots.enumerate().min_by_key(|&(i, minutes)| (minutes.abs_diff(target), i)).map(|(i, _)| i)
}

/// 改开始时间保持时长;先选结束时间时开始取它前一小时;结束不晚于开始则忽略。
fn set_range_time(range: Option<TimeRange>, end: bool, time: Time) -> Option<TimeRange> {
	let minutes = i32::from(minutes_of(time));
	if !end {
		let length = range.map_or(60, |r| {
			i32::from(minutes_of(r.end)) - i32::from(minutes_of(r.start))
		});
		return Some(TimeRange { start: time, end: time_of(minutes + length) });
	}
	let start = range.map_or((minutes - 60).max(0), |r| i32::from(minutes_of(r.start)));
	if minutes > start { Some(TimeRange { start: time_of(start), end: time }) } else { range }
}

/* ── 日期文字 ── */

fn label_parts(locale: Locale, date: Date, range: bool, with_year: bool) -> Vec<LabelPart> {
	if range { locale.short_parts(date, with_year) } else { locale.day_parts(date, with_year) }
}

fn join(parts: &[LabelPart]) -> String {
	parts.iter().map(LabelPart::text).collect()
}

/// `Wed Oct 21`、`Oct 21 → Oct 24`;不在当前年时带年。
fn date_label(value: CalendarValue, today: Date, locale: Locale) -> String {
	let other = |date: Date| date.year() != today.year();
	match value {
		CalendarValue::Single(date) => join(&label_parts(locale, date, false, other(date))),
		CalendarValue::Range { from, to } => {
			let with_year = other(from) || to.is_some_and(other);
			let text = |date| join(&label_parts(locale, date, true, with_year));
			match to {
				Some(to) => format!("{} → {}", text(from), text(to)),
				None => format!("{} →", text(from)),
			}
		},
	}
}

/// 解析一天;不存在的日期或认不出的写法返回 `None`。
pub fn parse_date_input(text: &str, today: Date, locale: &str) -> Option<Date> {
	parse_date(text, today, Locale::parse(locale))
}

fn parse_date(text: &str, today: Date, locale: Locale) -> Option<Date> {
	let input = text.to_lowercase().replace(',', " ");
	let words: Vec<&str> = input.split_whitespace().collect();
	let number = |s: &str| {
		(!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
			.then(|| s.parse::<u16>().ok())
			.flatten()
	};
	let build = |year: u16, month: u16, day: u16| {
		date::date(i16::try_from(year).ok()?, i8::try_from(month).ok()?, i8::try_from(day).ok()?)
	};
	let this_year = today.year() as u16;
	if let [word] = words[..] {
		let relative = match word {
			"yesterday" => Some(-1),
			"today" => Some(0),
			"tomorrow" => Some(1),
			_ => None,
		};
		if let Some(offset) = relative {
			return Some(date::add_days(today, offset));
		}
		let iso: Vec<&str> = word.split('-').collect();
		if let [y, m, d] = iso[..]
			&& y.len() == 4
			&& m.len() <= 2
			&& d.len() <= 2
		{
			return build(number(y)?, number(m)?, number(d)?);
		}
		let slashed: Vec<&str> = word.split(['/', '.']).collect();
		if let [first, second, rest @ ..] = &slashed[..]
			&& first.len() <= 2
			&& second.len() <= 2
			&& rest.len() <= 1
			&& let (Some(first), Some(second)) = (number(first), number(second))
		{
			let (month, day) = if locale.month_first() { (first, second) } else { (second, first) };
			let year = match rest.first() {
				Some(y) if y.len() == 4 => number(y)?,
				Some(y) if y.len() == 2 => number(y)? + 2000,
				Some(_) => return None,
				None => this_year,
			};
			return build(year, month, day);
		}
	}
	let (mut month, mut day, mut year) = (0, 0, 0);
	for word in words {
		let ordinal = ["st", "nd", "rd", "th", "."]
			.iter()
			.find_map(|s| word.strip_suffix(s))
			.unwrap_or(word);
		match number(ordinal) {
			Some(n) if ordinal.len() <= 2 && day == 0 && n > 0 => day = n,
			_ if word.len() == 4 && year == 0 && number(word).is_some() => year = number(word)?,
			_ => {
				let clean = word.strip_suffix('.').unwrap_or(word);
				match locale.month_index(clean).filter(|_| month == 0) {
					Some(found) => month = found as u16 + 1,
					None if locale.is_weekday_name(clean) => {},
					None => return None,
				}
			},
		}
	}
	(month > 0 && day > 0).then(|| build(if year > 0 { year } else { this_year }, month, day))?
}

/// 两天用 `→ -> – — to` 或两侧带空格的 `-` 分隔,顺序任意;只写一天是单日范围。
fn parse_range(text: &str, today: Date, locale: Locale) -> Option<CalendarValue> {
	let text = text.to_lowercase();
	let marked = ["→", "->", "–", "—"].iter().fold(text, |text, mark| text.replace(mark, "\n"));
	let mut parts = vec![String::new()];
	for (i, piece) in marked.split('\n').enumerate() {
		if i > 0 {
			parts.push(String::new());
		}
		for word in piece.split_whitespace() {
			if word == "to" || word == "-" {
				parts.push(String::new());
			} else if let Some(part) = parts.last_mut() {
				part.push_str(word);
				part.push(' ');
			}
		}
	}
	let (from, to) = match &parts[..] {
		[one] => {
			let day = parse_date(one, today, locale)?;
			(day, day)
		},
		[from, to] => (parse_date(from, today, locale)?, parse_date(to, today, locale)?),
		_ => return None,
	};
	Some(CalendarValue::Range { from: from.min(to), to: Some(from.max(to)) })
}

/* ── 构建器 ── */

type OnValue = Rc<dyn Fn(&mut Document, Option<CalendarValue>)>;
type OnOpen = Rc<dyn Fn(&mut Document, bool)>;
type OnTime = Rc<dyn Fn(&mut Document, Option<Time>)>;
type OnRange = Rc<dyn Fn(&mut Document, Option<TimeRange>)>;

/// 日期选择器。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct DatePicker {
	mode:               CalendarMode,
	value:              Option<Option<CalendarValue>>,
	default_value:      Option<CalendarValue>,
	on_value_change:    Option<OnValue>,
	presets:            Vec<DatePreset>,
	variant:            DatePickerVariant,
	size:               Option<Size>,
	placeholder:        Option<String>,
	disabled:           bool,
	not_clearable:      bool,
	fit_label:          bool,
	typeable:           bool,
	open:               Option<bool>,
	default_open:       bool,
	on_open_change:     Option<OnOpen>,
	time:               Option<Option<Time>>,
	default_time:       Option<Option<Time>>,
	on_time_change:     Option<OnTime>,
	time_range:         Option<Option<TimeRange>>,
	default_time_range: Option<Option<TimeRange>>,
	on_range_change:    Option<OnRange>,
	step:               Option<u16>,
	hour_cycle:         Option<HourCycle>,
	locale:             Option<String>,
	number_of_months:   Option<u8>,
	orientation:        CalendarOrientation,
	availability:       Availability,
	min:                u32,
	max:                u32,
	day_detail:         Option<Detail>,
	cell_size:          Option<f32>,
	show_week_number:   bool,
	week_starts_on:     Option<u8>,
	today:              Option<Date>,
	id:                 Option<String>,
	aria_label:         Option<String>,
}

macro_rules! setters {
	($($(#[$doc:meta])* $name:ident: $ty:ty;)*) => {
		$($(#[$doc])* pub fn $name(mut self, $name: $ty) -> Self {
			self.$name = $name;
			self
		})*
	};
}

impl DatePicker {
	pub fn new() -> Self {
		Self::default()
	}

	setters! {
		mode: CalendarMode;
		variant: DatePickerVariant;
		disabled: bool;
		/// 标签区域按当前文字收缩,不按最长的日期占位。
		fit_label: bool;
		/// 日期段是文本框,可直接键入。
		typeable: bool;
		default_open: bool;
		orientation: CalendarOrientation;
		show_week_number: bool;
	}

	/// 受控的选中值;之后用 [`set_value`] 改。
	pub fn value(mut self, value: Option<CalendarValue>) -> Self {
		self.value = Some(value);
		self
	}

	pub fn default_value(mut self, value: impl Into<CalendarValue>) -> Self {
		self.default_value = Some(value.into());
		self
	}

	pub fn on_value_change(
		mut self,
		f: impl Fn(&mut Document, Option<CalendarValue>) + 'static,
	) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 只在范围模式下显示。
	pub fn presets(mut self, presets: impl IntoIterator<Item = DatePreset>) -> Self {
		self.presets = presets.into_iter().collect();
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn placeholder(mut self, text: impl Into<String>) -> Self {
		self.placeholder = Some(text.into());
		self
	}

	/// 描边样式有值时是否显示清除按钮,默认显示。
	pub fn clearable(mut self, clearable: bool) -> Self {
		self.not_clearable = !clearable;
		self
	}

	/// 受控的开合;之后用 [`set_open`] 改。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 受控的时间;调用即显示时间段。之后用 [`set_time`] 改。
	pub fn time(mut self, time: Option<Time>) -> Self {
		self.time = Some(time);
		self
	}

	/// 初始时间;调用即显示时间段,`None` 是空着。
	pub fn default_time(mut self, time: Option<Time>) -> Self {
		self.default_time = Some(time);
		self
	}

	pub fn on_time_change(mut self, f: impl Fn(&mut Document, Option<Time>) + 'static) -> Self {
		self.on_time_change = Some(Rc::new(f));
		self
	}

	/// 受控的起止时间;调用即显示两个时间段。之后用 [`set_time_range`] 改。
	pub fn time_range(mut self, range: Option<TimeRange>) -> Self {
		self.time_range = Some(range);
		self
	}

	pub fn default_time_range(mut self, range: Option<TimeRange>) -> Self {
		self.default_time_range = Some(range);
		self
	}

	pub fn on_time_range_change(
		mut self,
		f: impl Fn(&mut Document, Option<TimeRange>) + 'static,
	) -> Self {
		self.on_range_change = Some(Rc::new(f));
		self
	}

	/// 时间列表的间隔(分钟),默认 15。
	pub fn step(mut self, minutes: u16) -> Self {
		self.step = Some(minutes.max(1));
		self
	}

	pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
		self.hour_cycle = Some(cycle);
		self
	}

	/// BCP 47;内置 `en-US`、`en-GB`、`zh-CN`。
	pub fn locale(mut self, locale: &str) -> Self {
		self.locale = Some(locale.to_owned());
		self
	}

	/// 范围模式默认 2,单选默认 1。
	pub fn number_of_months(mut self, months: u8) -> Self {
		self.number_of_months = Some(months);
		self
	}

	pub fn booked(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.booked = matchers.into();
		self
	}

	pub fn available(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.available = Some(matchers.into());
		self
	}

	pub fn disabled_days(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.disabled = matchers.into();
		self
	}

	/// 范围模式最少晚数。
	pub fn min(mut self, nights: u32) -> Self {
		self.min = nights;
		self
	}

	/// 范围模式最多晚数。
	pub fn max(mut self, nights: u32) -> Self {
		self.max = nights;
		self
	}

	pub fn day_detail(mut self, f: impl Fn(Date) -> Option<DayDetail> + 'static) -> Self {
		self.day_detail = Some(Rc::new(f));
		self
	}

	pub fn cell_size(mut self, px: f32) -> Self {
		self.cell_size = Some(px);
		self
	}

	/// 0 是周日。
	pub fn week_starts_on(mut self, day: u8) -> Self {
		self.week_starts_on = Some(day % 7);
		self
	}

	pub fn today(mut self, today: Date) -> Self {
		self.today = Some(today);
		self
	}

	/// 日期段的 `id`,配外部 `<label for>` 用。
	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.aria_label = Some(label.into());
		self
	}

	/// 返回根元素,[`value`]、[`set_value`] 等用它指代这个选择器。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		mount(self, doc, parent)
	}
}

/* ── 实例 ── */

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
	Time,
	Start,
	End,
}

impl Field {
	const fn name(self) -> &'static str {
		match self {
			Self::Time => "Time",
			Self::Start => "Start time",
			Self::End => "End time",
		}
	}

	const fn placeholder(self) -> &'static str {
		match self {
			Self::Time => "Time",
			Self::Start => "Start",
			Self::End => "End",
		}
	}

	const fn attr(self) -> &'static str {
		match self {
			Self::Time => "time",
			Self::Start => "start",
			Self::End => "end",
		}
	}
}

struct TimeField {
	field:    Field,
	segment:  NodeId,
	input:    NodeId,
	/// 占位里跟当前文字走的那一份。
	sample:   NodeId,
	duration: Option<NodeId>,
	popover:  Rc<Popover>,
	list_id:  String,
}

/// 打开着的时间列表。
struct TimeList {
	field:     usize,
	viewport:  NodeId,
	rows:      Vec<(NodeId, u16)>,
	highlight: Highlight,
	/// 回车会提交的行。
	active:    Option<usize>,
}

#[derive(Default)]
struct State {
	value:        Option<CalendarValue>,
	open:         bool,
	time:         Option<Time>,
	range:        Option<TimeRange>,
	/// 范围只定了起点。
	draft:        Option<CalendarValue>,
	/// 键入时的预览。
	typed:        Option<CalendarValue>,
	month:        Date,
	/// 弹层里的内容与日历。
	content:      Option<(NodeId, NodeId)>,
	/// 日期框里有还没提交的文字。
	dirty:        bool,
	time_dirty:   bool,
	list:         Option<TimeList>,
	clear:        Option<NodeId>,
	/// 占位按是否带年构建过。
	measured:     Option<bool>,
	/// 单行时的内容宽。
	single_width: f32,
	close_timer:  Option<TimerId>,
}

struct Inner {
	root:      NodeId,
	options:   DatePicker,
	locale:    Locale,
	cycle:     HourCycle,
	today:     Date,
	segment:   NodeId,
	/// 可键入时是 `<input>`,否则是显示标签的 `span`。
	text:      NodeId,
	sizer:     NodeId,
	/// 占位:逐段候选与提示文字;`fit_label` 的文本框只有一份当前文字。
	measure:   RefCell<Vec<NodeId>>,
	highlight: Highlight,
	fields:    Vec<TimeField>,
	popover:   Rc<Popover>,
	state:     RefCell<State>,
	/// 指针正按在某一段上:此时的聚焦不算键盘操作。
	pressing:  Cell<bool>,
	/// 最近一次输入来自键盘。
	keyboard:  Cell<bool>,
	/// 下一次聚焦是还焦点,不打开日历。
	silent:    Cell<bool>,
}

struct Handle(Rc<Inner>);

fn handle(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 当前日期值。
pub fn value(doc: &Document, root: NodeId) -> Option<CalendarValue> {
	handle(doc, root).and_then(|inner| inner.state.borrow().value)
}

/// 由程序改值,不触发回调。
pub fn set_value(doc: &mut Document, root: NodeId, value: Option<CalendarValue>) {
	if let Some(inner) = handle(doc, root) {
		inner.state.borrow_mut().value = value;
		inner.sync_calendar(doc);
		inner.refresh(doc);
	}
}

pub fn is_open(doc: &Document, root: NodeId) -> bool {
	handle(doc, root).is_some_and(|inner| inner.state.borrow().open)
}

/// 由程序开合日期弹层,不触发回调。
pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
	if let Some(inner) = handle(doc, root) {
		inner.apply_open(doc, open);
	}
}

pub fn time(doc: &Document, root: NodeId) -> Option<Time> {
	handle(doc, root).and_then(|inner| inner.state.borrow().time)
}

/// 由程序改时间,不触发回调。
pub fn set_time(doc: &mut Document, root: NodeId, time: Option<Time>) {
	if let Some(inner) = handle(doc, root) {
		inner.state.borrow_mut().time = time;
		inner.refresh(doc);
	}
}

pub fn time_range(doc: &Document, root: NodeId) -> Option<TimeRange> {
	handle(doc, root).and_then(|inner| inner.state.borrow().range)
}

/// 由程序改起止时间,不触发回调。
pub fn set_time_range(doc: &mut Document, root: NodeId, range: Option<TimeRange>) {
	if let Some(inner) = handle(doc, root) {
		inner.state.borrow_mut().range = range;
		inner.refresh(doc);
	}
}

/* ── 装载 ── */

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

fn span(doc: &mut Document, parent: NodeId, class: &str, content: &str) -> NodeId {
	let node = element(doc, parent, Tag::Span, class);
	doc.set_text(node, content);
	node
}

fn button(doc: &mut Document, parent: NodeId, class: &str) -> NodeId {
	let node = element(doc, parent, Tag::Button, class);
	doc.set_attr(node, "type", "button");
	node
}

fn icon(doc: &mut Document, parent: NodeId, glyph: Glyph) {
	let holder = element(doc, parent, Tag::Span, "zx-dp-icon");
	glyph.mount(doc, holder);
}

fn toggle(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

fn within(doc: &Document, node: NodeId, ancestor: NodeId) -> bool {
	doc.inclusive_ancestors(node).any(|n| n == ancestor)
}

fn text_input(doc: &mut Document, parent: NodeId, placeholder: &str) -> NodeId {
	let input = element(doc, parent, Tag::Input, "zx-dp-input");
	doc.set_attr(input, "type", "text");
	doc.set_attr(input, "size", "1");
	doc.set_attr(input, "role", "combobox");
	doc.set_attr(input, "autocomplete", "off");
	doc.set_attr(input, "spellcheck", "false");
	doc.set_attr(input, "placeholder", placeholder.to_owned());
	input
}

fn mount(options: DatePicker, doc: &mut Document, parent: NodeId) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let locale = options.locale.as_deref().map_or(Locale::EnUs, Locale::parse);
	let cycle = options.hour_cycle.unwrap_or_else(|| locale.hour_cycle());
	let today = options.today.unwrap_or_else(date::today);
	let range = options.mode == CalendarMode::Range;
	let outline = options.variant == DatePickerVariant::Outline;
	let has_time = !range && (options.time.is_some() || options.default_time.is_some());
	let has_range = !range
		&& !has_time
		&& (options.time_range.is_some() || options.default_time_range.is_some());

	let root = element(doc, parent, Tag::Div, "zx-date-picker");
	theme::scope_size(doc, root, options.size);
	doc.set_attr(root, "role", "group");
	doc.set_attr(root, "data-variant", if outline { "outline" } else { "ghost" });
	if let Some(label) = &options.aria_label {
		doc.set_attr(root, "aria-label", label.clone());
	}
	if options.disabled {
		doc.set_attr(root, "aria-disabled", "true");
		doc.set_attr(root, "data-disabled", true);
	}
	let highlight = Highlight::attach(doc, root);
	highlight.add_class(doc, "zx-dp-highlight");

	let hint = options
		.placeholder
		.clone()
		.unwrap_or_else(|| if range { "Pick dates" } else { "Pick a date" }.to_owned());
	let segment = if options.typeable {
		element(doc, root, Tag::Label, "zx-dp-segment")
	} else {
		button(doc, root, "zx-dp-segment")
	};
	doc.set_attr(segment, "data-kind", "date");
	highlight.add(doc, segment);
	if outline {
		icon(doc, segment, Glyph::Calendar);
	}
	let sizer = element(doc, segment, Tag::Span, "zx-dp-sizer");
	let text = if options.typeable {
		text_input(doc, sizer, &hint)
	} else {
		element(doc, sizer, Tag::Span, "zx-dp-value")
	};
	// 可键入时语义在输入框上,否则在按钮上。
	let control = if options.typeable { text } else { segment };
	doc.set_attr(control, "aria-haspopup", "dialog");
	doc.set_attr(control, "aria-expanded", "false");
	if let Some(id) = &options.id {
		doc.set_attr(control, "id", id.clone());
	}
	if options.typeable {
		match &options.aria_label {
			Some(label) => doc.set_attr(text, "aria-label", label.clone()),
			None if options.id.is_none() => doc.set_attr(text, "aria-label", "Date"),
			None => {},
		}
	}
	if options.disabled {
		doc.set_attr(control, "disabled", true);
	}

	let fields: &[Field] = if has_time {
		&[Field::Time]
	} else if has_range {
		&[Field::Start, Field::End]
	} else {
		&[]
	};
	if !fields.is_empty() {
		let separator = element(doc, root, Tag::Span, "zx-dp-separator");
		doc.set_attr(separator, "aria-hidden", "true");
	}
	let parts: Vec<_> = fields
		.iter()
		.map(|&field| {
			let segment = element(doc, root, Tag::Label, "zx-dp-segment");
			doc.set_attr(segment, "data-kind", "time");
			doc.set_attr(segment, "data-field", field.attr());
			highlight.add(doc, segment);
			icon(doc, segment, if field == Field::End { Glyph::ArrowRight } else { Glyph::Clock });
			let sizer = element(doc, segment, Tag::Span, "zx-dp-sizer");
			// 上下午各一个两位小时,撑住最宽的写法。
			for minutes in [600, 1320, 720, 0] {
				let sample = span(doc, sizer, "zx-dp-measure", &locale.format_time(minutes, cycle));
				doc.set_attr(sample, "aria-hidden", "true");
			}
			let hint_sample = span(doc, sizer, "zx-dp-measure", field.placeholder());
			doc.set_attr(hint_sample, "aria-hidden", "true");
			let sample = span(doc, sizer, "zx-dp-measure", "");
			doc.set_attr(sample, "aria-hidden", "true");
			let input = text_input(doc, sizer, field.placeholder());
			doc.set_attr(input, "aria-label", field.name());
			doc.set_attr(input, "aria-expanded", "false");
			doc.set_attr(input, "aria-autocomplete", "list");
			if options.disabled {
				doc.set_attr(input, "disabled", true);
			}
			let duration = (field == Field::End).then(|| span(doc, segment, "zx-dp-duration", ""));
			(field, segment, input, sample, duration)
		})
		.collect();

	let popover = Popover::mount(doc, root, root, "zx-date-picker-popover", move |doc| {
		if let Some(inner) = handle(doc, root) {
			inner.request_open(doc, false);
		}
	});
	let fields: Vec<TimeField> = parts
		.into_iter()
		.enumerate()
		.map(|(index, (field, segment, input, sample, duration))| {
			let popover = Popover::mount(doc, root, segment, "zx-date-picker-times", move |doc| {
				if let Some(inner) = handle(doc, root) {
					inner.close_list(doc, index);
				}
			});
			popover.set_anchor(segment, root);
			TimeField {
				field,
				segment,
				input,
				sample,
				duration,
				popover,
				list_id: crate::input::unique_id(doc),
			}
		})
		.collect();

	let value = options.value.unwrap_or(options.default_value);
	let state = State {
		value,
		time: options.time.or(options.default_time).flatten(),
		range: options.time_range.or(options.default_time_range).flatten(),
		month: value.map_or(today, CalendarValue::start).first_of_month(),
		..State::default()
	};
	let initial_open = options.open.unwrap_or(options.default_open);
	let inner = Rc::new(Inner {
		root,
		locale,
		cycle,
		today,
		segment,
		text,
		sizer,
		measure: RefCell::default(),
		highlight,
		fields,
		popover,
		state: RefCell::new(state),
		pressing: Cell::new(false),
		keyboard: Cell::new(false),
		silent: Cell::new(false),
		options,
	});
	doc.set_state(root, Handle(inner.clone()));
	inner.refresh(doc);
	listen(doc, &inner);

	if !inner.fields.is_empty() {
		let relayout = move |doc: &mut Document| {
			if let Some(inner) = handle(doc, root) {
				inner.relayout_rows(doc);
			}
		};
		resize::watch(doc, parent, relayout);
		resize::watch(doc, root, relayout);
	}
	if initial_open {
		doc.after_layout(root, move |doc| {
			if let Some(inner) = handle(doc, root) {
				inner.apply_open(doc, true);
			}
		});
	}
	root
}

fn listen(doc: &mut Document, inner: &Rc<Inner>) {
	let root = inner.root;
	let on = |doc: &mut Document, node: NodeId, kind: EventKind, f: fn(&Rc<Inner>, &mut Document, &mut Event)| {
		doc.on(node, kind, move |doc, ev| {
			if let Some(inner) = handle(doc, root) {
				f(&inner, doc, ev);
			}
		});
	};
	on(doc, root, EventKind::PointerDown, |inner, doc, ev| {
		inner.keyboard.set(false);
		// 按在字段自己的图标、内边距、时长上不算离开输入框。
		let inputs = inner
			.fields
			.iter()
			.map(|f| (f.segment, f.input))
			.chain(inner.options.typeable.then_some((inner.segment, inner.text)));
		for (segment, input) in inputs {
			if within(doc, ev.target, segment) {
				inner.pressing.set(true);
				if ev.target != input && doc.focused() == Some(input) {
					ev.keep_focus();
				}
			}
		}
	});
	on(doc, root, EventKind::KeyDown, |inner, _, _| {
		inner.keyboard.set(true);
		inner.pressing.set(false);
	});
	on(doc, root, EventKind::Click, |inner, doc, ev| inner.click(doc, ev.target));

	if inner.options.typeable {
		let input = inner.text;
		on(doc, input, EventKind::Focus, |inner, doc, _| {
			inner.mark_keyboard(doc, inner.text);
			doc.select_input(inner.text);
			if !inner.silent.replace(false) {
				inner.request_open(doc, true);
			}
		});
		on(doc, input, EventKind::Input, |inner, doc, _| inner.draft_typed(doc));
		on(doc, input, EventKind::KeyDown, |inner, doc, ev| match ev.key {
			Some(Key::Enter) => {
				ev.prevent();
				inner.commit_date(doc);
				inner.request_open(doc, false);
			},
			Some(Key::Escape) => {
				let (open, dirty) = {
					let state = inner.state.borrow();
					(state.open, state.dirty)
				};
				if open || dirty {
					ev.prevent();
					ev.stop();
					inner.discard_draft(doc);
					inner.request_open(doc, false);
				}
			},
			_ => {},
		});
		on(doc, input, EventKind::Blur, |inner, doc, _| {
			let root = inner.root;
			doc.after_for(root, 0.0, move |doc| {
				let Some(inner) = handle(doc, root) else { return };
				// 焦点进了日历时草稿保留,弹层关上才提交。
				if !doc.focused().is_some_and(|f| within(doc, f, inner.popover.panel) || f == inner.text) {
					inner.commit_date(doc);
				}
			});
		});
	}

	for (index, field) in inner.fields.iter().enumerate() {
		let input = field.input;
		let on = |doc: &mut Document, kind: EventKind, f: fn(&Rc<Inner>, &mut Document, &mut Event, usize)| {
			doc.on(input, kind, move |doc, ev| {
				if let Some(inner) = handle(doc, root) {
					f(&inner, doc, ev, index);
				}
			});
		};
		on(doc, EventKind::Focus, |inner, doc, _, index| {
			let input = inner.fields[index].input;
			inner.mark_keyboard(doc, input);
			doc.select_input(input);
			inner.open_list(doc, index);
		});
		on(doc, EventKind::Click, |inner, doc, _, index| inner.open_list(doc, index));
		on(doc, EventKind::Input, |inner, doc, _, index| {
			inner.state.borrow_mut().time_dirty = true;
			doc.set_attr(inner.fields[index].input, "data-draft", true);
			inner.fields[index].duration.inspect(|&d| doc.add_class(d, "zx-dp-hidden"));
			inner.open_list(doc, index);
			inner.locate(doc, index, None);
		});
		on(doc, EventKind::KeyDown, Inner::time_key);
		on(doc, EventKind::Blur, |inner, doc, _, index| {
			inner.commit_time(doc, index, None);
			inner.close_list(doc, index);
		});
	}
}

impl Inner {
	fn range_mode(&self) -> bool {
		self.options.mode == CalendarMode::Range
	}

	fn parse(&self, text: &str) -> Option<CalendarValue> {
		if self.range_mode() {
			parse_range(text, self.today, self.locale)
		} else {
			parse_date(text, self.today, self.locale).map(CalendarValue::Single)
		}
	}

	fn mark_keyboard(&self, doc: &mut Document, input: NodeId) {
		// 按下引起的聚焦不显示焦点环;还焦点沿用最近一次输入方式。
		let keyboard =
			!self.pressing.replace(false) && (!self.silent.get() || self.keyboard.get());
		toggle(doc, input, "data-keyboard", keyboard);
	}

	fn click(self: &Rc<Self>, doc: &mut Document, target: NodeId) {
		self.pressing.set(false);
		if self.options.disabled {
			return;
		}
		let clear = self.state.borrow().clear;
		if let Some(clear) = clear
			&& within(doc, target, clear)
		{
			self.cancel_close(doc);
			// 按钮随后卸载,焦点先交回日期段。
			self.focus_date(doc);
			self.clear(doc);
		} else if within(doc, target, self.segment) {
			if !self.options.typeable {
				self.cancel_close(doc);
				let open = self.state.borrow().open;
				self.request_open(doc, !open);
			} else {
				if doc.focused() != Some(self.text) {
					self.pressing.set(true);
					doc.focus(self.text);
				}
				self.request_open(doc, true);
			}
		} else if let Some(field) = self.fields.iter().find(|f| within(doc, target, f.segment))
			&& target != field.input
			&& doc.focused() != Some(field.input)
		{
			self.pressing.set(true);
			doc.focus(field.input);
		}
	}

	/// 把焦点交回日期段,不因此打开日历。
	fn focus_date(&self, doc: &mut Document) {
		let target = self.return_target();
		if doc.focused() != Some(target) {
			self.silent.set(self.options.typeable);
			doc.focus(target);
		}
	}

	fn return_target(&self) -> NodeId {
		if self.options.typeable { self.text } else { self.segment }
	}

	fn clear(self: &Rc<Self>, doc: &mut Document) {
		{
			let mut state = self.state.borrow_mut();
			state.draft = None;
			state.typed = None;
			state.dirty = false;
		}
		doc.remove_attr(self.text, "data-draft");
		self.report_value(doc, None);
		if self.fields.iter().any(|f| f.field == Field::Time) {
			self.report_time(doc, None);
		}
		if self.fields.iter().any(|f| f.field == Field::Start) {
			self.report_range(doc, None);
		}
	}

	/* ── 回报 ── */

	fn report_value(self: &Rc<Self>, doc: &mut Document, value: Option<CalendarValue>) {
		let changed = self.state.borrow().value != value;
		if self.options.value.is_none() {
			self.state.borrow_mut().value = value;
		}
		self.sync_calendar(doc);
		self.refresh(doc);
		if changed && let Some(f) = self.options.on_value_change.clone() {
			f(doc, value);
		}
	}

	fn report_time(self: &Rc<Self>, doc: &mut Document, time: Option<Time>) {
		let changed = self.state.borrow().time != time;
		if self.options.time.is_none() {
			self.state.borrow_mut().time = time;
		}
		self.refresh(doc);
		if changed && let Some(f) = self.options.on_time_change.clone() {
			f(doc, time);
		}
	}

	fn report_range(self: &Rc<Self>, doc: &mut Document, range: Option<TimeRange>) {
		let changed = self.state.borrow().range != range;
		if self.options.time_range.is_none() {
			self.state.borrow_mut().range = range;
		}
		self.refresh(doc);
		if changed && let Some(f) = self.options.on_range_change.clone() {
			f(doc, range);
		}
	}

	/* ── 开合 ── */

	fn cancel_close(&self, doc: &mut Document) {
		let timer = self.state.borrow_mut().close_timer.take();
		if let Some(timer) = timer {
			doc.cancel_timer_for(self.root, timer);
		}
	}

	/// 使用者开合:受控时只通知。
	fn request_open(self: &Rc<Self>, doc: &mut Document, open: bool) {
		if self.state.borrow().open == open || open && self.options.disabled {
			return;
		}
		if self.options.open.is_none() {
			self.apply_open(doc, open);
		}
		if let Some(f) = self.options.on_open_change.clone() {
			f(doc, open);
		}
	}

	fn apply_open(self: &Rc<Self>, doc: &mut Document, open: bool) {
		let open = open && !self.options.disabled;
		if self.state.borrow().open == open {
			return;
		}
		self.cancel_close(doc);
		self.state.borrow_mut().open = open;
		if open {
			self.build_content(doc);
			self.popover.open(doc);
		} else {
			// 弹层关上时提交还没提交的文字。
			self.commit_date(doc);
			{
				let mut state = self.state.borrow_mut();
				state.draft = None;
				state.typed = None;
			}
			let target = self.return_target();
			if self.options.typeable
				&& doc.focused().is_some_and(|f| within(doc, f, self.popover.panel))
			{
				self.silent.set(true);
			}
			self.popover.close(doc, Some(target));
		}
		let control = self.return_target();
		doc.set_attr(control, "aria-expanded", if open { "true" } else { "false" });
		toggle(doc, self.segment, "data-open", open);
	}

	/// 弹层每次打开重新建内容:月份、排列方向按打开时决定。
	fn build_content(self: &Rc<Self>, doc: &mut Document) {
		let old = self.state.borrow_mut().content.take();
		if let Some((content, _)) = old {
			doc.remove(content);
		}
		let options = &self.options;
		let months = options.number_of_months.unwrap_or(if self.range_mode() { 2 } else { 1 });
		let presets = self.range_mode() && !options.presets.is_empty();
		let orientation = if options.orientation != CalendarOrientation::Auto
			|| (months == 1 && !presets)
		{
			options.orientation
		} else {
			let cell = options.cell_size.unwrap_or_else(|| {
				if theme::size_of(doc, self.root) == Size::Compact { 32.0 } else { 36.0 }
			});
			let columns = if options.show_week_number { 7.75 } else { 7.0 };
			let needed =
				columns * cell * f32::from(months) + 48.0 + if presets { 152.0 } else { 0.0 };
			let window = doc.box_size(doc.root()).w;
			if window - 16.0 >= needed {
				CalendarOrientation::Horizontal
			} else {
				CalendarOrientation::Vertical
			}
		};
		toggle(
			doc,
			self.popover.panel,
			"data-stacked",
			self.range_mode() && orientation == CalendarOrientation::Vertical,
		);

		let shown = {
			let mut state = self.state.borrow_mut();
			state.month = state
				.typed
				.or(state.value)
				.map_or(self.today, CalendarValue::start)
				.first_of_month();
			state.typed.or(state.draft).or(state.value)
		};
		let month = self.state.borrow().month;
		let content = element(doc, self.popover.panel, Tag::Div, "zx-dp-layout");
		let root = self.root;
		let mut calendar = Calendar::new()
			.mode(options.mode)
			.required(!self.range_mode())
			.value(shown)
			.availability(options.availability.clone())
			.min(options.min)
			.max(options.max)
			.day_detail_shared(options.day_detail.clone())
			.number_of_months(months)
			.orientation(orientation)
			.show_week_number(options.show_week_number)
			.locale(options.locale.as_deref().unwrap_or("en-US"))
			.today(self.today)
			.default_month(month)
			.auto_focus(!options.typeable)
			.on_month_change(move |doc, month| {
				if let Some(inner) = handle(doc, root) {
					inner.state.borrow_mut().month = month;
				}
			})
			.on_value_change(move |doc, value| {
				if let Some(inner) = handle(doc, root) {
					inner.pick(doc, value);
				}
			});
		if let Some(cell) = options.cell_size {
			calendar = calendar.cell_size(cell);
		}
		if let Some(day) = options.week_starts_on {
			calendar = calendar.week_starts_on(day);
		}
		if let Some(size) = options.size {
			calendar = calendar.size(size);
		}
		let calendar = calendar.mount(doc, content);
		if presets {
			self.build_presets(doc, content);
		}
		self.state.borrow_mut().content = Some((content, calendar));
	}

	fn build_presets(self: &Rc<Self>, doc: &mut Document, parent: NodeId) {
		let group = element(doc, parent, Tag::Div, "zx-dp-presets");
		doc.set_attr(group, "role", "group");
		doc.set_attr(group, "aria-label", "Presets");
		let highlight = Highlight::attach(doc, group);
		highlight.add_class(doc, "zx-dp-preset-highlight");
		let root = self.root;
		for preset in &self.options.presets {
			let item = button(doc, group, "zx-dp-preset");
			doc.set_text(item, &preset.label);
			press::attach(doc, item);
			highlight.add(doc, item);
			let (from, to) = (preset.from, preset.to);
			doc.set_state(item, PresetRange(from, to));
			doc.on(item, EventKind::Click, move |doc, _| {
				let Some(inner) = handle(doc, root) else { return };
				let month = from.first_of_month();
				let calendar = {
					let mut state = inner.state.borrow_mut();
					state.draft = None;
					state.typed = None;
					state.month = month;
					state.content.map(|(_, calendar)| calendar)
				};
				inner.report_value(doc, Some((from, to).into()));
				if let Some(calendar) = calendar {
					calendar::set_month(doc, calendar, month);
				}
			});
		}
		self.mark_presets(doc, group);
	}

	fn mark_presets(&self, doc: &mut Document, group: NodeId) {
		let value = self.state.borrow().value;
		for item in doc.children(group).to_vec() {
			let Some(&PresetRange(from, to)) = doc.state::<PresetRange>(item) else { continue };
			let selected = value == Some((from, to).into());
			toggle(doc, item, "data-active", selected);
			doc.set_attr(item, "aria-pressed", if selected { "true" } else { "false" });
		}
	}

	/// 日历显示 预览 > 草稿 > 当前值。
	fn sync_calendar(&self, doc: &mut Document) {
		let (content, shown) = {
			let state = self.state.borrow();
			(state.content, state.typed.or(state.draft).or(state.value))
		};
		let Some((content, calendar)) = content else { return };
		calendar::set_value(doc, calendar, shown);
		for group in doc.children(content).to_vec() {
			if doc.has_class(group, "zx-dp-presets") {
				self.mark_presets(doc, group);
			}
		}
	}

	fn pick(self: &Rc<Self>, doc: &mut Document, next: Option<CalendarValue>) {
		self.discard_text(doc);
		let calendar = self.state.borrow().content.map(|(_, calendar)| calendar);
		let restoring = calendar.is_some_and(|c| calendar::is_restoring(doc, c));
		let (draft, emit, close) = match next {
			_ if restoring => (None, false, false),
			Some(CalendarValue::Single(_)) => (None, true, true),
			None => (None, true, false),
			Some(CalendarValue::Range { to: None, .. }) => (next, false, false),
			Some(CalendarValue::Range { .. }) => (None, true, true),
		};
		{
			let mut state = self.state.borrow_mut();
			state.typed = None;
			state.draft = draft;
		}
		if emit {
			self.report_value(doc, next);
		} else {
			self.sync_calendar(doc);
			self.refresh(doc);
		}
		if close {
			self.cancel_close(doc);
			let root = self.root;
			let timer = doc.after_for(root, CLOSE_HOLD_MS, move |doc| {
				if let Some(inner) = handle(doc, root) {
					inner.state.borrow_mut().close_timer = None;
					inner.request_open(doc, false);
				}
			});
			self.state.borrow_mut().close_timer = Some(timer);
		}
	}

	/* ── 键入日期 ── */

	fn draft_typed(self: &Rc<Self>, doc: &mut Document) {
		let parsed = self.parse(doc.input_value(self.text));
		let month = parsed.map(|v| v.start().first_of_month());
		{
			let mut state = self.state.borrow_mut();
			state.dirty = true;
			state.typed = parsed;
			if let Some(month) = month {
				state.month = month;
			}
		}
		doc.set_attr(self.text, "data-draft", true);
		self.request_open(doc, true);
		self.sync_calendar(doc);
		let calendar = self.state.borrow().content.map(|(_, calendar)| calendar);
		if let (Some(calendar), Some(month)) = (calendar, month) {
			calendar::set_month(doc, calendar, month);
		}
	}

	/// 丢掉草稿文字(不改值)。
	fn discard_text(&self, doc: &mut Document) {
		if !self.options.typeable {
			return;
		}
		self.state.borrow_mut().dirty = false;
		doc.remove_attr(self.text, "data-draft");
		let value = self.state.borrow().value;
		let label = value.map_or_else(String::new, |v| date_label(v, self.today, self.locale));
		doc.set_input_value(self.text, &label);
	}

	fn discard_draft(self: &Rc<Self>, doc: &mut Document) {
		self.state.borrow_mut().typed = None;
		self.discard_text(doc);
		self.sync_calendar(doc);
	}

	fn commit_date(self: &Rc<Self>, doc: &mut Document) {
		if !std::mem::take(&mut self.state.borrow_mut().dirty) {
			return;
		}
		let text = doc.input_value(self.text).trim().to_owned();
		let parsed = if text.is_empty() { None } else { self.parse(&text) };
		{
			let mut state = self.state.borrow_mut();
			state.typed = None;
			state.draft = None;
		}
		doc.remove_attr(self.text, "data-draft");
		if text.is_empty() || parsed.is_some() {
			self.report_value(doc, parsed);
		} else {
			self.sync_calendar(doc);
		}
		self.discard_text(doc);
	}

	/* ── 时间 ── */

	fn field_value(&self, field: Field) -> Option<Time> {
		let state = self.state.borrow();
		match field {
			Field::Time => state.time,
			Field::Start => state.range.map(|r| r.start),
			Field::End => state.range.map(|r| r.end),
		}
	}

	fn format(&self, time: Time) -> String {
		self.locale.format_time(minutes_of(time), self.cycle)
	}

	fn open_list(self: &Rc<Self>, doc: &mut Document, index: usize) {
		let field = &self.fields[index];
		if self.options.disabled || field.popover.is_open() {
			return;
		}
		let step = self.options.step.unwrap_or(15);
		let now = jiff::Zoned::now().time();
		let value = self.field_value(field.field);
		let start = self.state.borrow().range.map(|r| r.start);
		let (slots, fallback) = if field.field == Field::End {
			let base = start.unwrap_or(now);
			(end_slots(start, step, now), time_of(i32::from(minutes_of(base)) + 60))
		} else {
			(time_slots(step), now)
		};

		let panel = field.popover.panel;
		for child in doc.children(panel).to_vec() {
			doc.remove(child);
		}
		let viewport = element(doc, panel, Tag::Div, "zx-dp-times-viewport");
		let list = element(doc, viewport, Tag::Div, "zx-dp-times");
		doc.set_attr(list, "role", "listbox");
		doc.set_attr(list, "id", field.list_id.clone());
		doc.set_attr(list, "aria-label", field.field.name());
		let with_duration = field.field == Field::End && start.is_some();
		toggle(doc, list, "data-duration", with_duration);
		let highlight = Highlight::attach(doc, list).pointer_only();
		highlight.add_class(doc, "zx-dp-times-highlight");
		let samples: Vec<String> = {
			let mut samples: Vec<String> = [600, 1320, 720, 0]
				.iter()
				.map(|&m| self.locale.format_time(m, self.cycle))
				.collect();
			samples.sort();
			samples.dedup();
			samples
		};
		let current = value.map(minutes_of);
		let rows: Vec<(NodeId, u16)> = slots
			.iter()
			.map(|slot| {
				let row = element(doc, list, Tag::Div, "zx-dp-option");
				let id = format!("{}-{}", field.list_id, slot.minutes);
				doc.set_attr(row, "id", id);
				doc.set_attr(row, "role", "option");
				let selected = current == Some(slot.minutes);
				toggle(doc, row, "data-current", selected);
				doc.set_attr(row, "aria-selected", if selected { "true" } else { "false" });
				let sizer = element(doc, row, Tag::Span, "zx-dp-option-sizer");
				for sample in &samples {
					let node = span(doc, sizer, "zx-dp-measure", sample);
					doc.set_attr(node, "aria-hidden", "true");
				}
				span(doc, sizer, "zx-dp-option-time", &self.locale.format_time(slot.minutes, self.cycle));
				if let Some(duration) = slot.duration.filter(|_| start.is_some()) {
					span(doc, row, "zx-dp-option-duration", &format_duration(duration));
				}
				highlight.add(doc, row);
				(row, slot.minutes)
			})
			.collect();

		let root = self.root;
		// 点列表时焦点留在输入框(行间空隙和内边距也一样)。
		doc.on(viewport, EventKind::PointerDown, |_, ev| ev.keep_focus());
		doc.on(viewport, EventKind::PointerMove, move |doc, ev| {
			let Some(inner) = handle(doc, root) else { return };
			inner.hover_row(doc, index, ev.target);
		});
		doc.on(viewport, EventKind::Click, move |doc, ev| {
			let Some(inner) = handle(doc, root) else { return };
			let picked = inner.row_at(doc, ev.target);
			if let Some(minutes) = picked {
				inner.commit_time(doc, index, Some(time_of(i32::from(minutes))));
				inner.close_list(doc, index);
			}
		});
		doc.on(viewport, EventKind::Scroll, move |doc, _| fade_edges(doc, viewport));

		let target = minutes_of(value.unwrap_or(fallback));
		self.state.borrow_mut().list =
			Some(TimeList { field: index, viewport, rows, highlight, active: None });
		doc.set_attr(field.input, "aria-expanded", "true");
		doc.set_attr(field.input, "aria-controls", field.list_id.clone());
		field.duration.inspect(|&d| doc.add_class(d, "zx-dp-hidden"));
		field.popover.open(doc);
		doc.after_layout(viewport, move |doc| {
			if let Some(inner) = handle(doc, root) {
				inner.locate(doc, index, Some(target));
			}
		});
	}

	fn row_at(&self, doc: &Document, target: NodeId) -> Option<u16> {
		let state = self.state.borrow();
		let list = state.list.as_ref()?;
		doc.inclusive_ancestors(target)
			.find_map(|n| list.rows.iter().find(|(row, _)| *row == n))
			.map(|&(_, minutes)| minutes)
	}

	/// 指针悬停的行就是回车要提交的行。
	fn hover_row(&self, doc: &mut Document, index: usize, target: NodeId) {
		let found = {
			let state = self.state.borrow();
			let Some(list) = state.list.as_ref().filter(|l| l.field == index) else { return };
			doc.inclusive_ancestors(target)
				.find_map(|n| list.rows.iter().position(|(row, _)| *row == n))
				.filter(|&i| list.active != Some(i))
				.map(|i| (i, list.rows[i].0))
		};
		if let Some((at, row)) = found {
			if let Some(list) = self.state.borrow_mut().list.as_mut() {
				list.active = Some(at);
			}
			if let Some(id) = doc.attr(row, "id").and_then(|v| v.text().map(|t| t.into_owned())) {
				doc.set_attr(self.fields[index].input, "aria-activedescendant", id);
			}
		}
	}

	/// 高亮停在第 `at` 行并滚到可见处。
	fn point(&self, doc: &mut Document, at: usize, center: bool) {
		let (row, viewport, highlight, field) = {
			let mut state = self.state.borrow_mut();
			let Some(list) = state.list.as_mut() else { return };
			let Some(&(row, _)) = list.rows.get(at) else { return };
			list.active = Some(at);
			(row, list.viewport, list.highlight.clone(), list.field)
		};
		highlight.set_active(doc, Some(row));
		if let Some(id) = doc.attr(row, "id").and_then(|v| v.text().map(|t| t.into_owned())) {
			doc.set_attr(self.fields[field].input, "aria-activedescendant", id);
		}
		doc.rect(row);
		let list = doc.parent(row).unwrap_or(viewport);
		let top = doc.offset_in(row, list).y;
		let height = doc.box_size(row).h;
		let view = doc.box_size(viewport).h;
		let scroll = doc.node(viewport).scroll;
		let y = if center {
			top - (view - height) / 2.0
		} else if top - 4.0 < scroll.y {
			top - 4.0
		} else if top + height + 4.0 > scroll.y + view {
			top + height + 4.0 - view
		} else {
			scroll.y
		};
		let max = doc.max_scroll(viewport).y;
		doc.set_scroll(viewport, scroll.x, y.clamp(0.0, max));
		fade_edges(doc, viewport);
	}

	/// 高亮停在离草稿最近的一行;没有可解析的草稿时停在 `fallback` 时刻附近。
	fn locate(&self, doc: &mut Document, index: usize, fallback: Option<u16>) {
		let dirty = self.state.borrow().time_dirty;
		let typed = dirty
			.then(|| parse_time(doc.input_value(self.fields[index].input)))
			.flatten()
			.map(minutes_of);
		let at = {
			let state = self.state.borrow();
			let Some(list) = state.list.as_ref().filter(|l| l.field == index) else { return };
			typed
				.or(fallback)
				.and_then(|target| nearest_slot(list.rows.iter().map(|r| r.1), target))
		};
		if let Some(at) = at {
			self.point(doc, at, true);
		}
	}

	fn time_key(self: &Rc<Self>, doc: &mut Document, ev: &mut Event, index: usize) {
		let field = &self.fields[index];
		match ev.key {
			Some(key @ (Key::Down | Key::Up)) => {
				ev.prevent();
				if !field.popover.is_open() {
					self.open_list(doc, index);
					return;
				}
				let value = self.field_value(field.field).map(minutes_of);
				let next = {
					let state = self.state.borrow();
					let Some(list) = state.list.as_ref() else { return };
					let from = list
						.active
						.or_else(|| list.rows.iter().position(|r| Some(r.1) == value));
					let next = match (from, key) {
						(Some(i), Key::Down) => (i + 1).min(list.rows.len() - 1),
						(Some(i), _) => i.saturating_sub(1),
						(None, _) => 0,
					};
					list.rows.get(next).map(|&(_, minutes)| (next, minutes))
				};
				let Some((at, minutes)) = next else { return };
				self.point(doc, at, false);
				doc.set_input_value(field.input, &self.locale.format_time(minutes, self.cycle));
				doc.set_attr(field.input, "data-draft", true);
				self.state.borrow_mut().time_dirty = true;
				doc.select_input(field.input);
			},
			Some(Key::Enter) => {
				ev.prevent();
				let active = {
					let state = self.state.borrow();
					state
						.list
						.as_ref()
						.and_then(|l| l.active.map(|i| time_of(i32::from(l.rows[i].1))))
				};
				let typed = self.typed_time(doc, index);
				self.commit_time(doc, index, typed.or(active));
				self.close_list(doc, index);
			},
			Some(Key::Escape) => {
				if field.popover.is_open() || self.state.borrow().time_dirty {
					ev.prevent();
					ev.stop();
					self.settle_time(doc, index);
					self.close_list(doc, index);
				}
			},
			_ => {},
		}
	}

	fn typed_time(&self, doc: &Document, index: usize) -> Option<Time> {
		self.state
			.borrow()
			.time_dirty
			.then(|| parse_time(doc.input_value(self.fields[index].input)))
			.flatten()
	}

	/// 提交 `time`(没给时取键入的文字),然后输入框回到已提交的值。
	fn commit_time(self: &Rc<Self>, doc: &mut Document, index: usize, time: Option<Time>) {
		let field = self.fields[index].field;
		let time = time.or_else(|| self.typed_time(doc, index));
		let range = self.state.borrow().range;
		// 结束时间里不晚于开始的值丢弃。
		let time = time.filter(|&t| field != Field::End || range.is_none_or(|r| t > r.start));
		self.settle_time(doc, index);
		let Some(time) = time else { return };
		match field {
			Field::Time => self.report_time(doc, Some(time)),
			Field::Start => self.report_range(doc, set_range_time(range, false, time)),
			Field::End => self.report_range(doc, set_range_time(range, true, time)),
		}
	}

	fn settle_time(&self, doc: &mut Document, index: usize) {
		self.state.borrow_mut().time_dirty = false;
		let field = &self.fields[index];
		doc.remove_attr(field.input, "data-draft");
		let text = self.field_value(field.field).map_or_else(String::new, |t| self.format(t));
		doc.set_input_value(field.input, &text);
	}

	fn close_list(&self, doc: &mut Document, index: usize) {
		let field = &self.fields[index];
		if !field.popover.is_open() {
			return;
		}
		if self.state.borrow().list.as_ref().is_some_and(|l| l.field == index) {
			self.state.borrow_mut().list = None;
		}
		field.popover.close(doc, None);
		doc.set_attr(field.input, "aria-expanded", "false");
		doc.remove_attr(field.input, "aria-controls");
		doc.remove_attr(field.input, "aria-activedescendant");
		field.duration.inspect(|&d| doc.remove_class(d, "zx-dp-hidden"));
	}

	/* ── 绘制 ── */

	fn refresh(self: &Rc<Self>, doc: &mut Document) {
		let (value, time, range, dirty, time_dirty) = {
			let state = self.state.borrow();
			(state.value, state.time, state.range, state.dirty, state.time_dirty)
		};
		let label = value.map(|v| date_label(v, self.today, self.locale));
		let hint = self.options.placeholder.clone().unwrap_or_else(|| {
			if self.range_mode() { "Pick dates" } else { "Pick a date" }.to_owned()
		});
		self.measure(doc, value, label.as_deref(), &hint);
		if self.options.typeable {
			if !dirty {
				doc.set_input_value(self.text, label.as_deref().unwrap_or(""));
			}
		} else {
			doc.set_text(self.text, label.as_deref().unwrap_or(&hint));
			toggle(doc, self.text, "data-placeholder", label.is_none());
			if let Some(name) = &self.options.aria_label {
				let name = format!("{name}: {}", label.as_deref().unwrap_or(&hint));
				doc.set_attr(self.segment, "aria-label", name);
			}
		}
		for field in &self.fields {
			let value = self.field_value(field.field);
			let text = value.map_or_else(String::new, |t| self.format(t));
			doc.set_text(field.sample, &text);
			if !time_dirty || doc.focused() != Some(field.input) {
				doc.set_input_value(field.input, &text);
			}
			if let Some(duration) = field.duration {
				let text = range.map_or_else(String::new, |r| {
					format_duration(minutes_of(r.end).saturating_sub(minutes_of(r.start)))
				});
				doc.set_text(duration, &text);
			}
		}

		let has_value = value.is_some() || time.is_some() || range.is_some();
		let show = self.options.variant == DatePickerVariant::Outline
			&& !self.options.not_clearable
			&& !self.options.disabled
			&& has_value;
		let clear = self.state.borrow().clear;
		match (show, clear) {
			(true, None) => {
				let mounted = doc.is_attached(self.root) && doc.box_size(self.root).w > 0.0;
				let node = doc.create(Tag::Button);
				doc.add_class(node, "zx-dp-clear");
				doc.set_attr(node, "type", "button");
				doc.set_attr(node, "aria-label", "Clear");
				press::attach(doc, node);
				Glyph::Close.mount(doc, node);
				doc.insert_before(self.root, node, Some(self.popover.shield));
				// 首次渲染不做进场。
				if mounted {
					presence::attach(doc, node, PresenceKind::Fade, Tier::Fast);
					presence::show(doc, node);
				}
				self.highlight.add(doc, node);
				self.state.borrow_mut().clear = Some(node);
			},
			(false, Some(node)) => {
				self.state.borrow_mut().clear = None;
				if self.highlight.active() == Some(node) {
					self.highlight.clear(doc);
				}
				presence::attach(doc, node, PresenceKind::Fade, Tier::Fast);
				presence::remove(doc, node);
			},
			_ => {},
		}
	}

	/// 固定宽度的占位:每一段是一叠候选文字,叠在一格里由最宽的撑开。
	fn measure(
		&self,
		doc: &mut Document,
		value: Option<CalendarValue>,
		label: Option<&str>,
		hint: &str,
	) {
		if self.options.fit_label {
			// 文本框没有别的内容撑宽,按当前文字量。
			if !self.options.typeable {
				return;
			}
			let text = label.unwrap_or(hint);
			let node = self.measure.borrow().first().copied();
			match node {
				Some(node) => doc.set_text(node, text),
				None => {
					let node = doc.create(Tag::Span);
					doc.add_class(node, "zx-dp-measure");
					doc.set_attr(node, "aria-hidden", "true");
					doc.set_text(node, text);
					doc.insert_before(self.sizer, node, Some(self.text));
					self.measure.borrow_mut().push(node);
				},
			}
			return;
		}
		let other = |date: Date| date.year() != self.today.year();
		let with_year = value.is_some_and(|v| {
			let (from, to) = v.range();
			other(from) || to.is_some_and(other)
		});
		if self.state.borrow().measured == Some(with_year) {
			return;
		}
		self.state.borrow_mut().measured = Some(with_year);
		for node in self.measure.borrow_mut().drain(..) {
			doc.remove(node);
		}
		let range = self.range_mode();
		let template = label_parts(self.locale, self.today, range, with_year);
		let arrow = [LabelPart::Text(" → ".to_owned())];
		let parts: Vec<&LabelPart> = if range {
			template.iter().chain(&arrow).chain(&template).collect()
		} else {
			template.iter().collect()
		};
		let slots = doc.create(Tag::Span);
		doc.add_class(slots, "zx-dp-measure");
		doc.add_class(slots, "zx-dp-slots");
		for part in parts {
			let slot = element(doc, slots, Tag::Span, "zx-dp-slot");
			match part {
				LabelPart::Text(text) => {
					span(doc, slot, "zx-dp-candidate", text);
				},
				other => {
					for candidate in self.locale.candidates(other) {
						span(doc, slot, "zx-dp-candidate", candidate);
					}
				},
			}
		}
		let placeholder = doc.create(Tag::Span);
		doc.add_class(placeholder, "zx-dp-measure");
		doc.set_text(placeholder, hint);
		for node in [slots, placeholder] {
			doc.set_attr(node, "aria-hidden", "true");
			doc.insert_before(self.sizer, node, Some(self.text));
			self.measure.borrow_mut().push(node);
		}
	}

	/// 单行放不下时换两行。
	fn relayout_rows(&self, doc: &mut Document) {
		if doc.attr(self.root, "data-rows").is_none() {
			let edge = doc
				.children(self.root)
				.to_vec()
				.into_iter()
				.filter(|&n| {
					["zx-dp-segment", "zx-dp-separator", "zx-dp-clear"]
						.iter()
						.any(|class| doc.has_class(n, class))
				})
				.map(|n| doc.offset_in(n, self.root).x + doc.box_size(n).w)
				.fold(0.0, f32::max);
			let chrome = if self.options.variant == DatePickerVariant::Outline { 3.0 } else { 0.0 };
			self.state.borrow_mut().single_width = edge + chrome;
		}
		let Some(parent) = doc.parent(self.root) else { return };
		let available = doc.content_size(parent).w;
		let single = self.state.borrow().single_width;
		let rows = available > 0.0 && single - available > 0.5;
		if rows != doc.attr(self.root, "data-rows").is_some() {
			toggle(doc, self.root, "data-rows", rows);
			self.highlight.refresh(doc);
		}
	}
}

/// 快捷项按钮对应的区间。
struct PresetRange(Date, Date);

/// 列表上下还能滚时对应的一边渐隐。
fn fade_edges(doc: &mut Document, viewport: NodeId) {
	let (scroll, max) = (doc.node(viewport).scroll.y, doc.max_scroll(viewport).y);
	toggle(doc, viewport, "data-fade-start", scroll > 0.5);
	toggle(doc, viewport, "data-fade-end", scroll < max - 0.5);
}
