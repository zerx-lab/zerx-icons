//! `DataTable`:表头与表身。行高亮、合并选中背景和分隔线沿用 Table 的做法。

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use nsh_core::element::{set_timeout, 
    KeyOptions, apple_keys, layout_rtl, on_key_with, os, request_animation_frame,
};
use nsh_core::keymap::{Modifiers, When};
use nsh_core::platform::Os;
use nsh_core::platform::InputModality;
use nsh_core::prelude::{View, *};
use nsh_core::{JsonValue, PointerEvents, TouchEvent, TouchPhase};

use super::cells;
use super::editors::{self, CellEditor};
use super::layout::{Flip, Layout, padding};
use super::model::*;
use super::reorder::{self, Drag, watch_rect};
use super::state::{DataTableColumn, TableState};
use super::table_state;
use crate::button::{ButtonSize, ButtonVariant, button};
use crate::checkbox::checkbox;
use crate::dropdown::{dropdown_content, dropdown_menu, dropdown_trigger};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph, glyph_with};
use crate::kbd::Keys;
use crate::menu::{Menu, menu_item};
use crate::primitives::{
    Group, Highlight, Item, Roving, Tier, fade, group, highlight, merge, roving, travel,
};
use crate::table::{cell_padding, head_fill, row_height, rule};
use crate::theme::{Size, color, palette, radii, radius, scope_size, sizes};
use crate::tokens::Palette;
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{TextRole, typed};

/// 单元格的垂直对齐。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DataTableCellAlign {
    #[default]
    Auto,
    Center,
    Top,
}

/// 空表身的文案;`action` 是按钮文字,按下发 `empty_action`。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableEmptyState {
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    #[prop(default)]
    pub description: SharedString,
    #[prop(default)]
    pub action: SharedString,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableCellEdit {
    pub row_id: SharedString,
    pub column_id: SharedString,
    pub value: JsonValue,
    pub row: JsonValue,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableRowActionCall {
    pub value: SharedString,
    pub row_id: SharedString,
    pub row: JsonValue,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableRowMove {
    pub row_ids: Vec<SharedString>,
    pub rows: Vec<JsonValue>,
    pub target_id: SharedString,
    pub target: JsonValue,
    /// `"before"` 或 `"after"`。
    pub place: SharedString,
}

/// The props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// Density of the table and its controls.
    pub size: Prop<Option<Size>>,
    /// What an empty body says.
    pub empty: Prop<Option<DataTableEmptyState>>,
    /// Rows open on click: `row_click` fires, and rows take the keyboard.
    #[prop(default)]
    pub row_click_enabled: Prop<bool>,
    /// Whether rows show the hover fill. Omitted: only when a row can be acted on.
    pub row_hover: Prop<Option<bool>>,
    /// Columns are resized by dragging their end edge.
    #[prop(default)]
    pub resize_columns: Prop<bool>,
    /// Data columns are moved by dragging their headers.
    #[prop(default)]
    pub reorder_columns: Prop<bool>,
    /// Vertical alignment of cells; `auto` aligns to the top when rows wrap.
    #[prop(default)]
    pub cell_align: Prop<DataTableCellAlign>,
    /// Fill the height of the parent and keep the header in view.
    #[prop(default)]
    pub fill: Prop<bool>,
    /// Show placeholder rows.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Number of placeholder rows; omitted: the page size.
    pub loading_rows: Prop<Option<u32>>,
    /// Accessible name of the table.
    pub aria_label: Prop<Option<SharedString>>,
}

/// The events of a [`DataTable`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// A row was opened.
    #[args(row)]
    RowClick(JsonValue),
    /// A cell was edited.
    #[args(edit)]
    CellEdit(DataTableCellEdit),
    /// Rows were dragged to another place.
    #[args(movement)]
    RowReorder(DataTableRowMove),
    /// An item of a row's action menu was chosen.
    #[args(call)]
    RowAction(DataTableRowActionCall),
    /// The button of the empty state was pressed.
    EmptyAction,
}

/// 表内各处共用的东西。
#[derive(Clone)]
pub(super) struct Grid {
    pub state: TableState,
    pub emit: Rc<dyn Fn(DataTableEvent)>,
    pub size: Memo<Size>,
    pub layout: Layout,
    pub widths: Memo<Rc<Vec<f32>>>,
    pub drag: Drag,
    pub flip: Flip,
    /// 浮起的文本框所在的(行, 列)。
    pub raised: Signal<Option<(SharedString, SharedString)>>,
    /// 开了调宽 / 移动列。
    resize: Prop<bool>,
    reorder: Prop<bool>,
    /// 固定列离起始端 / 结束端的距离。
    pins: Memo<Rc<Vec<Option<(bool, f32)>>>>,
    /// 起始端手柄列与选择列的宽:分隔线从它们之后开始。
    lead: Memo<f32>,
    /// 内容比可视区宽:固定列要自己画底色。
    overflowing: Memo<bool>,
    pub lines: Memo<Rc<Vec<ColumnLines>>>,
    rows: Group,
    highlight: Highlight,
    roving: Roving,
    /// 各行的焦点节点,按 id 找:行换位后登记序号会过期。
    row_nodes: Stored<std::collections::HashMap<SharedString, ElementRef>>,
    pub focusable: Memo<bool>,
    selectable: Memo<bool>,
    expandable: Memo<bool>,
    align_top: Memo<bool>,
    row_click: Prop<bool>,
    /// 当前行的键盘停靠点。
    stop: Signal<Option<SharedString>>,
    /// 刚用键盘移过的行,下一帧把焦点给它。
    moved: Signal<Option<SharedString>>,
    anchor: Stored<Option<SharedString>>,
    /// Shift 扩选上一次覆盖的行。
    range: Stored<Vec<SharedString>>,
}

impl Grid {
    fn ids(&self) -> Vec<SharedString> {
        self.state.rows.get_untracked().iter().map(|n| n.id.clone()).collect()
    }

    fn selected(&self, id: &SharedString) -> bool {
        self.state.selection.get_untracked().contains(id)
    }

    fn between(&self, a: &SharedString, b: &SharedString) -> Vec<SharedString> {
        let ids = self.ids();
        let find = |id| ids.iter().position(|each| each == id);
        match (find(a), find(b)) {
            (Some(a), Some(b)) => ids[a.min(b)..=a.max(b)].to_vec(),
            _ => vec![b.clone()],
        }
    }

    /// 切换一行;按住 Shift 时把锚点到本行都设成本行切换后的状态。
    pub fn toggle(&self, id: &SharedString, shift: bool) {
        let value = !self.selected(id);
        let anchor = self.anchor.get().filter(|a| shift && a != id);
        match anchor {
            Some(anchor) => self.state.select(&self.between(&anchor, id), value, None),
            None => self.state.select(std::slice::from_ref(id), value, None),
        }
        self.anchor.replace(Some(id.clone()));
        self.range.replace(Vec::new());
    }

    /// Shift + 方向键:锚点为一端扩大或缩小范围。
    fn extend(&self, from: &SharedString, to: &SharedString) {
        let anchor = self.anchor.get().unwrap_or_else(|| from.clone());
        let next = self.between(&anchor, to);
        let previous = self.range.replace(next.clone());
        let mut base = (*self.state.selection.get_untracked()).clone();
        for id in &previous {
            base.remove(id);
        }
        self.state.select(&next, true, Some(&base));
        self.anchor.replace(Some(anchor));
    }

    /// 焦点移到第 `index` 行。非当前 Tab 位的行不可聚焦,先把 Tab 位给它。
    pub fn focus_row(&self, index: usize) {
        let id = self.state.rows.with_untracked(|rows| rows.get(index).map(|n| n.id.clone()));
        if let Some(id) = id {
            let node = self.row_nodes.with(|nodes| nodes.get(&id).copied());
            self.stop.set(Some(id));
            if let Some(node) = node {
                node.focus();
            }
        }
    }

    fn open(&self, id: &SharedString) {
        if let Some(node) = self.state.node(id) {
            (self.emit)(DataTableEvent::RowClick((*node.row).clone()));
        }
    }

    /// 指针下的行;高亮是键盘移过去的就不算。
    fn pointed(&self) -> Option<usize> {
        self.highlight.active().filter(|_| !self.highlight.by_keyboard())
    }

    /// 焦点移到指针下的第 `index` 行,按键作用在它上面。
    fn press_hovered(&self, index: usize, key: &str, modifiers: Modifiers) {
        let node = self.state.rows.with_untracked(|rows| rows.get(index).cloned());
        if let Some(node) = node {
            self.focus_row(index);
            self.key(index, &node, key, modifiers);
        }
    }

    /// 行上的按键;处理了返回 `true`。
    fn key(&self, index: usize, node: &Node, key: &str, modifiers: Modifiers) -> bool {
        // 编辑器里的按键会冒泡上来,交给编辑器自己
        if self.state.editing.get_untracked() > 0 {
            return false;
        }
        let id = &node.id;
        if modifiers.alt && matches!(key, "ArrowUp" | "ArrowDown") {
            let down = key == "ArrowDown";
            if reorder::keyboard_row_move(self, id, down) {
                self.follow(id.clone());
                return true;
            }
            return false;
        }
        let count = self.state.rows.get_untracked().len();
        let move_to = |target: usize| {
            if modifiers.shift {
                let ids = self.ids();
                if let Some(to) = ids.get(target) {
                    self.extend(id, to);
                }
            } else {
                self.range.replace(Vec::new());
            }
            self.focus_row(target);
        };
        let selectable = self.selectable.get_untracked();
        let expandable = !node.children.is_empty();
        match key {
            "ArrowDown" if !modifiers.alt => move_to((index + 1).min(count.saturating_sub(1))),
            "ArrowUp" if !modifiers.alt => move_to(index.saturating_sub(1)),
            "Home" => move_to(0),
            "End" => move_to(count.saturating_sub(1)),
            "x" | "X" if selectable && !modifiers.cmd && !modifiers.ctrl => self.toggle(id, false),
            "Enter" if selectable => self.toggle(id, false),
            "Enter" if self.row_click.get_untracked() => self.open(id),
            " " | "Space" if self.row_click.get_untracked() => self.open(id),
            " " | "Space" if selectable => self.toggle(id, false),
            "Enter" | " " | "Space" if expandable => {
                let open = self.state.expanded.get_untracked().contains(id);
                self.expand(id, !open);
            }
            "ArrowRight" if expandable => {
                if self.state.expanded.get_untracked().contains(id) {
                    self.focus_row((index + 1).min(count.saturating_sub(1)));
                } else {
                    self.expand(id, true);
                }
            }
            "ArrowLeft" if expandable && self.state.expanded.get_untracked().contains(id) => {
                self.expand(id, false);
            }
            "ArrowLeft" if node.parent.is_some() => {
                let ids = self.ids();
                if let Some(at) = ids.iter().position(|each| Some(each) == node.parent.as_ref()) {
                    self.focus_row(at);
                }
            }
            "a" | "A" if selectable && (modifiers.cmd || modifiers.ctrl) => self.state.select_all(),
            "Escape" if !self.state.selection.get_untracked().is_empty() => {
                self.state.clear_selection();
            }
            _ => return false,
        }
        true
    }

    /// 开合子行:下面的行滑过去,新出现的行淡入。
    fn expand(&self, id: &SharedString, open: bool) {
        self.flip.arm();
        if open && let Some(node) = self.state.node(id) {
            let expanded = self.state.expanded.get_untracked();
            let mut below: Vec<&Node> = node.children.iter().collect();
            while let Some(child) = below.pop() {
                self.flip.reveal_row(&child.id);
                if expanded.contains(&child.id) {
                    below.extend(child.children.iter());
                }
            }
        }
        self.state.set_expanded(id, open);
    }

    /// 移动后焦点跟着这一行走。
    fn follow(&self, id: SharedString) {
        self.stop.set(Some(id.clone()));
        self.moved.set(Some(id));
    }

    /// 单元格外框:宽度、固定、换位动画;`pad` 时带内边距。`row` 为 `None` 时是表头。
    /// `lifted` 为真时不裁剪并抬高(浮起的文本框)。
    fn frame(
        &self,
        at: usize,
        id: &SharedString,
        row: Option<Memo<usize>>,
        selected: Option<Memo<bool>>,
        lifted: Option<Memo<bool>>,
    ) -> View {
        let (widths, pins, overflowing, size) =
            (self.widths, self.pins, self.overflowing, self.size);
        let width = computed(move || widths.get().get(at).copied());
        let pin = computed(move || pins.get().get(at).copied().flatten());
        let columns = self.state.visible;
        let pad = computed(move || padding(&columns.get(), at, size.get()));
        let align_top = self.align_top;
        let lit = self.highlight.clone();
        let covered = computed(move || overflowing.get() && pin.get().is_some());
        let mut cell = view()
            .flex_shrink_0()
            .flex_col()
            .min_w(px(0.0))
            .bind_translate_x(&self.flip.column_x(id))
            .bind_opacity(&self.flip.column_shown(id))
            .min_h(move || -> Length { px(row_height(size.get())).into() })
            .when_some_width(width);
        if row.is_some() {
            cell = cell
                .pl(move || -> Length { px(pad.get().0).into() })
                .pr(move || -> Length { px(pad.get().1).into() })
                .py(move || -> Length { px(cell_padding(size.get()).0).into() });
        }
        cell = cell
            .style_when(
                move || !lifted.is_some_and(|lifted| lifted.get()),
                |s| s.overflow_hidden(),
            )
            .style_when(move || !align_top.get(), |s| s.justify_center())
            .style_when(move || pin.get().is_some(), |s| s.sticky().z_index(2))
            .style_when(
                move || lifted.is_some_and(|lifted| lifted.get()),
                |s| s.z_index(16),
            )
            .left(move || -> Length {
                match pin.get() {
                    Some((false, offset)) => px(offset).into(),
                    _ => auto(),
                }
            })
            .right(move || -> Length {
                match pin.get() {
                    Some((true, offset)) => px(offset).into(),
                    _ => auto(),
                }
            })
            .bg(move || -> AdaptiveColor {
                rgba(if covered.get() { palette().background } else { 0 }).into()
            });
        // 固定格盖住了行的高亮层,自己补一层同色
        cell.child(when(
            move || covered.get(),
            move || {
                let lit = lit.clone();
                view().absolute().inset(px(0.0)).bg(move || -> AdaptiveColor {
                    let p = palette();
                    rgba(if row.is_some_and(|row| lit.active() == Some(row.get())) {
                        p.hover
                    } else if selected.is_some_and(|s| s.get()) {
                        p.active
                    } else {
                        0
                    })
                    .into()
                })
            },
        ))
    }

    /// 量内容宽度的盒子。
    fn measured(&self, column: &Column, at: usize, head: bool) -> View {
        let layout = self.layout;
        let id = layout.claim();
        let name = column.id.clone();
        cleanup({
            let name = name.clone();
            move || layout.remove(&name, id)
        });
        let (size, columns) = (self.size, self.state.visible);
        view()
            .flex_row()
            .items_center()
            .max_w_full()
            .on_layout(move |bounds: &Bounds<Points>| {
                let (start, end) = padding(&columns.get_untracked(), at, size.get_untracked());
                layout.report(&name, id, (bounds.size.width.0 + start + end).ceil(), head);
            })
    }
}

/// 量好之前不设宽度,由内容撑开。
trait CellWidth {
    fn when_some_width(self, width: Memo<Option<f32>>) -> Self;
}

impl CellWidth for View {
    fn when_some_width(self, width: Memo<Option<f32>>) -> Self {
        self.w(move || -> Length { width.get().map_or_else(auto, |w| px(w).into()) })
    }
}

fn justify(cell: View, align: ColumnAlign) -> View {
    match align {
        ColumnAlign::Start => cell.items_start(),
        ColumnAlign::Center => cell.items_center().text_center(),
        ColumnAlign::End => cell.items_end().text_right(),
    }
}

/// The header and body of a table. Stack it with the other DataTable parts.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let state = table_state();
    let own = scope_size(move || props.size.get());
    let size = computed(own);
    let layout = Layout::new();
    let visible = state.visible;
    let lines = {
        let state = state.clone();
        computed(move || {
            Rc::new(
                visible
                    .get()
                    .iter()
                    .map(|column| state.lines_of(column))
                    .collect::<Vec<_>>(),
            )
        })
    };
    let pinning = state.pinning;
    let widths = {
        let sizing = state.sizing.clone();
        let resize = props.resize_columns;
        let columns = state.columns;
        computed(move || {
            let specs = columns.get();
            Rc::new(layout.widths(
                &visible.get(),
                &lines.get(),
                resize.get(),
                &sizing.get(),
                &pinning.get(),
                |column| {
                    column.kind == ColumnType::Date
                        && specs.iter().any(|c| c.editable && c.id == column.id)
                },
            ))
        })
    };
    let flip = Flip::new();
    let pins = computed(move || {
        let (columns, widths, pinning) = (visible.get(), widths.get(), pinning.get());
        let width = |at: usize| widths.get(at).copied().unwrap_or(0.0);
        let mut pins = vec![None; columns.len()];
        let mut start = 0.0;
        for (at, column) in columns.iter().enumerate() {
            if pinning.left.contains(&column.id) {
                pins[at] = Some((false, start));
                start += width(at);
            }
        }
        let mut end = 0.0;
        for (at, column) in columns.iter().enumerate().rev() {
            if pinning.right.contains(&column.id) {
                pins[at] = Some((true, end));
                end += width(at);
            }
        }
        Rc::new(if widths.is_empty() { vec![None; columns.len()] } else { pins })
    });
    let total = computed(move || widths.get().iter().sum::<f32>());
    let lead = computed(move || {
        visible
            .get()
            .iter()
            .take_while(|c| matches!(c.helper, ColumnHelper::Handle | ColumnHelper::Select))
            .zip(widths.get().iter())
            .map(|(_, width)| width)
            .sum::<f32>()
    });
    let overflowing = computed(move || total.get() > layout.available.get() + 0.5);

    // 数据条数、每页行数、尺寸、列或可编辑性变了才重量
    {
        let state = state.clone();
        let key = computed(move || {
            let specs = state.columns.get();
            let columns: Vec<(SharedString, bool)> = visible
                .get()
                .iter()
                .map(|c| {
                    let editable = specs.iter().any(|spec| spec.editable && spec.id == c.id);
                    (c.id.clone(), editable)
                })
                .collect();
            (
                state.data.with(|data| data.len()),
                state.page_size.get(),
                size.get() == Size::Compact,
                columns,
                lines.get(),
                state.rows.with(|rows| rows.iter().any(|n| n.depth > 0)),
            )
        });
        let loading = props.loading;
        effect(move || {
            key.get();
            loading.get();
            untracked(|| layout.remeasure());
        });
    }
    // 换列序、显隐和固定时滑到新位置,新列淡入
    {
        let flip = flip.clone();
        let seen: Stored<Vec<SharedString>> = stored(Vec::new());
        effect(move || {
            let ids: Vec<SharedString> = visible.get().iter().map(|c| c.id.clone()).collect();
            let before = seen.with(|seen| std::mem::replace(seen, ids.clone()));
            if before.is_empty() || before == ids {
                return;
            }
            flip.arm();
            for id in ids.iter().filter(|id| !before.contains(id)) {
                flip.reveal_column(id);
            }
        });
    }

    let rows = group();
    let lit = highlight(rows.clone()).over_selected();
    let keys = roving(rows.clone());
    keys.light(lit.clone());
    let selectable =
        computed(move || visible.get().iter().any(|c| c.helper == ColumnHelper::Select));
    let has_tree = state.sub_key;
    let row_click = props.row_click_enabled;
    let focusable = computed(move || {
        selectable.get()
            || row_click.get()
            || !has_tree.get().is_empty()
            || visible.get().iter().any(|c| c.helper == ColumnHelper::Handle)
    });
    let expandable = computed(move || !has_tree.get().is_empty());
    let cell_align = props.cell_align;
    let align_top = computed(move || match cell_align.get() {
        DataTableCellAlign::Top => true,
        DataTableCellAlign::Center => false,
        DataTableCellAlign::Auto => lines
            .get()
            .iter()
            .any(|l| matches!(l, ColumnLines::Two | ColumnLines::Wrap)),
    });
    let emit: Rc<dyn Fn(DataTableEvent)> = Rc::new(move |event| cx.emit(event));
    let grid = Grid {
        state: state.clone(),
        emit,
        size,
        layout,
        widths,
        drag: Drag::new(state.table_ref),
        flip,
        raised: signal(None),
        resize: props.resize_columns,
        reorder: props.reorder_columns,
        pins,
        lead,
        overflowing,
        lines,
        rows: rows.clone(),
        highlight: lit.clone(),
        roving: keys.clone(),
        row_nodes: stored(Default::default()),
        focusable,
        selectable,
        expandable,
        align_top,
        row_click,
        stop: signal(None),
        moved: signal(None),
        anchor: stored(None),
        range: stored(Vec::new()),
    };

    // 按键回调里排的帧回调不会执行,放到表格自己的作用域里排
    {
        let grid = grid.clone();
        effect(move || {
            if let Some(id) = grid.moved.get() {
                let grid = grid.clone();
                request_animation_frame(move |_| {
                    let index = grid
                        .state
                        .rows
                        .with_untracked(|rows| rows.iter().position(|n| n.id == id));
                    if let Some(index) = index {
                        grid.focus_row(index);
                    }
                });
            }
        });
    }
    // 撤销与重做
    {
        let history = grid.clone();
        on_key("mod+z", move |_| {
            history.flip.arm();
            history.state.undo();
        });
        for stroke in ["mod+shift+z", "ctrl+y"] {
            let history = grid.clone();
            on_key(stroke, move |_| {
                history.flip.arm();
                history.state.redo();
            });
        }
    }
    // 部件把焦点送进表里
    {
        let grid = grid.clone();
        state.row_focus.with(|slot| {
            *slot = Some(Rc::new(move |first: bool| {
                let index = if first {
                    0
                } else {
                    let stop = grid.stop.get_untracked();
                    grid.state
                        .rows
                        .with_untracked(|rows| {
                            rows.iter().position(|n| Some(&n.id) == stop.as_ref())
                        })
                        .unwrap_or(0)
                };
                grid.focus_row(index);
            }));
        });
    }

    let head = head_row(&grid);
    let label = props.aria_label;
    let body = body(&grid, props);
    let content = view()
        .flex_col()
        .w(move || -> Length {
            let (total, available) = (total.get(), layout.available.get());
            if total <= 0.0 {
                auto()
            } else {
                px(total.max(available)).into()
            }
        })
        .child(head)
        .child(body);
    let (scroller, scroll_x) = (grid.drag.scroller, grid.drag.scroll_x);
    let row_drag = grid.drag.row;
    let dragging_rows = computed(move || row_drag.with(Option::is_some));
    let escape = {
        let grid = grid.clone();
        when(
            move || dragging_rows.get(),
            move || {
                let grid = grid.clone();
                on_key_with(
                    "escape",
                    KeyOptions {
                        when: When::Always,
                        ..KeyOptions::default()
                    },
                    move |_| reorder::cancel_row(&grid),
                );
                view()
            },
        )
    };
    let hover_keys = hover_keys(&grid, &state.table_ref, &state.root_ref);
    let table_layout = state.table_layout;
    typed(view(), TextRole::Body, Weight::NORMAL)
        .element_ref(&state.table_ref)
        .relative()
        .w_full()
        .min_w(px(0.0))
        .role(AccessibilityRole::Table)
        .label(move || label.get().unwrap_or_default())
        .on_layout(move |bounds: &Bounds<Points>| {
            layout.available.set(bounds.size.width.0);
            table_layout.update(|layouts| *layouts = layouts.wrapping_add(1));
        })
        .child(
            scroll()
                .horizontal()
                .element_ref(&scroller)
                .on_scroll(move |event: &ScrollEvent| scroll_x.set(event.offset.x.0))
                .w_full()
                .child(content),
        )
        .child(frozen_edges(&grid, total))
        .child(reorder::drag_layer(&grid))
        .child(reorder::sort_dialog(&grid))
        .child(escape)
        .child(hover_keys)
}

/* ── 固定列边线与渐隐 ── */

/// 渐隐带的宽。
const FADE: f32 = 48.0;

/// 一侧还有内容时,固定区内缘起渐隐;有内容滚到固定区下面时画 1px 边线。
fn frozen_edges(grid: &Grid, total: Memo<f32>) -> impl IntoElement + use<> {
    let (widths, columns, pinning) = (grid.widths, grid.state.visible, grid.state.pinning);
    let available = grid.layout.available;
    let scroll_x = grid.drag.scroll_x;
    let pinned = move |end: bool| {
        computed(move || {
            let pinning = pinning.get();
            let side = if end { &pinning.right } else { &pinning.left };
            let widths = widths.get();
            columns
                .get()
                .iter()
                .enumerate()
                .filter(|(_, c)| side.contains(&c.id))
                .filter_map(|(at, _)| widths.get(at).copied())
                .sum::<f32>()
        })
    };
    let sides = [false, true].map(|end| {
        let inset = pinned(end);
        // 这一侧还能滚多远
        let hidden = computed(move || {
            let offset = scroll_x.get();
            if end {
                total.get() - available.get() - offset
            } else {
                offset
            }
        });
        (end, inset, hidden)
    });
    let layers: Vec<AnyElement> = sides
        .into_iter()
        .map(|(end, inset, hidden)| {
            // 起始侧在右边时(RTL)左右互换
            let right = end != layout_rtl();
            let place = move |view: View, offset: fn(f32) -> f32| {
                let at = move || -> Length { px(offset(inset.get())).into() };
                if right { view.right(at) } else { view.left(at) }
            };
            let shown = animated_value(0.0);
            effect(move || {
                fade(&shown, if hidden.get() > 0.5 { 1.0 } else { 0.0 }, Tier::Fast);
            });
            let strip = {
                let grid = grid.clone();
                fade_strips(&grid, right)
            };
            let fade_layer = place(view(), |inset| inset)
                .test_id(if end { "zx-dt-fade-end" } else { "zx-dt-fade-start" })
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(FADE))
                .bind_opacity(&shown)
                .child(gradient(right, || palette().background))
                .child(strip);
            let line = place(view(), |inset| inset - 1.0)
                .test_id(if end { "zx-dt-edge-end" } else { "zx-dt-edge-start" })
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(1.0))
                .opacity(move || {
                    if inset.get() > 0.0 {
                        (hidden.get() / 2.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })
                .bg(move || -> AdaptiveColor { rgba(faded(palette().foreground, 0.08)).into() });
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .child(fade_layer)
                .child(line)
                .into_element()
        })
        .collect();
    view()
        .absolute()
        .inset(px(0.0))
        .z_index(3)
        .pointer_events(PointerEvents::None)
        .child(layers)
}

/// 从固定区一侧向内淡出的一条。
fn gradient(right: bool, tone: impl Fn() -> u32 + Copy + 'static) -> View {
    let edge = move || -> AdaptiveColor { rgba(tone()).into() };
    let clear = move || -> AdaptiveColor { rgba(faded(tone(), 0.0)).into() };
    let base = view().absolute().inset(px(0.0));
    let base = if right {
        base.bg_linear_to_l()
    } else {
        base.bg_linear_to_r()
    };
    base.gradient_from(edge).gradient_to(clear)
}

/// 渐隐不能把选中和悬停底色一起淡掉:按行补回同样走向的一条。
fn fade_strips(grid: &Grid, right: bool) -> impl IntoElement + use<> {
    let grid = grid.clone();
    dynamic(move || {
        let selection = grid.state.selection.get();
        let active = grid.highlight.active();
        let bounds = grid.drag.box_.get();
        grid.state
            .rows
            .get()
            .iter()
            .enumerate()
            .filter_map(|(at, node)| {
                let selected = selection.contains(&node.id);
                let lit = active == Some(at);
                if !selected && !lit {
                    return None;
                }
                let rect = grid.drag.body.with(|body| body.get(&node.id).copied())?;
                let strip = view()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(px(rect.y - bounds.y))
                    .h(px(rect.h));
                Some(
                    strip
                        .child(selected.then(|| gradient(right, || palette().active)))
                        .child(lit.then(|| gradient(right, || palette().hover)))
                        .into_element(),
                )
            })
            .collect::<Vec<_>>()
    })
}

/* ── 表头 ── */

fn head_row(grid: &Grid) -> impl IntoElement + use<> {
    let dragging = grid.drag.column;
    let heads = group();
    let lit = highlight(heads.clone());
    let pressed = signal(None::<usize>);
    let open = signal(None::<usize>);
    let hovered = signal(false);
    let grid = grid.clone();
    let columns = grid.state.visible;
    let lead = grid.lead;
    let cells = {
        let (heads, lit) = (heads.clone(), lit.clone());
        dynamic(move || {
            columns
                .get()
                .iter()
                .enumerate()
                .map(|(at, column)| {
                    untracked(|| {
                        head_cell(
                            &grid,
                            HeadContext {
                                group: heads.clone(),
                                highlight: lit.clone(),
                                pressed,
                                open,
                                hovered,
                            },
                            at,
                            column.clone(),
                        )
                    })
                })
                .collect::<Vec<_>>()
        })
    };
    let shown = lit.clone();
    view()
        .w_full()
        .role(AccessibilityRole::RowGroup)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            lit.attach(view(), |_| {})
                .focusable(false)
                .relative()
                .w_full()
                .child(
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .pointer_events(PointerEvents::None)
                        .opacity(move || {
                            if dragging.with(Option::is_some) {
                                0.0_f32
                            } else {
                                1.0
                            }
                        })
                        .child(head_fill(shown, move || pressed.get(), move || open.get())),
                )
                .child(
                    view()
                        .flex_row()
                        .items_stretch()
                        .w_full()
                        .role(AccessibilityRole::Row)
                        .child(cells),
                ),
        )
        .child(row_rule(lead, || false))
}

#[derive(Clone)]
struct HeadContext {
    group: Group,
    highlight: Highlight,
    pressed: Signal<Option<usize>>,
    open: Signal<Option<usize>>,
    hovered: Signal<bool>,
}

/// 表头格外壳上的调宽手柄:本列末缘一半,前一列末缘的另一半。
fn resizers(grid: &Grid, at: usize, column: &Column) -> Vec<AnyElement> {
    let mut grips = Vec::new();
    if !grid.resize.get_untracked() {
        return grips;
    }
    let columns = grid.state.visible.get_untracked();
    if let Some(before) = at.checked_sub(1).and_then(|at| columns.get(at))
        && before.resizable
    {
        grips.push(
            reorder::resizer(grid, before.id.clone(), before.display_label(), false, false)
                .into_element(),
        );
    }
    if column.resizable {
        let edge = at + 1 == columns.len();
        grips.push(
            reorder::resizer(grid, column.id.clone(), column.display_label(), true, edge)
                .into_element(),
        );
    }
    grips
}

/// 有子行时首个数据列的量宽探针:折叠着的子行文字也要算进列宽。
fn tree_probe(grid: &Grid, at: usize, column: &Column) -> impl IntoElement + use<> {
    let grid = grid.clone();
    let column = column.clone();
    when(
        {
            let measuring = grid.layout.measuring;
            move || measuring.get()
        },
        move || {
            let mut nodes: Vec<Node> = grid.state.nodes.get_untracked().to_vec();
            let mut texts = Vec::new();
            let mut words = std::collections::BTreeSet::new();
            while let Some(node) = nodes.pop() {
                let value = value_text(value_of(&node.row, &column.id));
                words.extend(value.split_whitespace().map(str::to_owned));
                texts.push(value);
                nodes.extend(node.children.iter().cloned());
            }
            let layout = grid.layout;
            let (size, columns) = (grid.size, grid.state.visible);
            // 左右内边距,加 chevron 槽 24 和间距 4
            let chrome = move || {
                let (start, end) = padding(&columns.get_untracked(), at, size.get_untracked());
                start + end + 28.0
            };
            let probe = |value: String, report: Box<dyn Fn(f32)>| {
                view()
                    .self_start()
                    .on_layout(move |bounds: &Bounds<Points>| {
                        report((bounds.size.width.0 + chrome()).ceil())
                    })
                    .child(text(value).whitespace_nowrap())
                    .into_element()
            };
            let mut probes: Vec<AnyElement> = Vec::new();
            for value in texts {
                let (id, claimed) = (column.id.clone(), layout.claim());
                probes.push(probe(
                    value,
                    Box::new(move |width| layout.report(&id, claimed, width, false)),
                ));
            }
            for word in words {
                let id = column.id.clone();
                probes.push(probe(
                    word,
                    Box::new(move |width| layout.report_floor(&id, width)),
                ));
            }
            typed(view(), TextRole::Body, Weight::NORMAL)
                .absolute()
                .flex_col()
                .opacity(0.0)
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .child(probes)
        },
    )
}

fn head_cell(grid: &Grid, head: HeadContext, at: usize, column: Column) -> AnyElement {
    let state = grid.state.clone();
    let spec = state.column(&column.id).unwrap_or_default();
    let cell = grid.frame(at, &column.id, None, None, None);
    let cell = typed(cell, TextRole::Body, Weight::SEMIBOLD);
    let node = element_ref();
    {
        let (flip, id) = (grid.flip.clone(), column.id.clone());
        watch_rect(node, grid.drag.heads, column.id.clone(), move |origin| {
            flip.column_moved(&id, origin.x.0)
        });
    }
    let cell = cell.element_ref(&node);
    let (columns, size) = (state.visible, grid.size);
    let padded = move || {
        view()
            .flex_auto()
            .w_full()
            .pl(move || -> Length { px(padding(&columns.get(), at, size.get()).0).into() })
            .pr(move || -> Length { px(padding(&columns.get(), at, size.get()).1).into() })
            .py(move || -> Length { px(cell_padding(size.get()).0).into() })
            .justify_center()
            .role(AccessibilityRole::ColumnHeader)
    };

    if column.is_helper() {
        let inner = padded();
        let inner = if column.helper == ColumnHelper::Select {
            justify(inner, ColumnAlign::Start).child(select_all(grid, head.hovered))
        } else {
            inner
        };
        return cell
            .child(inner)
            .child(resizers(grid, at, &column))
            .into_element();
    }

    let id = column.id.clone();
    let direction = {
        let (sorting, id) = (state.sorting.clone(), id.clone());
        computed(move || sorting.get().iter().find(|r| r.id == id).map(|r| r.desc))
    };
    let filterable = column.filterable;
    let movable = grid.reorder.get_untracked()
        && !state.pinning.get_untracked().right.contains(&column.id);
    let pinnable = column.pinnable && state.pinning_enabled.get_untracked();
    let sortable = column.sortable;
    let lit = {
        let (open, direction) = (head.open, direction);
        computed(move || open.get() == Some(at) || direction.get().is_some())
    };
    let tint = move || -> AdaptiveColor {
        let p = palette();
        rgba(if lit.get() {
            p.foreground
        } else {
            p.muted_foreground
        })
        .into()
    };
    let label = column.display_label();
    let title: SharedString = if column.header.is_empty() {
        label.clone()
    } else {
        column.header.clone()
    };
    let dragged = {
        let (drag, id) = (grid.drag.column, id.clone());
        move || drag.with(|drag| drag.as_ref().is_some_and(|drag| drag.id == id))
    };
    let mut content = grid
        .measured(&column, at, true)
        .gap(px(4.0))
        .opacity(move || if dragged() { reorder::SOURCE_OPACITY } else { 1.0 })
        .text_color(tint);
    if let Some(icon) = spec.icon {
        content = content.child(glyph_with(icon, Some(14.0), None).flex_shrink_0());
    }
    // 截断时字形比盒子窄,继承来的右对齐会把它推离起点;浏览器里溢出的行总是从起点排
    content = content.child(text(title).truncate().text_left().flex_shrink(1.0).min_w(px(0.0)));
    if sortable {
        content = content.child(sort_arrow(direction));
    }
    let inner = justify(padded(), spec.align);
    let probe = (grid.expandable.get_untracked()
        && state
            .visible
            .get_untracked()
            .iter()
            .position(|c| !c.is_helper())
            == Some(at))
    .then(|| tree_probe(grid, at, &column));

    let hoverable = sortable || filterable || movable || pinnable;
    if !hoverable {
        return cell
            .child(inner.child(content))
            .child(probe)
            .child(resizers(grid, at, &column))
            .into_element();
    }

    let menu = Menu::new(Prop::from(None), false, Prop::from(false), move |next| {
        if next {
            head.open.set(Some(at));
        } else if head.open.get_untracked() == Some(at) {
            head.open.set(None);
        }
    });
    let item: Item = head.group.item(at, || false, || false);
    let anchor = item.node();
    menu.set_anchor(anchor);
    let (down, up) = menu.trigger_press(|| false);
    let skip = stored(false);
    let pressed = head.pressed;
    let lit_head = head.highlight.clone();
    let focus_lit = head.highlight.clone();
    let blur_lit = head.highlight.clone();
    let cycle = {
        let (state, id) = (state.clone(), id.clone());
        move || state.set_sorting(cycle_sort(&state.sorting.peek(), &id))
    };
    let shift_press = cycle.clone();
    let shift_key = cycle;
    let keys = {
        let grid = grid.clone();
        let id = id.clone();
        move |event: &KeyEvent| match &*event.key {
            "Enter" if event.modifiers.shift && sortable => {
                skip.replace(true);
                shift_key();
            }
            "ArrowDown" => grid.focus_row(0),
            "ArrowLeft" | "ArrowRight" if event.modifiers.alt && movable => {
                let right = (&*event.key == "ArrowRight") != layout_rtl();
                reorder::move_column_by(&grid, &id, right);
            }
            _ => {}
        }
    };
    let mut trigger = item
        .attach(inner)
        .focusable(true)
        .label(label.clone())
        .cursor_pointer()
        .child(content)
        .on_press_down(move |event: &PressEvent| {
            pressed.set(Some(at));
            if event.modifiers.shift && sortable {
                skip.replace(true);
                shift_press();
            } else if !movable {
                // 能拖的表头松手才开菜单,拖动时不弹
                down();
            }
        })
        .on_press_up(move |_: &PressEvent| pressed.set(None))
        .on_press(move |_: &PressEvent| {
            if !skip.replace(false) {
                up();
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if lit_head.active().is_none() {
                pressed.set(None);
            }
        })
        .on_focus(move || {
            if input_modality() == Some(InputModality::Keyboard) {
                focus_lit.set(Some(at));
            }
        })
        .on_blur(move || {
            if blur_lit.active() == Some(at) {
                blur_lit.set(None);
            }
        })
        .on_key_down(keys);
    if movable {
        let (grid, id) = (grid.clone(), id.clone());
        trigger = reorder::track(trigger, Some(4.0), move |phase, page| {
            reorder::column_pointer(&grid, &id, phase, page)
        });
    }
    let items = column_menu(grid, &column, direction);
    let panel = dynamic(move || {
        provide_context(menu.clone());
        dropdown_content()
            .side_offset(2.0)
            .width(208.0)
            .child(items())
            .into_element()
    });
    cell.child(trigger)
        .child(panel)
        .child(probe)
        .child(resizers(grid, at, &column))
        .into_element()
}

/// 排序箭头:未排序时淡出,降序换成向下。
fn sort_arrow(direction: Memo<Option<bool>>) -> impl IntoElement {
    let shown = animated_value(if direction.get_untracked().is_some() {
        1.0
    } else {
        0.0
    });
    effect(move || {
        fade(
            &shown,
            if direction.get().is_some() { 1.0 } else { 0.0 },
            Tier::Fast,
        );
    });
    view()
        .size(px(14.0))
        .flex_shrink_0()
        .text_color(color(|p| p.foreground))
        .bind_opacity(&shown)
        .child(dynamic(move || {
            let desc = direction.get() == Some(true);
            glyph_with(
                if desc { Glyph::ArrowDown } else { Glyph::ArrowUp },
                Some(14.0),
                None,
            )
        }))
}

fn column_menu(
    grid: &Grid,
    column: &Column,
    direction: Memo<Option<bool>>,
) -> impl Fn() -> Vec<AnyElement> + use<> {
    let state = grid.state.clone();
    let column = column.clone();
    let reorderable = grid.reorder;
    move || {
        let mut items: Vec<AnyElement> = Vec::new();
        let id = column.id.clone();
        if column.sortable {
            for (value, label, icon, desc) in [
                ("asc", "Sort ascending", Glyph::ArrowUp, false),
                ("desc", "Sort descending", Glyph::ArrowDown, true),
            ] {
                let (state, id) = (state.clone(), id.clone());
                items.push(
                    menu_item()
                        .value(value)
                        .label(label)
                        .icon(glyph(icon))
                        .on_select(move || {
                            state.set_sorting(vec![SortRule {
                                id: id.clone(),
                                desc,
                            }]);
                        })
                        .into_element(),
                );
            }
            if untracked(|| direction.get()).is_some() {
                let (state, id) = (state.clone(), id.clone());
                items.push(
                    menu_item()
                        .value("clear")
                        .label("Clear sort")
                        .icon(glyph(Glyph::Close))
                        .on_select(move || {
                            let mut next = state.sorting.peek();
                            next.retain(|rule| rule.id != id);
                            state.set_sorting(next);
                        })
                        .into_element(),
                );
            }
        }
        if column.filterable && state.chip_rows.get_untracked() > 0 {
            let (state, id) = (state.clone(), id.clone());
            items.push(
                menu_item()
                    .value("filter")
                    .label("Filter")
                    .icon(glyph(Glyph::Filter))
                    .on_select(move || {
                        if state.filters.peek().iter().any(|f| f.id == id) {
                            state.set_filters_hidden(false);
                            state.requested_filter.set(Some(id.clone()));
                        } else {
                            state.add_filter(&id);
                        }
                    })
                    .into_element(),
            );
        }
        let visible = state.visible.get_untracked();
        let pinning = state.pinning.get_untracked();
        let data: Vec<SharedString> = visible
            .iter()
            .filter(|c| !c.is_helper() && !pinning.right.contains(&c.id))
            .map(|c| c.id.clone())
            .collect();
        let position = data.iter().position(|each| *each == id);
        if let Some(position) = position.filter(|_| reorderable.get_untracked()) {
            let before = position.checked_sub(1).map(|at| data[at].clone());
            let (left, this) = (state.clone(), id.clone());
            items.push(
                menu_item()
                    .value("left")
                    .label("Move left")
                    .icon(glyph(Glyph::ArrowLeft))
                    .shortcut(Keys::from("alt+arrowleft"))
                    .disabled(position == 0)
                    .on_select(move || left.move_column(&this, before.as_deref()))
                    .into_element(),
            );
            let after = data.get(position + 2).cloned();
            let (right, this) = (state.clone(), id.clone());
            items.push(
                menu_item()
                    .value("right")
                    .label("Move right")
                    .icon(glyph(Glyph::ArrowRight))
                    .shortcut(Keys::from("alt+arrowright"))
                    .disabled(position + 1 >= data.len())
                    .on_select(move || right.move_column(&this, after.as_deref()))
                    .into_element(),
            );
        }
        let pinnable = state.pinning_enabled.get_untracked()
            && column.pinnable
            && !pinning.right.contains(&id);
        if pinnable {
            let frozen: Vec<&SharedString> = pinning
                .left
                .iter()
                .filter(|each| data.contains(each))
                .collect();
            let last = frozen.last() == Some(&&id);
            let state = state.clone();
            let this = id.clone();
            items.push(
                menu_item()
                    .value("freeze")
                    .label(if last {
                        "Unfreeze columns"
                    } else {
                        "Freeze up to here"
                    })
                    .icon(glyph(Glyph::Sidebar))
                    .on_select(move || {
                        let visible = state.visible.get_untracked();
                        let end = visible.iter().position(|c| c.id == this).unwrap_or(0);
                        let left = visible
                            .iter()
                            .enumerate()
                            .filter(|(at, c)| {
                                if last {
                                    matches!(
                                        c.helper,
                                        ColumnHelper::Handle | ColumnHelper::Select
                                    )
                                } else {
                                    *at <= end
                                }
                            })
                            .map(|(_, c)| c.id.clone())
                            .collect();
                        let right = state.pinning.get_untracked().right;
                        state.set_pinning(Pinning { left, right });
                    })
                    .into_element(),
            );
        }
        items
    }
}

/// 焦点在 `target` 里时为真。
fn focus_within(target: &ElementRef) -> Signal<bool> {
    let within = signal(false);
    target.on_focus_in(move || within.set(true));
    target.on_focus_out(move || within.set(false));
    within
}

/// 悬停即聚焦:指针所在行响应行按键。绑定只在指着某一行、焦点不在表里时存在;
/// 焦点在同一 provider 的其他部件上(搜索、筛选、分页)时只留 `mod+a`,与 React 一致。
/// NSH 没有查询全局焦点的接口,provider 外的控件持有焦点时无从得知。
fn hover_keys(grid: &Grid, table: &ElementRef, root: &ElementRef) -> impl IntoElement + use<> {
    let (in_table, in_provider) = (focus_within(table), focus_within(root));
    let pointing = {
        let grid = grid.clone();
        computed(move || !in_table.get() && grid.pointed().is_some())
    };
    let grid = grid.clone();
    when(
        move || pointing.get(),
        move || {
            let plain = Modifiers::default();
            let command = Modifiers { cmd: true, ..plain };
            bind_hovered(&grid, "mod+a", "a", command);
            let grid = grid.clone();
            view().child(when(
                move || !in_provider.get(),
                move || {
                    let shift = Modifiers { shift: true, ..plain };
                    let alt = Modifiers { alt: true, ..plain };
                    for (stroke, key, modifiers) in [
                        ("up", "ArrowUp", plain),
                        ("down", "ArrowDown", plain),
                        ("shift+up", "ArrowUp", shift),
                        ("shift+down", "ArrowDown", shift),
                        ("alt+up", "ArrowUp", alt),
                        ("alt+down", "ArrowDown", alt),
                        ("home", "Home", plain),
                        ("end", "End", plain),
                        ("x", "x", plain),
                        ("shift+x", "X", shift),
                        ("enter", "Enter", plain),
                        ("space", " ", plain),
                        ("escape", "Escape", plain),
                    ] {
                        bind_hovered(&grid, stroke, key, modifiers);
                    }
                    view()
                },
            ))
        },
    )
}

fn bind_hovered(grid: &Grid, stroke: &str, key: &'static str, modifiers: Modifiers) {
    let grid = grid.clone();
    on_key_with(
        stroke,
        KeyOptions {
            when: When::NotEditing,
            repeat: matches!(key, "ArrowUp" | "ArrowDown"),
            // 表里没有可取消的东西时,Escape 仍要能关掉外层弹层
            pass_through: key == "Escape",
            ..KeyOptions::default()
        },
        move |_| {
            if let Some(at) = grid.pointed() {
                grid.press_hovered(at, key, modifiers);
            }
        },
    );
}

fn select_all(grid: &Grid, hovered: Signal<bool>) -> impl IntoElement + use<> {
    let state = grid.state.clone();
    let counts = {
        let state = state.clone();
        computed(move || {
            let mut ids = Vec::new();
            for node in state.filtered.get().iter() {
                subtree_ids(node, &mut ids);
            }
            let selection = state.selection.get();
            let picked = ids.iter().filter(|id| selection.contains(*id)).count();
            (ids.len(), picked)
        })
    };
    let all = computed(move || counts.get().0 > 0 && counts.get().0 == counts.get().1);
    let some = computed(move || counts.get().1 > 0 && !all.get());
    let total = {
        let state = state.clone();
        move || state.total()
    };
    let focused = signal(false);
    let shown = move || hovered.get() || focused.get() || all.get() || some.get();
    let toggle = state.clone();
    view()
        .h(line_height(grid.size))
        .justify_center()
        .opacity(move || if shown() { 1.0_f32 } else { 0.0 })
        .child(
            tooltip()
                .content(move || -> SharedString {
                    format!(
                        "{} all {}",
                        if all.get() { "Unselect" } else { "Select" },
                        total()
                    )
                    .into()
                })
                .hoverable(false)
                .child(
                    checkbox()
                        .checked(move || Some(all.get()))
                        .indeterminate(move || some.get())
                        .aria_label("Select all rows")
                        .on_checked_change(move |_: &bool| {
                            if all.get_untracked() {
                                toggle.clear_selection();
                            } else {
                                toggle.select_all();
                            }
                        }),
                ),
        )
}

/// 一行正文的高度。
fn line_height(size: Memo<Size>) -> impl Fn() -> Length + Copy + 'static {
    move || -> Length { px(sizes(Some(size.get())).body.line_height).into() }
}

/* ── 表身 ── */

fn body(grid: &Grid, props: DataTableProps) -> impl IntoElement + use<> {
    let selected = {
        let state = grid.state.clone();
        let drag = grid.drag.row;
        move || {
            let selection = state.selection.get();
            // 拖着走的行不画合并背景
            let dragged = drag.with(|drag| drag.as_ref().map(|d| d.ids.clone()));
            state
                .rows
                .get()
                .iter()
                .enumerate()
                .filter(|(_, node)| selection.contains(&node.id))
                .filter(|(_, node)| !dragged.as_ref().is_some_and(|d| d.contains(&node.id)))
                .map(|(at, _)| at)
                .collect::<Vec<_>>()
        }
    };
    let merged = merge(grid.rows.clone(), selected).styled(|p| p.active, || radii().merged);
    // 翻页、排序、展开时背景跟着行直接到位;保留下来的行只换了位置,要重量一遍
    {
        let rows = grid.state.rows;
        let group = grid.rows.clone();
        effect(move || {
            rows.get();
            merged.snap();
            untracked(|| group.measure());
        });
    }
    let hover = {
        let grid = grid.clone();
        let own = props.row_hover;
        computed(move || {
            own.get().unwrap_or_else(|| {
                grid.focusable.get()
                    || grid
                        .state
                        .visible
                        .get()
                        .iter()
                        .any(|c| c.helper != ColumnHelper::None)
                    || grid.state.columns.get().iter().any(|c| c.editable)
            })
        })
    };
    // 停靠点:最后聚焦过的行,否则第一行
    {
        let (state, stop) = (grid.state.clone(), grid.stop);
        effect(move || {
            let rows = state.rows.get();
            let current = stop.get_untracked();
            if !rows.iter().any(|n| Some(&n.id) == current.as_ref()) {
                stop.set(rows.first().map(|n| n.id.clone()));
            }
        });
    }
    let loading = props.loading;
    let items = {
        let rows = grid.state.rows;
        computed(move || {
            if loading.get() {
                return Vec::new();
            }
            rows.get().to_vec()
        })
    };
    // 按 id 认行:排序、展开、移动只挪节点,焦点和进行中的动画留在原行上
    let list = {
        let grid = grid.clone();
        each(
            items,
            |node: &Node| node.id.clone(),
            move |item, index| body_row(&grid, item, index),
        )
    };
    let skeleton = {
        let grid = grid.clone();
        let wanted = props.loading_rows;
        dynamic(move || {
            if !loading.get() {
                return Vec::new();
            }
            let count = wanted.get().unwrap_or_else(|| grid.state.page_size.get());
            (0..count as usize)
                .map(|row| untracked(|| skeleton_row(&grid, row).into_element()))
                .collect()
        })
    };
    let empty = empty_state(grid, props);
    let highlight_layer = grid.highlight.layer();
    let container = grid
        .highlight
        .attach(view(), |_| {})
        .focusable(false)
        .relative()
        .w_full();
    container
        .role(AccessibilityRole::RowGroup)
        .child(merged.layer())
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .opacity(move || if hover.get() { 1.0_f32 } else { 0.0 })
                .child(highlight_layer),
        )
        .child(list)
        .child(skeleton)
        .child(empty)
}

fn body_row(
    grid: &Grid,
    item: ReadSignal<Node>,
    at: ReadSignal<usize>,
) -> impl IntoElement + use<> {
    let id = untracked(|| item.with(|node| node.id.clone()));
    let index = computed(move || at.get());
    let node = computed(move || item.get());
    let data = computed(move || item.with(|node| node.row.clone()));
    let selected = {
        let (selection, id) = (grid.state.selection, id.clone());
        computed(move || selection.get().contains(&id))
    };
    let entry: Rc<Item> = Rc::new(grid.rows.item(
        index.get_untracked(),
        || false,
        move || selected.get(),
    ));
    let focus_node = entry.node();
    grid.row_nodes
        .with(|nodes| nodes.insert(id.clone(), focus_node));
    // 焦点在这一行时记着它的序号:行换位或销毁时焦点环要跟着改
    let here = Rc::new(Cell::new(None::<usize>));
    {
        let (entry, here, keys) = (entry.clone(), here.clone(), grid.roving.clone());
        effect(move || {
            let index = index.get();
            untracked(|| {
                entry.move_to(index);
                if here.get().is_some() {
                    here.set(Some(index));
                    keys.has_focus(index);
                }
            });
        });
    }
    {
        let (here, keys) = (here.clone(), grid.roving.clone());
        cleanup(move || {
            if let Some(index) = here.get() {
                keys.dropped(index);
            }
        });
    }
    let columns = grid.state.visible;
    let cells = {
        let (grid, id) = (grid.clone(), id.clone());
        dynamic(move || {
            columns
                .get()
                .iter()
                .enumerate()
                .map(|(at, column)| {
                    untracked(|| {
                        body_cell(&grid, at, column.clone(), index, &id, node, data, selected)
                    })
                })
                .collect::<Vec<_>>()
        })
    };
    let (rows, lit) = (grid.state.rows, grid.highlight.clone());
    let selection = grid.state.selection;
    let hidden = computed(move || {
        let index = index.get();
        let active = lit.active();
        let selection = selection.get();
        let next_selected =
            rows.with(|rows| rows.get(index + 1).is_some_and(|n| selection.contains(&n.id)));
        // 展开组内部没有分隔线
        let inside = rows.with(|rows| rows.get(index + 1).is_some_and(|n| n.depth > 0));
        inside
            || selected.get()
            || next_selected
            || active == Some(index)
            || active == Some(index + 1)
    });
    let owner = Owner::current();
    let tab_stop = {
        let (stop, focusable, id) = (grid.stop, grid.focusable, id.clone());
        computed(move || focusable.get() && stop.get().as_ref() == Some(&id))
    };
    let row_click = grid.row_click;
    let dragged = {
        let (drag, id) = (grid.drag.row, id.clone());
        computed(move || drag.with(|drag| drag.as_ref().is_some_and(|d| d.ids.contains(&id))))
    };
    let cells = entry
        .attach(view().flex_row().items_stretch().w_full().child(cells))
        .opacity(move || {
            if dragged.get() {
                reorder::SOURCE_OPACITY
            } else {
                1.0
            }
        })
        .focusable(tab_stop)
        .style_when(
            move || row_click.get(),
            |s| s.cursor_pointer(),
        )
        .accessibility_state(move || AccessibilityState {
            selected: selected.get(),
            ..AccessibilityState::default()
        })
        .on_focus({
            let (grid, id, here) = (grid.clone(), id.clone(), here.clone());
            move || {
                here.set(Some(index.get_untracked()));
                grid.roving.has_focus(index.get_untracked());
                grid.stop.set(Some(id.clone()));
            }
        })
        .on_blur({
            let (keys, here) = (grid.roving.clone(), here.clone());
            move || {
                here.set(None);
                keys.lost_focus(index.get_untracked(), &owner);
            }
        })
        .on_key_down({
            let grid = grid.clone();
            move |event: &KeyEvent| {
                let node = node.get_untracked();
                let at = index.get_untracked();
                let retarget = matches!(
                    &*event.key,
                    "ArrowUp" | "ArrowDown" | "Home" | "End" | "x" | "X" | "Enter" | " " | "Escape"
                ) || event.modifiers.alt;
                // 上次按键后指针确实动过:以指针下的行为准。
                match grid.pointed() {
                    Some(hovered) if retarget && hovered != at && here.get().is_some() => {
                        grid.press_hovered(hovered, &event.key, event.modifiers);
                    }
                    _ => {
                        grid.key(at, &node, &event.key, event.modifiers);
                    }
                }
            }
        })
        .on_press({
            let (grid, id) = (grid.clone(), id.clone());
            move |_: &PressEvent| {
                grid.focus_row(index.get_untracked());
                if grid.row_click.get_untracked() {
                    grid.open(&id);
                }
            }
        });
    let outer = element_ref();
    {
        let (flip, id) = (grid.flip.clone(), id.clone());
        watch_rect(outer, grid.drag.body, id.clone(), move |origin| {
            flip.row_moved(&id, origin.y.0)
        });
    }
    let raised = {
        let (raised, id) = (grid.raised, id.clone());
        computed(move || raised.with(|raised| raised.as_ref().is_some_and(|(row, _)| *row == id)))
    };
    view()
        .element_ref(&outer)
        .w_full()
        .bind_translate_y(&grid.flip.row_y(&id))
        .bind_opacity(&grid.flip.row_shown(&id))
        .style_when(move || raised.get(), |s| s.z_index(1))
        .role(AccessibilityRole::Row)
        .child(cells)
        .child(row_rule(grid.lead, move || hidden.get()))
}

#[allow(clippy::too_many_arguments)]
fn body_cell(
    grid: &Grid,
    at: usize,
    column: Column,
    index: Memo<usize>,
    id: &SharedString,
    node: Memo<Node>,
    data: Memo<Rc<JsonValue>>,
    selected: Memo<bool>,
) -> AnyElement {
    let state = grid.state.clone();
    let spec: DataTableColumn = state.column(&column.id).unwrap_or_default();
    let size = grid.size;
    let lifted = {
        let (raised, row, column) = (grid.raised, id.clone(), column.id.clone());
        computed(move || {
            raised.with(|raised| {
                raised
                    .as_ref()
                    .is_some_and(|(r, c)| *r == row && *c == column)
            })
        })
    };
    let frame = grid.frame(at, &column.id, Some(index), Some(selected), Some(lifted));
    let frame = frame
        .role(AccessibilityRole::Cell)
        .text_color(color(|p| p.foreground));
    match column.helper {
        ColumnHelper::Select => {
            return select_cell(grid, frame, index, id.clone(), selected).into_element();
        }
        ColumnHelper::Handle => {
            return frame
                .child(handle(grid, index, id.clone()))
                .into_element();
        }
        ColumnHelper::Actions => {
            return justify(frame, ColumnAlign::End)
                .child(
                    view()
                        .h(line_height(size))
                        .justify_center()
                        .child(row_menu(grid, spec, id.clone())),
                )
                .into_element();
        }
        ColumnHelper::None => {}
    }
    let lines = grid.lines;
    let line = computed(move || lines.get().get(at).copied().unwrap_or_default());
    let numeric = matches!(column.kind, ColumnType::Number | ColumnType::Date);
    let editor = spec.editable.then(|| {
        editors::editor_for(
            CellEditor {
                grid: grid.clone(),
                spec: spec.clone(),
                row_id: id.clone(),
                data,
                index,
                at,
            },
            line,
        )
    });
    let measured = grid
        .measured(&column, at, false)
        .min_h(line_height(size));
    let mut frame = justify(frame, spec.align);
    if numeric {
        frame = frame.tabular_nums();
    }
    let measured = match editor {
        Some(editor) => {
            let measuring = grid.layout.measuring;
            let press = editor.press;
            frame = frame
                .cursor(editor.cursor)
                .on_press(move |_: &PressEvent| press());
            measured
                .style_when(move || !measuring.get(), |s| s.w_full())
                .child(editor.element)
        }
        None => measured.child(cells::content(spec.clone(), id.clone(), data, move || line.get())),
    };
    let first = grid.expandable.get_untracked()
        && state
            .visible
            .get_untracked()
            .iter()
            .position(|c| !c.is_helper())
            == Some(at);
    if first {
        return frame
            .child(guide(grid, at, index, id.clone(), node))
            .child(
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(4.0))
                    .max_w_full()
                    .child(expander(grid, id.clone(), node))
                    .child(measured),
            )
            .into_element();
    }
    frame.child(measured).into_element()
}

/// 子行引导线:从父行的 chevron 下面穿过所有后代行。
fn guide(
    grid: &Grid,
    at: usize,
    index: Memo<usize>,
    id: SharedString,
    node: Memo<Node>,
) -> impl IntoElement + use<> {
    let (rows, expanded) = (grid.state.rows, grid.state.expanded);
    let (columns, size) = (grid.state.visible, grid.size);
    // (从 chevron 下开始, 在末行收住)
    let kind = computed(move || {
        let open = expanded.get().contains(&id) && node.with(|n| !n.children.is_empty());
        let depth = node.with(|n| n.depth);
        let next = index.get() + 1;
        let more = rows.with(|rows| rows.get(next).is_some_and(|n| n.depth > 0));
        (open || depth > 0).then_some((open && depth == 0, !more && !open))
    });
    when(
        move || kind.get().is_some(),
        move || {
            let lh = move || sizes(Some(size.get())).body.line_height;
            view()
                .test_id("zx-dt-guide")
                .absolute()
                .left(move || -> Length {
                    px(padding(&columns.get(), at, size.get()).0 + 11.5).into()
                })
                .w(px(1.0))
                .top(move || -> Length {
                    if kind.get().is_some_and(|k| k.0) {
                        px(cell_padding(size.get()).0 + lh() / 2.0 + 18.0).into()
                    } else {
                        px(0.0).into()
                    }
                })
                .bottom(move || -> Length {
                    px(if kind.get().is_some_and(|k| k.1) {
                        8.0
                    } else {
                        0.0
                    })
                    .into()
                })
                .bg(color(|p| p.border))
        },
    )
}

/// 行的拖动手柄:跟着行高亮出现。
fn handle(grid: &Grid, index: Memo<usize>, id: SharedString) -> impl IntoElement + use<> {
    let size = grid.size;
    let lit = grid.highlight.clone();
    let hovered = signal(false);
    let keys = if apple_keys() { "⌥" } else { "Alt " };
    let grid = grid.clone();
    let grip = view()
        .test_id(&format!("zx-dt-handle-{id}"))
        .w(px(16.0))
        .h(line_height(size))
        .items_center()
        .justify_center()
        .cursor(Cursor::Grab)
        .focusable(false)
        .role(AccessibilityRole::Button)
        .label("Drag to move row")
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .opacity(move || {
            if matches!(os(), Os::Ios | Os::Android) || lit.active() == Some(index.get()) {
                1.0_f32
            } else {
                0.0
            }
        })
        .text_color(move || -> AdaptiveColor {
            let p = palette();
            rgba(if hovered.get() {
                p.foreground
            } else {
                p.muted_foreground
            })
            .into()
        })
        .child(dynamic(move || {
            glyph_with(
                Glyph::Grip,
                Some(if size.get() == Size::Compact { 14.0 } else { 16.0 }),
                None,
            )
        }));
    let grip = reorder::track(grip, None, move |phase, page| {
        reorder::row_pointer(&grid, &id, phase, page)
    });
    tooltip()
        .content(SharedString::from(format!("Drag to move {keys}↑ ↓")))
        .hoverable(false)
        .child(grip)
}

fn expander(grid: &Grid, id: SharedString, node: Memo<Node>) -> impl IntoElement + use<> {
    let size = grid.size;
    let grid = grid.clone();
    let open = {
        let (expanded, id) = (grid.state.expanded, id.clone());
        computed(move || expanded.get().contains(&id))
    };
    let count = computed(move || node.with(|n| n.children.len()));
    view()
        .w(px(24.0))
        .h(line_height(size))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(when(
            move || count.get() > 0,
            move || {
                let (grid, id) = (grid.clone(), id.clone());
                let hovered = signal(false);
                let turn = animated_value(if open.get_untracked() { 90.0 } else { 0.0 });
                effect(move || {
                    travel(&turn, if open.get() { 90.0 } else { 0.0 }, Tier::Moderate);
                });
                let title = move || -> SharedString {
                    format!(
                        "{} {}",
                        if open.get() { "Collapse" } else { "Expand" },
                        count.get()
                    )
                    .into()
                };
                let button = view()
                    .size(px(24.0))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(move || -> Length { px(radii().control.min(4.0)).into() })
                    .cursor_pointer()
                    .focusable(false)
                    .role(AccessibilityRole::Button)
                    .label(move || -> SharedString {
                        let count = count.get();
                        format!(
                            "{} {count} {}",
                            if open.get() { "Collapse" } else { "Expand" },
                            if count == 1 { "sub-row" } else { "sub-rows" }
                        )
                        .into()
                    })
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(open.get()),
                        ..AccessibilityState::default()
                    })
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                    .bg(move || -> AdaptiveColor {
                        rgba(if hovered.get() { palette().hover } else { 0 }).into()
                    })
                    .text_color(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if hovered.get() {
                            p.foreground
                        } else {
                            p.muted_foreground
                        })
                        .into()
                    })
                    .on_press(move |_: &PressEvent| grid.expand(&id, !open.get_untracked()))
                    .child(
                        view()
                            .bind_rotate(&turn)
                            .child(glyph_with(Glyph::ChevronRight, Some(14.0), None)),
                    );
                tooltip().content(title).hoverable(false).child(button)
            },
        ))
}

/// 选择格:整格可点,按住拖动选一段。
fn select_cell(
    grid: &Grid,
    frame: View,
    index: Memo<usize>,
    id: SharedString,
    selected: Memo<bool>,
) -> impl IntoElement + use<> {
    let state = grid.state.clone();
    let partial = {
        let (state, id) = (state.clone(), id.clone());
        computed(move || {
            if selected.get() {
                return false;
            }
            let selection = state.selection.get();
            state.node(&id).is_some_and(|node| {
                let mut ids = Vec::new();
                subtree_ids(&node, &mut ids);
                ids.iter().any(|each| selection.contains(each))
            })
        })
    };
    let lit = grid.highlight.clone();
    let shown = computed(move || {
        selected.get() || partial.get() || lit.active() == Some(index.get())
    });
    let start = stored(None::<(f32, f32, bool, HashSet<SharedString>)>);
    let drag = grid.clone();
    let row = id.clone();
    let touch = move |event: &TouchEvent| {
        let Some(point) = event.points.first() else {
            return;
        };
        let y = point.page.y.0;
        match event.phase {
            TouchPhase::Start => {
                let before = (*drag.state.selection.get_untracked()).clone();
                let value = !before.contains(&row);
                start.replace(Some((y, y, value, before)));
                drag.toggle(&row, event.modifiers.shift);
            }
            TouchPhase::Move => {
                let height = drag
                    .rows
                    .rect(index.get_untracked())
                    .map_or(37.0, |rect| rect.height.max(1.0));
                let Some((from, to, moved_far)) = start.with(|start| {
                    start.as_mut().map(|(from, last, _, _)| {
                        *last = y;
                        (*from, y, (y - *from).abs() >= 2.0)
                    })
                }) else {
                    return;
                };
                if !moved_far {
                    return;
                }
                let rows = drag.rows.rects.get_untracked();
                let index = index.get_untracked();
                let Some(origin) = rows.get(&index).map(|r| r.y + r.height / 2.0) else {
                    return;
                };
                let at = origin + (to - from);
                let target = rows
                    .iter()
                    .find(|(_, rect)| at >= rect.y && at < rect.y + rect.height)
                    .map(|(&i, _)| i)
                    .unwrap_or_else(|| {
                        let steps = ((to - from) / height).round() as isize;
                        (index as isize + steps).max(0) as usize
                    });
                let ids = drag.ids();
                let Some(last) = ids.get(target.min(ids.len().saturating_sub(1))) else {
                    return;
                };
                let range = drag.between(&row, last);
                let (value, before) = start.with(|start| {
                    start
                        .as_ref()
                        .map(|(_, _, value, before)| (*value, before.clone()))
                        .unwrap_or_default()
                });
                drag.state.select(&range, value, Some(&before));
                drag.anchor.replace(Some(last.clone()));
            }
            TouchPhase::End => {
                start.replace(None);
            }
            TouchPhase::Cancel => {
                if let Some((_, _, _, before)) = start.replace(None) {
                    drag.state.select(&[], true, Some(&before));
                }
            }
        }
    };
    justify(frame, ColumnAlign::Start)
        .claim_touches(TouchClaim::on_start())
        .on_touch(touch)
        .child(
            view()
                .h(line_height(grid.size))
                .justify_center()
                .pointer_events(PointerEvents::None)
                .opacity(move || if shown.get() { 1.0_f32 } else { 0.0 })
                .child(
                    checkbox()
                        .checked(move || Some(selected.get()))
                        .indeterminate(move || partial.get())
                        .aria_label("Select row"),
                ),
        )
}

fn row_menu(grid: &Grid, column: DataTableColumn, id: SharedString) -> impl IntoElement + use<> {
    let grid = grid.clone();
    let label: SharedString = if column.label.is_empty() {
        "Row actions".into()
    } else {
        column.label.clone()
    };
    let items: Vec<AnyElement> = column
        .actions
        .iter()
        .map(|action| {
            let (grid, id, value) = (grid.clone(), id.clone(), action.value.clone());
            let mut item = menu_item()
                .value(action.value.clone())
                .label(action.label.clone())
                .destructive(action.destructive)
                .disabled(action.disabled)
                .on_select(move || {
                    if let Some(node) = grid.state.node(&id) {
                        (grid.emit)(DataTableEvent::RowAction(DataTableRowActionCall {
                            value: value.clone(),
                            row_id: id.clone(),
                            row: (*node.row).clone(),
                        }));
                    }
                });
            if let Some(icon) = action.icon {
                item = item.icon(glyph(icon));
            }
            item.into_element()
        })
        .collect();
    dropdown_menu()
        .child(
            dropdown_trigger().child(
                button()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconCompact)
                    .label(label)
                    .child(glyph(Glyph::Dots)),
            ),
        )
        .child(dropdown_content().width(224.0).align(Align::End).child(items))
}

fn skeleton_row(grid: &Grid, row: usize) -> impl IntoElement + use<> {
    const WIDTHS: [f32; 7] = [72.0, 56.0, 88.0, 64.0, 48.0, 80.0, 60.0];
    let size = grid.size;
    let pulse = animated_value(0.0);
    // 先等 160ms,快的请求看不到骨架
    let wait = set_timeout(std::time::Duration::from_millis(160), move || {
        fade(&pulse, 1.0, Tier::Moderate);
    });
    cleanup(move || wait.cancel());
    // 占位行不参与高亮
    let nowhere = computed(|| usize::MAX);
    let cells: Vec<AnyElement> = grid
        .state
        .visible
        .get_untracked()
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let frame = grid.frame(at, &column.id, Some(nowhere), None, None);
            let bar = match column.helper {
                ColumnHelper::Select => view()
                    .size(px(if size.get_untracked() == Size::Compact {
                        14.0
                    } else {
                        16.0
                    }))
                    .rounded(radius(|r| r.focus)),
                ColumnHelper::None => view()
                    .h(px(10.0))
                    .w(relative(WIDTHS[(row * 3 + at) % 7] / 100.0))
                    .rounded(radius(|r| r.focus)),
                _ => return frame.into_element(),
            };
            frame
                .child(
                    view()
                        .h(line_height(size))
                        .justify_center()
                        .w_full()
                        .bind_opacity(&pulse)
                        .child(bar.bg(color(|p| p.hover))),
                )
                .into_element()
        })
        .collect();
    view()
        .w_full()
        .accessibility_elements_hidden(true)
        .child(view().flex_row().items_stretch().w_full().child(cells))
        .child(row_rule(grid.lead, || false))
}

/// 行底边,从手柄列与选择列之后开始。
fn row_rule(lead: Memo<f32>, hidden: impl Fn() -> bool + Copy + 'static) -> View {
    rule(hidden).ml(move || -> Length { px(lead.get()).into() })
}

fn empty_state(grid: &Grid, props: DataTableProps) -> impl IntoElement + use<> {
    let state = grid.state.clone();
    let size = grid.size;
    let emit = grid.emit.clone();
    let loading = props.loading;
    let empty = props.empty;
    let shown = {
        let rows = state.rows;
        computed(move || !loading.get() && rows.with(|rows| rows.is_empty()))
    };
    when(
        move || shown.get(),
        move || {
            let custom = empty.get().unwrap_or_default();
            let filtered = state.filters.get().len();
            let clear = filtered > 0 && custom.description.is_empty() && custom.action.is_empty();
            let title = custom.title.unwrap_or_else(|| "No results".into());
            let description: SharedString = if clear {
                "Remove a filter to see more.".into()
            } else {
                custom.description
            };
            let rows = state
                .page_size
                .get()
                .min(state.data.with(|data| data.len()) as u32)
                .max(1);
            let line = |value: SharedString, weight: Weight, pick: fn(&Palette) -> u32| {
                typed(text(value), TextRole::Body, weight)
                    .text_center()
                    .text_color(color(pick))
            };
            let mut body = view()
                .w_full()
                .items_center()
                .justify_center()
                .gap(px(4.0))
                .px(px(12.0))
                .py(px(16.0))
                .min_h(move || -> Length {
                    px(rows as f32 * (row_height(size.get()) + 1.0)).into()
                })
                .child(line(title, Weight::SEMIBOLD, |p| p.foreground));
            if !description.is_empty() {
                body = body.child(line(description, Weight::NORMAL, |p| p.muted_foreground));
            }
            if clear {
                let state = state.clone();
                body = body.child(
                    view().mt(px(8.0)).child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact)
                            .child(if filtered == 1 {
                                "Clear filter"
                            } else {
                                "Clear filters"
                            })
                            .on_click(move || state.set_filters(Vec::new())),
                    ),
                );
            } else if !custom.action.is_empty() {
                let emit = emit.clone();
                body = body.child(
                    view().mt(px(8.0)).child(
                        button()
                            .variant(ButtonVariant::Tertiary)
                            .size(ButtonSize::Compact)
                            .child(custom.action.clone())
                            .on_click(move || emit(DataTableEvent::EmptyAction)),
                    ),
                );
            }
            view().w_full().child(body).child(rule(|| false))
        },
    )
}

