//! 日历与日期选择器用的纯函数,移植自 `packages/ui-core/src/components/date.ts`。
//!
//! 日期是 epoch 日序号(1970-01-01 为 0),对外写成 `YYYY-MM-DD`,按本地日历日比较,
//! 不带时刻和时区,夏令时不会让某天消失或重复。QuickJS 和引擎都没有 `Intl`,名称只
//! 内置英文与中文,其余 locale 用英文。

use std::rc::Rc;

#[cfg(test)]
mod tests;

/// 一个日历日。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Day(pub i32);

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// `month` 是 1–12。
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    /// 调用方保证是合法日期。
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Day {
        let y = year - i32::from(month <= 2);
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let shifted = (month as i32 + 9) % 12;
        let doy = (153 * shifted + 2) / 5 + day as i32 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Day(era * 146_097 + doe - 719_468)
    }

    /// `(年, 月 1–12, 日)`。
    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (yoe + era * 400 + i32::from(month <= 2), month, day)
    }

    /// 格式不对或日期不存在(2/30、13 月)时返回 `None`。
    pub fn parse(text: &str) -> Option<Day> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let number = |from: usize, to: usize| -> Option<u32> {
            bytes[from..to].iter().try_fold(0, |all, &byte| {
                byte.is_ascii_digit()
                    .then(|| all * 10 + u32::from(byte - b'0'))
            })
        };
        Day::checked(number(0, 4)? as i32, number(5, 7)?, number(8, 10)?)
    }

    pub fn checked(year: i32, month: u32, day: u32) -> Option<Day> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
            .then(|| Day::from_ymd(year, month, day))
    }

    pub fn iso(self) -> String {
        let (year, month, day) = self.ymd();
        format!("{year:04}-{month:02}-{day:02}")
    }

    pub fn year(self) -> i32 {
        self.ymd().0
    }

    pub fn month(self) -> u32 {
        self.ymd().1
    }

    pub fn day_of_month(self) -> u32 {
        self.ymd().2
    }

    pub fn add_days(self, days: i32) -> Day {
        Day(self.0 + days)
    }

    /// 目标月没有这一天时落到月末(1/31 加一个月是 2/28 或 2/29)。
    pub fn add_months(self, months: i32) -> Day {
        let (year, month, day) = self.ymd();
        let index = year * 12 + month as i32 - 1 + months;
        let year = index.div_euclid(12);
        let month = index.rem_euclid(12) as u32 + 1;
        Day::from_ymd(year, month, day.min(days_in_month(year, month)))
    }

    pub fn start_of_month(self) -> Day {
        Day(self.0 - self.day_of_month() as i32 + 1)
    }

    pub fn end_of_month(self) -> Day {
        let (year, month, day) = self.ymd();
        Day(self.0 + (days_in_month(year, month) - day) as i32)
    }

    pub fn same_month(self, other: Day) -> bool {
        let (a, b) = (self.ymd(), other.ymd());
        a.0 == b.0 && a.1 == b.1
    }

    /// `to` 所在月减 `self` 所在月。
    pub fn months_to(self, to: Day) -> i32 {
        let index = |day: Day| {
            let (year, month, _) = day.ymd();
            year * 12 + month as i32
        };
        index(to) - index(self)
    }

    /// 0 是周日。
    pub fn weekday(self) -> u8 {
        // 1970-01-01 是周四
        (self.0 + 4).rem_euclid(7) as u8
    }

    pub fn start_of_week(self, week_start: u8) -> Day {
        Day(self.0 - i32::from((self.weekday() + 7 - week_start % 7) % 7))
    }

    pub fn end_of_week(self, week_start: u8) -> Day {
        Day(self.start_of_week(week_start).0 + 6)
    }
}

/// 覆盖整月的周,每周 7 天(含邻月日期),4–6 行。
pub fn month_weeks(month: Day, week_start: u8) -> Vec<[Day; 7]> {
    let first = month.start_of_month().start_of_week(week_start);
    let last = month.end_of_month();
    (first.0..=last.0)
        .step_by(7)
        .map(|start| std::array::from_fn(|i| Day(start + i as i32)))
        .collect()
}

/// 第 1 周是含 1 月 `first_week_contains` 日的那一周;ISO 8601 是周一起始、含 1 月 4 日。
pub fn week_number(date: Day, week_start: u8, first_week_contains: u32) -> u32 {
    let start = date.start_of_week(week_start);
    let week_one =
        |year: i32| Day::from_ymd(year, 1, first_week_contains).start_of_week(week_start);
    let mut year = date.year() + 1;
    while week_one(year) > start {
        year -= 1;
    }
    ((start.0 - week_one(year).0) / 7 + 1) as u32
}

pub fn iso_week(date: Day) -> u32 {
    week_number(date, 1, 4)
}

/// 本地时间:`(今天, 从零点起的分钟数)`。
pub fn local_now() -> (Day, u32) {
    let ms = nsh_core::time::unix_ms();
    let seconds = (ms / 1000.0).floor() as i64 + local_offset(ms);
    (
        Day(seconds.div_euclid(86_400) as i32),
        (seconds.rem_euclid(86_400) / 60) as u32,
    )
}

/// 本地时间相对 UTC 的偏移,秒,东为正。
#[cfg(not(target_arch = "wasm32"))]
fn local_offset(ms: f64) -> i64 {
    use chrono::{Offset, TimeZone};
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64).unwrap_or_default();
    i64::from(
        chrono::Local
            .offset_from_utc_datetime(&utc.naive_utc())
            .fix()
            .local_minus_utc(),
    )
}

#[cfg(target_arch = "wasm32")]
fn local_offset(ms: f64) -> i64 {
    #[link(wasm_import_module = "nsh")]
    unsafe extern "C" {
        /// `nsh.js` 的 `localOffset`,浏览器给的偏移(秒)。
        fn local_offset(ms: f64) -> f64;
    }
    // SAFETY: 宿主的纯函数。
    let east = unsafe { local_offset(ms) };
    if east.is_finite() { east as i64 } else { 0 }
}

pub fn today() -> Day {
    local_now().0
}

/* ── 匹配器 ── */

/// 一条日期规则。
#[derive(Clone)]
pub enum Matcher {
    On(Day),
    /// 两端都算。
    Between(Day, Day),
    /// `before` 之前与 `after` 之后;`before` 晚于 `after` 时是两者之间。
    Outside {
        before: Option<Day>,
        after: Option<Day>,
    },
    /// 0 是周日。
    Weekdays(Vec<u8>),
    Custom(Rc<dyn Fn(Day) -> bool>),
}

impl Matcher {
    pub fn matches(&self, date: Day) -> bool {
        match self {
            Matcher::On(day) => date == *day,
            Matcher::Between(from, to) => date >= *from && date <= *to,
            Matcher::Outside { before, after } => match (*before, *after) {
                (Some(before), Some(after)) if before > after => date > after && date < before,
                (Some(before), Some(after)) => date < before || date > after,
                (Some(before), None) => date < before,
                (None, after) => after.is_some_and(|after| date > after),
            },
            Matcher::Weekdays(days) => days.contains(&date.weekday()),
            Matcher::Custom(rule) => rule(date),
        }
    }
}

pub fn matches_any(date: Day, matchers: &[Matcher]) -> bool {
    matchers.iter().any(|matcher| matcher.matches(date))
}

/// 哪些日子选不了。
#[derive(Clone, Default)]
pub struct Availability {
    pub disabled: Vec<Matcher>,
    pub booked: Vec<Matcher>,
    /// 给了它时只有匹配的日子能选。
    pub available: Option<Vec<Matcher>>,
}

impl Availability {
    pub fn unavailable(&self, date: Day) -> bool {
        matches_any(date, &self.disabled)
            || matches_any(date, &self.booked)
            || self
                .available
                .as_ref()
                .is_some_and(|available| !matches_any(date, available))
    }

    /// 两端都算。
    pub fn range_blocked(&self, from: Day, to: Day) -> bool {
        (from.0..=to.0).any(|day| self.unavailable(Day(day)))
    }
}

/* ── 选择状态机 ── */

/// 一段日期;`to` 没有时是只定了起点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub from: Day,
    pub to: Option<Day>,
}

pub fn pick_single(value: Option<Day>, date: Day, required: bool) -> Option<Day> {
    if value == Some(date) {
        required.then_some(date)
    } else {
        Some(date)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PickRules {
    pub required: bool,
    /// 范围最少晚数,0 不限。
    pub min: i32,
    /// 范围最多晚数,0 不限。
    pub max: i32,
}

/// 第一下开新范围,第二下定终点。终点不满足 `min`/`max` 或范围跨过不可用日时,
/// 从所点日期重新开始。返回 `(值, 是否只定了起点)`。
pub fn pick_range(
    current: Option<Range>,
    picking: bool,
    date: Day,
    rules: PickRules,
    availability: &Availability,
) -> (Option<Range>, bool) {
    let PickRules { required, min, max } = rules;
    let fresh = Range {
        from: date,
        to: None,
    };
    let Some(current) = current.filter(|_| picking) else {
        if !required
            && current.is_some_and(|current| current.from == date && current.to == Some(date))
        {
            return (None, false);
        }
        return (Some(fresh), true);
    };
    let start = current.from;
    if date == start && min > 0 {
        return if required {
            (
                Some(Range {
                    from: start,
                    to: None,
                }),
                true,
            )
        } else {
            (None, false)
        };
    }
    let (from, to) = (date.min(start), date.max(start));
    let nights = to.0 - from.0;
    if (max > 0 && nights > max)
        || (min > 1 && nights < min)
        || availability.range_blocked(from, to)
    {
        return (Some(fresh), true);
    }
    (Some(Range { from, to: Some(to) }), false)
}

/* ── 键盘移动 ── */

#[derive(Debug, Clone, Copy, Default)]
pub struct Moving {
    pub week_start: u8,
    pub shift: bool,
    pub rtl: bool,
    pub start_month: Option<Day>,
    pub end_month: Option<Day>,
}

/// 导航键的目标日。目标不可用时沿同方向同步长继续找;越过 `start_month`/`end_month`
/// 停在边界。不是导航键返回 `None`;没有可去的日子返回原值。
pub fn move_date(
    date: Day,
    key: &str,
    options: Moving,
    availability: &Availability,
) -> Option<Day> {
    #[derive(Clone, Copy)]
    enum Step {
        Days(i32),
        Months(i32),
        WeekStart,
        WeekEnd,
    }
    let Moving {
        week_start,
        shift,
        rtl,
        start_month,
        end_month,
    } = options;
    let arrow = |days: i32| {
        if shift {
            Step::Months(days.signum() * if days.abs() == 7 { 12 } else { 1 })
        } else {
            Step::Days(days)
        }
    };
    let flip = if rtl { -1 } else { 1 };
    // Home/End 落到不可用日时往周内回找。
    let mut back = 0;
    let step = match key {
        "ArrowLeft" => arrow(-flip),
        "ArrowRight" => arrow(flip),
        "ArrowUp" => arrow(-7),
        "ArrowDown" => arrow(7),
        "PageUp" => Step::Months(if shift { -12 } else { -1 }),
        "PageDown" => Step::Months(if shift { 12 } else { 1 }),
        "Home" => {
            back = 1;
            Step::WeekStart
        }
        "End" => {
            back = -1;
            Step::WeekEnd
        }
        _ => return None,
    };
    let apply = |from: Day| match step {
        Step::Days(days) => from.add_days(days),
        Step::Months(months) => from.add_months(months),
        Step::WeekStart => from.start_of_week(week_start),
        Step::WeekEnd => from.end_of_week(week_start),
    };
    let min = start_month.map(Day::start_of_month);
    let max = end_month.map(Day::end_of_month);
    let clamp = |day: Day| match (min, max) {
        (Some(min), _) if day < min => min,
        (_, Some(max)) if day > max => max,
        _ => day,
    };
    let mut target = clamp(apply(date));
    // 上限只为防止匹配器把所有日期都排除时死循环。
    for _ in 0..732 {
        if !availability.unavailable(target) {
            break;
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
    Some(if availability.unavailable(target) {
        date
    } else {
        target
    })
}

/* ── locale ── */

/// 内置了名称的语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Zh,
}

pub fn lang(locale: &str) -> Lang {
    if locale.starts_with("zh") {
        Lang::Zh
    } else {
        Lang::En
    }
}

pub fn week_start_of(locale: &str) -> u8 {
    let region = locale
        .split(['-', '_'])
        .skip(1)
        .find(|part| part.len() == 2);
    match region {
        Some("US" | "CA" | "JP" | "BR" | "IL" | "IN" | "MX" | "KR" | "TW" | "HK") => 0,
        Some(_) => 1,
        None if locale == "en" || locale == "ja" || locale == "ko" || locale == "he" => 0,
        None => 1,
    }
}

/// 周数规则:周一起始按 ISO 8601,否则含 1 月 1 日的那周是第 1 周。
pub fn locale_week_number(date: Day, week_start: u8) -> u32 {
    if week_start == 1 {
        iso_week(date)
    } else {
        week_number(date, week_start, 1)
    }
}

pub(crate) const MONTHS: [&str; 12] = [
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
pub(crate) const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
pub(crate) const ZH_WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];

pub fn month_title(month: Day, locale: &str) -> String {
    let (year, month, _) = month.ymd();
    match lang(locale) {
        Lang::En => format!("{} {year}", MONTHS[month as usize - 1]),
        Lang::Zh => format!("{year}年{month}月"),
    }
}

/// 表头用的两字缩写和朗读用的全称。
pub fn weekday_name(weekday: u8, locale: &str) -> (String, String) {
    let index = usize::from(weekday % 7);
    match lang(locale) {
        Lang::En => (WEEKDAYS[index][..2].to_owned(), WEEKDAYS[index].to_owned()),
        Lang::Zh => (
            format!("周{}", ZH_WEEKDAYS[index]),
            format!("星期{}", ZH_WEEKDAYS[index]),
        ),
    }
}

/// 朗读用的完整日期;英语带序数后缀(`Wednesday, October 21st, 2026`)。
pub fn full_date_name(date: Day, locale: &str) -> String {
    let (year, month, day) = date.ymd();
    let weekday = usize::from(date.weekday());
    match lang(locale) {
        Lang::En => {
            let suffix = match (day % 10, day % 100) {
                (_, 11..=13) => "th",
                (1, _) => "st",
                (2, _) => "nd",
                (3, _) => "rd",
                _ => "th",
            };
            format!(
                "{}, {} {day}{suffix}, {year}",
                WEEKDAYS[weekday],
                MONTHS[month as usize - 1]
            )
        }
        Lang::Zh => format!("{year}年{month}月{day}日星期{}", ZH_WEEKDAYS[weekday]),
    }
}
