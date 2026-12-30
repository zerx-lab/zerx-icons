//! DatePicker 的纯函数,移植自 `packages/ui-core/src/components/date-picker.ts`。
//! 引擎里没有 `Intl`,名称内置英文与中文;`en-GB` 只在日月顺序和 24 小时制上不同。

use crate::date::{Day, MONTHS, WEEKDAYS, ZH_WEEKDAYS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    Us,
    Gb,
    Zh,
}

impl Style {
    /// BCP 47 标签;认不出按 `en-US`。
    pub(crate) fn of(tag: &str) -> Style {
        let mut parts = tag.split(['-', '_']);
        let language = parts.next().unwrap_or_default();
        if language.eq_ignore_ascii_case("zh") {
            Style::Zh
        } else if language.eq_ignore_ascii_case("en")
            && parts.any(|part| part.eq_ignore_ascii_case("GB"))
        {
            Style::Gb
        } else {
            Style::Us
        }
    }

    /// 没有系统设置可读时的时制。
    pub(crate) fn twelve_hour(self) -> bool {
        self == Style::Us
    }

    fn month_short(self, month: u32) -> String {
        match self {
            Style::Zh => format!("{month}月"),
            Style::Gb if month == 9 => "Sept".to_owned(),
            _ => MONTHS[month as usize - 1][..3].to_owned(),
        }
    }

    fn month_long(self, month: u32) -> String {
        match self {
            Style::Zh => {
                const NAMES: [&str; 12] = [
                    "一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月",
                    "十月", "十一月", "十二月",
                ];
                NAMES[month as usize - 1].to_owned()
            }
            _ => MONTHS[month as usize - 1].to_owned(),
        }
    }

    fn weekday_short(self, weekday: u8) -> String {
        match self {
            Style::Zh => format!("周{}", ZH_WEEKDAYS[usize::from(weekday)]),
            _ => WEEKDAYS[usize::from(weekday)][..3].to_owned(),
        }
    }

    fn weekday_long(self, weekday: u8) -> String {
        match self {
            Style::Zh => format!("星期{}", ZH_WEEKDAYS[usize::from(weekday)]),
            _ => WEEKDAYS[usize::from(weekday)].to_owned(),
        }
    }

    /// 日期标签的各段;`weekday` 为假时是范围端点的写法。
    fn parts(self, date: Day, weekday: bool, with_year: bool) -> Vec<Part> {
        let (year, month, day) = date.ymd();
        let month = Part::Month(self.month_short(month));
        let day = Part::Day(day);
        let week = Part::Weekday(self.weekday_short(date.weekday()));
        let literal = |text: &str| Part::Literal(text.to_owned());
        let mut parts = Vec::with_capacity(8);
        match self {
            Style::Us => {
                if weekday {
                    parts.extend([week, literal(" ")]);
                }
                parts.extend([month, literal(" "), day]);
                if with_year {
                    parts.extend([literal(", "), Part::Year(year)]);
                }
            }
            Style::Gb => {
                if weekday {
                    parts.extend([week, literal(" ")]);
                }
                parts.extend([day, literal(" "), month]);
                if with_year {
                    parts.extend([literal(" "), Part::Year(year)]);
                }
            }
            Style::Zh => {
                if with_year {
                    parts.extend([Part::Year(year), literal("年")]);
                }
                parts.extend([month, day, literal("日")]);
                if weekday {
                    parts.push(week);
                }
            }
        }
        parts
    }

    fn label(self, date: Day, weekday: bool, with_year: bool) -> String {
        self.parts(date, weekday, with_year)
            .iter()
            .map(Part::text)
            .collect()
    }
}

enum Part {
    Weekday(String),
    Month(String),
    Day(u32),
    Year(i32),
    Literal(String),
}

impl Part {
    fn text(&self) -> String {
        match self {
            Part::Weekday(text) | Part::Month(text) | Part::Literal(text) => text.clone(),
            Part::Day(day) => day.to_string(),
            Part::Year(year) => year.to_string(),
        }
    }
}

/* ── 日期标签 ── */

/// 标签里的值:单日,或范围(可能只定了起点)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dates {
    One(Day),
    Span(Day, Option<Day>),
}

impl Dates {
    fn outside_year(self, year: i32) -> bool {
        match self {
            Dates::One(day) => day.year() != year,
            Dates::Span(from, to) => from.year() != year || to.is_some_and(|to| to.year() != year),
        }
    }
}

/// `Wed Oct 21`、`Oct 21 → Oct 24`;不在当前年时带年;没有值返回 `None`。
pub(crate) fn date_label(value: Option<Dates>, today: Day, style: Style) -> Option<String> {
    let value = value?;
    let with_year = value.outside_year(today.year());
    Some(match value {
        Dates::One(day) => style.label(day, true, with_year),
        Dates::Span(from, Some(to)) => format!(
            "{} → {}",
            style.label(from, false, with_year),
            style.label(to, false, with_year)
        ),
        Dates::Span(from, None) => format!("{} →", style.label(from, false, with_year)),
    })
}

/// 固定宽度用的占位:每一段是一叠候选文字,叠在一格里由最宽的撑开
/// (所有星期名、所有月名、两位日,其余照写)。
pub(crate) fn label_slots(
    value: Option<Dates>,
    today: Day,
    style: Style,
    range: bool,
) -> Vec<Vec<String>> {
    let with_year = value.is_some_and(|value| value.outside_year(today.year()));
    let stacks = || -> Vec<Vec<String>> {
        style
            .parts(today, !range, with_year)
            .into_iter()
            .map(|part| match part {
                Part::Weekday(_) => (0..7).map(|day| style.weekday_short(day)).collect(),
                Part::Month(_) => (1..=12).map(|month| style.month_short(month)).collect(),
                Part::Day(_) => vec!["00".to_owned()],
                part => vec![part.text()],
            })
            .collect()
    };
    let mut all = stacks();
    if range {
        all.push(vec![" → ".to_owned()]);
        all.extend(stacks());
    }
    all
}

/* ── 手动输入 ── */

/// 名字前至少 3 个字母对得上时返回序号(从 0 起);整个缩写对得上不限长度。
fn name_index(word: &str, style: Style, month: bool) -> Option<u32> {
    let count: u8 = if month { 12 } else { 7 };
    for style in [style, Style::Us] {
        for long in [true, false] {
            let name = |index: u8| {
                match (month, long) {
                    (true, true) => style.month_long(u32::from(index) + 1),
                    (true, false) => style.month_short(u32::from(index) + 1),
                    (false, true) => style.weekday_long(index),
                    (false, false) => style.weekday_short(index),
                }
                .to_lowercase()
            };
            let exact = (0..count).find(|&index| name(index) == word);
            let found = exact.or_else(|| {
                (word.chars().count() >= 3)
                    .then(|| (0..count).find(|&index| name(index).starts_with(word)))
                    .flatten()
            });
            if let Some(index) = found {
                return Some(u32::from(index));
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
pub(crate) fn parse_date_input(text: &str, today: Day, style: Style) -> Option<Day> {
    let lower = text.to_lowercase().replace(',', " ");
    let words: Vec<&str> = lower.split_whitespace().collect();
    if let [word] = words[..] {
        match word {
            "yesterday" => return Some(today.add_days(-1)),
            "today" => return Some(today),
            "tomorrow" => return Some(today.add_days(1)),
            _ => {}
        }
        let build = |year: u32, month: u32, day: u32| Day::checked(year as i32, month, day);
        if let [year, month, day] = word.split('-').collect::<Vec<_>>()[..]
            && year.len() == 4
        {
            return build(number(year, 4)?, number(month, 2)?, number(day, 2)?);
        }
        let parts: Vec<&str> = word.split(['/', '.']).collect();
        if (2..=3).contains(&parts.len()) && parts.iter().all(|part| number(part, 4).is_some()) {
            let (first, second) = (number(parts[0], 2)?, number(parts[1], 2)?);
            let (month, day) = if style == Style::Gb {
                (second, first)
            } else {
                (first, second)
            };
            let year = match parts.get(2) {
                Some(year) if year.len() == 4 => number(year, 4)?,
                Some(year) if year.len() == 2 => number(year, 2)? + 2000,
                Some(_) => return None,
                None => today.year() as u32,
            };
            return build(year, month, day);
        }
    }
    let (mut month, mut day, mut year) = (0u32, 0u32, 0i32);
    for word in words {
        let ordinal = ["st", "nd", "rd", "th", "."]
            .iter()
            .find_map(|suffix| word.strip_suffix(suffix))
            .unwrap_or(word);
        if day == 0
            && let Some(value) = number(ordinal, 2)
        {
            day = value;
        } else if year == 0 && word.len() == 4 && number(word, 4).is_some() {
            year = number(word, 4)? as i32;
        } else {
            let clean = word.strip_suffix('.').unwrap_or(word);
            match (month == 0).then(|| name_index(clean, style, true)).flatten() {
                Some(index) => month = index + 1,
                None => {
                    name_index(clean, style, false)?;
                }
            }
        }
    }
    if month == 0 || day == 0 {
        return None;
    }
    Day::checked(if year == 0 { today.year() } else { year }, month, day)
}

/// 两天用 `→ -> – — to` 或两侧带空格的 `-` 分隔,顺序任意;只写一天是单日范围。
pub(crate) fn parse_range_input(text: &str, today: Day, style: Style) -> Option<(Day, Day)> {
    let mut marked = text.to_lowercase();
    for separator in ["→", "->", "–", "—"] {
        marked = marked.replace(separator, " \n ");
    }
    let marked = marked
        .split(' ')
        .map(|word| if word == "to" || word == "-" { "\n" } else { word })
        .collect::<Vec<_>>()
        .join(" ");
    let mut parts = marked.split('\n').map(str::trim);
    let from = parse_date_input(parts.next()?, today, style)?;
    let to = match parts.next() {
        Some(part) => parse_date_input(part, today, style)?,
        None => from,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((from.min(to), from.max(to)))
}

/* ── 时间(分钟数) ── */

pub(crate) const LAST_MINUTE: u32 = 23 * 60 + 59;

/// `HH:mm` → 分钟数;其他写法返回 `None`。
pub(crate) fn minutes_of(time: &str) -> Option<u32> {
    let (hour, minute) = time.split_once(':')?;
    let (hour, minute) = (number(hour, 2)?, number(minute, 2)?);
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// 分钟数(超出一天的夹住)→ `HH:mm`。
pub(crate) fn time_of(minutes: u32) -> String {
    let value = minutes.min(LAST_MINUTE);
    format!("{:02}:{:02}", value / 60, value % 60)
}

/// `930`、`11:30am`、`9pm`、`9h` 等;认不出返回 `None`。
pub(crate) fn parse_time(text: &str) -> Option<u32> {
    let clean: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    let (body, suffix) = ["am", "pm", "a", "p"]
        .iter()
        .find_map(|suffix| Some((clean.strip_suffix(suffix)?, Some(*suffix))))
        .unwrap_or((clean.as_str(), None));
    let (hour, minute) = match body.find(|c: char| !c.is_ascii_digit()) {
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
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

pub(crate) fn format_time(minutes: u32, style: Style, twelve: bool) -> String {
    let (hour, minute) = (minutes / 60, minutes % 60);
    if !twelve {
        return format!("{hour:02}:{minute:02}");
    }
    let shown = match hour % 12 {
        0 => 12,
        other => other,
    };
    let pm = hour >= 12;
    match style {
        Style::Us => format!("{shown}:{minute:02} {}", if pm { "PM" } else { "AM" }),
        Style::Gb => format!("{shown}:{minute:02} {}", if pm { "pm" } else { "am" }),
        Style::Zh => format!("{}{shown}:{minute:02}", if pm { "下午" } else { "上午" }),
    }
}

/// `90` → `1h 30min`。
pub(crate) fn format_duration(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest}min"),
        (hours, 0) => format!("{hours}h"),
        (hours, rest) => format!("{hours}h {rest}min"),
    }
}

/// 时间列表的一行;结束时间列表带相对开始的分钟数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot {
    pub time: u32,
    pub duration: Option<u32>,
}

pub(crate) fn time_slots(step: u32) -> Vec<Slot> {
    (0..=LAST_MINUTE)
        .step_by(step.max(1) as usize)
        .map(|time| Slot {
            time,
            duration: None,
        })
        .collect()
}

/// 结束时间:从 `start + step` 起到 23:59;没有开始时间时以向下取整到 step 的当前时间为基准。
pub(crate) fn end_slots(start: Option<u32>, step: u32, now: u32) -> Vec<Slot> {
    let step = step.clamp(1, LAST_MINUTE);
    let base = start.unwrap_or(now / step * step);
    let mut slots: Vec<Slot> = (base + step..=LAST_MINUTE)
        .step_by(step as usize)
        .map(|time| Slot {
            time,
            duration: Some(time - base),
        })
        .collect();
    if slots.is_empty() {
        slots.push(Slot {
            time: LAST_MINUTE,
            duration: Some(LAST_MINUTE.saturating_sub(base)),
        });
    }
    slots
}

/// 离 `time` 最近的一行。
pub(crate) fn nearest_slot(slots: &[Slot], time: u32) -> usize {
    slots
        .iter()
        .enumerate()
        .min_by_key(|(_, slot)| slot.time.abs_diff(time))
        .map_or(0, |(index, _)| index)
}

/// 改开始时间保持时长;先选结束时间时开始取它前一小时;结束不晚于开始则忽略(返回原值)。
pub(crate) fn set_time_range(
    range: Option<(u32, u32)>,
    start: bool,
    time: u32,
) -> Option<(u32, u32)> {
    if start {
        let length = range.map_or(60, |(from, to)| to.saturating_sub(from));
        return Some((time, (time + length).min(LAST_MINUTE)));
    }
    let from = range.map_or_else(|| time.saturating_sub(60), |(from, _)| from);
    if time > from {
        Some((from, time))
    } else {
        range
    }
}
