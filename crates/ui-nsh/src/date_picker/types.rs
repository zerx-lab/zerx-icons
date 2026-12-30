//! `DatePicker` 属性的类型。

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::prelude::*;

use crate::calendar::DateRange;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DatePickerVariant {
    #[default]
    Outline,
    Ghost,
}

/// A named range offered next to the calendar.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DatePreset {
    pub label: SharedString,
    pub range: DateRange,
}

/// The `presets` prop.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DatePresets(pub Vec<DatePreset>);

impl JsValue for DatePresets {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("{}[]", <DatePreset as JsValue>::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::default());
        }
        let Some(len) = value.array_len()? else {
            return Err(value.expected("an array of presets"));
        };
        let mut all = Vec::with_capacity(len);
        for i in 0..len {
            all.push(<DatePreset as JsValue>::from_js(value.index(i)?.get())?);
        }
        Ok(Self(all))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// Start and end time on the same day, as `HH:mm`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TimeRange {
    pub start: SharedString,
    pub end: SharedString,
}

/// The value of the single time field.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum TimeValue {
    /// Not passed: no time field.
    #[default]
    Unset,
    /// `null`: the field is shown and empty.
    Empty,
    /// `HH:mm`.
    At(SharedString),
}

impl TimeValue {
    pub fn at(time: impl Into<SharedString>) -> Self {
        Self::At(time.into())
    }
}

impl JsValue for TimeValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | null".to_owned()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Unset),
            JsKind::Null => Ok(Self::Empty),
            JsKind::String => Ok(Self::At(value.as_string().unwrap_or_default().into())),
            _ => Err(value.expected("\"HH:mm\" or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Unset => Ok(JsOwned::new(host, host.undefined())),
            Self::Empty => Ok(JsOwned::new(host, host.null())),
            Self::At(time) => time.to_js(host),
        }
    }
}

/// The value of the start and end time fields.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum TimeRangeValue {
    /// Not passed: no time fields.
    #[default]
    Unset,
    /// `null`: the fields are shown and empty.
    Empty,
    Range(TimeRange),
}

impl TimeRangeValue {
    pub fn range(start: impl Into<SharedString>, end: impl Into<SharedString>) -> Self {
        Self::Range(TimeRange {
            start: start.into(),
            end: end.into(),
        })
    }
}

impl JsValue for TimeRangeValue {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("{} | null", <TimeRange as JsValue>::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Unset),
            JsKind::Null => Ok(Self::Empty),
            _ => <TimeRange as JsValue>::from_js(value).map(Self::Range),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Unset => Ok(JsOwned::new(host, host.undefined())),
            Self::Empty => Ok(JsOwned::new(host, host.null())),
            Self::Range(range) => range.to_js(host),
        }
    }
}
