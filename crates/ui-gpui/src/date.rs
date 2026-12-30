//! 日历与日期选择器用的纯函数,移植自 `packages/ui-core/src/components/date.ts` 与
//! `date-picker.ts`。日期按本地日历日比较:换算成 epoch 日序号做整数运算,不带时刻和时区,
//! 夏令时不会让某天消失或重复。名称只内置 `en-US`、`en-GB`、`zh-CN`,其他回退 `en-US`。

use std::fmt;
use std::rc::Rc;

use gpui_kit::SharedString;

// ------------------------------------------------------------------------------------------------
// 日期

/// 一个日历日。字段顺序保证派生的 `Ord` 就是时间先后。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

pub const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// `month` 是 1–12。
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// 不存在的日期(2/30、13 月)返回 `None`。
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// `YYYY-MM-DD`。
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let digits = |range: std::ops::Range<usize>| {
            bytes[range].iter().try_fold(0u32, |value, byte| {
                byte.is_ascii_digit()
                    .then(|| value * 10 + u32::from(byte - b'0'))
            })
        };
        Self::new(digits(0..4)? as i32, digits(5..7)? as u8, digits(8..10)? as u8)
    }

    /// 本地今天。
    pub fn today() -> Self {
        let (year, month, day, _, _) = local_now();
        Self { year, month, day }
    }

    pub const fn year(self) -> i32 {
        self.year
    }

    /// 1–12。
    pub const fn month(self) -> u8 {
        self.month
    }

    pub const fn day(self) -> u8 {
        self.day
    }

    /// 1970-01-01 起的日序号。
    pub const fn ordinal(self) -> i64 {
        // Howard Hinnant 的 days_from_civil。
        let month = self.month as i64;
        let year = self.year as i64 - if month <= 2 { 1 } else { 0 };
        let era = year.div_euclid(400);
        let of_era = year - era * 400;
        let shifted = if month > 2 { month - 3 } else { month + 9 };
        let of_year = (153 * shifted + 2) / 5 + self.day as i64 - 1;
        let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
        era * 146_097 + day_of_era - 719_468
    }

    pub const fn from_ordinal(value: i64) -> Self {
        let value = value + 719_468;
        let era = value.div_euclid(146_097);
        let day_of_era = value - era * 146_097;
        let of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let of_year = day_of_era - (365 * of_era + of_era / 4 - of_era / 100);
        let shifted = (5 * of_year + 2) / 153;
        let day = (of_year - (153 * shifted + 2) / 5 + 1) as u8;
        let month = if shifted < 10 { shifted + 3 } else { shifted - 9 } as u8;
        let year = of_era + era * 400 + if month <= 2 { 1 } else { 0 };
        Self {
            year: year as i32,
            month,
            day,
        }
    }

    pub const fn add_days(self, days: i64) -> Self {
        Self::from_ordinal(self.ordinal() + days)
    }

    /// 目标月没有这一天时落到月末(1/31 加一个月是 2/28 或 2/29)。
    pub fn add_months(self, months: i32) -> Self {
        let index = self.year * 12 + i32::from(self.month) - 1 + months;
        let year = index.div_euclid(12);
        let month = index.rem_euclid(12) as u8 + 1;
        Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    pub const fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    pub const fn end_of_month(self) -> Self {
        Self {
            day: days_in_month(self.year, self.month),
            ..self
        }
    }

    pub const fn same_month(self, other: Self) -> bool {
        self.year == other.year && self.month == other.month
    }

    /// `to` 所在月减 `self` 所在月。
    pub const fn months_until(self, to: Self) -> i32 {
        (to.year - self.year) * 12 + to.month as i32 - self.month as i32
    }

    /// 0 是周日。
    pub const fn weekday(self) -> u8 {
        (self.ordinal() + 4).rem_euclid(7) as u8
    }

    pub const fn start_of_week(self, week_starts_on: u8) -> Self {
        self.add_days(-(((self.weekday() + 7 - week_starts_on) % 7) as i64))
    }

    pub const fn end_of_week(self, week_starts_on: u8) -> Self {
        self.start_of_week(week_starts_on).add_days(6)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// 覆盖整月的周,每周 7 天(含邻月日期),4–6 行。返回首日与行数。
pub const fn month_grid(month: Date, week_starts_on: u8) -> (Date, usize) {
    let first = month.start_of_month().start_of_week(week_starts_on);
    let days = month.end_of_month().ordinal() - first.ordinal() + 1;
    (first, ((days + 6) / 7) as usize)
}

/// 第 1 周是含 1 月 `first_week_contains` 日的那一周;ISO 8601 是周一起始、含 1 月 4 日。
pub fn week_number(date: Date, week_starts_on: u8, first_week_contains: u8) -> i64 {
    let start = date.start_of_week(week_starts_on).ordinal();
    let week_one = |year: i32| {
        Date {
            year,
            month: 1,
            day: first_week_contains,
        }
        .start_of_week(week_starts_on)
        .ordinal()
    };
    let mut year = date.year + 1;
    while week_one(year) > start {
        year -= 1;
    }
    (start - week_one(year)) / 7 + 1
}

pub fn iso_week(date: Date) -> i64 {
    week_number(date, 1, 4)
}

/// 本地时间:年、月、日、时、分。
fn local_now() -> (i32, u8, u8, u8, u8) {
    #[cfg(target_family = "wasm")]
    {
        let now = js_sys::Date::new_0();
        (
            now.get_full_year() as i32,
            now.get_month() as u8 + 1,
            now.get_date() as u8,
            now.get_hours() as u8,
            now.get_minutes() as u8,
        )
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let now = jiff::Zoned::now();
        (
            i32::from(now.year()),
            now.month() as u8,
            now.day() as u8,
            now.hour() as u8,
            now.minute() as u8,
        )
    }
}

// ------------------------------------------------------------------------------------------------
// 值与匹配器

/// 范围值;`to` 为空表示只定了起点。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub from: Date,
    pub to: Option<Date>,
}

impl DateRange {
    pub const fn new(from: Date, to: Date) -> Self {
        Self { from, to: Some(to) }
    }

    pub const fn open(from: Date) -> Self {
        Self { from, to: None }
    }
}

/// 日历和日期选择器的值:单选是一天,范围模式是一段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarValue {
    Day(Date),
    Range(DateRange),
}

impl CalendarValue {
    pub const fn day(self) -> Option<Date> {
        match self {
            Self::Day(date) => Some(date),
            Self::Range(_) => None,
        }
    }

    /// 单日按一天长的范围看。
    pub const fn range(self) -> DateRange {
        match self {
            Self::Day(date) => DateRange::new(date, date),
            Self::Range(range) => range,
        }
    }
}

impl From<Date> for CalendarValue {
    fn from(date: Date) -> Self {
        Self::Day(date)
    }
}

impl From<DateRange> for CalendarValue {
    fn from(range: DateRange) -> Self {
        Self::Range(range)
    }
}

impl From<Date> for Option<CalendarValue> {
    fn from(date: Date) -> Self {
        Some(CalendarValue::Day(date))
    }
}

impl From<DateRange> for Option<CalendarValue> {
    fn from(range: DateRange) -> Self {
        Some(CalendarValue::Range(range))
    }
}

/// 一条日期匹配规则。
#[derive(Clone)]
pub enum DateMatcher {
    Date(Date),
    /// 含两端。
    Range {
        from: Date,
        to: Date,
    },
    /// 严格早于。
    Before(Date),
    /// 严格晚于。
    After(Date),
    /// `before` 晚于 `after` 时是两者之间的开区间,否则是 `before` 之前或 `after` 之后。
    Outside {
        before: Date,
        after: Date,
    },
    /// 星期掩码,第 0 位是周日;用 [`DateMatcher::weekdays`] 构造。
    Weekdays(u8),
    Custom(Rc<dyn Fn(Date) -> bool>),
}

impl DateMatcher {
    /// 0 是周日。
    pub fn weekdays(days: impl IntoIterator<Item = u8>) -> Self {
        Self::Weekdays(days.into_iter().fold(0, |mask, day| mask | 1 << (day % 7)))
    }

    pub fn custom(matches: impl Fn(Date) -> bool + 'static) -> Self {
        Self::Custom(Rc::new(matches))
    }

    pub fn matches(&self, date: Date) -> bool {
        match self {
            Self::Date(day) => date == *day,
            Self::Range { from, to } => date >= *from && date <= *to,
            Self::Before(before) => date < *before,
            Self::After(after) => date > *after,
            Self::Outside { before, after } => {
                if before > after {
                    date > *after && date < *before
                } else {
                    date < *before || date > *after
                }
            }
            Self::Weekdays(mask) => mask & (1 << date.weekday()) != 0,
            Self::Custom(matches) => matches(date),
        }
    }
}

impl From<Date> for DateMatcher {
    fn from(date: Date) -> Self {
        Self::Date(date)
    }
}

/// 一组匹配规则,任一命中即算。
#[derive(Clone, Default)]
pub struct DateMatchers(Option<Rc<[DateMatcher]>>);

impl DateMatchers {
    /// 没设置过规则。`available` 靠它区分“不限”和“一个都不开放”。
    pub fn is_unset(&self) -> bool {
        self.0.is_none()
    }

    pub fn matches(&self, date: Date) -> bool {
        self.0
            .as_ref()
            .is_some_and(|rules| rules.iter().any(|rule| rule.matches(date)))
    }
}

impl From<DateMatcher> for DateMatchers {
    fn from(rule: DateMatcher) -> Self {
        Self(Some(Rc::from([rule])))
    }
}

impl From<Date> for DateMatchers {
    fn from(date: Date) -> Self {
        DateMatcher::Date(date).into()
    }
}

impl<T: Into<DateMatcher>> From<Vec<T>> for DateMatchers {
    fn from(rules: Vec<T>) -> Self {
        Self(Some(rules.into_iter().map(Into::into).collect()))
    }
}

/// 哪些日子不能选。
#[derive(Clone, Default)]
pub struct Availability {
    pub disabled: DateMatchers,
    pub booked: DateMatchers,
    /// 设置后,不匹配的日期一律不可选。
    pub available: DateMatchers,
}

impl Availability {
    pub fn is_unavailable(&self, date: Date) -> bool {
        self.disabled.matches(date)
            || self.booked.matches(date)
            || (!self.available.is_unset() && !self.available.matches(date))
    }

    /// 两端都算。
    pub fn range_has_unavailable(&self, from: Date, to: Date) -> bool {
        if self.disabled.is_unset() && self.booked.is_unset() && self.available.is_unset() {
            return false;
        }
        (from.ordinal()..=to.ordinal()).any(|day| self.is_unavailable(Date::from_ordinal(day)))
    }
}

// ------------------------------------------------------------------------------------------------
// 选择状态机

#[derive(Clone, Default)]
pub struct PickRules {
    pub availability: Availability,
    pub required: bool,
    /// 范围最少晚数,0 为不限。
    pub min: u32,
    /// 范围最多晚数,0 为不限。
    pub max: u32,
}

pub fn pick_single(value: Option<Date>, date: Date, required: bool) -> Option<Date> {
    if value == Some(date) && !required {
        None
    } else {
        Some(date)
    }
}

/// 第一下开新范围,第二下定终点。终点不满足 `min`/`max` 或范围跨过不可用日时,
/// 从所点日期重新开始。返回(新值, 是否只定了起点)。
pub fn pick_range(
    current: Option<DateRange>,
    picking: bool,
    date: Date,
    rules: &PickRules,
) -> (Option<DateRange>, bool) {
    let PickRules {
        required, min, max, ..
    } = *rules;
    let Some(current) = current.filter(|_| picking) else {
        let same = current.is_some_and(|c| c.from == date && c.to == Some(date));
        if same && !required {
            return (None, false);
        }
        return (Some(DateRange::open(date)), true);
    };
    let start = current.from;
    if date == start && min > 0 {
        return if required {
            (Some(DateRange::open(start)), true)
        } else {
            (None, false)
        };
    }
    let (from, to) = if date < start {
        (date, start)
    } else {
        (start, date)
    };
    let nights = to.ordinal() - from.ordinal();
    if (max > 0 && nights > i64::from(max))
        || (min > 1 && nights < i64::from(min))
        || rules.availability.range_has_unavailable(from, to)
    {
        return (Some(DateRange::open(date)), true);
    }
    (Some(DateRange::new(from, to)), false)
}

// ------------------------------------------------------------------------------------------------
// 键盘移动

#[derive(Clone, Default)]
pub struct MoveDateOptions {
    pub availability: Availability,
    pub week_starts_on: u8,
    pub shift: bool,
    pub rtl: bool,
    pub start_month: Option<Date>,
    pub end_month: Option<Date>,
}

/// 导航键(gpui 键名)的目标日。目标不可用时沿同方向同步长继续找;越过
/// `start_month`/`end_month` 停在边界。不是导航键返回 `None`;没有可去的日子返回原值。
pub fn move_date(date: Date, key: &str, options: &MoveDateOptions) -> Option<Date> {
    #[derive(Clone, Copy)]
    enum Step {
        Days(i64),
        Months(i32),
        WeekStart,
        WeekEnd,
    }
    let shift = options.shift;
    let rtl = if options.rtl { -1 } else { 1 };
    let step = match key {
        "left" if shift => Step::Months(-rtl),
        "right" if shift => Step::Months(rtl),
        "up" if shift => Step::Months(-12),
        "down" if shift => Step::Months(12),
        "left" => Step::Days(-i64::from(rtl)),
        "right" => Step::Days(i64::from(rtl)),
        "up" => Step::Days(-7),
        "down" => Step::Days(7),
        "pageup" => Step::Months(if shift { -12 } else { -1 }),
        "pagedown" => Step::Months(if shift { 12 } else { 1 }),
        "home" => Step::WeekStart,
        "end" => Step::WeekEnd,
        _ => return None,
    };
    // Home/End 落到不可用日时往周内回找。
    let back = match step {
        Step::WeekStart => 1,
        Step::WeekEnd => -1,
        _ => 0,
    };
    let apply = |from: Date| match step {
        Step::Days(days) => from.add_days(days),
        Step::Months(months) => from.add_months(months),
        Step::WeekStart => from.start_of_week(options.week_starts_on),
        Step::WeekEnd => from.end_of_week(options.week_starts_on),
    };
    let min = options.start_month.map(Date::start_of_month);
    let max = options.end_month.map(Date::end_of_month);
    let clamp = |value: Date| {
        if min.is_some_and(|min| value < min) {
            min.unwrap_or(value)
        } else if max.is_some_and(|max| value > max) {
            max.unwrap_or(value)
        } else {
            value
        }
    };
    let mut target = clamp(apply(date));
    // 上限只为防止匹配器把所有日期都排除时死循环。
    for _ in 0..732 {
        if !options.availability.is_unavailable(target) {
            return Some(target);
        }
        let next = clamp(if back != 0 {
            target.add_days(back)
        } else {
            apply(target)
        });
        if next == target || (back != 0 && next == date) {
            return Some(date);
        }
        target = next;
    }
    Some(if options.availability.is_unavailable(target) {
        date
    } else {
        target
    })
}

/// 下一个周六到周日;今天是周六就从今天起。
pub fn weekend_range(today: Date) -> DateRange {
    let from = today.add_days(i64::from((13 - today.weekday()) % 7));
    DateRange::new(from, from.add_days(1))
}

// ------------------------------------------------------------------------------------------------
// locale

/// 内置名称表的三种 locale。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateLocale {
    #[default]
    EnUs,
    EnGb,
    ZhCn,
}

/// 12 或 24 小时制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HourCycle {
    H12,
    H24,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTHS_SHORT_US: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_SHORT_GB: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
];
const MONTHS_ZH: [&str; 12] = [
    "一月",
    "二月",
    "三月",
    "四月",
    "五月",
    "六月",
    "七月",
    "八月",
    "九月",
    "十月",
    "十一月",
    "十二月",
];
const MONTHS_SHORT_ZH: [&str; 12] = [
    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
];
/// 下标 0 是周日。
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const WEEKDAYS_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAYS_ZH: [&str; 7] = [
    "星期日",
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
];
const WEEKDAYS_SHORT_ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
const WEEKDAYS_TWO: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

impl DateLocale {
    /// BCP 47 标签;认不出回退 `en-US`。
    pub fn from_tag(tag: &str) -> Self {
        let mut parts = tag.split(['-', '_', '.']);
        let language = parts.next().unwrap_or_default();
        if language.eq_ignore_ascii_case("zh") {
            Self::ZhCn
        } else if language.eq_ignore_ascii_case("en")
            && parts.any(|part| part.eq_ignore_ascii_case("GB"))
        {
            Self::EnGb
        } else {
            Self::EnUs
        }
    }

    /// 系统 locale;取不到时是 `en-US`。
    pub fn system() -> Self {
        sys_locale::get_locale().map_or(Self::EnUs, |tag| Self::from_tag(&tag))
    }

    pub const fn week_start(self) -> u8 {
        match self {
            Self::EnUs => 0,
            Self::EnGb | Self::ZhCn => 1,
        }
    }

    /// 周数规则:周一起始按 ISO 8601,否则用 locale 自己的。
    pub fn week_number(self, date: Date, week_starts_on: u8) -> i64 {
        if week_starts_on == 1 {
            return iso_week(date);
        }
        let minimal = if self == Self::EnGb { 4 } else { 1 };
        week_number(date, week_starts_on, minimal)
    }

    pub const fn hour_cycle(self) -> HourCycle {
        match self {
            Self::EnUs => HourCycle::H12,
            Self::EnGb | Self::ZhCn => HourCycle::H24,
        }
    }

    fn month_long(self, month: u8) -> &'static str {
        let index = usize::from(month - 1);
        match self {
            Self::EnUs | Self::EnGb => MONTHS[index],
            Self::ZhCn => MONTHS_ZH[index],
        }
    }

    fn month_short(self, month: u8) -> &'static str {
        let index = usize::from(month - 1);
        match self {
            Self::EnUs => MONTHS_SHORT_US[index],
            Self::EnGb => MONTHS_SHORT_GB[index],
            Self::ZhCn => MONTHS_SHORT_ZH[index],
        }
    }

    pub fn weekday_long(self, weekday: u8) -> &'static str {
        let index = usize::from(weekday % 7);
        match self {
            Self::EnUs | Self::EnGb => WEEKDAYS[index],
            Self::ZhCn => WEEKDAYS_ZH[index],
        }
    }

    fn weekday_short(self, weekday: u8) -> &'static str {
        let index = usize::from(weekday % 7);
        match self {
            Self::EnUs | Self::EnGb => WEEKDAYS_SHORT[index],
            Self::ZhCn => WEEKDAYS_SHORT_ZH[index],
        }
    }

    /// 星期头上的两个字。
    pub fn weekday_header(self, weekday: u8) -> &'static str {
        let index = usize::from(weekday % 7);
        match self {
            Self::EnUs | Self::EnGb => WEEKDAYS_TWO[index],
            Self::ZhCn => WEEKDAYS_SHORT_ZH[index],
        }
    }

    pub fn month_title(self, month: Date) -> String {
        match self {
            Self::EnUs | Self::EnGb => format!("{} {}", self.month_long(month.month), month.year),
            Self::ZhCn => format!("{}年{}月", month.year, month.month),
        }
    }

    /// 朗读用的完整日期;英语带序数后缀(`Wednesday, October 21st, 2026`)。
    pub fn full_date_name(self, date: Date) -> String {
        let weekday = self.weekday_long(date.weekday());
        let suffix = match (date.day % 10, date.day % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        let (day, year) = (date.day, date.year);
        let month = self.month_long(date.month);
        match self {
            Self::EnUs => format!("{weekday}, {month} {day}{suffix}, {year}"),
            Self::EnGb => format!("{weekday} {day}{suffix} {month} {year}"),
            Self::ZhCn => format!("{year}年{}月{day}日{weekday}", date.month),
        }
    }

    /// `month` 是否写在 `day` 前面(解析 `11/4` 用)。
    const fn month_first(self) -> bool {
        !matches!(self, Self::EnGb)
    }

    /// 标签的各段;`weekday` 为假时是范围端点的写法。
    fn label_parts(self, date: Date, weekday: bool, with_year: bool) -> Vec<LabelPart> {
        use LabelPart::{Day, Literal, Month, Weekday};
        let month = Month(self.month_short(date.month));
        let day = Day(date.day);
        let week = Weekday(self.weekday_short(date.weekday()));
        let mut parts = Vec::with_capacity(8);
        match self {
            Self::EnUs => {
                if weekday {
                    parts.extend([week, Literal(" ")]);
                }
                parts.extend([month, Literal(" "), day]);
                if with_year {
                    parts.extend([Literal(", "), LabelPart::Year(date.year)]);
                }
            }
            Self::EnGb => {
                if weekday {
                    parts.extend([week, Literal(" ")]);
                }
                parts.extend([day, Literal(" "), month]);
                if with_year {
                    parts.extend([Literal(" "), LabelPart::Year(date.year)]);
                }
            }
            Self::ZhCn => {
                if with_year {
                    parts.extend([LabelPart::Year(date.year), Literal("年")]);
                }
                parts.extend([month, day, Literal("日")]);
                if weekday {
                    parts.push(week);
                }
            }
        }
        parts
    }
}

#[derive(Clone, Copy)]
enum LabelPart {
    Weekday(&'static str),
    Month(&'static str),
    Day(u8),
    Year(i32),
    Literal(&'static str),
}

impl LabelPart {
    fn push(self, out: &mut String) {
        use fmt::Write as _;
        match self {
            Self::Weekday(text) | Self::Month(text) | Self::Literal(text) => out.push_str(text),
            Self::Day(day) => {
                let _ = write!(out, "{day}");
            }
            Self::Year(year) => {
                let _ = write!(out, "{year}");
            }
        }
    }
}

fn joined(parts: &[LabelPart]) -> String {
    let mut out = String::new();
    for part in parts {
        part.push(&mut out);
    }
    out
}

/// `Wed Oct 21`、`Oct 21 → Oct 24`;不在当前年时带年;没有值返回 `None`。
pub fn format_date_label(
    value: Option<CalendarValue>,
    today: Date,
    locale: DateLocale,
) -> Option<String> {
    Some(match value? {
        CalendarValue::Day(date) => {
            joined(&locale.label_parts(date, true, date.year != today.year))
        }
        CalendarValue::Range(DateRange { from, to }) => {
            let with_year = from.year != today.year || to.is_some_and(|to| to.year != today.year);
            let text = |date| joined(&locale.label_parts(date, false, with_year));
            match to {
                Some(to) => format!("{} → {}", text(from), text(to)),
                None => format!("{} →", text(from)),
            }
        }
    })
}

/// 固定宽度用的占位:每一段是一叠候选文字,叠在一格里由最宽的撑开
/// (所有星期名、所有月名、两位日,其余照写)。
pub fn date_label_slots(
    value: Option<CalendarValue>,
    today: Date,
    locale: DateLocale,
    range: bool,
) -> Vec<Vec<SharedString>> {
    let with_year = value.is_some_and(|value| {
        let value = value.range();
        value.from.year != today.year || value.to.is_some_and(|to| to.year != today.year)
    });
    let stacks: Vec<Vec<SharedString>> = locale
        .label_parts(today, !range, with_year)
        .into_iter()
        .map(|part| match part {
            LabelPart::Weekday(_) => (0..7)
                .map(|day| SharedString::from(locale.weekday_short(day)))
                .collect(),
            LabelPart::Month(_) => (1..=12)
                .map(|month| SharedString::from(locale.month_short(month)))
                .collect(),
            LabelPart::Day(_) => vec!["00".into()],
            part => vec![joined(&[part]).into()],
        })
        .collect();
    if range {
        let mut out = stacks.clone();
        out.push(vec![" → ".into()]);
        out.extend(stacks);
        out
    } else {
        stacks
    }
}

// ------------------------------------------------------------------------------------------------
// 手动输入

/// 名字前至少 3 个字母对得上时返回序号(从 0 起)。
fn name_index(word: &str, locale: DateLocale, month: bool) -> Option<usize> {
    let count = if month { 12u8 } else { 7 };
    for locale in [locale, DateLocale::EnUs] {
        for long in [true, false] {
            let name = |index: u8| {
                match (month, long) {
                    (true, true) => locale.month_long(index + 1),
                    (true, false) => locale.month_short(index + 1),
                    (false, true) => locale.weekday_long(index),
                    (false, false) => locale.weekday_short(index),
                }
                .to_lowercase()
            };
            // 整个缩写对得上不限长度,前缀匹配至少 3 个字母。
            if let Some(index) = (0..count).find(|&index| name(index) == word) {
                return Some(usize::from(index));
            }
            if word.chars().count() >= 3
                && let Some(index) = (0..count).find(|&index| name(index).starts_with(word))
            {
                return Some(usize::from(index));
            }
        }
    }
    None
}

fn number(text: &str, max_len: usize) -> Option<u32> {
    (!text.is_empty() && text.len() <= max_len && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// 解析一天;不存在的日期或认不出的写法返回 `None`。
pub fn parse_date_input(text: &str, today: Date, locale: DateLocale) -> Option<Date> {
    let lower = text.to_lowercase().replace(',', " ");
    let words: Vec<&str> = lower.split_whitespace().collect();
    if let [word] = words[..] {
        match word {
            "yesterday" => return Some(today.add_days(-1)),
            "today" => return Some(today),
            "tomorrow" => return Some(today.add_days(1)),
            _ => {}
        }
        let build = |year: u32, month: u32, day: u32| {
            Date::new(year as i32, month.try_into().ok()?, day.try_into().ok()?)
        };
        let iso: Vec<&str> = word.split('-').collect();
        if let [year, month, day] = iso[..]
            && year.len() == 4
        {
            return build(number(year, 4)?, number(month, 2)?, number(day, 2)?);
        }
        let parts: Vec<&str> = word.split(['/', '.']).collect();
        if (2..=3).contains(&parts.len()) && parts.iter().all(|part| number(part, 4).is_some()) {
            let (first, second) = (number(parts[0], 2)?, number(parts[1], 2)?);
            let (month, day) = if locale.month_first() {
                (first, second)
            } else {
                (second, first)
            };
            let year = match parts.get(2) {
                Some(year) if year.len() == 4 => number(year, 4)?,
                Some(year) if year.len() == 2 => number(year, 2)? + 2000,
                Some(_) => return None,
                None => today.year as u32,
            };
            return build(year, month, day);
        }
    }
    let (mut month, mut day, mut year) = (0u8, 0u8, 0i32);
    for word in words {
        let ordinal = ["st", "nd", "rd", "th", "."]
            .iter()
            .find_map(|suffix| word.strip_suffix(suffix))
            .unwrap_or(word);
        if day == 0
            && let Some(value) = number(ordinal, 2)
        {
            day = value as u8;
        } else if year == 0 && word.len() == 4 && number(word, 4).is_some() {
            year = number(word, 4)? as i32;
        } else {
            let clean = word.strip_suffix('.').unwrap_or(word);
            match (month == 0).then(|| name_index(clean, locale, true)).flatten() {
                Some(index) => month = index as u8 + 1,
                None => {
                    name_index(clean, locale, false)?;
                }
            }
        }
    }
    if month == 0 || day == 0 {
        return None;
    }
    Date::new(if year == 0 { today.year } else { year }, month, day)
}

/// 两天用 `→ -> – — to` 或两侧带空格的 `-` 分隔,顺序任意;只写一天是单日范围。
pub fn parse_range_input(text: &str, today: Date, locale: DateLocale) -> Option<DateRange> {
    let mut marked = text.to_lowercase();
    for separator in ["→", "->", "–", "—"] {
        marked = marked.replace(separator, "\n");
    }
    let marked = marked
        .split_whitespace()
        .map(|word| if word == "to" || word == "-" { "\n" } else { word })
        .collect::<Vec<_>>()
        .join(" ");
    let mut parts = marked.split('\n').map(str::trim);
    let from = parse_date_input(parts.next()?, today, locale)?;
    let to = match parts.next() {
        Some(part) => parse_date_input(part, today, locale)?,
        None => from,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(DateRange::new(from.min(to), from.max(to)))
}

// ------------------------------------------------------------------------------------------------
// 时间

const LAST_MINUTE: u16 = 23 * 60 + 59;

/// 一天里的时刻,精确到分。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(u16);

/// 同一天内的开始与结束时间。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeRange {
    pub start: Time,
    pub end: Time,
}

impl Time {
    pub const fn new(hour: u8, minute: u8) -> Option<Self> {
        if hour > 23 || minute > 59 {
            return None;
        }
        Some(Self(hour as u16 * 60 + minute as u16))
    }

    /// 超出一天的分钟数夹到 `00:00`–`23:59`。
    pub fn from_minutes(minutes: i32) -> Self {
        Self(minutes.clamp(0, i32::from(LAST_MINUTE)) as u16)
    }

    pub const fn minutes(self) -> u16 {
        self.0
    }

    /// 本地当前时刻。
    pub fn now() -> Self {
        let (_, _, _, hour, minute) = local_now();
        Self(u16::from(hour) * 60 + u16::from(minute))
    }

    /// `930`、`11:30am`、`9pm`、`9h` 等;认不出返回 `None`。
    pub fn parse(text: &str) -> Option<Self> {
        let clean: String = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect();
        let (body, suffix) = ["am", "pm", "a", "p"]
            .iter()
            .find_map(|suffix| Some((clean.strip_suffix(suffix)?, Some(*suffix))))
            .unwrap_or((clean.as_str(), None));
        let split = body.find(|c: char| !c.is_ascii_digit());
        let (hour, minute) = match split {
            Some(at) => {
                let (hour, rest) = body.split_at(at);
                let rest = rest.strip_prefix([':', '.', 'h'])?;
                let minute = match rest.len() {
                    0 => 0,
                    2 => number(rest, 2)?,
                    _ => return None,
                };
                (number(hour, 2)?, minute)
            }
            None => match body.len() {
                1 | 2 => (number(body, 2)?, 0),
                3 | 4 => {
                    let at = body.len() - 2;
                    (number(&body[..at], 2)?, number(&body[at..], 2)?)
                }
                _ => return None,
            },
        };
        let hour = match suffix {
            Some(suffix) => {
                if !(1..=12).contains(&hour) {
                    return None;
                }
                hour % 12 + if suffix.starts_with('p') { 12 } else { 0 }
            }
            None => hour,
        };
        Self::new(u8::try_from(hour).ok()?, u8::try_from(minute).ok()?)
    }

    /// 按 locale 与时制显示。
    pub fn format(self, locale: DateLocale, cycle: Option<HourCycle>) -> String {
        let (hour, minute) = (self.0 / 60, self.0 % 60);
        match cycle.unwrap_or(locale.hour_cycle()) {
            HourCycle::H24 => format!("{hour:02}:{minute:02}"),
            HourCycle::H12 => {
                let shown = match hour % 12 {
                    0 => 12,
                    other => other,
                };
                let pm = hour >= 12;
                match locale {
                    DateLocale::EnUs => {
                        format!("{shown}:{minute:02} {}", if pm { "PM" } else { "AM" })
                    }
                    DateLocale::EnGb => {
                        format!("{shown}:{minute:02} {}", if pm { "pm" } else { "am" })
                    }
                    DateLocale::ZhCn => {
                        format!("{}{shown}:{minute:02}", if pm { "下午" } else { "上午" })
                    }
                }
            }
        }
    }
}

impl fmt::Display for Time {
    /// `HH:mm`。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

/// `90` → `1h 30min`。
pub fn format_duration(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest}min"),
        (hours, 0) => format!("{hours}h"),
        (hours, rest) => format!("{hours}h {rest}min"),
    }
}

/// 时间列表的一行;结束时间列表带相对开始的分钟数。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeSlot {
    pub time: Time,
    pub duration: Option<u16>,
}

pub fn time_slots(step: u32) -> Vec<TimeSlot> {
    let step = step.max(1) as usize;
    (0..=usize::from(LAST_MINUTE))
        .step_by(step)
        .map(|minute| TimeSlot {
            time: Time(minute as u16),
            duration: None,
        })
        .collect()
}

/// 结束时间:从 `start + step` 起到 23:59;没有开始时间时以向下取整到 step 的当前时间为基准。
pub fn end_slots(start: Option<Time>, step: u32, now: Time) -> Vec<TimeSlot> {
    let step = step.clamp(1, u32::from(LAST_MINUTE)) as u16;
    let base = start.map_or(now.0 / step * step, |start| start.0);
    let mut slots: Vec<TimeSlot> = (u32::from(base) + u32::from(step)..=u32::from(LAST_MINUTE))
        .step_by(usize::from(step))
        .map(|minute| TimeSlot {
            time: Time(minute as u16),
            duration: Some(minute as u16 - base),
        })
        .collect();
    if slots.is_empty() {
        slots.push(TimeSlot {
            time: Time(LAST_MINUTE),
            duration: Some(LAST_MINUTE - base),
        });
    }
    slots
}

/// 离 `time` 最近的一行;列表为空时返回 0。
pub fn nearest_slot(slots: &[TimeSlot], time: Time) -> usize {
    slots
        .iter()
        .enumerate()
        .min_by_key(|(_, slot)| slot.time.0.abs_diff(time.0))
        .map_or(0, |(index, _)| index)
}

/// 改开始时间保持时长;先选结束时间时开始取它前一小时;结束不晚于开始则忽略(返回原值)。
pub fn set_time_range(range: Option<TimeRange>, start: bool, time: Time) -> Option<TimeRange> {
    let minutes = i32::from(time.0);
    if start {
        let length = range.map_or(60, |range| i32::from(range.end.0) - i32::from(range.start.0));
        return Some(TimeRange {
            start: time,
            end: Time::from_minutes(minutes + length),
        });
    }
    let from = range.map_or_else(|| Time::from_minutes(minutes - 60), |range| range.start);
    if time > from {
        Some(TimeRange {
            start: from,
            end: time,
        })
    } else {
        range
    }
}
