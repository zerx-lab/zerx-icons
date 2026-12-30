//! 单元格的静止显示与各类型编辑器,移植自 React 的 `data-table-cells.tsx`。

use std::any::Any;
use std::rc::Rc;

use gpui_kit::base::input::{
    Enter, Escape, IndentInline, OutdentInline, TextareaMode, TextareaState,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, Focusable as _, Hsla,
    IntoElement, MouseButton, SharedString, Window, deferred, div, px,
};

use super::model::{Column, ColumnType, DataTableOption, Lines, Value, date_key, write_date};
use crate::badge::{Badge, BadgeColor, BadgeVariant};
use crate::combobox::{Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxVariant};
use crate::calendar::CalendarMode;
use crate::date::{CalendarValue, Date};
use crate::date_picker::{DatePicker, DatePickerVariant};
use crate::dropdown::{Align, DropdownContent, DropdownMenu, DropdownTrigger};
use crate::input::{TextSync, sync_text, use_text};
use crate::menu::MenuItem;
use crate::primitives::{TextExt as _, TextRole, Weight};
use crate::selection::{child_id, text_width};
use crate::table::TableAlign;
use crate::theme::{ActiveZx as _, ZxSize, color};

pub(crate) type ValueChange = Rc<dyn Fn(Value, &mut Window, &mut App)>;

pub(crate) fn line_height(size: ZxSize) -> f32 {
    TextRole::Body.metrics(size).line_height
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `YYYY-MM-DD` 开头的值显示成 `Mar 3, 2025`。
pub(crate) fn format_date(value: &Value) -> Option<String> {
    let date = Date::parse(date_key(value)?)?;
    Some(format!(
        "{} {}, {}",
        MONTHS[usize::from(date.month()) - 1],
        date.day(),
        date.year()
    ))
}

fn has_scheme(value: &str) -> bool {
    value.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
    })
}

fn encode_component(value: &str) -> String {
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

pub(crate) fn link_href(column: &Column, value: &str) -> String {
    match &column.href {
        Some(href) => href.replace("{value}", &encode_component(value)),
        None if has_scheme(value) => value.to_owned(),
        None => format!("https://{value}"),
    }
}

/// 圆点取 badge 的颜色,gray 用次要文字色。
pub(crate) fn dot_color(color_: BadgeColor, cx: &App) -> Hsla {
    let palette = cx.zx().colors();
    if color_ == BadgeColor::Gray {
        color(palette.muted_foreground)
    } else {
        color_.tints(palette).1
    }
}

pub(crate) fn dot(tone: Hsla) -> impl IntoElement {
    div().flex_none().size(px(7.)).rounded_full().bg(tone)
}

/// select 值:选项带颜色时是带圆点的 ghost badge。
fn badge_for(option: Option<&DataTableOption>, value: &str, size: ZxSize) -> AnyElement {
    match option {
        Some(DataTableOption {
            label,
            color: Some(tone),
            ..
        }) => Badge::new(label.clone())
            .variant(BadgeVariant::Ghost)
            .color(*tone)
            .size(size)
            .into_any_element(),
        Some(option) => truncated(option.label.clone()),
        None => truncated(value.to_owned()),
    }
}

/// flex 行里的文字默认不收缩,放不下时要自己截断。
fn truncated(text: String) -> AnyElement {
    div()
        .min_w_0()
        .truncate()
        .child(SharedString::from(text))
        .into_any_element()
}

/// 一行高的盒子:badge、复选框、按钮在里面上下等量溢出,不把行撑高。
pub(crate) fn line_box(size: ZxSize, align: TableAlign) -> gpui_kit::Div {
    div()
        .h(px(line_height(size)))
        .flex()
        .items_center()
        .min_w_0()
        .map(|line| match align {
            TableAlign::Start => line.justify_start(),
            TableAlign::Center => line.justify_center(),
            TableAlign::End => line.justify_end(),
        })
}

/// 按换行档位排一段内容。
pub(crate) fn clamp_box(lines: Option<Lines>, align: TableAlign, size: ZxSize) -> gpui_kit::Div {
    let lh = line_height(size);
    div()
        .min_w_0()
        .w_full()
        .min_h(px(lh))
        .map(|root| match lines {
            Some(Lines::Wrap) => root,
            Some(Lines::Two) => root.line_clamp(2).text_ellipsis(),
            _ => root.overflow_hidden().whitespace_nowrap().text_ellipsis(),
        })
        .map(|root| match align {
            TableAlign::Start => root,
            TableAlign::Center => root.text_center(),
            TableAlign::End => root.text_right(),
        })
}

fn tags(column: &Column, values: &[String], lines: Option<Lines>, size: ZxSize) -> AnyElement {
    div()
        .flex()
        .gap(px(4.))
        .min_w_0()
        .h(px(line_height(size)))
        .items_center()
        .map(|row| match lines {
            Some(Lines::Wrap) => row.flex_wrap().h_auto(),
            _ => row.overflow_hidden(),
        })
        .children(values.iter().map(|value| {
            let option = column.option(value);
            Badge::new(option.map_or_else(|| value.clone(), |o| o.label.clone()))
                .color(option.and_then(|o| o.color).unwrap_or(BadgeColor::Gray))
                .size(size)
                .flex_none()
        }))
        .into_any_element()
}

/// 静止时的内容。
pub(crate) fn display(
    column: &Column,
    row: &dyn Any,
    lines: Option<Lines>,
    size: ZxSize,
    link: Option<(&ElementId, &FocusHandle)>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if let Some(cell) = &column.cell {
        return clamp_box(lines, column.align, size)
            .child(cell(row, window, cx))
            .into_any_element();
    }
    let value = column.value_of(row);
    if column.kind == Some(ColumnType::Tags) {
        return match &value {
            Value::List(values) => tags(column, values, lines, size),
            _ => clamp_box(lines, column.align, size).into_any_element(),
        };
    }
    if value.is_empty() {
        return clamp_box(lines, column.align, size).into_any_element();
    }
    match column.kind {
        Some(ColumnType::Select) => {
            let text = value.text();
            line_box(size, column.align)
                // React 里行内 badge 把行框撑高 4px。
                .h(px(line_height(size) + 4.))
                .child(badge_for(column.option(&text), &text, size))
                .into_any_element()
        }
        Some(ColumnType::Date) => clamp_box(lines, column.align, size)
            .child(SharedString::from(
                format_date(&value).unwrap_or_else(|| value.text()),
            ))
            .into_any_element(),
        Some(ColumnType::Link) => {
            let text = value.text();
            let href = link_href(column, &text);
            clamp_box(lines, column.align, size)
                .flex()
                .child(link_text(text.into(), href, link, size, window, cx))
                .into_any_element()
        }
        _ => clamp_box(lines, column.align, size)
            .child(SharedString::from(value.text()))
            .into_any_element(),
    }
}

/// 下划线链接:点击打开,不触发行点击。
fn link_text(
    text: SharedString,
    href: String,
    link: Option<(&ElementId, &FocusHandle)>,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let foreground = color(cx.zx().colors().foreground);
    let Some((id, focus)) = link else {
        return div()
            .min_w_0()
            .truncate()
            .underline()
            .text_decoration_color(foreground.opacity(0.3))
            .child(text)
            .into_any_element();
    };
    let hovered = window.use_keyed_state(child_id(id, "link-hover"), cx, |_, _| false);
    let over = *hovered.read(cx);
    let decoration = if over {
        foreground
    } else {
        foreground.opacity(0.3)
    };
    let open = href.clone();
    let key_open = href;
    let _ = size;
    div()
        .id(child_id(id, "link"))
        .track_focus(&focus.clone().tab_stop(true))
        .role(gpui_kit::Role::Link)
        .min_w_0()
        .truncate()
        .cursor(CursorStyle::PointingHand)
        .underline()
        .text_decoration_color(decoration)
        .on_hover(move |over, _, cx| hovered.update(cx, |state, cx| {
            *state = *over;
            cx.notify();
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.open_url(&open);
        })
        .on_key_down(move |event, _, cx| {
            if event.keystroke.key == "enter" {
                cx.stop_propagation();
                cx.open_url(&key_open);
            }
        })
        .child(text)
        .into_any_element()
}

/// 编辑器需要的东西。
pub(crate) struct Editor<'a> {
    /// 这一格唯一的 id。
    pub id: ElementId,
    pub column: &'a Column,
    pub row: &'a dyn Any,
    pub lines: Option<Lines>,
    pub size: ZxSize,
    /// 上一帧这一格的内容可用宽度。
    pub width: f32,
    /// 浮起的文本框最多能有多宽:到可视区结束缘(扣掉固定列)为止,再留 4px。
    pub room: f32,
    /// 静止的文本单元格拿焦点用的句柄。
    pub focus: FocusHandle,
    pub on_change: ValueChange,
    /// `Enter`、`Escape` 结束编辑,焦点回到行。
    pub finish: Rc<dyn Fn(&mut Window, &mut App)>,
}

pub(crate) fn editor(editor: Editor<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
    match editor.column.kind {
        Some(ColumnType::Number) => number(editor, cx),
        Some(ColumnType::Tags) => tag_editor(editor, window, cx),
        Some(ColumnType::Select) => select(editor, window, cx),
        Some(ColumnType::Date) => date(editor),
        _ => text(editor, window, cx),
    }
}

/// 非文本编辑器的外框:一行高,控件向内边距伸出 `bleed`。
fn control_frame(size: ZxSize, bleed: (f32, f32)) -> gpui_kit::Div {
    let bleed = match size {
        ZxSize::Default => bleed.0,
        ZxSize::Compact => bleed.1,
    };
    div()
        .h(px(line_height(size)))
        .flex()
        .items_center()
        .min_w_0()
        .mx(px(-bleed))
        .cursor(CursorStyle::PointingHand)
}

fn parse_number(query: &str) -> Option<f64> {
    query
        .trim()
        .replacen(',', ".", 1)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

fn number(editor: Editor<'_>, cx: &mut App) -> AnyElement {
    let column = editor.column;
    let raw = column.value_of(editor.row);
    let value = if raw.is_empty() {
        String::new()
    } else {
        raw.text()
    };
    let mut choices: Vec<f64> = column
        .options
        .iter()
        .flatten()
        .filter_map(|option| parse_number(&option.value))
        .collect();
    choices.extend(parse_number(&value));
    choices.sort_by(f64::total_cmp);
    choices.dedup();
    let items = choices.into_iter().map(|n| {
        let text = super::model::number_text(n);
        ComboboxItem::new(text.clone(), text)
    });
    let change = editor.on_change.clone();
    let selected: Vec<SharedString> = if value.is_empty() {
        Vec::new()
    } else {
        vec![value.into()]
    };
    let _ = cx;
    control_frame(editor.size, (10., 8.))
        .child(
            Combobox::new(editor.id)
                .cell(true)
                .size(editor.size)
                .items(items)
                .value(selected)
                .filter(|item, query| item.label().starts_with(query.trim()))
                .on_create(|query, _, _| {
                    parse_number(query).map(|n| super::model::number_text(n).into())
                })
                .create_label(|query| {
                    format!(
                        "Use {}",
                        parse_number(query)
                            .map_or_else(|| "NaN".to_owned(), super::model::number_text)
                    )
                    .into()
                })
                .on_value_change(move |next, window, cx| {
                    let value = next
                        .first()
                        .and_then(|next| parse_number(next))
                        .map_or(Value::Empty, Value::Number);
                    change(value, window, cx);
                })
                .child(
                    ComboboxInput::new()
                        .variant(ComboboxVariant::Borderless)
                        .placeholder(column.placeholder.clone().unwrap_or_else(|| "Empty".into()))
                        .aria_label(column.label_text()),
                )
                .child(ComboboxContent::new().empty("Type a number")),
        )
        .into_any_element()
}

fn tag_editor(editor: Editor<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
    let column = editor.column;
    let value: Vec<SharedString> = column
        .value_of(editor.row)
        .as_list()
        .iter()
        .map(|each| each.clone().into())
        .collect();
    let created =
        window.use_keyed_state(child_id(&editor.id, "created"), cx, |_, _| Vec::new());
    let mut items: Vec<ComboboxItem> = column
        .options
        .iter()
        .flatten()
        .map(|option| {
            ComboboxItem::new(option.value.clone(), option.label.clone())
                .color(option.color.unwrap_or(BadgeColor::Gray))
        })
        .collect();
    let extras: Vec<SharedString> = value
        .iter()
        .chain(created.read(cx).iter())
        .cloned()
        .collect();
    for extra in extras {
        if !items.iter().any(|item| item.value() == extra.as_ref()) {
            items.push(ComboboxItem::new(extra.clone(), extra).color(BadgeColor::Gray));
        }
    }
    let change = editor.on_change.clone();
    let wrap = editor.lines == Some(Lines::Wrap);
    let mut combobox = Combobox::new(editor.id)
        .cell(wrap)
        .size(editor.size)
        .multiple(true)
        .items(items)
        .value(value)
        .on_value_change(move |next, window, cx| {
            let next = next.iter().map(ToString::to_string).collect();
            change(Value::List(next), window, cx);
        })
        .child(
            ComboboxInput::new()
                .variant(ComboboxVariant::Borderless)
                .placeholder(column.placeholder.clone().unwrap_or_default())
                .aria_label(column.label_text()),
        )
        .child(ComboboxContent::new().empty("No tags match"));
    if column.creatable {
        combobox = combobox.on_create(move |query, _, cx| {
            let query: SharedString = query.to_owned().into();
            created.update(cx, |created: &mut Vec<SharedString>, _| {
                created.push(query.clone())
            });
            Some(query)
        });
    }
    let frame = control_frame(editor.size, (6., 4.));
    let frame = if wrap {
        // 控件伸进单元格内边距,行高和其他单元格一致。
        let control = match editor.size {
            ZxSize::Default => 36.,
            ZxSize::Compact => 28.,
        };
        frame
            .h_auto()
            .my(px((line_height(editor.size) - control) / 2.))
    } else {
        frame
    };
    frame.child(combobox).into_any_element()
}

fn select(editor: Editor<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
    let column = editor.column;
    let value = column.value_of(editor.row).text();
    let trigger = if value.is_empty() {
        div()
            .text_color(color(cx.zx().colors().muted_foreground))
            .child(SharedString::from(
                column.placeholder.clone().unwrap_or_else(|| "Select".into()),
            ))
            .into_any_element()
    } else {
        display(column, editor.row, editor.lines, editor.size, None, window, cx)
    };
    let mut content = DropdownContent::new().width(px(224.)).align(Align::Start);
    for option in column.options.iter().flatten() {
        let change = editor.on_change.clone();
        let next = option.value.clone();
        let mut item = MenuItem::new(option.value.clone())
            .label(option.label.clone())
            .checked(option.value == value)
            .on_select(move |window, cx| change(Value::Text(next.clone()), window, cx));
        if let Some(tone) = option.color {
            item = item.leading(dot(dot_color(tone, cx)));
        }
        content = content.child(item);
    }
    div()
        .flex()
        .w_full()
        .min_w_0()
        // 一行高:badge 上下等量溢出,编辑中的行不比别的行高。
        .h(px(line_height(editor.size)))
        .items_center()
        .cursor(CursorStyle::PointingHand)
        .child(
            DropdownMenu::new(editor.id)
                .size(editor.size)
                .child(DropdownTrigger::element(
                    // 菜单外层按内容定宽;给定单元格的宽,值放不下才会截断。
                    div()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .when(editor.width > 0., |d| d.w(px(editor.width)))
                        .child(trigger),
                ))
                .child(content),
        )
        .into_any_element()
}

fn date(editor: Editor<'_>) -> AnyElement {
    let column = editor.column;
    let value = column.value_of(editor.row);
    let picked = date_key(&value).and_then(Date::parse).map(CalendarValue::Day);
    let change = editor.on_change.clone();
    control_frame(editor.size, (8., 6.))
        .child(
            DatePicker::new(editor.id)
                .mode(CalendarMode::Single)
                .variant(DatePickerVariant::Ghost)
                .size(editor.size)
                .aria_label(column.label_text())
                .placeholder(
                    column
                        .placeholder
                        .clone()
                        .unwrap_or_else(|| "Pick a date".into()),
                )
                .value(picked)
                .on_value_change(move |next, window, cx| {
                    let next = match next {
                        Some(CalendarValue::Day(date)) => Some(date.to_string()),
                        _ => None,
                    };
                    change(write_date(&value, next.as_deref()), window, cx);
                }),
        )
        .into_any_element()
}

/* ── 文本与链接 ── */

/// gpui-base 文本域在自身右侧留给光标的宽度。
const WRAP_INSET: f32 = 10.0;

/// 静止时显示内容本身(放不下有省略号),拿到焦点换成输入框;超出格子的单行文本浮起。
fn text(editor: Editor<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
    let column = editor.column;
    let value: SharedString = column.value_of(editor.row).text().into();
    let link = column.kind == Some(ColumnType::Link);
    let single = matches!(editor.lines, None | Some(Lines::One));
    let change = editor.on_change.clone();
    let normalize = {
        let change = change.clone();
        Rc::new(move |next: &str, window: &mut Window, cx: &mut App| {
            let next = if single {
                next.replace('\n', " ")
            } else {
                next.to_owned()
            };
            change(Value::Text(next), window, cx);
        }) as Rc<dyn Fn(&str, &mut Window, &mut App)>
    };
    let blur: Rc<dyn Fn(&str, &mut Window, &mut App)> = Rc::new(move |next, window, cx| {
        // 没带协议的链接补 https://。
        if link && !next.is_empty() && !has_scheme(next) {
            change(Value::Text(format!("https://{next}")), window, cx);
        }
    });
    let sync = TextSync {
        value: Some(value.clone()),
        placeholder: column.placeholder.clone().unwrap_or_default().into(),
        disabled: false,
        read_only: false,
        accessibility: gpui_kit::base::input::InputAccessibility::new(Some(if single {
            gpui_kit::Role::TextInput
        } else {
            gpui_kit::Role::MultilineTextInput
        }))
        .with_label(Some(SharedString::from(column.label_text()))),
        on_change: Some(normalize),
        on_submit: None,
        on_blur: Some(blur),
    };
    // 单行列也用文本域:超宽浮起时要换行向下长高。回车在下面拦掉,粘贴进来的换行写回时换成空格。
    let initial = value.clone();
    let max_rows = if editor.lines == Some(Lines::Two) { 2 } else { 100 };
    let holder = use_text::<TextareaMode>(child_id(&editor.id, "text"), window, cx, move |window, cx| {
        TextareaState::new(window, cx)
            .auto_grow(1, max_rows)
            .default_value(initial)
    });
    sync_text(&holder, sync, window, cx);
    let field = holder.read(cx).state.clone();
    let focus = field.focus_handle(cx);
    // 输入框自己的句柄进 Tab 顺序的时机:静止时换成这个占位句柄。
    let editing = focus.is_focused(window);
    let resting = !editing && !value.is_empty() && (link || single);
    let id = editor.id.clone();
    let size = editor.size;
    let foreground = color(cx.zx().colors().foreground);

    if editor.focus.is_focused(window) && !(resting && link) {
        // 占位句柄拿到焦点(Tab 或点击)就交给输入框,光标放末尾。静止的链接格里它是链接本身的焦点,留着,`F2` 才编辑。
        let end = value.len();
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.set_selected_range(end..end, cx);
        });
        window.refresh();
    }

    if !editing {
        let content = if value.is_empty() {
            clamp_box(editor.lines, column.align, size)
                .text_color(color(cx.zx().colors().muted_foreground))
                .child(SharedString::from(
                    column.placeholder.clone().unwrap_or_default(),
                ))
                .into_any_element()
        } else if resting && link {
            display(
                column,
                editor.row,
                editor.lines,
                size,
                Some((&id, &editor.focus)),
                window,
                cx,
            )
        } else {
            display(column, editor.row, editor.lines, size, None, window, cx)
        };
        // `tab_stop` 写进句柄的共享状态:静止的链接格不能在这里动它,否则链接被移出 Tab 顺序。
        let placeholder = (!(resting && link)).then(|| editor.focus.clone().tab_stop(true));
        let grab = focus.clone();
        let end = value.len();
        let key_field = field.clone();
        let link_focus = editor.focus.clone();
        return div()
            .id(child_id(&id, "rest"))
            .min_w_0()
            .w_full()
            .cursor(CursorStyle::IBeam)
            .when_some(placeholder, |rest, focus| rest.track_focus(&focus))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                grab.focus(window, cx);
                key_field.update(cx, |field, cx| field.set_selected_range(end..end, cx));
            })
            .when(resting && link, |rest| {
                // F2 从链接进入编辑。
                let field = field.clone();
                rest.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "f2" && link_focus.is_focused(window) {
                        cx.stop_propagation();
                        field.update(cx, |field, cx| {
                            field.focus(window, cx);
                            field.set_selected_range(end..end, cx);
                        });
                    }
                })
            })
            .child(content)
            .into_any_element();
    }

    let finish = editor.finish.clone();
    let finish_escape = editor.finish.clone();
    let text = field.read(cx).value();
    let measured = text_width(
        &text,
        TextRole::Body.metrics(size).size,
        Weight::Normal,
        window,
    );
    let raised = single && measured > editor.width;
    let lh = line_height(size);
    let wrapper = div()
        .id(child_id(&id, "edit"))
        .w_full()
        .min_w_0()
        // 浮起层是 deferred 画的,拿不到单元格的字号与行高。
        .zx_text(TextRole::Body, size)
        .text_color(foreground)
        .map(|wrapper| match editor.lines {
            Some(Lines::Two) => wrapper.max_h(px(2. * lh)),
            _ => wrapper,
        })
        .capture_action(move |action: &Enter, window, cx| {
            if single || !action.shift {
                cx.stop_propagation();
                finish(window, cx);
            }
        })
        .capture_action(move |_: &Escape, window, cx| {
            cx.stop_propagation();
            finish_escape(window, cx);
        })
        // `Tab` 换到下一格,不缩进。
        .capture_action(|_: &IndentInline, window, cx| {
            cx.stop_propagation();
            window.focus_next(cx);
        })
        .capture_action(|_: &OutdentInline, window, cx| {
            cx.stop_propagation();
            window.focus_prev(cx);
        })
        .child(field);
    // 文本域换行的宽度比自身窄 10px:原地编辑时向右多占这点内边距,换行位置才和静止时一致。
    if !raised {
        return div()
            .w_full()
            .min_w_0()
            .child(wrapper.w(px(editor.width + WRAP_INSET)))
            .into_any_element();
    }
    let pad_y = match size {
        ZxSize::Default => 8.,
        ZxSize::Compact => 5.,
    };
    // 左右各 8px 内边距加 1px 边线。
    let width = (measured.ceil() + WRAP_INSET + 19.)
        .min(400_f32.min(editor.room))
        .max(editor.width + 18.);
    let zx = cx.zx();
    let surface = color(zx.colors().surface(3));
    let border = color(zx.colors().border);
    let radius = zx.radii().control;
    // 8px 内边距加 1px 边线,第一行文字留在原处。
    let floating = wrapper
        .absolute()
        .left(px(-9.))
        .top(px(-pad_y))
        .w(px(width))
        .px(px(8.))
        .py(px(pad_y - 1.))
        .border_1()
        .border_color(border)
        .rounded(px(radius))
        .bg(surface)
        .occlude();
    div()
        .relative()
        .h(px(lh))
        .w_full()
        .child(deferred(floating).with_priority(1))
        .into_any_element()
}
