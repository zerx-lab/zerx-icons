//! 单元格静止时的内容。

use nsh_core::JsonValue;
use nsh_core::prelude::*;

use super::model::*;
use super::state::{DataTableCellValue, DataTableColumn};
use crate::badge::{BadgeColor, BadgeVariant, badge};
use crate::theme::{color, palette, sizes};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `2026-01-05…` → `Jan 5, 2026`;认不出返回 `None`。
pub(super) fn format_date(value: &JsonValue) -> Option<String> {
    let key = date_key(value)?;
    let month: usize = key[5..7].parse().ok()?;
    let day: u32 = key[8..10].parse().ok()?;
    Some(format!("{} {day}, {}", MONTHS[month - 1], &key[..4]))
}

/// 没写颜色链接时补 `https://`。
pub(super) fn link_href(template: Option<&str>, value: &str) -> String {
    if let Some(template) = template {
        return template.replace("{value}", &encode(value));
    }
    let scheme = value.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    if scheme {
        value.to_string()
    } else {
        format!("https://{value}")
    }
}

/// `encodeURIComponent`。
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// 下拉项前的圆点颜色:取 badge 的圆点色,gray 用次要文字色。
pub(super) fn dot_color(tone: BadgeColor) -> u32 {
    let p = palette();
    match tone {
        BadgeColor::Gray => p.muted_foreground,
        BadgeColor::Accent => p.accent,
        other => other.pick(&p).1,
    }
}

/// 一段单元格文字:`one` 时单行截断,`two` 时两行后裁掉。
fn line(value: String, lines: ColumnLines) -> AnyElement {
    let text = text(value);
    // 文字默认不换行,也不收缩让出宽度
    let wrapping = |text: Text| text.whitespace_normal().flex_shrink(1.0).min_w(px(0.0));
    match lines {
        ColumnLines::Wrap => wrapping(text).into_element(),
        ColumnLines::Two => view()
            .min_w(px(0.0))
            .max_w_full()
            .max_h(px(sizes(None).body.line_height * 2.0))
            .overflow_hidden()
            .child(wrapping(text))
            .into_element(),
        _ => text
            .truncate()
            .text_left()
            .flex_shrink(1.0)
            .min_w(px(0.0))
            .into_element(),
    }
}

fn tags(values: &[JsonValue], column: &DataTableColumn, wrap: bool) -> AnyElement {
    let chips: Vec<_> = values
        .iter()
        .map(|value| {
            let value = value_text(value);
            let option = column.option(&value);
            let label = option
                .and_then(|o| o.label.clone())
                .unwrap_or_else(|| value.clone().into());
            badge()
                .color(option.and_then(|o| o.color).unwrap_or_default())
                .child(label)
        })
        .collect();
    let row = view().flex_row().items_center().gap(px(4.0)).child(chips);
    if wrap {
        row.flex_wrap().into_element()
    } else {
        row.overflow_hidden().into_element()
    }
}

/// `value` 按列类型画出来。
pub(super) fn display(
    column: &DataTableColumn,
    value: &JsonValue,
    lines: ColumnLines,
) -> AnyElement {
    let wrap = matches!(lines, ColumnLines::Two | ColumnLines::Wrap);
    if column.r#type == ColumnType::Tags {
        return match value {
            JsonValue::Array(values) => tags(values, column, wrap),
            _ => view().into_element(),
        };
    }
    if is_empty_value(value) {
        return view().into_element();
    }
    match column.r#type {
        ColumnType::Select => {
            let value = value_text(value);
            match column.option(&value) {
                Some(option) if option.color.is_some() => view()
                    .flex_row()
                    .max_w_full()
                    .min_w(px(0.0))
                    .child(
                        badge()
                            .variant(BadgeVariant::Ghost)
                            .color(option.color.unwrap_or(BadgeColor::Gray))
                            .child(option.label.clone().unwrap_or_else(|| value.into())),
                    )
                    .into_element(),
                option => line(
                    option
                        .and_then(|o| o.label.as_ref())
                        .map_or(value, |label| label.to_string()),
                    lines,
                ),
            }
        }
        ColumnType::Date => line(
            format_date(value).unwrap_or_else(|| value_text(value)),
            lines,
        ),
        ColumnType::Link => {
            let shown = value_text(value);
            let href = link_href(column.href.as_deref(), &shown);
            text(shown)
                .underline()
                .truncate()
                .self_start()
                .cursor_pointer()
                .text_color(color(|p| p.foreground))
                .role(AccessibilityRole::Link)
                .on_press(move |_: &PressEvent| {
                    let _ = open_url(&href);
                })
                .into_element()
        }
        _ => line(value_text(value), lines),
    }
}

/// 单元格内容:自定义的 `cell` 优先。
pub(super) fn content(
    column: DataTableColumn,
    row_id: SharedString,
    row: Memo<std::rc::Rc<JsonValue>>,
    lines: impl Fn() -> ColumnLines + 'static,
) -> impl IntoElement {
    let id = column.id.clone();
    let value = computed({
        let id = id.clone();
        move || value_of(&row.get(), &id).clone()
    });
    dynamic(move || {
        let value = value.get();
        if let Some(cell) = column.cell.clone() {
            let row = untracked(|| row.get());
            return cell
                .render(
                    format!("{row_id}\u{1}{id}"),
                    DataTableCellValue {
                        value,
                        row: (*row).clone(),
                        row_id: row_id.clone(),
                        column_id: id.clone(),
                    },
                )
                .into_element();
        }
        display(&column, &value, lines())
    })
}
