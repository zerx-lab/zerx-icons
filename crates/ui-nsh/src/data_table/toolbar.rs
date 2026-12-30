//! 表上方的工具:搜索框、Filter 按钮、Columns 菜单。

use nsh_core::element::{Owner, input, on_key_with};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{PointerEvents, TouchEvent, TouchPhase};
use std::rc::Rc;

use super::SearchValue;
use super::model::{Column, ColumnLines};
use super::state::TableState;
use super::table_state;
use crate::button::{ButtonSize, ButtonVariant, button};
use crate::dropdown::{
    dropdown_content, dropdown_empty, dropdown_label, dropdown_menu, dropdown_search,
    dropdown_separator, dropdown_trigger,
};
use crate::glyphs::{Glyph, glyph, glyph_with};
use crate::menu::menu_item;
use crate::primitives::{Tier, color_transition, travel};
use crate::theme::{Size, color, palette, radius, reduced_motion, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{TextRole, typed};

/// 列在菜单、chip、读屏里的名字。
pub(super) fn column_label(column: &Column) -> SharedString {
    [&column.label, &column.header]
        .into_iter()
        .find(|text| !text.is_empty())
        .unwrap_or(&column.id)
        .clone()
}

/* ── 搜索 ── */

/// The props of [`DataTableSearch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableSearchProps {
    /// Search only this column; empty searches every column.
    #[prop(default)]
    pub column: Prop<SharedString>,
    /// Placeholder of the field; without its ellipsis it names the control.
    #[prop(default = "Search…".into())]
    pub placeholder: Prop<SharedString>,
    /// Starts as a magnifier button and opens into a field.
    #[prop(default = true)]
    pub collapsible: Prop<bool>,
    /// Width of the open field.
    #[prop(default = 224.0)]
    pub width: Prop<f32>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// The search field of a table.
#[component]
pub fn DataTableSearch(props: DataTableSearchProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let query = {
        let search = state.search.clone();
        computed(move || search.get().query)
    };
    let expanded = signal(query.with_untracked(|q| !q.is_empty()));
    let open = computed(move || {
        !props.collapsible.get() || expanded.get() || query.with(|q| !q.is_empty())
    });
    let hovered = signal(false);
    let focused = signal(false);
    let field = element_ref();
    let editor_ref = element_ref();
    let opener = element_ref();
    let expand = move |next: bool| {
        if next != expanded.get_untracked() && !reduced_motion() {
            field.animate_layout(Tier::Moderate.layout());
        }
        expanded.set(next);
    };
    let write = {
        let state = state.clone();
        move |next: SharedString| {
            let column = props.column.get_untracked();
            state.set_search(SearchValue {
                column,
                query: next,
            });
            state.set_page(0);
        }
    };
    let label = computed(move || -> SharedString {
        let text = props.placeholder.get();
        text.trim_end_matches('…').to_string().into()
    });
    let compact = computed(move || sizes(props.size.get()).control < 36.0);
    let component = Rc::new(Owner::current());
    // Esc 清空并收起,抢在输入框自己的失焦和外层对话框前面
    {
        let write = write.clone();
        let owner = Rc::new(Owner::current());
        effect(move || {
            if !focused.get() {
                return;
            }
            let (write, owner) = (write.clone(), owner.clone());
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    write(SharedString::default());
                    if props.collapsible.get_untracked() {
                        expand(false);
                        // 收起会让这个绑定重跑,回调挂在组件上
                        owner.run(|| {
                            request_animation_frame(move |_| opener.focus());
                        });
                    }
                },
            );
        });
    }
    let on_key = {
        let state = state.clone();
        move |event: &KeyEvent| {
            let modifiers = event.modifiers;
            if &*event.key == "ArrowDown"
                && !modifiers.alt
                && !modifiers.cmd
                && !modifiers.ctrl
                && !modifiers.shift
            {
                state.focus_rows(true);
            }
        }
    };
    let editor = input()
        .element_ref(&editor_ref)
        .absolute()
        .inset(px(0.0))
        .pl(move || -> Length { px(sizes(props.size.get()).control).into() })
        .pr(move || -> Length { px(if compact.get() { 10.0 } else { 12.0 }).into() })
        .rounded(radius(|r| r.control))
        .value(move || query.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .auto_correct(false)
        .focusable(open)
        .label(move || label.get())
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .caret_color(move || Hsla::from(rgba(palette().foreground)))
        .bg(move || -> AdaptiveColor {
            rgba(if open.get() && (hovered.get() || focused.get()) {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .on_change({
            let write = write.clone();
            move |text: &str| write(SharedString::from(text.to_owned()))
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || {
            focused.set(false);
            if query.with_untracked(|q| q.is_empty()) {
                expand(false);
            }
        });
    let magnifier = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(move || -> Length { px(if compact.get() { 7.0 } else { 10.0 }).into() })
        .justify_center()
        .pointer_events(PointerEvents::None)
        .text_color(color(|p| p.muted_foreground))
        .child(dynamic(move || {
            glyph_with(
                Glyph::Search,
                Some(if compact.get() { 14.0 } else { 16.0 }),
                None,
            )
        }));
    typed(view(), TextRole::Body, Weight::NORMAL)
        .element_ref(&field)
        .h(move || -> Length { px(sizes(props.size.get()).control).into() })
        .w(move || -> Length {
            let control = sizes(props.size.get()).control;
            px(if open.get() { props.width.get() } else { control }).into()
        })
        .max_w_full()
        .flex_shrink_0()
        .overflow_hidden()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_key_down(on_key)
        .child(editor)
        .child(magnifier)
        .child(when(
            move || !open.get(),
            move || {
                let component = component.clone();
                tooltip().content(label.get()).child(
                    view()
                        .element_ref(&opener)
                        .absolute()
                        .inset(px(0.0))
                        .rounded(radius(|r| r.control))
                        .focusable(true)
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(move || label.get())
                        .on_press(move |_: &PressEvent| {
                            // 这次更新提交后输入框才可聚焦;按钮随展开移除,帧回调要挂在组件上
                            component.run(|| {
                                request_animation_frame(move |_| editor_ref.focus());
                            });
                            expand(true);
                        }),
                )
            },
        ))
}

/* ── 筛选 ── */

/// 还能加筛选的列。
pub(super) fn addable(state: &TableState) -> Vec<Column> {
    let filters = state.filters.get();
    state
        .ordered
        .get()
        .iter()
        .filter(|c| !c.is_helper() && c.filterable && filters.iter().all(|f| f.id != c.id))
        .cloned()
        .collect()
}

/// 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。
pub(super) fn column_picker(state: &TableState, align: Align) -> impl IntoElement + use<> {
    let state = state.clone();
    let query = signal(SharedString::default());
    let found = {
        let state = state.clone();
        computed(move || {
            let needle = query.get().trim().to_lowercase();
            addable(&state)
                .into_iter()
                .filter(|c| column_label(c).to_lowercase().contains(&needle))
                .collect::<Vec<_>>()
        })
    };
    dropdown_content()
        .width(224.0)
        .align(align)
        .child(
            dropdown_search()
                .placeholder("Filter by…")
                .on_value_change(move |next: &SharedString| query.set(next.clone())),
        )
        .child(dynamic(move || {
            found
                .get()
                .iter()
                .map(|column| {
                    let (state, id) = (state.clone(), column.id.clone());
                    let icon = untracked(|| state.column(&id)).and_then(|c| c.icon);
                    let mut item = menu_item()
                        .value(column.id.clone())
                        .label(column_label(column));
                    if let Some(icon) = icon {
                        item = item.icon(glyph(icon));
                    }
                    item.on_select(move || {
                        state.add_filter(&id);
                        state.set_page(0);
                    })
                })
                .collect::<Vec<_>>()
        }))
        .child(when(
            move || found.with(Vec::is_empty),
            || dropdown_empty().child("No columns match"),
        ))
}

/// The props of [`DataTableFilters`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableFiltersProps {
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// The Filter button: adds a filter, or hides and shows the chips once there are some.
#[component]
pub fn DataTableFilters(props: DataTableFiltersProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let toggling = {
        let (filters, rows) = (state.filters.clone(), state.chip_rows);
        computed(move || !filters.get().is_empty() && rows.get() > 0)
    };
    dynamic(move || {
        let state = state.clone();
        if toggling.get() {
            let hidden = {
                let hidden = state.filters_hidden.clone();
                computed(move || hidden.get())
            };
            let filters = state.filters.clone();
            tooltip()
                .content(move || -> SharedString {
                    let count = filters.get().len();
                    if hidden.get() {
                        let noun = if count == 1 { "filter" } else { "filters" };
                        format!("Show {count} {noun}").into()
                    } else {
                        "Hide filters".into()
                    }
                })
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .label("Filters")
                        .active(move || !hidden.get())
                        .on_click(move || state.set_filters_hidden(!hidden.get_untracked()))
                        .child(glyph(Glyph::Filter))
                        .child(when(
                            move || hidden.get(),
                            || {
                                view()
                                    .absolute()
                                    .top(px(6.0))
                                    .right(px(6.0))
                                    .size(px(6.0))
                                    .rounded_full()
                                    .bg(color(|p| p.accent))
                            },
                        )),
                )
                .into_element()
        } else {
            let none = {
                let state = state.clone();
                computed(move || addable(&state).is_empty())
            };
            // 跟着菜单一起建:选中一列后按钮换成开关,菜单来不及报告关闭
            let open = signal(false);
            dropdown_menu()
                .open(move || Some(open.get()))
                .on_open_change(move |next: &bool| open.set(*next))
                .child(
                    tooltip()
                        .content("Filter")
                        .open(move || open.get().then_some(false))
                        .child(
                            dropdown_trigger().child(
                                button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .label("Filter")
                                    .disabled(none)
                                    .child(glyph(Glyph::Filter)),
                            ),
                        ),
                )
                .child(column_picker(&state, Align::End))
                .into_element()
        }
    })
}

/* ── Columns 菜单 ── */

/// The props of [`DataTableViewOptions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableViewOptionsProps {
    /// Name of the button and title of the list.
    #[prop(default = "Columns".into())]
    pub label: Prop<SharedString>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// 菜单项之间的缝,与 menu 的列表一致。
const MENU_ROW_GAP: f32 = 2.0;

/// Columns 菜单里正在拖的一项。
#[derive(Debug, Clone, PartialEq, Default)]
struct Lift {
    id: SharedString,
    /// 拖动开始时它在列表里的位置。
    from: usize,
    /// 指针走过的纵向距离,已夹在列表范围内。
    dy: f32,
}

impl Lift {
    fn steps(&self, pitch: f32) -> isize {
        (self.dy / pitch).round() as isize
    }

    /// 第 `index` 项为拖着的那项让出的位移。
    fn shift(&self, index: usize, pitch: f32) -> f32 {
        let to = self.from.saturating_add_signed(self.steps(pitch));
        if index > self.from && index <= to {
            -pitch
        } else if index < self.from && index >= to {
            pitch
        } else {
            0.0
        }
    }
}

/// 一项在菜单列表里的位置,拖动用。
#[derive(Clone, Copy)]
struct Slot {
    index: usize,
    count: usize,
    pitch: f32,
}

/// 行上的拖动把手:按住上下拖,整项跟手,松手时换到指针所在的位置。
fn grip(
    state: TableState,
    id: SharedString,
    slot: Slot,
    lift: Signal<Lift>,
    landing: Stored<(SharedString, f32)>,
) -> View {
    let start = stored(0.0_f32);
    color_transition(view())
        .size(px(16.0))
        .items_center()
        .justify_center()
        .cursor(Cursor::Grab)
        .text_color(color(|p| p.muted_foreground))
        .on_touch(move |event: &TouchEvent| {
            let Some(point) = event.points.iter().find(|p| p.changed) else {
                return;
            };
            let Slot {
                index,
                count,
                pitch,
            } = slot;
            let held = |dy: f32| Lift {
                id: id.clone(),
                from: index,
                dy: dy.clamp(
                    -(index as f32) * pitch,
                    (count - 1 - index) as f32 * pitch,
                ),
            };
            match event.phase {
                TouchPhase::Start => {
                    start.with(|y| *y = point.page.y.0);
                    lift.set(held(0.0));
                }
                TouchPhase::Move => lift.set(held(point.page.y.0 - start.with(|y| *y))),
                TouchPhase::End => {
                    let end = held(point.page.y.0 - start.with(|y| *y));
                    let steps = end.steps(pitch);
                    batch(|| {
                        if steps != 0 {
                            // 重建出来的这一项从松手处落到位
                            landing.with(|landing| {
                                *landing = (id.clone(), end.dy - steps as f32 * pitch);
                            });
                            move_listed(&state, &id, steps);
                        }
                        lift.set(Lift::default());
                    });
                }
                TouchPhase::Cancel => lift.set(Lift::default()),
            }
        })
        .child(glyph_with(Glyph::Grip, Some(14.0), None))
}

/// 在菜单列出的列里前后移动 `steps` 位。
fn move_listed(state: &TableState, id: &SharedString, steps: isize) {
    let columns = state.ordered.get_untracked();
    let data: Vec<&Column> = columns.iter().filter(|c| !c.is_helper()).collect();
    let listed: Vec<usize> = (0..data.len()).filter(|&i| data[i].hideable).collect();
    let Some(from) = listed.iter().position(|&i| data[i].id == *id) else {
        return;
    };
    let to = from.saturating_add_signed(steps).min(listed.len() - 1);
    if to == from {
        return;
    }
    // 往后挪落在目标之后,往前挪落在目标之前
    let before = data.get(listed[to] + usize::from(to > from));
    state.move_column(id, before.map(|c| &*c.id));
}

/// The Columns menu: show, hide, wrap and reorder columns.
#[component]
pub fn DataTableViewOptions(props: DataTableViewOptionsProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let open = signal(false);
    let lift = signal(Lift::default());
    let landing = stored((SharedString::default(), 0.0_f32));
    let pitch = untracked(|| sizes(None).control) + MENU_ROW_GAP;
    let wrappable = {
        let state = state.clone();
        computed(move || {
            state
                .ordered
                .get()
                .iter()
                .filter(|c| !c.is_helper() && c.lines != ColumnLines::Auto)
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let wrapped = {
        let state = state.clone();
        computed(move || {
            let columns = wrappable.get();
            !columns.is_empty()
                && columns
                    .iter()
                    .all(|c| state.lines_of(c) == ColumnLines::Wrap)
        })
    };
    let wrap = {
        let state = state.clone();
        move || {
            let next = !wrapped.get_untracked();
            for column in wrappable.get_untracked() {
                let lines = if next {
                    ColumnLines::Wrap
                } else if column.lines == ColumnLines::Wrap {
                    ColumnLines::One
                } else {
                    column.lines
                };
                state.set_lines(&column.id, Some(lines));
            }
        }
    };
    let list = {
        let state = state.clone();
        dynamic(move || {
            let columns = state.ordered.get();
            let listed: Vec<&Column> = columns
                .iter()
                .filter(|c| !c.is_helper() && c.hideable)
                .collect();
            let count = listed.len();
            listed
                .into_iter()
                .enumerate()
                .map(|(index, column)| {
                    let id = column.id.clone();
                    let visible = {
                        let (hidden, id) = (state.clone(), id.clone());
                        computed(move || !hidden.hidden_list().contains(&id))
                    };
                    let icon = untracked(|| state.column(&id)).and_then(|c| c.icon);
                    let toggled = state.clone();
                    let keyed = state.clone();
                    let (select_id, key_id) = (id.clone(), id.clone());
                    let mut item = menu_item()
                        .value(column.id.clone())
                        .label(column_label(column))
                        .checked(move || Some(visible.get()))
                        .close_on_click(Some(false))
                        .leading(grip(
                            state.clone(),
                            id.clone(),
                            Slot {
                                index,
                                count,
                                pitch,
                            },
                            lift,
                            landing,
                        ))
                        .on_select(move || {
                            toggled.set_hidden(&select_id, visible.get_untracked());
                        });
                    if let Some(icon) = icon {
                        item = item.icon(glyph(icon));
                    }
                    // 拖着的项跟指针,其余项让位;刚挪过的从松手处落到位
                    let offset = animated_value(landing.with(|(held, dy)| {
                        if *held == id {
                            std::mem::take(dy)
                        } else {
                            0.0
                        }
                    }));
                    let (moving, moved_id) = (offset.clone(), id.clone());
                    effect(move || {
                        let held = lift.get();
                        if held.id == moved_id {
                            moving.set(held.dy);
                        } else {
                            travel(&moving, held.shift(index, pitch), Tier::Fast);
                        }
                    });
                    view()
                        .bind_translate_y(&offset)
                        .style_when(move || lift.with(|l| l.id == id), |s| s.z_index(1))
                        .on_key_down(move |event: &KeyEvent| {
                            if event.modifiers.alt {
                                match &*event.key {
                                    "ArrowUp" => move_listed(&keyed, &key_id, -1),
                                    "ArrowDown" => move_listed(&keyed, &key_id, 1),
                                    _ => {}
                                }
                            }
                        })
                        .child(item)
                })
                .collect::<Vec<_>>()
        })
    };
    dropdown_menu()
        .open(move || Some(open.get()))
        .on_open_change(move |next: &bool| open.set(*next))
        .child(
            tooltip()
                .content(props.label)
                .open(move || open.get().then_some(false))
                .child(
                    dropdown_trigger().child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .label(move || Some(props.label.get()))
                            .child(glyph(Glyph::Sliders)),
                    ),
                ),
        )
        .child(
            dropdown_content()
                .align(Align::End)
                .width(224.0)
                .multiple(true)
                .child(when(
                    move || wrappable.with(|w| !w.is_empty()),
                    move || {
                        let wrap = wrap.clone();
                        view()
                            .child(
                                menu_item()
                                    .value("__wrap")
                                    .label("Wrap text")
                                    .checked(move || Some(wrapped.get()))
                                    .close_on_click(Some(false))
                                    .on_select(move || wrap()),
                            )
                            .child(dropdown_separator())
                    },
                ))
                .child(dropdown_label().child(dynamic(move || text(props.label.get()))))
                .child(list),
        )
}
