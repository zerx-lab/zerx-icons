//! `DataTable` 的周边部件:标题、搜索、筛选、列菜单、分页、选择栏、保存的视图。
//! 移植自 React 的 `data-table-parts.tsx`。

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::input::{Enter, Escape, InputMode, InputState, MoveDown};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, CursorStyle, ElementId, Entity, FocusHandle, Focusable as _,
    IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, SharedString,
    StyleRefinement, Subscription, Window, anchored, canvas, deferred, div, point, px,
};

use super::cells::dot_color;
use super::model::{
    self, Column, DataTableFilter, DataTableFilterValue, DataTableView, DateFilterOp, Lines,
    OptionsFilterOp, RowData, TextFilterOp,
};
use super::state::{DataTableState, DataTableViewsState};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::calendar::CalendarMode;
use crate::command_menu::{
    CommandMenu, CommandMenuDialog, CommandMenuFooter, CommandMenuInput, CommandMenuItem,
    CommandMenuList,
};
use crate::date::{CalendarValue, Date, DateRange};
use crate::date_picker::{DatePicker, DatePickerVariant, DatePreset};
use crate::dropdown::{
    Align, DropdownContent, DropdownEmpty, DropdownLabel, DropdownMenu, DropdownSearch,
    DropdownSeparator, DropdownTrigger,
};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TextSync, sync_text, use_text};
use crate::menu::MenuItem;
use crate::primitives::{
    Shift, Side, TextExt as _, TextRole, Tier, Tween, Weight, collapse, presence, translate,
};
use crate::select::{Select, SelectContent, SelectItem, SelectTrigger, SelectVariant};
use crate::selection::{child_id, tabular_nums, text_width};
use crate::tabs::{Tabs, TabsItem, TabsList};
use crate::theme::{ActiveZx as _, SurfaceExt as _, ZxSize, color, resolve_size};
use crate::tokens::Timing;
use crate::tooltip::Tooltip;

const SLIDERS: &[&str] = &["M4 8h9", "M17 8h3", "M15 6v4", "M4 16h3", "M11 16h9", "M9 14v4"];

fn icon_button(size: ZxSize) -> ButtonSize {
    match size {
        ZxSize::Compact => ButtonSize::IconCompact,
        ZxSize::Default => ButtonSize::Icon,
    }
}

/// 一次渲染里订阅状态变化。
fn observe<T: 'static>(entity: &Entity<T>, window: &mut Window, cx: &mut App) {
    window.use_keyed_state(
        ElementId::Name(format!("zx-dt-observe-{}", entity.entity_id()).into()),
        cx,
        |_, cx| cx.observe(entity, |_, _, cx| cx.notify()),
    );
}

/// 菜单触发按钮加提示;菜单打开时提示收起。
fn tipped_menu(
    key: ElementId,
    label: impl Into<SharedString>,
    open: &Entity<bool>,
    size: ZxSize,
    button: Button,
    content: DropdownContent,
    cx: &App,
) -> AnyElement {
    let shown = *open.read(cx);
    let state = open.clone();
    let menu = DropdownMenu::new(child_id(&key, "menu"))
        .size(size)
        .open(shown)
        .on_open_change(move |open, _, cx| {
            state.update(cx, |state, cx| {
                *state = open;
                cx.notify();
            })
        })
        .child(DropdownTrigger::new(button))
        .child(content);
    let tip = Tooltip::new(child_id(&key, "tip")).content(label.into());
    let tip = if shown { tip.open(false) } else { tip };
    tip.child(div().flex_none().child(menu)).into_any_element()
}

/* ── 标题 ── */

/// 表的标题。有功能列时缩进到第一个数据列的起点。
#[derive(IntoElement)]
pub struct DataTableTitle {
    state: Entity<DataTableState>,
    size: Option<ZxSize>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DataTableTitle {
    pub fn new(state: &Entity<DataTableState>) -> Self {
        Self {
            state: state.clone(),
            size: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl ParentElement for DataTableTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DataTableTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DataTableTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let gutter = self.state.read(cx).gutter();
        let foreground = color(cx.zx().colors().foreground);
        let mut title = div()
            .id("zx-dt-title")
            .role(Role::Heading)
            .pl(px(gutter))
            .text_color(foreground)
            .zx_text(TextRole::Display, size)
            .zx_weight(Weight::Semibold)
            .children(self.children);
        title.style().refine(&self.style);
        title
    }
}

/* ── 搜索 ── */

/// 收起成一个图标按钮的搜索框。
#[derive(IntoElement)]
pub struct DataTableSearch {
    id: ElementId,
    state: Entity<DataTableState>,
    column: Option<String>,
    placeholder: SharedString,
    collapsible: bool,
    width: f32,
    size: Option<ZxSize>,
}

impl DataTableSearch {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            column: None,
            placeholder: "Search…".into(),
            collapsible: true,
            width: 224.0,
            size: None,
        }
    }

    /// 只搜这一列。
    pub fn column(mut self, column: impl Into<String>) -> Self {
        self.column = Some(column.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// 展开宽度。
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

struct SearchUi {
    expanded: bool,
    button: FocusHandle,
    /// 展开那一刻要把焦点交给输入框。
    grab: bool,
    width: Option<Tween>,
}

impl RenderOnce for DataTableSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let ui = window.use_keyed_state(child_id(&self.id, "ui"), cx, |_, cx| SearchUi {
            expanded: false,
            button: cx.focus_handle(),
            grab: false,
            width: None,
        });
        let query: SharedString = self.state.read(cx).search_value().query.clone().into();
        let open = !self.collapsible || ui.read(cx).expanded || !query.is_empty();
        let label: SharedString = self.placeholder.trim_end_matches('…').to_owned().into();
        let sizes = size.sizes();
        let control = sizes.control;
        let target = if open { self.width } else { control };
        let width = ui.update(cx, |ui, cx| {
            let tween = ui.width.get_or_insert_with(|| Tween::new(target, cx));
            tween.set(target, Timing::COLOR, cx);
            let width = tween.step(cx);
            if !tween.is_resting() {
                window.request_animation_frame();
            }
            width
        });

        let state = self.state.clone();
        let column = self.column.clone();
        let write = Rc::new(move |next: &str, _: &mut Window, cx: &mut App| {
            let next = model::DataTableSearchValue {
                column: column.clone(),
                query: next.to_owned(),
            };
            state.update(cx, |state, cx| state.set_search(next, cx));
        }) as Rc<dyn Fn(&str, &mut Window, &mut App)>;
        let blur_ui = ui.clone();
        let collapsible = self.collapsible;
        let field = inline_input(
            child_id(&self.id, "input"),
            query.clone(),
            self.placeholder.clone(),
            label.clone(),
            write.clone(),
            Some(Rc::new(move |value: &str, _: &mut Window, cx: &mut App| {
                if value.is_empty() && collapsible {
                    blur_ui.update(cx, |ui, cx| {
                        ui.expanded = false;
                        cx.notify();
                    });
                }
            })),
            window,
            cx,
        );
        if ui.read(cx).grab {
            ui.update(cx, |ui, _| ui.grab = false);
            field.update(cx, |field, cx| field.focus(window, cx));
        }
        let focused = field.focus_handle(cx).is_focused(window);
        let palette = cx.zx().colors();
        let (muted, foreground, hover, ring) = (
            color(palette.muted_foreground),
            color(palette.foreground),
            color(palette.hover),
            color(palette.focus_ring),
        );
        let radius = cx.zx().radii().control;
        let (inset, icon) = match size {
            ZxSize::Default => (10.0, 16.0),
            ZxSize::Compact => (7.0, 14.0),
        };

        let dismiss_ui = ui.clone();
        let table_state = self.state.clone();
        let mut box_ = div()
            .id(child_id(&self.id, "field"))
            .debug_selector(|| "zx-dt-search".into())
            .relative()
            .flex()
            .items_center()
            .overflow_hidden()
            .h(px(control))
            .w(px(width))
            .max_w_full()
            .rounded(px(radius))
            .when(open && focused, |field| field.bg(hover))
            .when(open, |field| field.hover(move |style| style.bg(hover)))
            .capture_action(move |_: &Escape, window, cx| {
                cx.stop_propagation();
                write("", window, cx);
                let button = dismiss_ui.update(cx, |ui, cx| {
                    ui.expanded = false;
                    cx.notify();
                    ui.button.clone()
                });
                if collapsible {
                    button.focus(window, cx);
                }
            })
            // `↓` 在输入框里是 `MoveDown` 动作,按键监听收不到。
            .capture_action(move |_: &MoveDown, window, cx| {
                if let Some(row) = table_state.read(cx).first_focus.clone() {
                    cx.stop_propagation();
                    row.focus(window, cx);
                }
            })
            .child(
                div()
                    .absolute()
                    .left(px(inset))
                    .top(px((control - icon) / 2.0))
                    .text_color(muted)
                    .child(glyph(Glyph::Search).size(px(icon))),
            );
        if open || width > control + 0.5 {
            box_ = box_.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pl(px(control))
                    .pr(px(sizes.pad_control))
                    .zx_text(TextRole::Body, size)
                    .text_color(foreground)
                    .child(field.clone()),
            );
        }
        if !open {
            let focus = ui.read(cx).button.clone();
            let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
            let expand = ui.clone();
            box_ = box_.child(
                div()
                    .absolute()
                    .inset_0()
                    .child(
                        Tooltip::new(child_id(&self.id, "tip"))
                            .content(label.clone())
                            .child(
                                div()
                                    .id(child_id(&self.id, "open"))
                                    .role(Role::Button)
                                    .aria_label(label)
                                    .debug_selector(|| "zx-dt-search-open".into())
                                    .track_focus(&focus.tab_stop(true))
                                    .size(px(control))
                                    .rounded(px(radius))
                                    .when(ringed, |button| button.border_1().border_color(ring))
                                    .cursor(CursorStyle::PointingHand)
                                    .on_click(move |_, _, cx| {
                                        expand.update(cx, |ui, cx| {
                                            ui.expanded = true;
                                            ui.grab = true;
                                            cx.notify();
                                        })
                                    }),
                            ),
                    ),
            );
        }
        div().flex().min_w_0().child(box_)
    }
}

/// 行内的无外框输入框,值由外面控制。
#[allow(clippy::too_many_arguments)]
fn inline_input(
    key: ElementId,
    value: SharedString,
    placeholder: SharedString,
    label: SharedString,
    on_change: Rc<dyn Fn(&str, &mut Window, &mut App)>,
    on_blur: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let initial = value.clone();
    let holder = use_text::<InputMode>(key, window, cx, move |window, cx| {
        InputState::new(window, cx).default_value(initial)
    });
    sync_text(
        &holder,
        TextSync {
            value: Some(value),
            placeholder,
            disabled: false,
            read_only: false,
            accessibility: gpui_kit::base::input::InputAccessibility::new(Some(Role::TextInput))
                .with_label(Some(label)),
            on_change: Some(on_change),
            on_submit: None,
            on_blur,
        },
        window,
        cx,
    );
    holder.read(cx).state.clone()
}

/* ── 筛选 ── */

/// 还能加筛选的列。
fn addable(state: &DataTableState) -> Vec<Column> {
    state
        .columns()
        .iter()
        .filter(|column| {
            column.is_data()
                && column.filterable
                && !state.filters().iter().any(|filter| filter.id == column.id)
        })
        .cloned()
        .collect()
}

/// 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。
fn column_picker(
    key: &ElementId,
    table: &Entity<DataTableState>,
    align: Align,
    window: &mut Window,
    cx: &mut App,
) -> DropdownContent {
    let query = window.use_keyed_state(child_id(key, "query"), cx, |_, _| SharedString::default());
    let needle = query.read(cx).trim().to_lowercase();
    let mut content = DropdownContent::new().width(px(224.)).align(align);
    let typed = query.clone();
    content = content.child(
        DropdownSearch::new()
            .placeholder("Filter by…")
            .value(query.read(cx).clone())
            .on_value_change(move |next, _, cx| {
                typed.update(cx, |query, cx| {
                    *query = next.into();
                    cx.notify();
                })
            }),
    );
    let columns: Vec<Column> = addable(table.read(cx))
        .into_iter()
        .filter(|column| column.label_text().to_lowercase().contains(&needle))
        .collect();
    if columns.is_empty() {
        return content.child(DropdownEmpty::new("No columns match"));
    }
    for column in columns {
        let table = table.clone();
        let id = column.id.clone();
        let mut item = MenuItem::new(column.id.clone())
            .label(column.label_text())
            .on_select(move |_, cx| {
                table.update(cx, |table, cx| {
                    table.add_filter(&id, cx);
                    table.set_page_index(0, cx);
                })
            });
        if let Some(icon) = column.icon {
            item = item.icon(icon);
        }
        content = content.child(item);
    }
    content
}

macro_rules! part {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            state: Entity<DataTableState>,
            size: Option<ZxSize>,
        }

        impl $name {
            pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
                Self {
                    id: id.into(),
                    state: state.clone(),
                    size: None,
                }
            }

            pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
                self.size = size.into();
                self
            }
        }
    };
}

part!(
    /// 漏斗按钮:有 chip 行且已有筛选时切换它的显示,否则打开可筛选列菜单。
    DataTableFilters
);

impl RenderOnce for DataTableFilters {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let open = window.use_keyed_state(child_id(&self.id, "open"), cx, |_, _| false);
        let state = self.state.read(cx);
        let count = state.filters().len();
        if count > 0 && state.chips_mounted {
            let hidden = state.is_filters_hidden();
            let tip = if hidden {
                format!("Show {count} {}", if count == 1 { "filter" } else { "filters" })
            } else {
                "Hide filters".to_owned()
            };
            let table = self.state.clone();
            let accent = color(cx.zx().colors().accent);
            return Tooltip::new(child_id(&self.id, "toggle-tip"))
                .content(tip)
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .debug_selector(|| "zx-dt-filters".into())
                        .child(
                            Button::new(child_id(&self.id, "toggle"))
                                .variant(ButtonVariant::Ghost)
                                .size(icon_button(size))
                                .active(!hidden)
                                .label("Filters")
                                .child(glyph(Glyph::Filter).size(px(size.sizes().icon)))
                                .on_click(move |_, _, cx| {
                                    table.update(cx, |table, cx| {
                                        table.set_filters_hidden(!hidden, cx)
                                    })
                                }),
                        )
                        .when(hidden, |button| {
                            button.child(
                                div()
                                    .absolute()
                                    .top(px(6.))
                                    .right(px(6.))
                                    .size(px(6.))
                                    .rounded_full()
                                    .bg(accent),
                            )
                        }),
                )
                .into_any_element();
        }
        let disabled = addable(state).is_empty();
        let content = column_picker(&self.id, &self.state, Align::End, window, cx);
        let button = Button::new(child_id(&self.id, "add"))
            .variant(ButtonVariant::Ghost)
            .size(icon_button(size))
            .label("Filter")
            .child(glyph(Glyph::Filter).size(px(size.sizes().icon)))
            .disabled(disabled);
        div()
            .flex_none()
            .debug_selector(|| "zx-dt-filters".into())
            .child(tipped_menu(self.id, "Filter", &open, size, button, content, cx))
            .into_any_element()
    }
}

/// 筛选 chip 行。
#[derive(IntoElement)]
pub struct DataTableFilterChips {
    id: ElementId,
    state: Entity<DataTableState>,
    size: Option<ZxSize>,
    actions: Vec<AnyElement>,
}

impl DataTableFilterChips {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            size: None,
            actions: Vec::new(),
        }
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 排在 chip 后面的内容(如「Save view」)。
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions.push(actions.into_any_element());
        self
    }
}

#[derive(Default)]
struct ChipRow {
    /// 上一次展开时的筛选:收起中内容保持最后的样子。
    last: Vec<DataTableFilter>,
    /// 退场中的 chip 和它原来的位置。
    leaving: Vec<(usize, DataTableFilter)>,
}

impl RenderOnce for DataTableFilterChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        if !self.state.read(cx).chips_mounted {
            self.state.update(cx, |state, cx| {
                state.chips_mounted = true;
                cx.notify();
            });
        }
        let row = window.use_keyed_state(child_id(&self.id, "row"), cx, |_, _| ChipRow::default());
        let state = self.state.read(cx);
        let open = !state.filters().is_empty() && !state.is_filters_hidden();
        let gutter = state.gutter();
        let can_add = !addable(state).is_empty();
        let current = state.filters().to_vec();
        let (filters, leaving) = row.update(cx, |row, _| {
            if open {
                for (at, gone) in row.last.iter().enumerate() {
                    if !current.iter().any(|filter| filter.id == gone.id) {
                        row.leaving.push((at, gone.clone()));
                    }
                }
                row.leaving
                    .retain(|(_, gone)| !current.iter().any(|filter| filter.id == gone.id));
                row.last = current.clone();
            }
            (row.last.clone(), row.leaving.clone())
        });

        let mut shown: Vec<(DataTableFilter, bool)> =
            filters.into_iter().map(|filter| (filter, false)).collect();
        for (at, gone) in leaving {
            let at = at.min(shown.len());
            shown.insert(at, (gone, true));
        }

        let mut list = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .py(px(1.));
        for (filter, exiting) in shown {
            let key = child_id(&self.id, format!("chip-{}", filter.id));
            let sample = presence(
                child_id(&key, "presence"),
                !exiting,
                Tier::Moderate,
                window,
                cx,
            );
            if !sample.mounted {
                if exiting {
                    row.update(cx, |row, cx| {
                        row.leaving.retain(|(_, gone)| gone.id != filter.id);
                        cx.notify();
                    });
                }
                continue;
            }
            if let Some(chip) = chip(key, &self.state, &filter, size, window, cx) {
                list = list.child(div().flex_none().max_w_full().opacity(sample.opacity()).child(chip));
            }
        }
        if can_add {
            let adding = window.use_keyed_state(child_id(&self.id, "adding"), cx, |_, _| false);
            let key = child_id(&self.id, "plus");
            let content = column_picker(&key, &self.state, Align::Start, window, cx);
            let button = Button::new(child_id(&key, "button"))
                .variant(ButtonVariant::Ghost)
                .size(icon_button(size))
                .label("Add filter")
                .child(glyph(Glyph::Plus).size(px(size.sizes().icon)));
            list = list.child(tipped_menu(
                key, "Add filter", &adding, size, button, content, cx,
            ));
        }
        let list = list.children(self.actions);
        // 没有筛选条件时不占堆叠间距。
        collapse(
            child_id(&self.id, "collapse"),
            open,
            div().w_full().pl(px(gutter)).child(list),
        )
        .detach_when_hidden()
    }
}

fn date_presets() -> Vec<DatePreset> {
    let today = Date::today();
    vec![
        DatePreset::new("Today", today, today),
        DatePreset::new("Last 7 days", today.add_days(-6), today),
        DatePreset::new("Last 30 days", today.add_days(-29), today),
        DatePreset::new("This month", today.start_of_month(), today),
        DatePreset::new("Last 3 months", today.add_months(-3), today),
        DatePreset::new(
            "This year",
            Date::new(today.year(), 1, 1).unwrap_or(today),
            today,
        ),
    ]
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// chip 里可点的一截文字。
fn chip_word(
    id: ElementId,
    text: SharedString,
    tone: gpui_kit::Hsla,
    cx: &App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let palette = cx.zx().colors();
    let (hover, foreground) = (color(palette.hover), color(palette.foreground));
    let radius = (cx.zx().radii().control - 3.0).max(0.0);
    div()
        .id(id)
        .h_full()
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(4.))
        .rounded(px(radius))
        .whitespace_nowrap()
        .text_color(tone)
        .cursor(CursorStyle::PointingHand)
        .hover(move |style| style.bg(hover).text_color(foreground))
        // 只放图形的调用传空串:空文字也会多占一份 gap。
        .when(!text.is_empty(), |word| word.child(text))
}

/// 单选词的下拉(操作符)。
fn operator<T: Copy + PartialEq + 'static>(
    key: ElementId,
    value: T,
    text: SharedString,
    choices: &[(T, &'static str)],
    size: ZxSize,
    on_select: Rc<dyn Fn(T, &mut App)>,
    cx: &App,
) -> AnyElement {
    let muted = color(cx.zx().colors().muted_foreground);
    let mut content = DropdownContent::new().width(px(144.)).align(Align::Start);
    for &(choice, name) in choices {
        let on_select = on_select.clone();
        content = content.child(
            MenuItem::new(name)
                .label(capital(name))
                .checked(choice == value)
                .on_select(move |_, cx| on_select(choice, cx)),
        );
    }
    DropdownMenu::new(child_id(&key, "menu"))
        .size(size)
        .child(DropdownTrigger::element(chip_word(key, text, muted, cx)))
        .child(content)
        .into_any_element()
}

/// chip 里随内容变宽的输入框。
#[allow(clippy::too_many_arguments)]
fn chip_input(
    key: ElementId,
    value: SharedString,
    placeholder: &'static str,
    label: String,
    range: (f32, f32),
    size: ZxSize,
    on_change: Rc<dyn Fn(&str, &mut Window, &mut App)>,
    grab: bool,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, bool) {
    let field = inline_input(
        key,
        value.clone(),
        placeholder.into(),
        label.into(),
        on_change,
        None,
        window,
        cx,
    );
    if grab {
        field.update(cx, |field, cx| field.focus(window, cx));
    }
    let shown: SharedString = if value.is_empty() {
        placeholder.into()
    } else {
        value
    };
    let font = TextRole::Body.metrics(size).size;
    let width = (text_width(&shown, font, Weight::Normal, window).ceil() + 10.0)
        .clamp(range.0, range.1);
    let focused = field.focus_handle(cx).is_focused(window);
    (
        div()
            .flex_none()
            .w(px(width))
            .px(px(4.))
            .child(field)
            .into_any_element(),
        focused,
    )
}

fn chip(
    key: ElementId,
    table: &Entity<DataTableState>,
    filter: &DataTableFilter,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let state = table.read(cx);
    let column = state.column(&filter.id)?.clone();
    let requested = state.requested_filter.as_deref() == Some(filter.id.as_str());
    if requested {
        table.update(cx, |table, _| table.requested_filter = None);
    }
    let label = column.label_text();
    let id = filter.id.clone();
    let write = {
        let table = table.clone();
        let id = id.clone();
        Rc::new(move |value: Option<DataTableFilterValue>, cx: &mut App| {
            table.update(cx, |table, cx| table.set_filter(&id, value, cx));
        })
    };
    let palette = cx.zx().colors();
    let (muted, foreground, border) = (
        color(palette.muted_foreground),
        color(palette.foreground),
        color(palette.border),
    );
    let word = |text: &'static str| div().px(px(4.)).text_color(muted).child(text);
    let mut body: Vec<AnyElement> = Vec::new();
    let mut focused = false;

    match &filter.value {
        DataTableFilterValue::Text { query, op } => {
            let (query, op) = (query.clone(), *op);
            let choices: Vec<(TextFilterOp, &'static str)> =
                TextFilterOp::ALL.iter().map(|&op| (op, op.as_str())).collect();
            let change = write.clone();
            let kept = query.clone();
            body.push(operator(
                child_id(&key, "op"),
                op,
                op.as_str().into(),
                &choices,
                size,
                Rc::new(move |op, cx| {
                    change(
                        Some(DataTableFilterValue::Text {
                            query: kept.clone(),
                            op,
                        }),
                        cx,
                    )
                }),
                cx,
            ));
            if op.needs_query() {
                let change = write.clone();
                let (input, on) = chip_input(
                    child_id(&key, "text"),
                    query.into(),
                    "text",
                    format!("{label} filter text"),
                    (24.0, 192.0),
                    size,
                    Rc::new(move |next: &str, _: &mut Window, cx: &mut App| {
                        change(
                            Some(DataTableFilterValue::Text {
                                query: next.to_owned(),
                                op,
                            }),
                            cx,
                        )
                    }),
                    requested,
                    window,
                    cx,
                );
                focused |= on;
                body.push(input);
            }
        }
        DataTableFilterValue::Number { min, max } => {
            let (min, max) = (*min, *max);
            for (name, text, value, lower) in
                [("min", "from", min, true), ("max", "to", max, false)]
            {
                body.push(word(text).into_any_element());
                // 保留键入中的文本(`-`、`1.`),解析出数字才写回。
                let kept = window.use_keyed_state(child_id(&key, format!("{name}-text")), cx, {
                    move |_, _| value.map(model::number_text).unwrap_or_default()
                });
                if parse_number(kept.read(cx)) != value {
                    kept.update(cx, |kept, _| {
                        *kept = value.map(model::number_text).unwrap_or_default()
                    });
                }
                let change = write.clone();
                let typed = kept.clone();
                let (input, on) = chip_input(
                    child_id(&key, name),
                    kept.read(cx).clone().into(),
                    name,
                    format!("{label} {name}"),
                    (16.0, 96.0),
                    size,
                    Rc::new(move |next: &str, _: &mut Window, cx: &mut App| {
                        typed.update(cx, |typed, cx| {
                            *typed = next.to_owned();
                            cx.notify();
                        });
                        let parsed = parse_number(next);
                        let (min, max) = if lower { (parsed, max) } else { (min, parsed) };
                        change(Some(DataTableFilterValue::Number { min, max }), cx)
                    }),
                    requested && lower,
                    window,
                    cx,
                );
                focused |= on;
                body.push(input);
            }
        }
        DataTableFilterValue::Date { op, from, to } => {
            let op = *op;
            let range = op == DateFilterOp::Between;
            let choices: Vec<(DateFilterOp, &'static str)> =
                DateFilterOp::ALL.iter().map(|&op| (op, op.as_str())).collect();
            let change = write.clone();
            let (kept_from, kept_to) = (from.clone(), to.clone());
            body.push(operator(
                child_id(&key, "op"),
                op,
                op.as_str().into(),
                &choices,
                size,
                Rc::new(move |op, cx| {
                    change(
                        Some(DataTableFilterValue::Date {
                            op,
                            from: kept_from.clone(),
                            to: kept_to.clone(),
                        }),
                        cx,
                    )
                }),
                cx,
            ));
            let day = |text: &Option<String>| text.as_deref().and_then(Date::parse);
            let value = day(from).map(|from| {
                if range {
                    CalendarValue::Range(DateRange { from, to: day(to) })
                } else {
                    CalendarValue::Day(from)
                }
            });
            let change = write.clone();
            let mut picker = DatePicker::new(child_id(&key, "date"))
                .variant(DatePickerVariant::Ghost)
                .size(size)
                .typeable(true)
                .fit_label(true)
                .placeholder("any day")
                .aria_label(format!("{label} filter date"))
                .value(value)
                .on_value_change(move |next, _, cx| {
                    let (from, to) = match next {
                        None => (None, None),
                        Some(CalendarValue::Day(day)) => (Some(day.to_string()), None),
                        Some(CalendarValue::Range(range)) => (
                            Some(range.from.to_string()),
                            range.to.map(|to| to.to_string()),
                        ),
                    };
                    change(Some(DataTableFilterValue::Date { op, from, to }), cx)
                });
            if range {
                picker = picker.mode(CalendarMode::Range).presets(date_presets());
            }
            body.push(picker.into_any_element());
        }
        DataTableFilterValue::Options { values, op } => {
            let (values, op) = (values.clone(), *op);
            let options = model::filter_options(&column, state_rows(table, cx));
            let picked: Vec<_> = options
                .iter()
                .filter(|option| values.contains(&option.value))
                .collect();
            let many = picked.len() > 1;
            let text = match (op, many) {
                (OptionsFilterOp::IsNot, true) => "is none of",
                (OptionsFilterOp::IsNot, false) => "is not",
                (OptionsFilterOp::Is, true) => "is any of",
                (OptionsFilterOp::Is, false) => "is",
            };
            let change = write.clone();
            let kept = values.clone();
            body.push(operator(
                child_id(&key, "op"),
                op,
                text.into(),
                &[(OptionsFilterOp::Is, "is"), (OptionsFilterOp::IsNot, "is not")],
                size,
                Rc::new(move |op, cx| {
                    change(
                        Some(DataTableFilterValue::Options {
                            values: kept.clone(),
                            op,
                        }),
                        cx,
                    )
                }),
                cx,
            ));
            let summary: SharedString = match picked.as_slice() {
                [] => "any".into(),
                [one] => one.label.clone().into(),
                many => format!("{} items", many.len()).into(),
            };
            let tone = if picked.is_empty() { muted } else { foreground };
            let dots: Vec<_> = picked
                .iter()
                .filter_map(|option| option.color)
                .take(4)
                .map(|tone| dot_color(tone, cx))
                .collect();
            let mut trigger = div()
                .flex()
                .items_center()
                .h_full()
                .child(
                    chip_word(child_id(&key, "value"), "".into(), tone, cx)
                        .max_w(px(224.))
                        .overflow_hidden()
                        .when(!dots.is_empty(), |word| {
                            word.child(div().flex().children(dots.into_iter().enumerate().map(
                                |(at, tone)| {
                                    div()
                                        .size(px(7.))
                                        .rounded_full()
                                        .bg(tone)
                                        .when(at > 0, |dot| dot.ml(px(-2.)))
                                },
                            )))
                        })
                        .child(summary),
                );
            trigger = trigger.debug_selector({
                let name = format!("zx-dt-chip-value-{id}");
                move || name
            });
            let mut content = DropdownContent::new()
                .width(px(192.))
                .align(Align::Start)
                .multiple(true);
            for option in &options {
                let checked = values.contains(&option.value);
                let change = write.clone();
                let next: Vec<String> = if checked {
                    values
                        .iter()
                        .filter(|each| **each != option.value)
                        .cloned()
                        .collect()
                } else {
                    values.iter().cloned().chain([option.value.clone()]).collect()
                };
                let mut item = MenuItem::new(option.value.clone())
                    .label(option.label.clone())
                    .checked(checked)
                    .close_on_click(false)
                    .on_select(move |_, cx| {
                        change(
                            Some(DataTableFilterValue::Options {
                                values: next.clone(),
                                op,
                            }),
                            cx,
                        )
                    });
                if let Some(tone) = option.color {
                    let tone = dot_color(tone, cx);
                    item = item.leading(div().size(px(7.)).rounded_full().bg(tone));
                }
                content = content.child(item);
            }
            let menu_open =
                window.use_keyed_state(child_id(&key, "menu-open"), cx, |_, _| false);
            if requested {
                menu_open.update(cx, |open, _| *open = true);
            }
            let shown = *menu_open.read(cx);
            let on_open = menu_open.clone();
            body.push(
                DropdownMenu::new(child_id(&key, "values"))
                    .size(size)
                    .open(shown)
                    .on_open_change(move |open, _, cx| {
                        on_open.update(cx, |state, cx| {
                            *state = open;
                            cx.notify();
                        })
                    })
                    .child(DropdownTrigger::element(trigger))
                    .child(content)
                    .into_any_element(),
            );
        }
    }

    let remove = write.clone();
    let remove_label = format!("Remove the {label} filter");
    let remove_width = match size {
        ZxSize::Default => 28.0,
        ZxSize::Compact => 24.0,
    };
    let name_pad = match size {
        ZxSize::Default => 8.0,
        ZxSize::Compact => 6.0,
    };
    let remove_button = Tooltip::new(child_id(&key, "remove-tip"))
        .content("Remove filter")
        .child(
            chip_word(child_id(&key, "remove"), "".into(), muted, cx)
                .role(Role::Button)
                .aria_label(remove_label)
                .tab_index(0)
                .debug_selector({
                    let name = format!("zx-dt-chip-remove-{id}");
                    move || name
                })
                .w(px(remove_width))
                .px(px(0.))
                .gap(px(0.))
                .justify_center()
                .child(glyph(Glyph::Close).size(px(14.)))
                .on_click(move |_, _, cx| remove(None, cx)),
        );
    Some(
        div()
            .id(key)
            .role(Role::Group)
            .aria_label(format!("{label} filter"))
            .debug_selector({
                let name = format!("zx-dt-chip-{id}");
                move || name
            })
            .flex()
            .items_center()
            .max_w_full()
            .h(px(size.sizes().control))
            .p(px(2.))
            .border_1()
            .border_color(if focused {
                foreground.opacity(0.4)
            } else {
                border
            })
            .rounded(px(cx.zx().radii().control))
            .overflow_hidden()
            .zx_text(TextRole::Body, size)
            .text_color(foreground)
            .child(div().pl(px(name_pad)).whitespace_nowrap().child(label))
            .children(body)
            .child(div().flex_none().h_full().child(remove_button))
            .into_any_element(),
    )
}

fn state_rows<'a>(table: &Entity<DataTableState>, cx: &'a App) -> impl Iterator<Item = &'a RowData> {
    table.read(cx).raw_data().iter()
}

fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    (!text.is_empty())
        .then(|| text.replacen(',', ".", 1).parse::<f64>().ok())
        .flatten()
        .filter(|number| number.is_finite())
}

/* ── Columns 菜单 ── */

/// 拖动换序时带着的东西。
struct Dragged {
    label: SharedString,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = resolve_size(None, cx);
        let radius = cx.zx().radii().item;
        let foreground = color(cx.zx().colors().foreground);
        div()
            .zx_surface(3, 2, cx)
            .rounded(px(radius))
            .px(px(8.))
            .py(px(4.))
            .zx_text(TextRole::Body, size)
            .text_color(foreground)
            .child(self.label.clone())
    }
}

#[derive(Clone)]
struct DraggedColumn(String, SharedString);

/// 正在拖的视图标签。标签自己吃掉按下事件,gpui 的 `on_drag` 到不了外层,这里自己跟指针。
struct ViewDrag {
    id: String,
    label: SharedString,
    origin: Point<Pixels>,
    pointer: Pixels,
    /// 越过 4px 后装上 `Esc` 监听;没装就还只是一次按下。
    escape: Option<Subscription>,
}

/// 指针位移超过这么多才算拖动。
const VIEW_DRAG_THRESHOLD: f32 = 4.;

/// 落点:第一个中心在指针右侧的标签之前,否则末尾(`None`)。停在原位时没有落点。
fn view_drop(
    order: &[String],
    bounds: &HashMap<String, Bounds<Pixels>>,
    dragged: &str,
    pointer: Pixels,
) -> Option<Option<String>> {
    let from = order.iter().position(|id| id == dragged)?;
    let before = order
        .iter()
        .position(|id| bounds.get(id).is_some_and(|b| pointer < b.center().x));
    let to = before.unwrap_or(order.len());
    (to != from && to != from + 1).then(|| before.map(|at| order[at].clone()))
}

/// 列菜单:换行开关、显隐、拖动或 `Alt + ↑ / ↓` 换序。
#[derive(IntoElement)]
pub struct DataTableViewOptions {
    id: ElementId,
    state: Entity<DataTableState>,
    label: SharedString,
    size: Option<ZxSize>,
}

impl DataTableViewOptions {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: "Columns".into(),
            size: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for DataTableViewOptions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let open = window.use_keyed_state(child_id(&self.id, "open"), cx, |_, _| false);
        let state = self.state.read(cx);
        let data: Vec<Column> = state
            .columns()
            .iter()
            .filter(|column| column.is_data())
            .cloned()
            .collect();
        let wrappable: Vec<Column> = data.iter().filter(|c| c.lines.is_some()).cloned().collect();
        let wrapped = !wrappable.is_empty()
            && wrappable
                .iter()
                .all(|column| state.lines_of(column) == Some(Lines::Wrap));
        let visibility = state.visibility().clone();
        let muted = color(cx.zx().colors().muted_foreground);
        let accent = color(cx.zx().colors().accent);
        let mut content = DropdownContent::new()
            .width(px(224.))
            .align(Align::End)
            .multiple(true);
        if !wrappable.is_empty() {
            let table = self.state.clone();
            let columns = wrappable.clone();
            content = content
                .child(
                    MenuItem::new("__wrap")
                        .label("Wrap text")
                        .checked(wrapped)
                        .close_on_click(false)
                        .on_select(move |_, cx| {
                            table.update(cx, |table, cx| {
                                let mut lines = table.lines().clone();
                                for column in &columns {
                                    let next = match column.lines {
                                        _ if !wrapped => Lines::Wrap,
                                        Some(Lines::Wrap) | None => Lines::One,
                                        Some(other) => other,
                                    };
                                    lines.insert(column.id.clone(), next);
                                }
                                table.set_column_lines(lines, cx);
                            })
                        }),
                )
                .child(DropdownSeparator::new());
        }
        content = content.child(DropdownLabel::new(self.label.clone()));
        let order: Rc<Vec<String>> = Rc::new(data.iter().map(|c| c.id.clone()).collect());
        for column in data.iter().filter(|column| column.hideable) {
            let visible = visibility.get(&column.id) != Some(&false);
            let table = self.state.clone();
            let id = column.id.clone();
            let label: SharedString = column.label_text().into();
            let mut item = MenuItem::new(column.id.clone())
                .label(label.clone())
                .checked(visible)
                .close_on_click(false)
                .leading(
                    // 行首插槽吃掉按下事件(点它不算点菜单项),拖动要挂在手柄自己身上。
                    div()
                        .id(child_id(&self.id, format!("grip-{}", column.id)))
                        .debug_selector({
                            let id = column.id.clone();
                            move || format!("zx-dt-grip-{id}")
                        })
                        .text_color(muted)
                        .cursor(CursorStyle::OpenHand)
                        .on_drag(DraggedColumn(column.id.clone(), label.clone()), |drag, _, _, cx| {
                            cx.new(|_| Dragged {
                                label: drag.1.clone(),
                            })
                        })
                        .child(glyph(Glyph::Grip).size(px(14.))),
                )
                .on_select(move |_, cx| {
                    table.update(cx, |table, cx| {
                        let mut next = table.visibility().clone();
                        next.insert(id.clone(), !visible);
                        table.set_column_visibility(next, cx);
                    })
                });
            if let Some(icon) = column.icon {
                item = item.icon(icon);
            }
            let (table, order, id) = (self.state.clone(), order.clone(), column.id.clone());
            item.decorate = Some(Rc::new(move |row| {
                let drag = DraggedColumn(id.clone(), label.clone());
                let (drop_table, drop_id, drop_order) = (table.clone(), id.clone(), order.clone());
                let (key_table, key_id, key_order) = (table.clone(), id.clone(), order.clone());
                row.on_drag(drag, |drag, _, _, cx| {
                    cx.new(|_| Dragged {
                        label: drag.1.clone(),
                    })
                })
                .drag_over::<DraggedColumn>(move |style, _, _, _| {
                    style.border_t_2().border_color(accent)
                })
                .on_drop(move |drag: &DraggedColumn, _, cx| {
                    // 从上面拖下来落在目标之后,从下面拖上来落在目标之前。
                    let from = drop_order.iter().position(|each| *each == drag.0);
                    let to = drop_order.iter().position(|each| *each == drop_id);
                    let (Some(from), Some(to)) = (from, to) else {
                        return;
                    };
                    if from == to {
                        return;
                    }
                    let before = if from < to {
                        drop_order.get(to + 1).cloned()
                    } else {
                        Some(drop_id.clone())
                    };
                    drop_table.update(cx, |table, cx| {
                        table.move_column(&drag.0, before.as_deref(), cx)
                    });
                })
                .capture_key_down(move |event, _, cx| {
                    let key = &event.keystroke;
                    if !key.modifiers.alt || !matches!(key.key.as_str(), "up" | "down") {
                        return;
                    }
                    cx.stop_propagation();
                    let Some(at) = key_order.iter().position(|each| *each == key_id) else {
                        return;
                    };
                    let before = if key.key == "up" {
                        if at == 0 {
                            return;
                        }
                        key_order.get(at - 1).cloned()
                    } else {
                        if at + 1 >= key_order.len() {
                            return;
                        }
                        key_order.get(at + 2).cloned()
                    };
                    key_table.update(cx, |table, cx| {
                        table.move_column(&key_id, before.as_deref(), cx)
                    });
                })
            }));
            content = content.child(item);
        }
        let button = Button::new(child_id(&self.id, "button"))
            .variant(ButtonVariant::Ghost)
            .size(icon_button(size))
            .label(self.label.clone())
            .child(glyph(Glyph::Custom(SLIDERS)).size(px(size.sizes().icon)));
        div()
            .flex_none()
            .debug_selector(|| "zx-dt-view-options".into())
            .child(tipped_menu(
                self.id,
                self.label,
                &open,
                size,
                button,
                content,
                cx,
            ))
    }
}

/* ── 分页 ── */

/// 行数、每页行数与翻页。
#[derive(IntoElement)]
pub struct DataTablePagination {
    id: ElementId,
    state: Entity<DataTableState>,
    page_sizes: Vec<usize>,
    size: Option<ZxSize>,
}

impl DataTablePagination {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            page_sizes: vec![10, 20, 50],
            size: None,
        }
    }

    /// 空列表不显示「Rows per page」。
    pub fn page_sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.page_sizes = sizes.into_iter().collect();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for DataTablePagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let state = self.state.read(cx);
        let (page, pages, page_size) = (
            state.current_page(),
            state.page_count(),
            state.current_page_size(),
        );
        let count = model::row_count_text(
            state.selected_top().len(),
            state.page_nodes().len(),
            state.total(),
            pages,
        );
        let choices = model::page_size_choices(&self.page_sizes, page_size);
        let muted = color(cx.zx().colors().muted_foreground);
        let group = || {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .whitespace_nowrap()
        };
        let mut controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.))
            .gap_y(px(8.))
            .ml_auto();
        if !choices.is_empty() {
            let table = self.state.clone();
            let mut content = SelectContent::default();
            for choice in choices {
                content = content.child(SelectItem::new(choice.to_string(), choice.to_string()));
            }
            controls = controls.child(
                group().child("Rows per page").child(
                    Select::new(child_id(&self.id, "size"))
                        .value(page_size.to_string())
                        .size(size)
                        .on_value_change(move |next, _, cx| {
                            if let Ok(next) = next.parse() {
                                table.update(cx, |table, cx| table.set_page_size(next, cx));
                            }
                        })
                        .child(
                            SelectTrigger::new()
                                .variant(SelectVariant::Borderless)
                                .aria_label("Rows per page"),
                        )
                        .child(content),
                ),
            );
        }
        let nav = |name: &'static str, icon: Glyph, to: usize, disabled: bool| {
            let table = self.state.clone();
            Tooltip::new(child_id(&self.id, format!("{name}-tip")))
                .content(name)
                .child(
                    div()
                        .flex_none()
                        .debug_selector(move || format!("zx-dt-{name}"))
                        .child(
                            Button::new(child_id(&self.id, name))
                                .variant(ButtonVariant::Ghost)
                                .size(icon_button(size))
                                .label(name)
                                .child(glyph(icon).size(px(size.sizes().icon)))
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    table.update(cx, |table, cx| table.set_page_index(to, cx))
                                }),
                        ),
                )
        };
        controls = controls.child(
            group()
                .child(SharedString::from(format!("Page {} of {pages}", page + 1)))
                .child(nav(
                    "Previous page",
                    Glyph::ChevronLeft,
                    page.saturating_sub(1),
                    page == 0,
                ))
                .child(nav(
                    "Next page",
                    Glyph::ChevronRight,
                    page + 1,
                    page + 1 >= pages,
                )),
        );
        div()
            .w_full()
            .flex()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap_x(px(16.))
            .gap_y(px(8.))
            .text_color(muted)
            .zx_text(TextRole::Body, size)
            .font_features(tabular_nums())
            .child(div().pl(px(8.)).child(SharedString::from(count)))
            .child(controls)
    }
}

/* ── 选择栏 ── */

type Actions = Rc<dyn Fn(&DataTableState) -> Vec<CommandMenuItem>>;

/// 有行选中时浮在表格底部的栏。
#[derive(IntoElement)]
pub struct DataTableSelectionBar {
    id: ElementId,
    state: Entity<DataTableState>,
    actions: Option<Actions>,
    shortcut: Option<SharedString>,
    placeholder: Option<SharedString>,
    size: Option<ZxSize>,
}

impl DataTableSelectionBar {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            actions: None,
            shortcut: Some("mod+k".into()),
            placeholder: None,
            size: None,
        }
    }

    /// 对选中行的操作。`R` 是行类型。
    pub fn actions<R: Clone + 'static>(
        mut self,
        actions: impl Fn(Vec<R>) -> Vec<CommandMenuItem> + 'static,
    ) -> Self {
        self.actions = Some(Rc::new(move |state| actions(state.selected_rows::<R>())));
        self
    }

    /// 打开操作菜单的快捷键;`None` 不绑定。
    pub fn shortcut(mut self, shortcut: impl Into<Option<SharedString>>) -> Self {
        self.shortcut = shortcut.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

#[derive(Default)]
struct BarUi {
    /// 退场期间保留最后的数字。
    shown: usize,
    /// 每一位数字(从个位起)和它的滚动。
    digits: Vec<(char, Option<Tween>)>,
    menu: bool,
    by_pointer: bool,
}

impl RenderOnce for DataTableSelectionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.state, window, cx);
        let size = resolve_size(self.size, cx);
        let ui = window.use_keyed_state(child_id(&self.id, "ui"), cx, |_, _| BarUi::default());
        let state = self.state.read(cx);
        let count = state.selected_top().len();
        let anchor = state.bounds.get();
        let viewport = window.viewport_size();
        let in_view =
            anchor.bottom() > px(0.) && anchor.top() < viewport.height - px(64.);
        let items = self.actions.as_ref().map(|actions| actions(state));
        let has_items = items.is_some();

        if count > 0 && count != ui.read(cx).shown {
            ui.update(cx, |ui, cx| {
                let up = count > ui.shown;
                let first = ui.shown == 0;
                ui.shown = count;
                let next: Vec<char> = count.to_string().chars().rev().collect();
                let digits = next
                    .iter()
                    .enumerate()
                    .map(|(power, &digit)| {
                        let same = ui.digits.get(power).is_some_and(|d| d.0 == digit);
                        let roll = (!same && !first && !cx.reduce_motion()).then(|| {
                            let from = if up { 0.5 } else { -0.5 };
                            let mut tween = Tween::new(from, cx);
                            tween.set(0.0, Timing::COLOR, cx);
                            tween
                        });
                        (digit, roll)
                    })
                    .collect();
                ui.digits = digits;
            });
        }
        let shown = ui.read(cx).shown;
        let open = count > 0 && in_view;
        let sample = presence(
            child_id(&self.id, "presence"),
            open,
            Tier::Moderate,
            window,
            cx,
        );
        let mut root = div().absolute().size_0();
        if let Some(items) = items {
            let noun = if shown == 1 { "row" } else { "rows" };
            let menu_open = ui.read(cx).menu;
            let change = ui.clone();
            let table = self.state.clone();
            let placeholder = self
                .placeholder
                .clone()
                .unwrap_or_else(|| format!("Act on {shown} {noun}…").into());
            root = root.child(
                CommandMenuDialog::new(child_id(&self.id, "dialog"))
                    .open(menu_open)
                    .shortcut(self.shortcut.clone().filter(|_| count > 0))
                    .title("Selection actions")
                    .description(format!("Actions for the {shown} selected {noun}."))
                    .on_open_change(move |next, window, cx| {
                        let by_pointer = change.update(cx, |ui, cx| {
                            ui.menu = next;
                            cx.notify();
                            !next && std::mem::take(&mut ui.by_pointer)
                        });
                        // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮。
                        if by_pointer {
                            let row = table.read(cx).stop_focus.clone();
                            if let Some(row) = row {
                                window.defer(cx, move |window, cx| {
                                    window.defer(cx, move |window, cx| row.focus(window, cx));
                                });
                            }
                        }
                    })
                    .child(
                        CommandMenu::new(child_id(&self.id, "menu"))
                            .items(items)
                            .child(CommandMenuInput::new().placeholder(placeholder))
                            .child(CommandMenuList::new().empty("No action matches."))
                            .child(CommandMenuFooter::new()),
                    ),
            );
        }
        if !sample.mounted || shown == 0 {
            return root;
        }

        let left = anchor.left().max(px(0.));
        let right = anchor.right().min(viewport.width);
        let center = (left + right) / 2.0;
        let bottom = (anchor.bottom() - px(20.)).min(viewport.height - px(20.));
        let palette = cx.zx().colors();
        let foreground = color(palette.foreground);
        let radius = match cx.zx().radii().control {
            control if control >= 9999.0 => 9999.0,
            control if control <= 1.0 => 1.0,
            _ => 12.0,
        };
        let lh = TextRole::Body.metrics(size).line_height;
        let mut digits: Vec<AnyElement> = Vec::new();
        let mut moving = false;
        ui.update(cx, |ui, cx| {
            for (digit, roll) in ui.digits.iter_mut().rev() {
                let (offset, alpha) = match roll {
                    Some(tween) => {
                        let value = tween.step(cx);
                        moving |= !tween.is_resting();
                        (value * lh, 1.0 - (value.abs() * 2.0).min(1.0))
                    }
                    None => (0.0, 1.0),
                };
                digits.push(
                    translate(
                        div().opacity(alpha).child(digit.to_string()),
                        point(px(0.), px(offset)),
                    )
                    .into_any_element(),
                );
            }
        });
        if moving {
            window.request_animation_frame();
        }
        let clear = self.state.clone();
        let escape = self.state.clone();
        let escape_ui = ui.clone();
        let mut bar = div()
            .id(child_id(&self.id, "bar"))
            .role(Role::Toolbar)
            .aria_label("Selected rows")
            .debug_selector(|| "zx-dt-selection".into())
            .zx_surface(3, 3, cx)
            .flex()
            .items_center()
            .gap(px(4.))
            .p(px(4.))
            .pl(px(match size {
                ZxSize::Default => 20.0,
                ZxSize::Compact => 18.0,
            }))
            .rounded(px(radius))
            .occlude()
            .whitespace_nowrap()
            .zx_text(TextRole::Body, size)
            .text_color(foreground)
            .on_key_down(move |event, _, cx| {
                if event.keystroke.key == "escape" && !escape_ui.read(cx).menu {
                    cx.stop_propagation();
                    escape.update(cx, |table, cx| table.clear_selection(cx));
                }
            })
            .child(
                div()
                    .flex()
                    .mr(px(4.))
                    .font_features(tabular_nums())
                    .children(digits)
                    .child(" selected"),
            );
        if has_items {
            let opener = ui.clone();
            let mut button = Button::new(child_id(&self.id, "actions"))
                .variant(ButtonVariant::Ghost)
                .text("Actions")
                .on_click(move |event, _, cx| {
                    opener.update(cx, |ui, cx| {
                        ui.by_pointer = !event.is_keyboard();
                        ui.menu = true;
                        cx.notify();
                    })
                });
            if let Some(shortcut) = &self.shortcut {
                button = button.shortcut(crate::kbd::KbdKeys::Shortcut(shortcut.clone()));
            }
            bar = bar.child(button);
        }
        bar = bar.child(
            Tooltip::new(child_id(&self.id, "clear-tip"))
                .content("Clear selection")
                .shortcut(crate::kbd::KbdKeys::from("escape"))
                .child(
                    div()
                        .flex_none()
                        .debug_selector(|| "zx-dt-selection-clear".into())
                        .child(
                            Button::new(child_id(&self.id, "clear"))
                                .variant(ButtonVariant::Ghost)
                                .size(icon_button(size))
                                .label("Clear selection")
                                .child(glyph(Glyph::Close).size(px(size.sizes().icon)))
                                .on_click(move |_, _, cx| {
                                    clear.update(cx, |table, cx| table.clear_selection(cx))
                                }),
                        ),
                ),
        );
        root.child(
            deferred(
                anchored()
                    .anchor(Anchor::BottomCenter)
                    .position(point(center, bottom))
                    .child(sample.wrap(bar, Side::Bottom, Shift::Popup, cx)),
            )
            .with_priority(2),
        )
    }
}

/* ── 保存的视图 ── */

type DeleteHandler = Rc<dyn Fn(&DataTableView, Rc<dyn Fn(&mut App)>, &mut Window, &mut App)>;

/// 按下视图标签后跟指针:越过阈值开始拖,松手换序,`Esc` 放弃。
fn view_drag_listeners(
    ui: Entity<ViewsUi>,
    views: Entity<DataTableViewsState>,
    order: Rc<Vec<String>>,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moving = ui.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                let own = window.window_handle();
                moving.update(cx, |state, cx| {
                    // 在窗口外松开过:收不到松手事件,按放弃处理。
                    if event.pressed_button != Some(MouseButton::Left) {
                        state.drag = None;
                        cx.notify();
                        return;
                    }
                    let Some(drag) = state.drag.as_mut() else {
                        return;
                    };
                    drag.pointer = event.position.x;
                    let moved = event.position - drag.origin;
                    if drag.escape.is_none() {
                        if f32::from(moved.x).hypot(f32::from(moved.y)) < VIEW_DRAG_THRESHOLD {
                            return;
                        }
                        let weak = cx.weak_entity();
                        drag.escape = Some(cx.intercept_keystrokes(move |event, window, cx| {
                            if window.window_handle() != own || event.keystroke.key != "escape" {
                                return;
                            }
                            cx.stop_propagation();
                            weak.update(cx, |state: &mut ViewsUi, cx| {
                                state.drag = None;
                                cx.notify();
                            })
                            .ok();
                        }));
                    }
                    cx.notify();
                })
            });
            let (ui, views, order) = (ui.clone(), views.clone(), order.clone());
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if !phase.capture() || event.button != MouseButton::Left {
                    return;
                }
                let Some((id, before)) = ui.update(cx, |state, cx| {
                    let drag = state.drag.take()?;
                    cx.notify();
                    drag.escape.as_ref()?;
                    let before = view_drop(&order, &state.tabs, &drag.id, drag.pointer)?;
                    Some((drag.id, before))
                }) else {
                    return;
                };
                views.update(cx, |views, cx| views.move_view(&id, before.as_deref(), cx));
            });
        },
    )
    .absolute()
    .size_0()
}

/// 视图标签行:`All` 加保存的视图;点已打开的视图改名。
#[derive(IntoElement)]
pub struct DataTableViews {
    id: ElementId,
    views: Entity<DataTableViewsState>,
    first_label: SharedString,
    on_delete: Option<DeleteHandler>,
    size: Option<ZxSize>,
}

impl DataTableViews {
    pub fn new(id: impl Into<ElementId>, views: &Entity<DataTableViewsState>) -> Self {
        Self {
            id: id.into(),
            views: views.clone(),
            first_label: "All".into(),
            on_delete: None,
            size: None,
        }
    }

    pub fn first_label(mut self, label: impl Into<SharedString>) -> Self {
        self.first_label = label.into();
        self
    }

    /// 删掉一个视图后调用,第二个参数把它放回来。
    pub fn on_delete(
        mut self,
        handler: impl Fn(&DataTableView, Rc<dyn Fn(&mut App)>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_delete = Some(Rc::new(handler));
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

const ALL: &str = "__all";

#[derive(Default)]
struct ViewsUi {
    renaming: Option<(String, String)>,
    /// 改名框刚出现,要拿焦点并全选。
    grab: bool,
    drag: Option<ViewDrag>,
    /// 标签行与各个视图标签上一帧的位置。
    row: Bounds<Pixels>,
    tabs: HashMap<String, Bounds<Pixels>>,
}

impl RenderOnce for DataTableViews {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        observe(&self.views, window, cx);
        let size = resolve_size(self.size, cx);
        let table = self.views.read(cx).table.clone();
        observe(&table, window, cx);
        let ui = window.use_keyed_state(child_id(&self.id, "ui"), cx, |_, _| ViewsUi::default());
        // 刚存下的视图立即进入命名。
        if let Some(id) = self.views.read(cx).renaming.clone() {
            self.views.update(cx, |views, _| views.renaming = None);
            let name = self
                .views
                .read(cx)
                .list()
                .iter()
                .find(|view| view.id == id)
                .map(|view| view.name.clone());
            if let Some(name) = name {
                ui.update(cx, |ui, _| {
                    ui.renaming = Some((id, name));
                    ui.grab = true;
                });
            }
        }
        let views = self.views.read(cx);
        let list = views.list().to_vec();
        let current: SharedString = views
            .current()
            .map_or_else(|| ALL.into(), |view| view.id.clone().into());
        let gutter = table.read(cx).gutter();
        let saved = !list.is_empty();
        let renaming = ui.read(cx).renaming.clone();
        let palette = cx.zx().colors();
        let (muted, danger, accent) = (
            color(palette.muted_foreground),
            color(palette.destructive),
            color(palette.accent),
        );

        let commit: Rc<dyn Fn(&mut App)> = {
            let ui = ui.clone();
            let views = self.views.clone();
            Rc::new(move |cx| {
                let Some((id, draft)) = ui.update(cx, |ui, cx| {
                    cx.notify();
                    ui.renaming.take()
                }) else {
                    return;
                };
                let name = draft.trim();
                if !name.is_empty() {
                    views.update(cx, |views, cx| views.rename(&id, name, cx));
                }
            })
        };

        let order: Rc<Vec<String>> = Rc::new(list.iter().map(|view| view.id.clone()).collect());
        let mut tabs = TabsList::new()
            .aria_label("Saved views")
            .child(TabsItem::new(ALL).label(self.first_label.clone()));
        for view in &list {
            let id = view.id.clone();
            let active = renaming.as_ref().is_some_and(|(each, _)| *each == id);
            let label: SharedString = view.name.clone().into();
            let mut item = TabsItem::new(id.clone()).label(label.clone());
            if active {
                let draft: SharedString = renaming
                    .as_ref()
                    .map(|(_, draft)| draft.clone())
                    .unwrap_or_default()
                    .into();
                let typed = ui.clone();
                let blur = commit.clone();
                let field = inline_input(
                    child_id(&self.id, format!("rename-{id}")),
                    draft.clone(),
                    SharedString::default(),
                    "View name".into(),
                    Rc::new(move |next: &str, _: &mut Window, cx: &mut App| {
                        typed.update(cx, |ui, cx| {
                            if let Some((_, draft)) = &mut ui.renaming {
                                *draft = next.to_owned();
                                cx.notify();
                            }
                        })
                    }),
                    Some(Rc::new(move |_: &str, _: &mut Window, cx: &mut App| blur(cx))),
                    window,
                    cx,
                );
                if ui.read(cx).grab {
                    ui.update(cx, |ui, _| ui.grab = false);
                    let end = draft.len();
                    field.update(cx, |field, cx| {
                        field.focus(window, cx);
                        field.set_selected_range(0..end, cx);
                    });
                }
                let font = TextRole::Body.metrics(size).size;
                // 留出一个字宽的余量:刚打下的字宽框要下一帧才跟上,不留会把开头滚出框外。
                let width = text_width(&draft, font, Weight::Semibold, window).ceil() + font;
                let done = commit.clone();
                let cancel = ui.clone();
                let views = self.views.clone();
                let on_delete = self.on_delete.clone();
                let removed = view.clone();
                let delete_ui = ui.clone();
                item = item.editor(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .w(px(width.max(16.0)))
                                .debug_selector(|| "zx-dt-view-rename".into())
                                .capture_action(move |_: &Enter, _, cx| {
                                    cx.stop_propagation();
                                    done(cx);
                                })
                                .capture_action(move |_: &Escape, _, cx| {
                                    cx.stop_propagation();
                                    cancel.update(cx, |ui, cx| {
                                        ui.renaming = None;
                                        cx.notify();
                                    });
                                })
                                .child(field),
                        )
                        .child(
                            Tooltip::new(child_id(&self.id, "delete-tip"))
                                .content("Delete view")
                                .child(
                                    div()
                                        .id(child_id(&self.id, "delete"))
                                        .role(Role::Button)
                                        .aria_label("Delete view")
                                        .debug_selector(|| "zx-dt-view-delete".into())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(24.))
                                        .my(px(-4.))
                                        .text_color(muted)
                                        .cursor(CursorStyle::PointingHand)
                                        .hover(move |style| style.text_color(danger))
                                        // 按下时不让改名框失焦提交。
                                        .on_mouse_down(gpui_kit::MouseButton::Left, |_, window, cx| {
                                            cx.stop_propagation();
                                            window.prevent_default();
                                        })
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            delete_ui.update(cx, |ui, _| ui.renaming = None);
                                            let id = removed.id.clone();
                                            let restore = views
                                                .update(cx, |views, cx| views.remove(&id, cx));
                                            if let Some(on_delete) = &on_delete {
                                                on_delete(&removed, restore, window, cx);
                                            }
                                        })
                                        .child(glyph(Glyph::Close).size(px(14.))),
                                ),
                        ),
                );
            } else {
                let start = ui.clone();
                let (name, view_id) = (view.name.clone(), id.clone());
                item = item.on_press_selected(move |_, cx| {
                    start.update(cx, |ui, cx| {
                        ui.renaming = Some((view_id.clone(), name.clone()));
                        ui.grab = true;
                        cx.notify();
                    })
                });
            }
            let views = self.views.clone();
            let order = order.clone();
            let drag_id = id.clone();
            let press = ui.clone();
            let source = ui
                .read(cx)
                .drag
                .as_ref()
                .is_some_and(|drag| drag.escape.is_some() && drag.id == *id);
            item = item.decorate(move |frame| {
                let (key_views, key_id, key_order) = (views.clone(), drag_id.clone(), order.clone());
                let (seen, seen_id) = (press.clone(), drag_id.clone());
                frame
                    .max_w(px(if active { 4096. } else { 216. }))
                    .when(source, |frame| frame.opacity(0.4))
                    .child(
                        canvas(
                            move |bounds, _, cx| {
                                seen.update(cx, |ui, _| ui.tabs.insert(seen_id.clone(), bounds));
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    // 改名中按下是在输入框里选字,不拖。
                    .when(!active, |frame| {
                        frame.capture_any_mouse_down(move |event, _, cx| {
                            if event.button != MouseButton::Left {
                                return;
                            }
                            press.update(cx, |ui, cx| {
                                ui.drag = Some(ViewDrag {
                                    id: drag_id.clone(),
                                    label: label.clone(),
                                    origin: event.position,
                                    pointer: event.position.x,
                                    escape: None,
                                });
                                cx.notify();
                            })
                        })
                    })
                    .capture_key_down(move |event, _, cx| {
                        let key = &event.keystroke;
                        if !key.modifiers.alt || !matches!(key.key.as_str(), "left" | "right") {
                            return;
                        }
                        cx.stop_propagation();
                        let Some(at) = key_order.iter().position(|each| *each == key_id) else {
                            return;
                        };
                        let before = if key.key == "left" {
                            if at == 0 {
                                return;
                            }
                            key_order.get(at - 1).cloned()
                        } else {
                            if at + 1 >= key_order.len() {
                                return;
                            }
                            key_order.get(at + 2).cloned()
                        };
                        key_views.update(cx, |views, cx| {
                            views.move_view(&key_id, before.as_deref(), cx)
                        });
                    })
            });
            tabs = tabs.child(item);
        }

        // 拖动中的监听、副本、落点线。监听画在标签之后。
        let drag_layer = ui.read(cx).drag.as_ref().map(|drag| {
            let listeners = view_drag_listeners(ui.clone(), self.views.clone(), order.clone());
            let state = ui.read(cx);
            let visuals = drag.escape.is_some().then(|| {
                let palette = cx.zx().colors();
                let metrics = state.tabs.get(&drag.id).map(|&tab| {
                    let low = (state.row.left() - tab.left()).min(px(0.));
                    let high = (state.row.right() - tab.right()).max(px(0.));
                    let offset = (drag.pointer - drag.origin.x).max(low).min(high);
                    (tab, point(tab.left() + offset, tab.top()))
                });
                let ghost = metrics.map(|(tab, at)| {
                    let selected = drag.id == current.as_ref();
                    deferred(
                        anchored().position(at).child(
                            div()
                                .debug_selector(|| "zx-dt-view-ghost".into())
                                .w(tab.size.width)
                                .h(tab.size.height)
                                .opacity(0.8)
                                .rounded(px(cx.zx().radii().item))
                                .overflow_hidden()
                                .bg(color(palette.background))
                                .child(
                                    div()
                                        .size_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .whitespace_nowrap()
                                        .bg(color(palette.active))
                                        .zx_text(TextRole::Body, size)
                                        .when(selected, |text| text.zx_weight(Weight::Semibold))
                                        .text_color(if selected {
                                            color(palette.foreground)
                                        } else {
                                            muted
                                        })
                                        .child(drag.label.clone()),
                                ),
                        ),
                    )
                    .with_priority(3)
                });
                let line = view_drop(&order, &state.tabs, &drag.id, drag.pointer).and_then(|before| {
                    let edge = match &before {
                        Some(next) => state.tabs.get(next)?.left(),
                        None => state.tabs.get(order.last()?)?.right(),
                    };
                    Some(
                        div()
                            .debug_selector(|| "zx-dt-view-drop".into())
                            .absolute()
                            .top(px(4.))
                            .bottom(px(4.))
                            .left(edge - state.row.left() - px(1.))
                            .w(px(2.))
                            .bg(accent),
                    )
                });
                let viewport = window.viewport_size();
                // 盖住整个窗口:别的标签不亮,松手也不算点击。
                let mask = deferred(
                    anchored().position(point(px(0.), px(0.))).child(
                        div()
                            .w(viewport.width)
                            .h(viewport.height)
                            .occlude()
                            .cursor(CursorStyle::ClosedHand),
                    ),
                )
                .with_priority(2);
                (ghost, line, mask)
            });
            (listeners, visuals)
        });

        let open = self.views.clone();
        let measured = ui.clone();
        let mut row = div()
            .relative()
            .w_full()
            .min_w_0()
            .pl(px(gutter))
            .debug_selector(|| "zx-dt-views".into())
            .child(
                canvas(
                    move |bounds, _, cx| measured.update(cx, |ui, _| ui.row = bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                Tabs::new(child_id(&self.id, "tabs"))
                    .value(current)
                    .size(size)
                    .on_value_change(move |next, _, cx| {
                        let next = (next.as_ref() != ALL).then(|| next.to_string());
                        open.update(cx, |views, cx| views.open(next, cx));
                    })
                    .child(tabs),
            );
        if let Some((listeners, visuals)) = drag_layer {
            row = row.child(listeners);
            if let Some((ghost, line, mask)) = visuals {
                row = row.children(line).children(ghost).child(mask);
            }
        }
        // 没有视图时不占堆叠间距。
        collapse(child_id(&self.id, "collapse"), saved, row).detach_when_hidden()
    }
}
