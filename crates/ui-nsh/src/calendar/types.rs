//! `Calendar` 的值和匹配器:对 TSX 与 Rust 调用方的那一层,运算在 [`crate::date`]。

use std::rc::Rc;

use nsh_core::element::{
    Arg, Callback, JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes,
};
use nsh_core::prelude::*;

use crate::date::{Day, Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalendarOrientation {
    #[default]
    Auto,
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DayTone {
    #[default]
    Muted,
    Success,
    Destructive,
}

/// A range of ISO dates; without `to` only the start is chosen.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DateRange {
    pub from: SharedString,
    pub to: Option<SharedString>,
}

/// The value of a calendar or date picker.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CalendarValue {
    /// Not set: the component keeps its own value.
    #[default]
    Uncontrolled,
    /// Nothing selected (`null`).
    Empty,
    /// One ISO date (`"2026-10-28"`).
    Date(SharedString),
    Range(DateRange),
}

/// 解析过的选中值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Selection {
    One(Day),
    Span(Range),
}

impl Selection {
    /// 单日当作首尾同一天的范围。
    pub(crate) fn range(self) -> Range {
        match self {
            Selection::One(day) => Range {
                from: day,
                to: Some(day),
            },
            Selection::Span(range) => range,
        }
    }

    pub(crate) fn one(self) -> Option<Day> {
        match self {
            Selection::One(day) => Some(day),
            Selection::Span(_) => None,
        }
    }

    pub(crate) fn value(selection: Option<Selection>) -> CalendarValue {
        match selection {
            None => CalendarValue::Empty,
            Some(Selection::One(day)) => CalendarValue::date(day.iso()),
            Some(Selection::Span(range)) => CalendarValue::range(range),
        }
    }
}

impl CalendarValue {
    pub fn date(date: impl Into<SharedString>) -> Self {
        CalendarValue::Date(date.into())
    }

    pub(crate) fn range(range: Range) -> Self {
        CalendarValue::Range(DateRange {
            from: range.from.iso().into(),
            to: range.to.map(|to| to.iso().into()),
        })
    }

    /// 不合法的日期按没有选中处理。
    pub(crate) fn selection(&self) -> Option<Selection> {
        match self {
            CalendarValue::Uncontrolled | CalendarValue::Empty => None,
            CalendarValue::Date(date) => Day::parse(date).map(Selection::One),
            CalendarValue::Range(range) => Day::parse(&range.from).map(|from| {
                Selection::Span(Range {
                    from,
                    to: range.to.as_deref().and_then(Day::parse),
                })
            }),
        }
    }
}

impl JsValue for CalendarValue {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ZxCalendarValue", |types| {
            format!(
                "/** An ISO date, a range of them, or `null` for none. */\nexport type ZxCalendarValue = string | {} | null;\n",
                <DateRange as JsValue>::ts_type(types)
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Empty),
            JsKind::String => Ok(Self::Date(value.as_string().unwrap_or_default().into())),
            _ => <DateRange as JsValue>::from_js(value).map(Self::Range),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Empty => Ok(JsOwned::new(host, host.null())),
            Self::Date(date) => date.to_js(host),
            Self::Range(range) => range.to_js(host),
        }
    }
}

/// A rule over dates.
#[derive(Clone)]
pub enum DateMatcher {
    /// One ISO date.
    Date(SharedString),
    /// `from` to `to`, inclusive.
    Range {
        from: SharedString,
        to: SharedString,
    },
    /// Before `before` and after `after`; between them when `before` is later.
    Outside {
        before: Option<SharedString>,
        after: Option<SharedString>,
    },
    /// Days of the week, 0 is Sunday.
    DayOfWeek(Vec<u8>),
    /// A function from JS, asked once per shown date.
    Js(Callback<SharedString, bool>),
    Rust(Rc<dyn Fn(&str) -> bool>),
}

impl std::fmt::Debug for DateMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Date(date) => f.debug_tuple("Date").field(date).finish(),
            Self::Range { from, to } => f.debug_tuple("Range").field(from).field(to).finish(),
            Self::Outside { before, after } => {
                f.debug_tuple("Outside").field(before).field(after).finish()
            }
            Self::DayOfWeek(days) => f.debug_tuple("DayOfWeek").field(days).finish(),
            Self::Js(_) => f.write_str("Js"),
            Self::Rust(_) => f.write_str("Rust"),
        }
    }
}

/// 函数无从比较:JS 函数再设一次就重新问。
impl PartialEq for DateMatcher {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Date(a), Self::Date(b)) => a == b,
            (Self::Range { from: a, to: b }, Self::Range { from: c, to: d }) => a == c && b == d,
            (
                Self::Outside {
                    before: a,
                    after: b,
                },
                Self::Outside {
                    before: c,
                    after: d,
                },
            ) => a == c && b == d,
            (Self::DayOfWeek(a), Self::DayOfWeek(b)) => a == b,
            (Self::Rust(a), Self::Rust(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// One rule or a list of them; a date matches when any does.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DateMatchers(pub Vec<DateMatcher>);

impl DateMatchers {
    pub fn dates(dates: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self(
            dates
                .into_iter()
                .map(|date| DateMatcher::Date(date.into()))
                .collect(),
        )
    }

    pub fn weekdays(days: impl Into<Vec<u8>>) -> Self {
        Self(vec![DateMatcher::DayOfWeek(days.into())])
    }

    pub fn before(date: impl Into<SharedString>) -> Self {
        Self(vec![DateMatcher::Outside {
            before: Some(date.into()),
            after: None,
        }])
    }
}

impl From<DateMatcher> for DateMatchers {
    fn from(matcher: DateMatcher) -> Self {
        Self(vec![matcher])
    }
}

const MATCHER_TS: &str = "/** One date, a span, the days outside bounds, days of the week, or a function of an ISO date (asked once per shown date). */\nexport type ZxDateMatcher = string | { from: string; to: string } | { before: string; after?: string } | { after: string; before?: string } | { dayOfWeek: number[] } | ((date: string) => boolean);\n";

fn matcher_from_js(value: JsIn<'_>) -> Result<DateMatcher, PropError> {
    match value.kind() {
        JsKind::String => Ok(DateMatcher::Date(
            value.as_string().unwrap_or_default().into(),
        )),
        JsKind::Function => {
            <Callback<SharedString, bool> as Arg>::from_js(value).map(DateMatcher::Js)
        }
        JsKind::Object => {
            let days = value.field("dayOfWeek")?;
            if let Some(len) = days.get().array_len()? {
                let mut all = Vec::with_capacity(len);
                for i in 0..len {
                    let day = days.get().index(i)?;
                    match day.get().as_number() {
                        Some(n) if (0.0..7.0).contains(&n) && n.fract() == 0.0 => {
                            all.push(n as u8)
                        }
                        _ => return Err(value.expected("days of the week, 0 (Sunday) to 6")),
                    }
                }
                return Ok(DateMatcher::DayOfWeek(all));
            }
            let field = |key: &str| -> Result<Option<SharedString>, PropError> {
                Ok(value.field(key)?.get().as_string().map(Into::into))
            };
            if let Some(from) = field("from")? {
                let to = field("to")?.ok_or_else(|| value.expected("`{ from, to }`"))?;
                return Ok(DateMatcher::Range { from, to });
            }
            Ok(DateMatcher::Outside {
                before: field("before")?,
                after: field("after")?,
            })
        }
        _ => Err(value.expected("a date matcher")),
    }
}

impl JsValue for DateMatchers {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ZxDateMatcher", |_| MATCHER_TS.to_owned());
        "ZxDateMatcher | ZxDateMatcher[]".to_owned()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::default());
        }
        let Some(len) = value.array_len()? else {
            return matcher_from_js(value).map(Self::from);
        };
        let mut all = Vec::with_capacity(len);
        for i in 0..len {
            all.push(matcher_from_js(value.index(i)?.get())?);
        }
        Ok(Self(all))
    }

    /// 匹配器只由应用给组件,不回传。
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// The extra line under a day: a price, a count.
#[derive(Debug, Clone, PartialEq)]
pub struct DayDetail {
    pub text: SharedString,
    pub tone: DayTone,
}

/// `dayDetail` 的返回值:字符串、`{ text, tone }` 或 `null`。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DayDetailValue(pub Option<DayDetail>);

const DETAIL_TS: &str = "string | { text: string; tone: \"muted\" | \"success\" | \"destructive\" } | null";

impl JsValue for DayDetailValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        DETAIL_TS.to_owned()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let detail = match value.kind() {
            JsKind::Undefined | JsKind::Null => None,
            JsKind::String => Some(DayDetail {
                text: value.as_string().unwrap_or_default().into(),
                tone: DayTone::Muted,
            }),
            JsKind::Object => {
                let text = value.field("text")?.get().as_string();
                let tone = value.field("tone")?;
                Some(DayDetail {
                    text: text.ok_or_else(|| value.expected(DETAIL_TS))?.into(),
                    tone: match tone.get().as_string().as_deref() {
                        Some("success") => DayTone::Success,
                        Some("destructive") => DayTone::Destructive,
                        _ => DayTone::Muted,
                    },
                })
            }
            _ => return Err(value.expected(DETAIL_TS)),
        };
        Ok(Self(detail.filter(|detail| !detail.text.is_empty())))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.null()))
    }
}

/// The `dayDetail` prop.
#[derive(Clone, Default)]
pub enum DayDetails {
    #[default]
    None,
    Js(Callback<SharedString, DayDetailValue>),
    Rust(Rc<dyn Fn(&str) -> Option<DayDetail>>),
}

impl std::fmt::Debug for DayDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "None",
            Self::Js(_) => "Js",
            Self::Rust(_) => "Rust",
        })
    }
}

impl PartialEq for DayDetails {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Rust(a), Self::Rust(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl JsValue for DayDetails {
    fn ts_type(_types: &mut TsTypes) -> String {
        format!("(date: string) => {DETAIL_TS}")
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::None),
            JsKind::Function => {
                <Callback<SharedString, DayDetailValue> as Arg>::from_js(value).map(Self::Js)
            }
            _ => Err(value.expected("a function")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}
