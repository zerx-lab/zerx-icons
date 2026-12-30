//! 日历与日期选择器用的纯函数,移植自 `packages/ui-core/src/components/date.ts`。
//!
//! 日期是 [`jiff::civil::Date`](不带时刻和时区,夏令时不会让某天消失或重复)。名称与格式
//! 内置 `en-US`、`en-GB`、`zh-CN` 三种,其他 locale 按 `en-US`。

use std::rc::Rc;

use brayer::ui::Key;
pub use jiff::civil::Date;
use jiff::Span;

/// 本地日期。
pub fn today() -> Date {
	jiff::Zoned::now().date()
}

/// 本地时间,从零点起的分钟数。
pub fn now_minutes() -> u16 {
	let now = jiff::Zoned::now();
	now.hour() as u16 * 60 + now.minute() as u16
}

/// 不存在的日期(2/30、13 月)返回 `None`。
pub fn date(year: i16, month: i8, day: i8) -> Option<Date> {
	Date::new(year, month, day).ok()
}

pub fn add_days(date: Date, days: i32) -> Date {
	date.saturating_add(Span::new().days(days))
}

/// 目标月没有这一天时落到月末(1/31 加一个月是 2/28 或 2/29)。
pub fn add_months(date: Date, months: i32) -> Date {
	date.saturating_add(Span::new().months(months))
}

/// `to` 减 `from` 的天数。
pub fn days_between(from: Date, to: Date) -> i32 {
	from.until(to).map_or(0, |span| span.get_days())
}

pub fn same_month(a: Date, b: Date) -> bool {
	a.year() == b.year() && a.month() == b.month()
}

/// `to` 所在月减 `from` 所在月。
pub fn months_between(from: Date, to: Date) -> i32 {
	(i32::from(to.year()) - i32::from(from.year())) * 12 + i32::from(to.month() - from.month())
}

/// 0 是周日。
pub fn weekday(date: Date) -> u8 {
	date.weekday().to_sunday_zero_offset() as u8
}

pub fn start_of_week(date: Date, week_starts_on: u8) -> Date {
	add_days(date, -i32::from((weekday(date) + 7 - week_starts_on) % 7))
}

pub fn end_of_week(date: Date, week_starts_on: u8) -> Date {
	add_days(start_of_week(date, week_starts_on), 6)
}

/// 覆盖整月的周,每周 7 天(含邻月日期),4–6 行。
pub fn month_weeks(month: Date, week_starts_on: u8) -> Vec<[Date; 7]> {
	let mut start = start_of_week(month.first_of_month(), week_starts_on);
	let last = month.last_of_month();
	let mut weeks = Vec::with_capacity(6);
	while start <= last {
		weeks.push(std::array::from_fn(|i| add_days(start, i as i32)));
		start = add_days(start, 7);
	}
	weeks
}

/// 第 1 周是含 1 月 `first_week_contains` 日的那一周;ISO 8601 是周一起始、含 1 月 4 日。
pub fn week_number(date: Date, week_starts_on: u8, first_week_contains: i8) -> i32 {
	let start = start_of_week(date, week_starts_on);
	let week_one = |year: i16| {
		Date::new(year, 1, first_week_contains)
			.map_or(start, |d| start_of_week(d, week_starts_on))
	};
	let mut year = date.year() + 1;
	while week_one(year) > start {
		year -= 1;
	}
	days_between(week_one(year), start) / 7 + 1
}

/* ── 匹配器 ── */

/// 一条日期规则。
#[derive(Clone)]
pub enum DateMatcher {
	On(Date),
	/// 两端都算。
	Range { from: Date, to: Date },
	/// 严格早于。
	Before(Date),
	/// 严格晚于。
	After(Date),
	/// `before` 晚于 `after` 时是两者之间的开区间,否则是 `before` 之前或 `after` 之后。
	BeforeAfter { before: Date, after: Date },
	/// 0 是周日。
	DayOfWeek(Vec<u8>),
	With(Rc<dyn Fn(Date) -> bool>),
}

impl DateMatcher {
	pub fn with(f: impl Fn(Date) -> bool + 'static) -> Self {
		Self::With(Rc::new(f))
	}

	pub fn matches(&self, date: Date) -> bool {
		match self {
			Self::On(on) => date == *on,
			Self::Range { from, to } => date >= *from && date <= *to,
			Self::Before(before) => date < *before,
			Self::After(after) => date > *after,
			Self::BeforeAfter { before, after } => {
				if before > after {
					date > *after && date < *before
				} else {
					date < *before || date > *after
				}
			},
			Self::DayOfWeek(days) => days.contains(&weekday(date)),
			Self::With(f) => f(date),
		}
	}
}

/// 任一命中即命中。
#[derive(Clone, Default)]
pub struct DateMatchers(Vec<DateMatcher>);

impl DateMatchers {
	pub fn matches(&self, date: Date) -> bool {
		self.0.iter().any(|m| m.matches(date))
	}
}

impl From<DateMatcher> for DateMatchers {
	fn from(matcher: DateMatcher) -> Self {
		Self(vec![matcher])
	}
}

impl From<Date> for DateMatchers {
	fn from(date: Date) -> Self {
		Self(vec![DateMatcher::On(date)])
	}
}

impl From<Vec<DateMatcher>> for DateMatchers {
	fn from(matchers: Vec<DateMatcher>) -> Self {
		Self(matchers)
	}
}

impl From<Vec<Date>> for DateMatchers {
	fn from(dates: Vec<Date>) -> Self {
		Self(dates.into_iter().map(DateMatcher::On).collect())
	}
}

/// 哪些日子不可选。
#[derive(Clone, Default)]
pub struct Availability {
	pub disabled:  DateMatchers,
	pub booked:    DateMatchers,
	/// 设了之后,不匹配的日期一律不可选。
	pub available: Option<DateMatchers>,
}

impl Availability {
	pub fn is_unavailable(&self, date: Date) -> bool {
		self.disabled.matches(date)
			|| self.booked.matches(date)
			|| self.available.as_ref().is_some_and(|open| !open.matches(date))
	}

	/// 两端都算。
	pub fn range_has_unavailable(&self, from: Date, to: Date) -> bool {
		let mut day = from;
		while day <= to {
			if self.is_unavailable(day) {
				return true;
			}
			if day == Date::MAX {
				break;
			}
			day = add_days(day, 1);
		}
		false
	}
}

/* ── 值与选择状态机 ── */

/// 日历的选中值:单选是一天,范围模式是起止两端(只定了起点时没有 `to`)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarValue {
	Single(Date),
	Range { from: Date, to: Option<Date> },
}

impl CalendarValue {
	/// 当作范围看:单日是首尾相同的范围。
	pub fn range(self) -> (Date, Option<Date>) {
		match self {
			Self::Single(date) => (date, Some(date)),
			Self::Range { from, to } => (from, to),
		}
	}

	/// 起点(单选时就是选中日)。
	pub fn start(self) -> Date {
		self.range().0
	}
}

impl From<Date> for CalendarValue {
	fn from(date: Date) -> Self {
		Self::Single(date)
	}
}

impl From<(Date, Date)> for CalendarValue {
	fn from((from, to): (Date, Date)) -> Self {
		Self::Range { from, to: Some(to) }
	}
}

/// 单选点 `date` 之后的值。
pub fn pick_single(value: Option<CalendarValue>, date: Date, required: bool) -> Option<CalendarValue> {
	let same = value == Some(CalendarValue::Single(date));
	(!same || required).then_some(CalendarValue::Single(date))
}

/// 范围拾取的规则。
#[derive(Clone, Copy, Debug, Default)]
pub struct PickRules {
	pub required: bool,
	/// 最少晚数,0 表示不限。
	pub min:      u32,
	/// 最多晚数,0 表示不限。
	pub max:      u32,
}

/// 第一下开新范围,第二下定终点。终点不满足 `min`/`max` 或范围跨过不可用日时,
/// 从所点日期重新开始。返回新值与是否仍在拾取(只定了起点)。
pub fn pick_range(
	current: Option<CalendarValue>,
	picking: bool,
	date: Date,
	rules: PickRules,
	availability: &Availability,
) -> (Option<CalendarValue>, bool) {
	let restart = (Some(CalendarValue::Range { from: date, to: None }), true);
	let Some(start) = current.filter(|_| picking).map(CalendarValue::start) else {
		let single = current.map(CalendarValue::range) == Some((date, Some(date)));
		return if single && !rules.required { (None, false) } else { restart };
	};
	if date == start && rules.min > 0 {
		return if rules.required {
			(Some(CalendarValue::Range { from: start, to: None }), true)
		} else {
			(None, false)
		};
	}
	let (from, to) = if date < start { (date, start) } else { (start, date) };
	let nights = days_between(from, to) as u32;
	if (rules.max > 0 && nights > rules.max)
		|| (rules.min > 1 && nights < rules.min)
		|| availability.range_has_unavailable(from, to)
	{
		return restart;
	}
	(Some(CalendarValue::Range { from, to: Some(to) }), false)
}

/* ── 键盘移动 ── */

/// [`move_date`] 的条件。
pub struct MoveRules<'a> {
	pub week_starts_on: u8,
	pub shift:          bool,
	pub rtl:            bool,
	pub start_month:    Option<Date>,
	pub end_month:      Option<Date>,
	pub availability:   &'a Availability,
}

/// 导航键的目标日。目标不可用时沿同方向同步长继续找;越过起止月停在边界。
/// 不是导航键返回 `None`;没有可去的日子返回原值。
pub fn move_date(date: Date, key: Key, rules: &MoveRules<'_>) -> Option<Date> {
	#[derive(Clone, Copy)]
	enum Step {
		Days(i32),
		Months(i32),
		WeekStart,
		WeekEnd,
	}
	let arrow = |days: i32| {
		if rules.shift {
			Step::Months(days.signum() * if days.abs() == 7 { 12 } else { 1 })
		} else {
			Step::Days(days)
		}
	};
	let months = if rules.shift { 12 } else { 1 };
	let horizontal = if rules.rtl { -1 } else { 1 };
	let step = match key {
		Key::Left => arrow(-horizontal),
		Key::Right => arrow(horizontal),
		Key::Up => arrow(-7),
		Key::Down => arrow(7),
		Key::PageUp => Step::Months(-months),
		Key::PageDown => Step::Months(months),
		Key::Home => Step::WeekStart,
		Key::End => Step::WeekEnd,
		_ => return None,
	};
	let apply = |from: Date| match step {
		Step::Days(n) => add_days(from, n),
		Step::Months(n) => add_months(from, n),
		Step::WeekStart => start_of_week(from, rules.week_starts_on),
		Step::WeekEnd => end_of_week(from, rules.week_starts_on),
	};
	// Home/End 落到不可用日时往周内回找。
	let back = match step {
		Step::WeekStart => 1,
		Step::WeekEnd => -1,
		_ => 0,
	};
	let min = rules.start_month.map(Date::first_of_month);
	let max = rules.end_month.map(Date::last_of_month);
	let clamp = |value: Date| {
		let value = min.map_or(value, |min| value.max(min));
		max.map_or(value, |max| value.min(max))
	};
	let blocked = |d: Date| rules.availability.is_unavailable(d);
	let mut target = clamp(apply(date));
	// 上限只为防止匹配器把所有日期都排除时死循环。
	for _ in 0..732 {
		if !blocked(target) {
			return Some(target);
		}
		let next = clamp(if back != 0 { add_days(target, back) } else { apply(target) });
		if next == target || (back != 0 && next == date) {
			return Some(date);
		}
		target = next;
	}
	Some(if blocked(target) { date } else { target })
}

/* ── locale ── */

/// 内置名称与格式的 locale。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
	#[default]
	EnUs,
	EnGb,
	ZhCn,
}

const MONTHS: [&str; 12] = [
	"January", "February", "March", "April", "May", "June", "July", "August", "September",
	"October", "November", "December",
];
const MONTHS_SHORT: [&str; 12] =
	["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_ZH: [&str; 12] = [
	"1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
];
const MONTHS_ZH_LONG: [&str; 12] = [
	"一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月", "十二月",
];
const WEEKDAYS: [&str; 7] =
	["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const WEEKDAYS_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAYS_ZH: [&str; 7] =
	["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];
const WEEKDAYS_ZH_SHORT: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

/// 日期标签的一段;固定宽度的占位按段叠放候选文字。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LabelPart {
	Weekday(&'static str),
	Month(&'static str),
	Day(String),
	Text(String),
}

impl LabelPart {
	pub fn text(&self) -> &str {
		match self {
			Self::Weekday(text) | Self::Month(text) => text,
			Self::Day(text) | Self::Text(text) => text,
		}
	}
}

impl Locale {
	/// BCP 47;认不出按 `en-US`。
	pub fn parse(tag: &str) -> Self {
		let tag = tag.to_ascii_lowercase();
		if tag.starts_with("zh") {
			Self::ZhCn
		} else if tag == "en-gb" {
			Self::EnGb
		} else {
			Self::EnUs
		}
	}

	pub const fn week_start(self) -> u8 {
		match self {
			Self::EnUs => 0,
			Self::EnGb | Self::ZhCn => 1,
		}
	}

	/// 周数:周一起始按 ISO 8601,否则用 locale 自己的。
	pub fn week_number(self, date: Date, week_starts_on: u8) -> i32 {
		if week_starts_on == 1 {
			i32::from(date.iso_week_date().week())
		} else {
			week_number(date, week_starts_on, if self == Self::EnGb { 4 } else { 1 })
		}
	}

	pub fn month_title(self, month: Date) -> String {
		let index = month.month() as usize - 1;
		match self {
			Self::ZhCn => format!("{}年{}", month.year(), MONTHS_ZH[index]),
			_ => format!("{} {}", MONTHS[index], month.year()),
		}
	}

	/// 星期头的两个字。`day` 中 0 是周日。
	pub fn weekday_short(self, day: u8) -> &'static str {
		match self {
			Self::ZhCn => WEEKDAYS_ZH_SHORT[usize::from(day)],
			_ => &WEEKDAYS[usize::from(day)][..2],
		}
	}

	pub fn weekday_long(self, day: u8) -> &'static str {
		match self {
			Self::ZhCn => WEEKDAYS_ZH[usize::from(day)],
			_ => WEEKDAYS[usize::from(day)],
		}
	}

	/// 朗读用的完整日期;英语带序数后缀(`Wednesday, October 21st, 2026`)。
	pub fn full_date_name(self, date: Date) -> String {
		let (year, month, day) = (date.year(), date.month() as usize - 1, date.day());
		let weekday = self.weekday_long(weekday(date));
		let suffix = match day {
			1 | 21 | 31 => "st",
			2 | 22 => "nd",
			3 | 23 => "rd",
			_ => "th",
		};
		match self {
			Self::EnUs => format!("{weekday}, {} {day}{suffix}, {year}", MONTHS[month]),
			Self::EnGb => format!("{weekday}, {day}{suffix} {} {year}", MONTHS[month]),
			Self::ZhCn => format!("{year}年{}{day}日{weekday}", MONTHS_ZH[month]),
		}
	}

	/// 单日标签的分段:`Wed Oct 21`、`Wed Oct 21, 2027`。
	pub fn day_parts(self, date: Date, with_year: bool) -> Vec<LabelPart> {
		let text = |s: &str| LabelPart::Text(s.to_owned());
		let dow = usize::from(weekday(date));
		let month = date.month() as usize - 1;
		let day = LabelPart::Day(date.day().to_string());
		let year = LabelPart::Text(date.year().to_string());
		match self {
			Self::EnUs => {
				let mut parts = vec![
					LabelPart::Weekday(WEEKDAYS_SHORT[dow]),
					text(" "),
					LabelPart::Month(MONTHS_SHORT[month]),
					text(" "),
					day,
				];
				if with_year {
					parts.extend([text(", "), year]);
				}
				parts
			},
			Self::EnGb => {
				let mut parts = vec![
					LabelPart::Weekday(WEEKDAYS_SHORT[dow]),
					text(" "),
					day,
					text(" "),
					LabelPart::Month(MONTHS_SHORT[month]),
				];
				if with_year {
					parts.extend([text(" "), year]);
				}
				parts
			},
			Self::ZhCn => {
				let mut parts = vec![
					LabelPart::Month(MONTHS_ZH[month]),
					day,
					text("日"),
					LabelPart::Weekday(WEEKDAYS_ZH_SHORT[dow]),
				];
				if with_year {
					parts.splice(0..0, [year, text("年")]);
				}
				parts
			},
		}
	}

	/// 范围两端用的分段:`Oct 21`、`Oct 21, 2027`。
	pub fn short_parts(self, date: Date, with_year: bool) -> Vec<LabelPart> {
		let text = |s: &str| LabelPart::Text(s.to_owned());
		let month = date.month() as usize - 1;
		let day = LabelPart::Day(date.day().to_string());
		let year = LabelPart::Text(date.year().to_string());
		match self {
			Self::EnUs => {
				let mut parts = vec![LabelPart::Month(MONTHS_SHORT[month]), text(" "), day];
				if with_year {
					parts.extend([text(", "), year]);
				}
				parts
			},
			Self::EnGb => {
				let mut parts = vec![day, text(" "), LabelPart::Month(MONTHS_SHORT[month])];
				if with_year {
					parts.extend([text(" "), year]);
				}
				parts
			},
			Self::ZhCn => {
				let mut parts = vec![LabelPart::Month(MONTHS_ZH[month]), day, text("日")];
				if with_year {
					parts.splice(0..0, [year, text("年")]);
				}
				parts
			},
		}
	}

	/// 与 `sample` 同类的全部候选文字(固定宽度用)。
	pub(crate) fn candidates(self, sample: &LabelPart) -> Vec<&str> {
		match sample {
			LabelPart::Weekday(_) => match self {
				Self::ZhCn => WEEKDAYS_ZH_SHORT.to_vec(),
				_ => WEEKDAYS_SHORT.to_vec(),
			},
			LabelPart::Month(_) => match self {
				Self::ZhCn => MONTHS_ZH.to_vec(),
				_ => MONTHS_SHORT.to_vec(),
			},
			LabelPart::Day(_) => vec!["00"],
			LabelPart::Text(_) => Vec::new(),
		}
	}

	/// 数字日期里月在前还是日在前。
	pub(crate) const fn month_first(self) -> bool {
		!matches!(self, Self::EnGb)
	}

	/// 月名的全称与缩写(本 locale 与英语),小写。
	pub(crate) fn month_index(self, word: &str) -> Option<usize> {
		let local: &[&[&str]] = match self {
			Self::ZhCn => &[&MONTHS_ZH_LONG, &MONTHS_ZH],
			_ => &[],
		};
		name_index(word, local.iter().copied().chain([&MONTHS[..], &MONTHS_SHORT[..]]))
	}

	pub(crate) fn is_weekday_name(self, word: &str) -> bool {
		let local: &[&[&str]] = match self {
			Self::ZhCn => &[&WEEKDAYS_ZH, &WEEKDAYS_ZH_SHORT],
			_ => &[],
		};
		name_index(word, local.iter().copied().chain([&WEEKDAYS[..], &WEEKDAYS_SHORT[..]])).is_some()
	}

	pub const fn hour_cycle(self) -> HourCycle {
		match self {
			Self::EnUs => HourCycle::H12,
			Self::EnGb | Self::ZhCn => HourCycle::H24,
		}
	}

	/// `minutes` 从零点起;`11:00 AM` 或 `11:00`。
	pub fn format_time(self, minutes: u16, cycle: HourCycle) -> String {
		let (hour, minute) = (minutes / 60, minutes % 60);
		if cycle == HourCycle::H24 {
			return format!("{hour:02}:{minute:02}");
		}
		let morning = hour < 12;
		let hour = match hour % 12 {
			0 => 12,
			h => h,
		};
		match self {
			Self::EnUs => format!("{hour}:{minute:02} {}", if morning { "AM" } else { "PM" }),
			Self::EnGb => format!("{hour}:{minute:02} {}", if morning { "am" } else { "pm" }),
			Self::ZhCn => format!("{}{hour}:{minute:02}", if morning { "上午" } else { "下午" }),
		}
	}
}

/// 时制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HourCycle {
	H12,
	H24,
}

/// 名字前至少 3 个字母对得上时返回序号;整个名字对得上不限长度。
fn name_index<'a>(word: &str, lists: impl Iterator<Item = &'a [&'a str]>) -> Option<usize> {
	for list in lists {
		let exact = list.iter().position(|name| name.eq_ignore_ascii_case(word));
		let found = exact.or_else(|| {
			(word.chars().count() >= 3)
				.then(|| {
					list.iter().position(|name| {
						name.get(..word.len()).is_some_and(|head| head.eq_ignore_ascii_case(word))
					})
				})
				.flatten()
		});
		if found.is_some() {
			return found;
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;

	fn d(y: i16, m: i8, day: i8) -> Date {
		date(y, m, day).unwrap()
	}

	#[test]
	fn month_ends() {
		assert_eq!(add_months(d(2026, 1, 31), 1), d(2026, 2, 28));
		assert_eq!(add_months(d(2028, 1, 31), 1), d(2028, 2, 29));
		assert_eq!(add_months(d(2026, 3, 31), -1), d(2026, 2, 28));
		assert_eq!(add_months(d(2026, 12, 15), 1), d(2027, 1, 15));
		assert_eq!(date(2026, 2, 29), None);
	}

	#[test]
	fn week_start_and_numbers() {
		// 2026-02 从周日开始、28 天:周日起始正好 4 行,周一起始 5 行。
		assert_eq!(month_weeks(d(2026, 2, 10), 0).len(), 4);
		assert_eq!(month_weeks(d(2026, 2, 10), 1).len(), 5);
		assert_eq!(month_weeks(d(2026, 8, 1), 0).len(), 6);
		assert_eq!(month_weeks(d(2026, 10, 1), 1)[0][0], d(2026, 9, 28));
		assert_eq!(Locale::EnGb.week_number(d(2027, 1, 1), 1), 53);
		assert_eq!(Locale::EnUs.week_number(d(2027, 1, 1), 0), 1);
		assert_eq!(Locale::EnUs.week_number(d(2026, 12, 27), 0), 1);
	}

	#[test]
	fn matchers_and_availability() {
		let before_after = DateMatcher::BeforeAfter { before: d(2026, 1, 10), after: d(2026, 1, 5) };
		assert!(before_after.matches(d(2026, 1, 7)) && !before_after.matches(d(2026, 1, 10)));
		let outside = DateMatcher::BeforeAfter { before: d(2026, 1, 5), after: d(2026, 1, 10) };
		assert!(outside.matches(d(2026, 1, 4)) && !outside.matches(d(2026, 1, 7)));
		let rules = Availability {
			available: Some(DateMatcher::DayOfWeek(vec![1, 2, 3, 4, 5]).into()),
			booked: d(2026, 1, 6).into(),
			..Availability::default()
		};
		assert!(rules.is_unavailable(d(2026, 1, 4)), "周日不开放");
		assert!(rules.is_unavailable(d(2026, 1, 6)), "已订");
		assert!(!rules.is_unavailable(d(2026, 1, 7)));
		assert!(rules.range_has_unavailable(d(2026, 1, 5), d(2026, 1, 7)));
	}

	#[test]
	fn range_picking_orders_and_restarts() {
		let free = Availability::default();
		let rules = PickRules::default();
		let (first, picking) = pick_range(None, false, d(2026, 1, 10), rules, &free);
		assert!(picking);
		let (done, picking) = pick_range(first, picking, d(2026, 1, 5), rules, &free);
		assert_eq!((done, picking), (Some((d(2026, 1, 5), d(2026, 1, 10)).into()), false));

		let nights = PickRules { min: 2, max: 3, required: false };
		let too_long = pick_range(first, true, d(2026, 1, 20), nights, &free);
		assert_eq!(too_long, (Some(CalendarValue::Range { from: d(2026, 1, 20), to: None }), true));
		assert_eq!(pick_range(first, true, d(2026, 1, 10), nights, &free), (None, false));

		let booked = Availability { booked: d(2026, 1, 12).into(), ..Availability::default() };
		let (value, picking) = pick_range(first, true, d(2026, 1, 14), rules, &booked);
		assert!(picking && value.map(CalendarValue::start) == Some(d(2026, 1, 14)));

		let single = Some((d(2026, 1, 5), d(2026, 1, 5)).into());
		assert_eq!(pick_range(single, false, d(2026, 1, 5), rules, &free), (None, false));
	}

	#[test]
	fn keyboard_skips_unavailable_and_stops_at_bounds() {
		let availability = Availability { booked: d(2026, 1, 8).into(), ..Availability::default() };
		let mut rules = MoveRules {
			week_starts_on: 0,
			shift:          false,
			rtl:            false,
			start_month:    Some(d(2026, 1, 1)),
			end_month:      Some(d(2026, 2, 1)),
			availability:   &availability,
		};
		assert_eq!(move_date(d(2026, 1, 7), Key::Right, &rules), Some(d(2026, 1, 9)));
		assert_eq!(move_date(d(2026, 1, 1), Key::Up, &rules), Some(d(2026, 1, 1)));
		assert_eq!(move_date(d(2026, 2, 28), Key::Down, &rules), Some(d(2026, 2, 28)));
		assert_eq!(move_date(d(2026, 1, 31), Key::PageDown, &rules), Some(d(2026, 2, 28)));
		rules.rtl = true;
		assert_eq!(move_date(d(2026, 1, 7), Key::Left, &rules), Some(d(2026, 1, 9)));
		rules.shift = true;
		assert_eq!(move_date(d(2026, 2, 15), Key::Up, &rules), Some(d(2026, 1, 1)));
		assert_eq!(move_date(d(2026, 1, 7), Key::Enter, &rules), None);
	}

	#[test]
	fn names_per_locale() {
		let date = d(2026, 10, 21);
		assert_eq!(Locale::EnUs.full_date_name(date), "Wednesday, October 21st, 2026");
		assert_eq!(Locale::ZhCn.month_title(date), "2026年10月");
		assert_eq!(Locale::parse("fr-FR").week_start(), 0);
		assert_eq!(Locale::EnUs.format_time(0, HourCycle::H12), "12:00 AM");
		assert_eq!(Locale::EnUs.format_time(13 * 60 + 5, HourCycle::H12), "1:05 PM");
	}
}
