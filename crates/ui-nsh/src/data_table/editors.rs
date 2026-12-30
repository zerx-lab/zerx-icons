//! 单元格编辑器:静止时和只读格一样,聚焦或按下后原地编辑,每次改动立即写回。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{Spawned, input as editor, layout_rtl};
use nsh_core::prelude::*;
use nsh_core::{JsonValue, PointerEvents};

use super::cells;
use super::grid::{DataTableCellEdit, DataTableEvent, Grid};
use super::layout::padding;
use super::model::*;
use super::state::DataTableColumn;
use crate::badge::BadgeColor;
use crate::calendar::CalendarValue;
use crate::carousel_dots::JsFn;
use crate::combobox::{
    ComboboxElement, ComboboxValue, ComboboxVariant, InCell, ListItemData, ListItemFields,
    combobox, combobox_chips, combobox_content, combobox_empty, combobox_input, combobox_list,
};
use crate::date_picker::{DatePickerVariant, date_picker};
use crate::dropdown::dropdown_content;
use crate::input::editor_text;
use crate::menu::{Menu, menu_item};
use crate::table::cell_padding;
use crate::theme::{Size, color, palette, radii, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 失焦到放开行序之间的等待:弹层关闭把焦点还给触发器需要时间。
const RELEASE: Duration = Duration::from_millis(60);
/// 浮起的文本框宽度上限。
const RAISED_MAX: f32 = 400.0;
/// 下拉编辑器的面板宽。
const SELECT_WIDTH: f32 = 224.0;

/// 一个单元格编辑器需要的东西。
#[derive(Clone)]
pub(super) struct CellEditor {
    pub grid: Grid,
    pub spec: DataTableColumn,
    pub row_id: SharedString,
    pub data: Memo<Rc<JsonValue>>,
    /// 行和列在页面里的下标;行换位后跟着变。
    pub index: Memo<usize>,
    pub at: usize,
}

impl CellEditor {
    fn value(&self) -> Memo<JsonValue> {
        let (data, id) = (self.data, self.spec.id.clone());
        computed(move || value_of(&data.get(), &id).clone())
    }

    fn label(&self) -> SharedString {
        self.spec.model().display_label()
    }

    /// 写回数据并上报。
    fn change(&self, value: JsonValue) {
        if untracked(|| value_of(&self.data.get(), &self.spec.id) == &value) {
            return;
        }
        let column_id = self.spec.id.clone();
        let Some(row) = self.grid.state.edit(&self.row_id, &column_id, value.clone()) else {
            return;
        };
        (self.grid.emit)(DataTableEvent::CellEdit(DataTableCellEdit {
            row_id: self.row_id.clone(),
            column_id,
            value,
            row,
        }));
    }

    /// `Enter` / `Esc`:焦点回到所在行,行不可聚焦时只失焦。
    fn leave(&self, node: ElementRef) {
        if self.grid.focusable.get_untracked() {
            self.grid.focus_row(self.index.get_untracked());
        } else {
            node.blur();
        }
    }
}

/// 一个编辑器对行序冻结的持有。
#[derive(Clone)]
struct Hold {
    grid: Grid,
    held: Rc<Cell<bool>>,
    timer: Stored<Option<Spawned<()>>>,
}

impl Hold {
    fn new(grid: &Grid) -> Self {
        let hold = Hold {
            grid: grid.clone(),
            held: Rc::new(Cell::new(false)),
            timer: stored(None),
        };
        cleanup({
            let (state, held) = (grid.state.clone(), hold.held.clone());
            move || {
                if held.replace(false) {
                    state.release_order();
                }
            }
        });
        hold
    }

    fn cancel(&self) {
        if let Some(timer) = self.timer.with(Option::take) {
            timer.cancel();
        }
    }

    fn take(&self) {
        self.cancel();
        if !self.held.replace(true) {
            self.grid.state.hold_order();
        }
    }

    fn release_soon(&self) {
        self.cancel();
        let (grid, held) = (self.grid.clone(), self.held.clone());
        let timer = set_timeout(RELEASE, move || {
            if held.replace(false) {
                grid.flip.arm();
                grid.state.release_order();
            }
        });
        self.timer.with(|slot| *slot = Some(timer));
    }
}

/// 编辑器和一个让整格可点的回调。
pub(super) struct Editor {
    pub element: AnyElement,
    pub press: Rc<dyn Fn()>,
    pub cursor: Cursor,
}

/// 没写类型的列按文本编辑。
pub(super) fn editor_for(cell: CellEditor, lines: Memo<ColumnLines>) -> Editor {
    match cell.spec.r#type {
        ColumnType::Select => select_editor(cell, lines),
        ColumnType::Date => date_editor(cell),
        ColumnType::Number => number_editor(cell, lines),
        ColumnType::Tags => tags_editor(cell, lines),
        ColumnType::Auto | ColumnType::Text | ColumnType::Link | ColumnType::Boolean => {
            text_editor(cell, lines)
        }
    }
}

/* ── 组合框:数字与标签 ── */

/// 静止内容只占位量宽(列宽与只读时一致),组合框盖在上面并向内边距伸出 `margin`,
/// 让文字起点与本列对齐。标签换行时组合框直接排在流里撑开行高。
fn combo_editor(
    cell: CellEditor,
    lines: Memo<ColumnLines>,
    margin: [f32; 2],
    field: impl Fn() -> AnyElement + 'static,
    on_value_change: impl Fn(&ComboboxValue) + Clone + 'static,
    build: impl Fn(ComboboxElement) -> ComboboxElement + 'static,
) -> Editor {
    let hold = Hold::new(&cell.grid);
    let open = signal(false);
    let size = cell.grid.size;
    let value = cell.value();
    let wrap = untracked(|| matches!(lines.get(), ColumnLines::Two | ColumnLines::Wrap));
    let focused = Rc::new(Cell::new(false));
    let input = Rc::new(Cell::new(None::<ElementRef>));
    let skin = InCell {
        wrap,
        focus: Rc::new({
            let (hold, focused) = (hold.clone(), focused.clone());
            move |within| {
                if focused.replace(within) == within {
                    return;
                }
                if within {
                    hold.take();
                } else if !open.get_untracked() {
                    hold.release_soon();
                }
            }
        }),
        input: input.clone(),
    };
    let on_open = move |next: &bool| {
        open.set(*next);
        if *next {
            hold.take();
        } else if !focused.get() {
            hold.release_soon();
        }
    };
    let line = move || -> Length { px(sizes(Some(size.get())).body.line_height).into() };
    let side = move || -margin[usize::from(size.get() == Size::Compact)];
    let spec = cell.spec.clone();
    let control = {
        let (on_open, on_value_change) = (on_open.clone(), on_value_change.clone());
        // context 只给这一个组合框:同一行的其他编辑器有自己的一份
        dynamic(move || {
            provide_context(skin.clone());
            untracked(|| {
                build(
                    combobox()
                        .open(move || Some(open.get()))
                        .on_open_change(on_open.clone())
                        .on_value_change(on_value_change.clone())
                        .child(field()),
                )
                .into_element()
            })
        })
    };
    let leave = cell.clone();
    let node = input.clone();
    let holder = view()
        .justify_center()
        .ml(move || -> Length { px(side()).into() })
        .mr(move || -> Length { px(side()).into() })
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == "Escape"
                && !open.get_untracked()
                && let Some(node) = node.get()
            {
                leave.leave(node);
            }
        })
        .child(control);
    let element = if wrap {
        // 控件高出行高的部分伸进上下内边距,行高和其他单元格一致
        let lift = move || -> Length {
            let chip = if size.get() == Size::Compact { 28.0 } else { 36.0 };
            px((sizes(Some(size.get())).body.line_height - chip) / 2.0).into()
        };
        holder.mt(lift).mb(lift).into_element()
    } else {
        view()
            .relative()
            .w_full()
            .h(line)
            .child(
                view()
                    .opacity(0.0)
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .child(dynamic(move || {
                        cells::display(&spec, &value.get(), ColumnLines::One)
                    })),
            )
            .child(holder.absolute().top(px(0.0)).left(px(0.0)).right(px(0.0)).h(line))
            .into_element()
    };
    Editor {
        element,
        press: Rc::new(move || {
            if let Some(node) = input.get() {
                node.focus();
            }
            open.set(true);
        }),
        cursor: Cursor::Pointer,
    }
}

/// 输入的数字:逗号按小数点。
fn parse_number(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

fn number_editor(cell: CellEditor, lines: Memo<ColumnLines>) -> Editor {
    let value = cell.value();
    let text = computed(move || SharedString::from(value_text(&value.get())));
    let options: Vec<f64> = cell
        .spec
        .options
        .iter()
        .filter_map(|option| parse_number(&option.value))
        .collect();
    let items = computed(move || {
        let mut numbers = options.clone();
        numbers.extend(parse_number(&text.get()));
        numbers.sort_by(f64::total_cmp);
        numbers.dedup();
        numbers
            .into_iter()
            .map(|number| ListItemData::from(number_text(number).as_str()))
            .collect::<Vec<_>>()
    });
    let placeholder: SharedString = if cell.spec.placeholder.is_empty() {
        "Empty".into()
    } else {
        cell.spec.placeholder.clone()
    };
    let label = cell.label();
    let commit = cell.clone();
    let change = move |next: &ComboboxValue| {
        let picked = next.to_vec().into_iter().next().unwrap_or_default();
        commit.change(match parse_number(&picked) {
            Some(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
                JsonValue::from(number as i64)
            }
            Some(number) => JsonValue::from(number),
            None => JsonValue::Null,
        });
    };
    combo_editor(
        cell,
        lines,
        [10.0, 8.0],
        move || {
            combobox_input()
                .variant(ComboboxVariant::Borderless)
                .placeholder(placeholder.clone())
                .aria_label(label.clone())
                .into_element()
        },
        change,
        move |root| {
            root.items(items)
                .value(move || Some(ComboboxValue::from(&*text.get())))
                .filter(JsFn::new(
                    |(item, query): (ListItemFields, String)| item.value.starts_with(query.trim()),
                ))
                .on_create(JsFn::new(|query: String| {
                    parse_number(&query)
                        .map(|number| ListItemData::from(number_text(number).as_str()))
                }))
                .create_label(JsFn::new(|query: String| {
                    format!(
                        "Use {}",
                        parse_number(&query).map_or_else(|| "NaN".into(), number_text)
                    )
                }))
                .child(
                    combobox_content()
                        .child(combobox_empty().child("Type a number"))
                        .child(combobox_list()),
                )
        },
    )
}

fn tags_editor(cell: CellEditor, lines: Memo<ColumnLines>) -> Editor {
    let value = cell.value();
    let picked = computed(move || match value.get() {
        JsonValue::Array(values) => values
            .iter()
            .map(|value| SharedString::from(value_text(value)))
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    });
    let created = signal(Vec::<SharedString>::new());
    let options = cell.spec.options.clone();
    let gray = || Some(SharedString::from(BadgeColor::Gray.name()));
    let items = computed(move || {
        let mut items: Vec<ListItemData> = options
            .iter()
            .map(|option| ListItemData {
                color: option
                    .color
                    .map_or_else(gray, |color| Some(color.name().into())),
                label: option.label.clone().unwrap_or_else(|| option.value.clone()),
                ..ListItemData::from(&*option.value)
            })
            .collect();
        for extra in picked.get().into_iter().chain(created.get()) {
            if !items.iter().any(|item| item.value == extra) {
                items.push(ListItemData {
                    color: gray(),
                    ..ListItemData::from(&*extra)
                });
            }
        }
        items
    });
    let placeholder = cell.spec.placeholder.clone();
    let label = cell.label();
    let creatable = cell.spec.creatable;
    let commit = cell.clone();
    let change = move |next: &ComboboxValue| {
        commit.change(JsonValue::Array(
            next.to_vec()
                .into_iter()
                .map(|value| JsonValue::String(value.to_string()))
                .collect(),
        ));
    };
    combo_editor(
        cell,
        lines,
        [6.0, 4.0],
        move || {
            combobox_chips()
                .variant(ComboboxVariant::Borderless)
                .placeholder(placeholder.clone())
                .aria_label(label.clone())
                .into_element()
        },
        change,
        move |root| {
            let mut root = root
                .multiple(true)
                .items(items)
                .value(move || Some(ComboboxValue::Many(picked.get())));
            if creatable {
                root = root.on_create(JsFn::new(move |query: String| {
                    let value = SharedString::from(query);
                    created.update(|created| created.push(value.clone()));
                    Some(ListItemData {
                        color: gray(),
                        ..ListItemData::from(&*value)
                    })
                }));
            }
            root.child(
                combobox_content()
                    .child(combobox_empty().child("No tags match"))
                    .child(combobox_list()),
            )
        },
    )
}

/* ── 文本与链接 ── */

fn has_scheme(value: &str) -> bool {
    value.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    })
}

fn text_editor(cell: CellEditor, lines: Memo<ColumnLines>) -> Editor {
    let link = cell.spec.r#type == ColumnType::Link;
    let value = {
        let value = cell.value();
        computed(move || SharedString::from(value_text(&value.get())))
    };
    let single = computed(move || matches!(lines.get(), ColumnLines::Auto | ColumnLines::One));
    let editing = signal(false);
    // 静止的链接和单行文本显示内容本身(放不下有省略号),输入框收成 1px 留在原地
    let resting = computed(move || {
        !editing.get() && value.with(|v| !v.is_empty()) && (link || single.get())
    });
    let node = element_ref();
    let hold = Hold::new(&cell.grid);
    let size = cell.grid.size;

    // 文字超过格内宽时浮起
    let text_width = signal(0.0_f32);
    let (widths, columns, at) = (cell.grid.widths, cell.grid.state.visible, cell.at);
    let inner = computed(move || {
        let (start, end) = padding(&columns.get(), at, size.get());
        widths.get().get(at).copied().unwrap_or(0.0) - start - end
    });
    let raised = computed(move || {
        editing.get() && single.get() && inner.get() > 0.0 && text_width.get() > inner.get()
    });
    let key = (cell.row_id.clone(), cell.spec.id.clone());
    {
        let (slot, key) = (cell.grid.raised, key.clone());
        let lifted = key.clone();
        effect(move || {
            if raised.get() {
                slot.set(Some(lifted.clone()));
            } else if slot.with_untracked(|slot| slot.as_ref() == Some(&lifted)) {
                slot.set(None);
            }
        });
        cleanup(move || {
            if slot.try_get().flatten().as_ref() == Some(&key) {
                slot.set(None);
            }
        });
    }
    let floating = {
        let cell = cell.clone();
        computed(move || {
            let (start, _) = padding(&columns.get(), at, size.get());
            let drag = &cell.grid.drag;
            let bounds = drag.box_.get();
            let head = drag.heads.with(|heads| heads.get(&cell.spec.id).copied());
            let pinned: f32 = {
                let pinning = cell.grid.state.pinning.get();
                let widths = widths.get();
                columns
                    .get()
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| pinning.right.contains(&c.id))
                    .filter_map(|(at, _)| widths.get(at).copied())
                    .sum()
            };
            let room = head.map_or(RAISED_MAX, |head| {
                if layout_rtl() {
                    head.right() - start + 9.0 - bounds.x - pinned
                } else {
                    bounds.right() - pinned - (head.x + start - 9.0)
                }
            });
            let limit = RAISED_MAX.min(room - 4.0);
            (inner.get() + 18.0).max(limit.min(text_width.get().ceil() + 22.0))
        })
    };

    let commit = cell.clone();
    let done = cell.clone();
    let submit = cell.clone();
    let blur = cell.clone();
    let focus_hold = hold.clone();
    let input = editor_text(editor())
        .value(move || value.get().to_string())
        .element_ref(&node)
        .test_id(&format!("zx-dt-edit-{}-{}", cell.row_id, cell.spec.id))
        .multiline(move || !single.get() || raised.get())
        .submit_behavior(SubmitBehavior::Submit)
        .placeholder(cell.spec.placeholder.to_string())
        .label(cell.label())
        .focusable(move || !(link && resting.get()))
        .p(px(0.0))
        .min_w(px(0.0))
        .style_when(move || !resting.get(), |s| s.w_full())
        .style_when(move || resting.get(), |s| s.absolute().w(px(1.0)).opacity(0.0))
        .on_change(move |text: &str| {
            let next = if single.get_untracked() {
                text.replace('\n', " ")
            } else {
                text.to_owned()
            };
            commit.change(JsonValue::String(next));
        })
        .on_focus(move || {
            let from_rest = resting.get_untracked();
            editing.set(true);
            focus_hold.take();
            if from_rest {
                let end = value.get_untracked().encode_utf16().count() as u32;
                node.set_selection(end, end);
            }
        })
        .on_blur(move || {
            editing.set(false);
            hold.release_soon();
            // 没带协议的链接补 https://
            let text = value.get_untracked();
            if link && !text.is_empty() && !has_scheme(&text) {
                blur.change(JsonValue::String(format!("https://{text}")));
            }
        })
        .on_submit(move |_: &str| submit.leave(node))
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == "Escape" {
                done.leave(node);
            }
        });

    let shown = {
        let spec = cell.spec.clone();
        let open = move || {
            editing.set(true);
            node.focus();
            let end = value.get_untracked().encode_utf16().count() as u32;
            node.set_selection(end, end);
        };
        when(
            move || resting.get(),
            move || {
                let spec = spec.clone();
                let open = open.clone();
                view()
                    .max_w_full()
                    .child(dynamic(move || {
                        let display =
                            cells::display(&spec, &JsonValue::String(value.get().to_string()), ColumnLines::One);
                        display
                    }))
                    .on_key_down(move |event: &KeyEvent| {
                        if link && &*event.key == "F2" {
                            open();
                        }
                    })
            },
        )
    };
    // 量文字宽的影子,只在编辑单行时存在
    let shadow = when(
        move || editing.get() && single.get(),
        move || {
            typed(view(), TextRole::Body, Weight::NORMAL)
                .absolute()
                .opacity(0.0)
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .flex_row()
                .on_layout(move |bounds: &Bounds<Points>| text_width.set(bounds.size.width.0))
                .child(text(move || value.get()).whitespace_nowrap())
        },
    );
    let pad_y = move || cell_padding(size.get()).0;
    let field = view()
        .test_id("zx-dt-field")
        .w_full()
        .min_w(px(0.0))
        .style_when(move || raised.get(), |s| s.absolute().z_index(15).border_1().px(px(8.0)))
        .left(move || -> Length { if raised.get() { px(-9.0).into() } else { auto() } })
        .top(move || -> Length { if raised.get() { px(-pad_y()).into() } else { auto() } })
        .w(move || -> Length {
            if raised.get() {
                px(floating.get()).into()
            } else {
                relative(1.0).into()
            }
        })
        .py(move || -> Length {
            px(if raised.get() { pad_y() - 1.0 } else { 0.0 }).into()
        })
        .rounded(move || -> Length { px(radii().control).into() })
        .border_color(move || -> AdaptiveColor { rgba(palette().border).into() })
        .bg(move || -> AdaptiveColor {
            rgba(if raised.get() { palette().surface_3 } else { 0 }).into()
        })
        .child(input);
    let line = move || -> Length { px(sizes(Some(size.get())).body.line_height).into() };
    let element = view()
        .relative()
        .w_full()
        .min_h(line)
        .child(shown)
        .child(field)
        .child(shadow)
        .into_element();
    Editor {
        element,
        press: Rc::new(move || {
            editing.set(true);
            node.focus();
            let end = value.get_untracked().encode_utf16().count() as u32;
            node.set_selection(end, end);
        }),
        cursor: Cursor::Text,
    }
}

/* ── 下拉 ── */

fn select_editor(cell: CellEditor, lines: Memo<ColumnLines>) -> Editor {
    let value = {
        let value = cell.value();
        computed(move || SharedString::from(value_text(&value.get())))
    };
    let hold = Hold::new(&cell.grid);
    let open = signal(false);
    let menu = Menu::new(Prop::from(None), false, Prop::from(false), {
        let hold = hold.clone();
        move |next| {
            open.set(next);
            if next {
                hold.take();
            } else {
                hold.release_soon();
            }
        }
    });
    let node = element_ref();
    menu.set_anchor(node);
    let focused = signal(false);
    menu.open_on_arrows(focused, || false);
    let (down, up) = menu.trigger_press(|| false);
    let size = cell.grid.size;
    let label = cell.label();
    let spec = cell.spec.clone();
    let placeholder: SharedString = if spec.placeholder.is_empty() {
        "Select".into()
    } else {
        spec.placeholder.clone()
    };
    let shown = {
        let spec = spec.clone();
        dynamic(move || {
            let current = value.get();
            if current.is_empty() {
                text(placeholder.clone())
                    .text_color(color(|p| p.muted_foreground))
                    .truncate()
                    .into_element()
            } else {
                cells::display(&spec, &JsonValue::String(current.to_string()), lines.get())
            }
        })
    };
    let leave = cell.clone();
    let line = move || -> Length { px(sizes(Some(size.get())).body.line_height).into() };
    let toggle = menu.clone();
    let focus_hold = hold.clone();
    let trigger = view()
        .element_ref(&node)
        .w_full()
        .h(line)
        .justify_center()
        .items_start()
        .focusable(true)
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(move || -> SharedString {
            let current = value.get();
            let current = if current.is_empty() {
                "empty"
            } else {
                &current
            };
            format!("{label}: {current}").into()
        })
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            ..AccessibilityState::default()
        })
        .on_focus(move || {
            focused.set(true);
            focus_hold.take();
        })
        .on_blur(move || {
            focused.set(false);
            if !open.get_untracked() {
                hold.release_soon();
            }
        })
        .on_press_down(move |_: &PressEvent| down())
        .on_press(move |_: &PressEvent| up())
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == "Escape" && !open.get_untracked() {
                leave.leave(node);
            }
        })
        .child(shown);
    let change = cell.clone();
    let options = spec.options.clone();
    let panel = dynamic(move || {
        provide_context(menu.clone());
        let items: Vec<AnyElement> = options
            .iter()
            .map(|option| {
                let (change, picked) = (change.clone(), option.value.clone());
                let checked = {
                    let option = option.value.clone();
                    move || Some(value.get() == option)
                };
                let mut item = menu_item()
                    .value(option.value.clone())
                    .label(option.label.clone().unwrap_or_else(|| option.value.clone()))
                    .checked(checked)
                    .on_select(move || change.change(JsonValue::String(picked.to_string())));
                if let Some(tone) = option.color {
                    item = item.leading(
                        view()
                            .size(px(7.0))
                            .rounded(px(9999.0))
                            .bg(move || -> AdaptiveColor { rgba(cells::dot_color(tone)).into() }),
                    );
                }
                item.into_element()
            })
            .collect();
        dropdown_content()
            .width(SELECT_WIDTH)
            .align(Align::Start)
            .child(items)
            .into_element()
    });
    Editor {
        element: view()
            .w_full()
            .child(trigger)
            .child(panel)
            .into_element(),
        press: Rc::new(move || {
            node.focus();
            toggle.toggle();
        }),
        cursor: Cursor::Pointer,
    }
}

/* ── 日期 ── */

fn date_editor(cell: CellEditor) -> Editor {
    let value = cell.value();
    let hold = Hold::new(&cell.grid);
    let open = signal(false);
    let size = cell.grid.size;
    let placeholder: SharedString = if cell.spec.placeholder.is_empty() {
        "Pick a date".into()
    } else {
        cell.spec.placeholder.clone()
    };
    let label = cell.label();
    let commit = cell.clone();
    let picker = date_picker()
        .variant(DatePickerVariant::Ghost)
        .value(move || {
            date_key(&value.get()).map_or(CalendarValue::Empty, |day| CalendarValue::date(day.to_string()))
        })
        .placeholder(placeholder)
        .aria_label(label)
        .open(move || Some(open.get()))
        .on_open_change(move |next: &bool| {
            open.set(*next);
            if *next {
                hold.take();
            } else {
                hold.release_soon();
            }
        })
        .on_value_change(move |next: &CalendarValue| {
            let day = match next {
                CalendarValue::Date(day) => Some(&**day),
                _ => None,
            };
            let previous = value.get_untracked();
            commit.change(write_date(&previous, day));
        });
    // 两侧各伸进内边距 8 / 6px,文字起点与本列对齐
    let side = move || -> Length { px(if size.get() == Size::Compact { -6.0 } else { -8.0 }).into() };
    Editor {
        // 盒高保持一个行高,控件高出的部分伸进上下内边距
        element: view()
            .items_start()
            .justify_center()
            .h(move || -> Length { px(sizes(Some(size.get())).body.line_height).into() })
            .ml(side)
            .mr(side)
            .child(picker)
            .into_element(),
        press: Rc::new(move || open.set(true)),
        cursor: Cursor::Pointer,
    }
}
