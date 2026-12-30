//! `DataTable` 本体:表头、行、行焦点与键盘、拖选、拖行、调宽与换列、编辑时冻结行序。
//! 手感记录见 `components/data-table/craft.md`。

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::Escape;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, CursorStyle, ElementId, Entity, FocusHandle, IntoElement, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Role, ScrollHandle, SharedString, Subscription, Task, Window,
    anchored, canvas, deferred, div, point, px, relative,
};
use web_time::Instant;

use super::cells::{self, Editor, clamp_box, display, line_box, line_height};
use super::model::{
    Column, ColumnType, DataTableSort, Helper, Lines, Node, Place, RowData, Value, cycle_sort,
    keyboard_move, DataTablePinning,
};
use super::state::DataTableState;
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::checkbox::Checkbox;
use crate::context_menu::{ContextMenu, ContextMenuContent, ContextMenuTrigger};
use crate::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogSize, DialogTitle,
};
use crate::dropdown::{Align, DropdownContent, DropdownMenu, DropdownTrigger};
use crate::glyphs::{Glyph, glyph};
use crate::kbd::KbdKeys;
use crate::menu::MenuItem;
use crate::primitives::{
    Group, Highlight, Merge, TextExt as _, TextRole, Tween, Weight, wheel_area,
};
use crate::selection::{child_id, tabular_nums, text_width};
use crate::table::grid::{
    Cell, ColumnSpec, Columns, Decor, FADE, GhostRow, Grid, GridState, Marker, Pin, Row, key_of,
};
use crate::table::{TableAlign, TableEmpty, cell_padding};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};
use crate::tokens::{Curve, Spring, Timing};
use crate::tooltip::Tooltip;

/// 单元格编辑器报上来的改动。
pub struct DataTableCellEdit {
    pub row_id: String,
    pub column_id: String,
    pub value: Value,
    row: RowData,
}

impl DataTableCellEdit {
    pub fn row<R: 'static>(&self) -> &R {
        super::column::typed::<R>(&*self.row)
    }
}

/// 一次行移动。用 [`move_rows`](super::model::move_rows) 应用。
#[derive(Clone)]
pub struct DataTableRowMove {
    /// 被移动的行,按显示顺序。
    pub row_ids: Vec<String>,
    pub target_id: String,
    pub place: Place,
}

/// 单元格内容的垂直位置;`Auto` 在有列换行时顶对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataTableCellAlign {
    #[default]
    Auto,
    Center,
    Top,
}

type RowHandler = Rc<dyn Fn(&dyn Any, &mut Window, &mut App)>;
type EditHandler = Rc<dyn Fn(&DataTableCellEdit, &mut Window, &mut App)>;
type MoveHandler = Rc<dyn Fn(&DataTableRowMove, &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 表格本体。状态在 [`DataTableState`] 里,各部件与它共享。
#[derive(IntoElement)]
pub struct DataTable {
    id: ElementId,
    state: Entity<DataTableState>,
    size: Option<ZxSize>,
    empty_title: Option<SharedString>,
    empty_description: Option<SharedString>,
    empty_action: Option<(SharedString, Handler)>,
    on_row_click: Option<RowHandler>,
    row_hover: Option<bool>,
    resize_columns: bool,
    reorder_columns: bool,
    cell_align: DataTableCellAlign,
    fill: bool,
    loading: bool,
    loading_rows: Option<usize>,
    on_cell_edit: Option<EditHandler>,
    on_row_reorder: Option<MoveHandler>,
    on_undo: Option<Handler>,
    on_redo: Option<Handler>,
    label: Option<SharedString>,
}

impl DataTable {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DataTableState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            size: None,
            empty_title: None,
            empty_description: None,
            empty_action: None,
            on_row_click: None,
            row_hover: None,
            resize_columns: false,
            reorder_columns: false,
            cell_align: DataTableCellAlign::Auto,
            fill: false,
            loading: false,
            loading_rows: None,
            on_cell_edit: None,
            on_row_reorder: None,
            on_undo: None,
            on_redo: None,
            label: None,
        }
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 空表体的文字,默认 “No results”。
    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = Some(title.into());
        self
    }

    pub fn empty_description(mut self, description: impl Into<SharedString>) -> Self {
        self.empty_description = Some(description.into());
        self
    }

    pub fn empty_action(
        mut self,
        label: impl Into<SharedString>,
        on_select: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.empty_action = Some((label.into(), Rc::new(on_select)));
        self
    }

    /// 点击或 `Space` 打开一行。
    pub fn on_row_click<R: 'static>(
        mut self,
        handler: impl Fn(&R, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_click = Some(Rc::new(move |row, window, cx| {
            handler(super::column::typed::<R>(row), window, cx)
        }));
        self
    }

    /// 行悬停底色。不设时只在行能响应点击的表格上显示。
    pub fn row_hover(mut self, hover: bool) -> Self {
        self.row_hover = Some(hover);
        self
    }

    pub fn resize_columns(mut self, resize: bool) -> Self {
        self.resize_columns = resize;
        self
    }

    pub fn reorder_columns(mut self, reorder: bool) -> Self {
        self.reorder_columns = reorder;
        self
    }

    pub fn cell_align(mut self, align: DataTableCellAlign) -> Self {
        self.cell_align = align;
        self
    }

    /// 占满弹性列:行在吸顶表头下面滚。
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.loading_rows = Some(rows);
        self
    }

    /// 打开可编辑列,接收每一次改动;把值写回数据。
    pub fn on_cell_edit(
        mut self,
        handler: impl Fn(&DataTableCellEdit, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cell_edit = Some(Rc::new(handler));
        self
    }

    /// 用手柄列或 `Alt + ↑ / ↓` 移动行。
    pub fn on_row_reorder(
        mut self,
        handler: impl Fn(&DataTableRowMove, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_reorder = Some(Rc::new(handler));
        self
    }

    pub fn on_undo(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    pub fn on_redo(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_redo = Some(Rc::new(handler));
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// 进行中的指针手势。
#[derive(Clone)]
enum Drag {
    /// 选择格上按下后拖过行。
    Select {
        id: String,
        value: bool,
        base: Vec<String>,
        start: f32,
        over: String,
        dragging: bool,
    },
    Row {
        id: String,
        origin: Point<Pixels>,
        pointer: Point<Pixels>,
        moving: Vec<String>,
        started: bool,
        drop: Option<(String, Place)>,
        line: f32,
    },
    Column {
        id: String,
        origin: Point<Pixels>,
        pointer: Point<Pixels>,
        started: bool,
        /// 外层 `None` 表示落点就是原位。
        before: Option<Option<String>>,
        line: f32,
    },
    Resize {
        id: String,
        start: f32,
        width: f32,
    },
}

/// 跨帧的界面状态。
#[derive(Default)]
pub(crate) struct ViewState {
    rows: HashMap<String, FocusHandle>,
    heads: HashMap<String, FocusHandle>,
    resizers: HashMap<String, FocusHandle>,
    edits: HashMap<(String, String), FocusHandle>,
    /// 单一 tab stop。
    stop: Option<String>,
    anchor: Option<String>,
    hovered: Option<String>,
    focused_row: Option<String>,
    open_head: Option<String>,
    head_press: Option<String>,
    menu_row: Option<String>,
    /// `menu_row` 里从 ⋯ 按钮打开菜单的那一行:指针还在行上,行内的勾选框与抓手照常显示。
    button_menu: Option<String>,
    /// 指针停在哪一行的选择格上。
    box_over: Option<String>,
    drag: Option<Drag>,
    /// 排序中想移动行:弹确认,带着要做的移动。
    prompt: Option<Option<DataTableRowMove>>,
    /// 编辑期间保持的行序。
    held: Option<Vec<String>>,
    holding: Option<(String, String)>,
    release: Option<Task<()>>,
    epoch: u64,
    scroll: ScrollHandle,
    loading_since: Option<Instant>,
    loaded_at: Option<Instant>,
    /// 上一帧可见的子行:揭开与收起动画按它算。
    subrows: Vec<(String, f32, f32)>,
    reveal: HashMap<String, (Tween, f32, f32)>,
    fold: Option<(Vec<(String, f32, f32)>, Tween)>,
    measure_key: u64,
    keys: Option<Subscription>,
    /// 键盘焦点所在、已经滚进来过的编辑器(行、列)。
    revealed: Option<(String, String)>,
    /// 指针按在哪一列的编辑器上,松手时滚进来。
    pressed_editor: Option<usize>,
}

/// 一次渲染里各监听器共用的东西。
struct Ctx {
    table: Entity<DataTableState>,
    view: Entity<ViewState>,
    grid: Entity<GridState>,
    selectable: bool,
    focusable: bool,
    movable_rows: bool,
    on_row_click: Option<RowHandler>,
    on_row_reorder: Option<MoveHandler>,
    on_undo: Option<Handler>,
    on_redo: Option<Handler>,
    has_menu: bool,
    fill: bool,
    /// 本帧显示的行 id。
    shown: RefCell<Vec<String>>,
}

impl Ctx {
    fn index_of(&self, id: &str) -> Option<usize> {
        self.shown.borrow().iter().position(|each| each == id)
    }

    /// 结束单元格编辑:行可聚焦时焦点回到行,否则撤掉焦点。
    fn finish_edit(&self, id: &str, window: &mut Window, cx: &mut App) {
        if self.focusable {
            self.focus_row(id, window, cx);
        } else {
            window.blur(cx);
        }
    }

    fn focus_row(&self, id: &str, window: &mut Window, cx: &mut App) {
        let handle = self.view.update(cx, |view, cx| {
            view.stop = Some(id.to_owned());
            cx.notify();
            view.rows
                .entry(id.to_owned())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        handle.focus(window, cx);
        if self.fill {
            self.reveal(id, cx);
        }
    }

    /// 编辑前把第 `at` 列整格横向滚进可视区,避开还能滚一侧的渐隐带,滚最少的量。
    fn reveal_column(&self, at: usize, window: &mut Window, cx: &mut App) {
        let geometry = self.grid.read(cx).geometry.clone();
        let geometry = geometry.borrow();
        let Some(&(left, width)) = geometry.columns.get(at) else {
            return;
        };
        let scroll = self.view.read(cx).scroll.clone();
        let (offset, max) = (scroll.offset(), scroll.max_offset().x);
        let fade = |shown: bool| if shown { FADE } else { 0.0 };
        let start = f32::from(geometry.viewport.left())
            + geometry.pins.0
            + fade(offset.x < px(0.));
        let end = f32::from(geometry.viewport.right())
            - geometry.pins.1
            - fade(-offset.x < max);
        let delta = if left < start {
            start - left
        } else if left + width > end {
            -(left + width - end).min(left - start)
        } else {
            return;
        };
        let x = (offset.x + px(delta)).clamp(-max, px(0.));
        if x != offset.x {
            scroll.set_offset(point(x, offset.y));
            window.refresh();
        }
    }

    /// 多露出前方一行,滚最少的量。
    fn reveal(&self, id: &str, cx: &mut App) {
        let geometry = self.grid.read(cx).geometry.borrow().clone();
        let Some((top, height)) = geometry.row(key_of(id)) else {
            return;
        };
        let scroll = self.view.read(cx).scroll.clone();
        let view = scroll.bounds();
        let under = f32::from(view.top()) + geometry.header_height - (top - height);
        let over = top + height * 2.0 - f32::from(view.bottom());
        let delta = if under > 0.0 {
            under
        } else if over > 0.0 {
            -over
        } else {
            return;
        };
        let offset = scroll.offset();
        scroll.set_offset(point(offset.x, (offset.y + px(delta)).min(px(0.))));
    }

    fn selected(&self, id: &str, cx: &App) -> bool {
        self.table.read(cx).is_selected(id)
    }

    fn toggle(&self, id: &str, cx: &mut App) {
        if !self.selectable {
            return;
        }
        self.view
            .update(cx, |view, _| view.anchor = Some(id.to_owned()));
        let value = !self.selected(id, cx);
        self.table
            .update(cx, |table, cx| table.select(&[id.to_owned()], value, None, cx));
    }

    fn between(&self, from: &str, to: &str) -> Vec<String> {
        let shown = self.shown.borrow();
        let at = |id: &str| shown.iter().position(|each| each == id);
        match (at(from), at(to)) {
            (Some(a), Some(b)) => shown[a.min(b)..=a.max(b)].to_vec(),
            _ => Vec::new(),
        }
    }

    /// `Shift + 方向键`:以锚点为一端扩缩,离开范围的取消。
    fn extend(&self, from: &str, to: &str, window: &mut Window, cx: &mut App) {
        let anchor = self
            .view
            .read(cx)
            .anchor
            .clone()
            .filter(|anchor| self.index_of(anchor).is_some())
            .unwrap_or_else(|| from.to_owned());
        self.view
            .update(cx, |view, _| view.anchor = Some(anchor.clone()));
        let mut next: HashSet<String> =
            self.table.read(cx).selection().iter().cloned().collect();
        for id in self.between(&anchor, from) {
            next.remove(&id);
        }
        next.extend(self.between(&anchor, to));
        self.table
            .update(cx, |table, cx| table.replace_selection(&next, cx));
        self.focus_row(to, window, cx);
    }

    fn commit_move(&self, step: DataTableRowMove, window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_row_reorder {
            handler(&step, window, cx);
            self.view.update(cx, |view, cx| {
                view.epoch += 1;
                cx.notify();
            });
        }
    }

    fn sorted(&self, cx: &App) -> bool {
        !self.table.read(cx).sort().is_empty()
    }

    fn prompt(&self, step: Option<DataTableRowMove>, cx: &mut App) {
        self.view.update(cx, |view, cx| {
            view.prompt = Some(step);
            cx.notify();
        });
    }

    fn move_by(&self, id: &str, down: bool, window: &mut Window, cx: &mut App) {
        if self.sorted(cx) {
            self.prompt(None, cx);
            return;
        }
        let table = self.table.read(cx);
        let ids: Vec<String> = table.page_nodes().iter().map(|node| node.id.clone()).collect();
        let picked: Vec<String> = ids.iter().filter(|id| table.is_selected(id)).cloned().collect();
        let moving = if picked.is_empty() {
            vec![id.to_owned()]
        } else {
            picked
        };
        let Some((target_id, place)) = keyboard_move(&ids, &moving, down) else {
            return;
        };
        self.commit_move(
            DataTableRowMove {
                row_ids: moving,
                target_id,
                place,
            },
            window,
            cx,
        );
        self.focus_row(id, window, cx);
    }

    fn open(&self, id: &str, window: &mut Window, cx: &mut App) {
        let row = self.table.read(cx).node(id).map(|node| node.row.clone());
        if let (Some(handler), Some(row)) = (&self.on_row_click, row) {
            handler(&*row, window, cx);
        }
    }

    /// `⌘A` 全选、`Esc` 清除选择。处理了返回 `true`。
    fn selection_key(&self, key: &Keystroke, cx: &mut App) -> bool {
        let command = key.modifiers.platform || key.modifiers.control;
        if command && !key.modifiers.alt && key.key == "a" {
            if !self.selectable {
                return false;
            }
            self.table.update(cx, |table, cx| table.select_all(cx));
            return true;
        }
        if key.key != "escape" || self.table.read(cx).selection().is_empty() {
            return false;
        }
        self.table.update(cx, |table, cx| table.clear_selection(cx));
        true
    }

    fn history_key(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let command = key.modifiers.platform || key.modifiers.control;
        if !command || !matches!(key.key.as_str(), "z" | "y") {
            return false;
        }
        let redo = key.key == "y" || key.modifiers.shift;
        let handler = if redo { &self.on_redo } else { &self.on_undo };
        match handler {
            Some(handler) => {
                handler(window, cx);
                true
            }
            None => false,
        }
    }

    /// 行上的按键。`on_row`:焦点在行本身而不是行里的控件。
    fn row_key(
        &self,
        id: &str,
        on_row: bool,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if self.selection_key(key, cx) || self.history_key(key, window, cx) {
            return true;
        }
        let Some(index) = self.index_of(id) else {
            return false;
        };
        let mods = key.modifiers;
        let name = key.key.as_str();
        if mods.alt && matches!(name, "up" | "down") {
            if !self.movable_rows {
                return false;
            }
            self.move_by(id, name == "down", window, cx);
            return true;
        }
        if mods.platform || mods.control || mods.alt {
            return false;
        }
        let shown = self.shown.borrow().clone();
        let node = self.table.read(cx).node(id).cloned();
        let expandable = node.as_ref().is_some_and(|node| !node.children.is_empty());
        let open = expandable && self.table.read(cx).open_rows().contains(id);
        match name {
            "up" | "down" | "home" | "end" => {
                let next = match name {
                    "home" => shown.first(),
                    "end" => shown.last(),
                    "up" => index.checked_sub(1).and_then(|at| shown.get(at)),
                    _ => shown.get(index + 1),
                };
                if let Some(next) = next {
                    if mods.shift && matches!(name, "up" | "down") && self.selectable {
                        self.extend(id, next, window, cx);
                    } else {
                        self.focus_row(next, window, cx);
                    }
                }
                true
            }
            "x" => {
                self.toggle(id, cx);
                true
            }
            "enter" | "space" if on_row => {
                if name == "space" && self.on_row_click.is_some() {
                    self.open(id, window, cx);
                } else if self.selectable {
                    self.toggle(id, cx);
                } else if self.on_row_click.is_some() {
                    self.open(id, window, cx);
                } else if expandable {
                    self.table
                        .update(cx, |table, cx| table.set_expanded(id, !open, cx));
                }
                true
            }
            "left" | "right" => {
                if name == "right" && expandable {
                    if !open {
                        self.table
                            .update(cx, |table, cx| table.set_expanded(id, true, cx));
                    } else if let Some(child) = shown.get(index + 1) {
                        self.focus_row(child, window, cx);
                    }
                    true
                } else if name == "left" && open {
                    self.table
                        .update(cx, |table, cx| table.set_expanded(id, false, cx));
                    true
                } else if name == "left"
                    && let Some(parent) = node.and_then(|node| node.parent)
                {
                    self.focus_row(&parent, window, cx);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /* ── 指针手势 ── */

    fn press_select(&self, id: &str, event: &MouseDownEvent, cx: &mut App) {
        if !self.selectable {
            return;
        }
        let value = !self.selected(id, cx);
        let anchor = self.view.read(cx).anchor.clone();
        self.view.update(cx, |view, cx| {
            view.stop = Some(id.to_owned());
            cx.notify();
        });
        if event.modifiers.shift
            && let Some(anchor) = anchor.as_deref().filter(|a| *a != id)
            && self.index_of(anchor).is_some()
        {
            let range = self.between(anchor, id);
            self.table
                .update(cx, |table, cx| table.select(&range, value, None, cx));
            self.view
                .update(cx, |view, _| view.anchor = Some(id.to_owned()));
            return;
        }
        let base = self.table.read(cx).selection().to_vec();
        self.view
            .update(cx, |view, _| view.anchor = Some(id.to_owned()));
        self.table
            .update(cx, |table, cx| table.select(&[id.to_owned()], value, None, cx));
        // 带修饰键只切换,不进入拖选。
        if event.modifiers.platform || event.modifiers.control || event.modifiers.alt {
            return;
        }
        self.view.update(cx, |view, _| {
            view.drag = Some(Drag::Select {
                id: id.to_owned(),
                value,
                base,
                start: f32::from(event.position.y),
                over: id.to_owned(),
                dragging: false,
            });
        });
    }

    fn pointer_move(&self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let geometry = self.grid.read(cx).geometry.borrow().clone();
        let shown = self.shown.borrow().clone();
        let columns = self.table.read(cx).visible_columns();
        let rows: Vec<(usize, f32, f32)> = shown
            .iter()
            .enumerate()
            .filter_map(|(at, id)| {
                geometry
                    .row(key_of(id))
                    .map(|(top, height)| (at, top, height))
            })
            .collect();
        let y = f32::from(position.y);
        let x = f32::from(position.x);
        let top_level: Vec<(String, f32, f32)> = {
            let table = self.table.read(cx);
            let mut groups: Vec<(String, f32, f32)> = Vec::new();
            for &(at, top, height) in &rows {
                let id = &shown[at];
                if table.node(id).is_some_and(|node| node.depth == 0) || groups.is_empty() {
                    groups.push((id.clone(), top, top + height));
                } else if let Some(last) = groups.last_mut() {
                    last.2 = top + height;
                }
            }
            groups
        };
        let selected: Vec<String> = self.table.read(cx).selection().to_vec();
        let mut apply_select = None;
        let mut resize = None;
        self.view.update(cx, |view, cx| {
            let Some(drag) = &mut view.drag else { return };
            match drag {
                Drag::Select {
                    id,
                    value,
                    base,
                    start,
                    over,
                    dragging,
                } => {
                    let hit = rows
                        .iter()
                        .find(|&&(_, top, height)| y < top + height)
                        .or(rows.last())
                        .map(|&(at, ..)| shown[at].clone());
                    let Some(hit) = hit else { return };
                    if !*dragging {
                        if hit == *id || (y - *start).abs() < 2.0 {
                            return;
                        }
                        *dragging = true;
                    }
                    if hit != *over {
                        over.clone_from(&hit);
                        apply_select = Some((id.clone(), hit, *value, base.clone()));
                    }
                }
                Drag::Row {
                    id,
                    origin,
                    pointer,
                    moving,
                    started,
                    drop,
                    line,
                } => {
                    *pointer = position;
                    if !*started {
                        let d = position - *origin;
                        if f32::from(d.x).hypot(f32::from(d.y)) < 4.0 {
                            return;
                        }
                        *started = true;
                        *moving = top_level
                            .iter()
                            .map(|group| group.0.clone())
                            .filter(|each| {
                                if selected.contains(id) {
                                    selected.contains(each)
                                } else {
                                    each == id
                                }
                            })
                            .collect();
                    }
                    let Some(source) = top_level.iter().find(|group| group.0 == *id) else {
                        return;
                    };
                    let mid = (source.1 + source.2) / 2.0 + y - f32::from(origin.y);
                    let at = top_level
                        .iter()
                        .position(|group| (group.1 + group.2) / 2.0 > mid)
                        .unwrap_or(top_level.len());
                    let ids: Vec<&String> = top_level.iter().map(|group| &group.0).collect();
                    let rest: Vec<&String> =
                        ids.iter().copied().filter(|id| !moving.contains(id)).collect();
                    let before = ids[..at].iter().filter(|id| !moving.contains(id)).count();
                    let mut next = rest.clone();
                    let moved: Vec<&String> =
                        ids.iter().copied().filter(|id| moving.contains(id)).collect();
                    next.splice(before..before, moved);
                    *drop = (next != ids)
                        .then(|| match rest.get(before) {
                            Some(target) => Some(((*target).clone(), Place::Before)),
                            None => rest.last().map(|target| ((*target).clone(), Place::After)),
                        })
                        .flatten();
                    *line = top_level
                        .get(at)
                        .map(|group| group.1)
                        .or(top_level.last().map(|group| group.2))
                        .unwrap_or_default();
                    cx.notify();
                }
                Drag::Column {
                    id,
                    origin,
                    pointer,
                    started,
                    before,
                    line,
                } => {
                    *pointer = position;
                    if !*started {
                        if f32::from(position.x - origin.x).abs() < 4.0 {
                            return;
                        }
                        *started = true;
                        view.head_press = None;
                        view.open_head = None;
                    }
                    let pinned_end = geometry.columns.clone();
                    let movable: Vec<(usize, &Column)> = columns
                        .iter()
                        .enumerate()
                        .filter(|(_, column)| column.is_data())
                        .collect();
                    let next = movable.iter().position(|&(at, _)| {
                        let (left, width) = pinned_end[at];
                        x < left + width / 2.0
                    });
                    let target = next.map(|at| movable[at].1.id.clone());
                    let own = movable.iter().position(|(_, column)| column.id == *id);
                    let after = own.and_then(|at| movable.get(at + 1)).map(|c| c.1.id.clone());
                    let same = target.as_deref() == Some(id.as_str()) || target == after;
                    *before = (!same).then(|| target.clone());
                    *line = match next {
                        Some(at) => pinned_end[movable[at].0].0,
                        None => movable
                            .last()
                            .map(|&(at, _)| pinned_end[at].0 + pinned_end[at].1)
                            .unwrap_or_default(),
                    };
                    cx.notify();
                }
                Drag::Resize { id, start, width } => {
                    let next = (*width + x - *start).max(width.min(64.0)).round();
                    resize = Some((id.clone(), next));
                }
            }
        });
        if let Some((from, to, value, base)) = apply_select {
            let range = self.between(&from, &to);
            self.table
                .update(cx, |table, cx| table.select(&range, value, Some(&base), cx));
        }
        if let Some((id, width)) = resize {
            self.resize_to(&id, width, cx);
        }
        let _ = window;
    }

    fn resize_to(&self, id: &str, width: f32, cx: &mut App) {
        self.table.update(cx, |table, cx| {
            let mut sizing: BTreeMap<String, f32> = table.sizing().clone();
            sizing.insert(id.to_owned(), width);
            table.set_column_sizing(sizing, cx);
        });
    }

    fn finish_drag(&self, commit: bool, window: &mut Window, cx: &mut App) {
        let Some(drag) = self.view.update(cx, |view, cx| {
            cx.notify();
            view.drag.take()
        }) else {
            return;
        };
        match drag {
            Drag::Select {
                id,
                value,
                base,
                over,
                dragging,
                ..
            } => {
                if !commit {
                    self.table
                        .update(cx, |table, cx| table.select(&[], value, Some(&base), cx));
                } else if dragging {
                    let range = self.between(&id, &over);
                    self.table
                        .update(cx, |table, cx| table.select(&range, value, Some(&base), cx));
                    self.view.update(cx, |view, _| view.anchor = Some(over));
                }
            }
            Drag::Row {
                moving,
                drop: Some((target_id, place)),
                started: true,
                ..
            } if commit => {
                let step = DataTableRowMove {
                    row_ids: moving,
                    target_id,
                    place,
                };
                // 排序中不静默清排序,也不让手柄没反应。
                if self.sorted(cx) {
                    self.prompt(Some(step), cx);
                } else {
                    self.commit_move(step, window, cx);
                }
            }
            Drag::Column {
                id,
                before: Some(before),
                started: true,
                ..
            } if commit => {
                self.table.update(cx, |table, cx| {
                    table.move_column(&id, before.as_deref(), cx)
                });
            }
            Drag::Column { started: false, .. } => {
                // 没拖动:当作点击,打开表头菜单。
                self.view.update(cx, |view, cx| {
                    view.open_head = view.head_press.take();
                    cx.notify();
                });
            }
            _ => {}
        }
    }

    /// 键盘移动列。
    fn move_column_by(&self, id: &str, step: isize, cx: &mut App) {
        let table = self.table.read(cx);
        let movable: Vec<String> = table
            .visible_columns()
            .iter()
            .filter(|column| column.is_data() && !table.pinned().right.contains(&column.id))
            .map(|column| column.id.clone())
            .collect();
        let Some(index) = movable.iter().position(|each| each == id) else {
            return;
        };
        let Some(next) = index.checked_add_signed(step).filter(|&at| at < movable.len()) else {
            return;
        };
        let before = if step < 0 {
            movable.get(next).cloned()
        } else {
            movable.get(index + 2).cloned()
        };
        self.table
            .update(cx, |table, cx| table.move_column(id, before.as_deref(), cx));
    }
}

impl RenderOnce for DataTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| data_table(self, window, cx))
    }
}

struct Layout {
    size: ZxSize,
    align_top: bool,
    tree: bool,
    first_data: Option<usize>,
    /// 紧跟勾选列的那一列。
    after_select: Option<String>,
    editable: bool,
}

/// 勾选列右边的一列。
fn after_select(columns: &[Column]) -> Option<String> {
    let select = columns
        .iter()
        .position(|column| column.helper == Some(Helper::Select))?;
    columns.get(select + 1).map(|column| column.id.clone())
}

fn data_table(props: DataTable, window: &mut Window, cx: &mut App) -> AnyElement {
    let size = resolve_size(props.size, cx);
    let id = props.id.clone();
    let view = window.use_keyed_state("zx-dt-view", cx, |_, _| ViewState::default());
    let grid_state = window.use_keyed_state("zx-dt-grid", cx, |_, _| GridState::default());
    let rows_group = Group::new("zx-dt-rows", window, cx);
    let head_group = Group::new("zx-dt-head", window, cx);
    let table = props.state.clone();
    window
        .use_keyed_state("zx-dt-observe", cx, |_, cx| {
            cx.observe(&table, |_, _, cx| cx.notify())
        });

    let state = table.read(cx);
    let columns = state.visible_columns();
    let pinning = state.pinned().clone();
    let has = |helper: Helper| columns.iter().any(|column| column.helper == Some(helper));
    let selectable = has(Helper::Select);
    let has_handle = has(Helper::Handle);
    let movable_rows = has_handle && props.on_row_reorder.is_some();
    let actions = columns
        .iter()
        .find(|column| column.helper == Some(Helper::Actions))
        .and_then(|column| column.actions.clone());
    let tree = state.has_sub_rows();
    let editable = props.on_cell_edit.is_some() && columns.iter().any(|column| column.editable);
    let focusable = selectable || props.on_row_click.is_some() || movable_rows || tree;
    let hover = props
        .row_hover
        .unwrap_or(focusable || actions.is_some() || has_handle || editable);
    let align_top = match props.cell_align {
        DataTableCellAlign::Top => true,
        DataTableCellAlign::Center => false,
        DataTableCellAlign::Auto => columns
            .iter()
            .any(|column| matches!(state.lines_of(column), Some(Lines::Two | Lines::Wrap))),
    };
    let layout = Layout {
        size,
        align_top,
        tree,
        first_data: columns.iter().position(Column::is_data),
        after_select: after_select(&columns),
        editable,
    };

    let ctx = Rc::new(Ctx {
        table: table.clone(),
        view: view.clone(),
        grid: grid_state.clone(),
        selectable,
        focusable,
        movable_rows,
        on_row_click: props.on_row_click.clone(),
        on_row_reorder: props.on_row_reorder.clone(),
        on_undo: props.on_undo.clone(),
        on_redo: props.on_redo.clone(),
        has_menu: actions.is_some(),
        fill: props.fill,
        shown: RefCell::new(Vec::new()),
    });

    // 编辑期间行序和所在页保持不变,只更新值。
    let nodes: Vec<Node> = match &view.read(cx).held {
        Some(held) => held
            .iter()
            .filter_map(|id| state.node(id).cloned())
            .collect(),
        None => state.page_rows(),
    };
    let loading = props.loading;
    if !loading {
        ctx.shown
            .borrow_mut()
            .extend(nodes.iter().map(|node| node.id.clone()));
    }
    let table_focus = window
        .use_keyed_state("zx-dt-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    table.update(cx, |state, _| state.table_focus = Some(table_focus.clone()));

    update_frame_state(&ctx, &nodes, loading, window, cx);
    install_keys(&ctx, window, cx);

    let state = table.read(cx);
    let all_ids = state.filtered_ids();
    let selected_count = all_ids.iter().filter(|id| state.is_selected(id)).count();
    let all_selected = !all_ids.is_empty() && selected_count == all_ids.len();
    let some_selected = selected_count > 0 && !all_selected;
    let total = state.total();
    let chips_mounted = state.chips_mounted;

    let pins: Vec<Option<Pin>> = columns
        .iter()
        .map(|column| {
            if pinning.left.contains(&column.id) {
                Some(Pin::Start)
            } else if pinning.right.contains(&column.id) {
                Some(Pin::End)
            } else {
                None
            }
        })
        .collect();

    // 表头。
    let header_cells = columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            head_cell(
                &ctx,
                &layout,
                column,
                at,
                HeadState {
                    all_selected,
                    some_selected,
                    total,
                    resizable: props.resize_columns && column.is_data() && column.resizable,
                    movable: props.reorder_columns
                        && column.is_data()
                        && !pinning.right.contains(&column.id),
                    chips_mounted,
                },
                &head_group,
                window,
                cx,
            )
        })
        .collect();
    let mut header = Row::new(0, header_cells);
    header.header = true;
    let mut rows = vec![header];

    let dragged: Vec<String> = match &view.read(cx).drag {
        Some(Drag::Row {
            moving,
            started: true,
            ..
        }) => moving.clone(),
        _ => Vec::new(),
    };

    if loading {
        let count = props
            .loading_rows
            .unwrap_or_else(|| table.read(cx).current_page_size());
        for line in 0..count {
            rows.push(skeleton_row(&ctx, &columns, line, size, window, cx));
        }
    } else if nodes.is_empty() {
        rows.push(empty_row(&props, &ctx, columns.len(), size, cx));
    } else {
        for (index, node) in nodes.iter().enumerate() {
            let in_group = nodes.get(index + 1).is_some_and(|next| next.depth > 0);
            let mut row = body_row(
                &ctx,
                &layout,
                &columns,
                node,
                index,
                in_group,
                &props,
                &rows_group,
                window,
                cx,
            );
            if dragged.contains(&node.id) {
                for cell in &mut row.cells {
                    cell.dim = 0.4;
                }
            }
            rows.push(row);
        }
    }

    // 收起中的子行:原位静态副本。
    let ghosts = ghost_rows(&ctx, &layout, &columns, window, cx);

    let state = table.read(cx);
    let sizing: Vec<Option<f32>> = columns
        .iter()
        .map(|column| state.sizing().get(&column.id).copied())
        .collect();
    let specs = column_specs(&ctx, &layout, &columns, &pins, window, cx);
    let slack = super::model::slack_column(&columns, props.resize_columns);
    let state = table.read(cx);
    let measure_key = {
        use std::hash::{DefaultHasher, Hash as _, Hasher as _};
        let mut hasher = DefaultHasher::new();
        state.derived.layout_key.hash(&mut hasher);
        (
            state.raw_data().len(),
            state.current_page_size(),
            size as u8,
            nodes.iter().any(|node| node.depth > 0),
            // 可编辑时日期列量的是控件,开关编辑要重量。
            layout.editable,
            loading,
        )
            .hash(&mut hasher);
        hasher.finish()
    };
    let flip_epoch = {
        use std::hash::{DefaultHasher, Hash as _, Hasher as _};
        let mut hasher = DefaultHasher::new();
        state.derived.layout_key.hash(&mut hasher);
        view.read(cx).epoch.hash(&mut hasher);
        format!("{:?}", state.open_rows()).hash(&mut hasher);
        hasher.finish()
    };
    // 加载期间沿用按真实行量过的宽度。
    let measure_key = if loading && view.read(cx).measure_key != 0 {
        view.read(cx).measure_key
    } else {
        view.update(cx, |view, _| view.measure_key = measure_key);
        measure_key
    };

    // 拖动落点线与原列压暗。
    let geometry = grid_state.read(cx).geometry.borrow().clone();
    let mut lines = Vec::new();
    let mut column_dim = vec![1.0; columns.len()];
    match &view.read(cx).drag {
        Some(Drag::Row {
            drop: Some(_),
            started: true,
            line,
            ..
        }) => lines.push(Bounds::new(
            point(geometry.viewport.left(), px(line - 1.0)),
            gpui_kit::size(
                geometry.bounds.size.width.min(geometry.viewport.size.width),
                px(1.),
            ),
        )),
        Some(Drag::Column {
            id,
            before,
            started: true,
            line,
            ..
        }) => {
            if before.is_some() {
                let x = line
                    .max(f32::from(geometry.viewport.left()))
                    .min(f32::from(geometry.viewport.right()));
                lines.push(Bounds::new(
                    point(px(x - 1.0), geometry.bounds.top()),
                    gpui_kit::size(px(1.), geometry.bounds.size.height),
                ));
            }
            if let Some(at) = columns.iter().position(|column| column.id == *id) {
                column_dim[at] = 0.4;
            }
        }
        _ => {}
    }

    let (cell_py, _) = cell_padding(size);
    let check = if size == ZxSize::Compact { 14.0 } else { 16.0 };
    let marker = columns
        .iter()
        .position(|column| column.helper == Some(Helper::Select))
        .filter(|&at| pins[at].is_none())
        .map(|column| Marker {
            column,
            inset: 8.0,
            size: check,
            top: cell_py + (line_height(size) - check) / 2.0,
        });

    let background = color(cx.zx().colors().background);
    let column_keys: Vec<u64> = columns.iter().map(|column| key_of(&column.id)).collect();
    let pin_cells = columns.len();
    debug_assert_eq!(pin_cells, pins.len());
    let grid = Grid {
        id: child_id(&id, "layout"),
        state: grid_state.clone(),
        rows,
        ghosts,
        columns: Columns::Measured {
            specs,
            key: measure_key,
            resize: props.resize_columns,
            sizing,
            slack,
        },
        pins,
        column_keys,
        column_dim,
        rows_group: rows_group.clone(),
        head_group: Some(head_group.clone()),
        background,
        decor: Decor {
            edges: true,
            fades: true,
            sticky_header: props.fill,
        },
        epoch: flip_epoch,
        marker,
        lines,
    };

    let palette = cx.zx().colors();
    let (hover_fill, active_fill) = (color(palette.hover), color(palette.active));
    let body = rows_group
        .container()
        .w_full()
        .merge(Merge::new().color(active_fill).fast(matches!(
            view.read(cx).drag,
            Some(Drag::Select { dragging: true, .. })
        )))
        .child(grid);
    let body = if window.last_input_was_touch() || !hover {
        body
    } else {
        body.highlight(
            Highlight::new()
                .color(hover_fill)
                .over_selected()
                .glide_selected(),
        )
    };
    let head_open = view.read(cx).open_head.is_some();
    let dragging_column = matches!(
        view.read(cx).drag,
        Some(Drag::Column { started: true, .. })
    );
    let head = head_group.container().w_full();
    let head = if window.last_input_was_touch() || dragging_column {
        head
    } else {
        head.highlight(
            Highlight::new()
                .color(if head_open { active_fill } else { hover_fill })
                .over_selected()
                .glide_selected(),
        )
    };
    let content = head.child(body);

    let scroll = view.read(cx).scroll.clone();
    let viewport = div()
        .id("zx-dt-viewport")
        .w_full()
        .min_w_0()
        .track_scroll(&scroll)
        .map(|viewport| {
            if props.fill {
                viewport.flex_1().min_h_0().overflow_scroll()
            } else {
                viewport.overflow_x_scroll()
            }
        })
        .map(|mut viewport| {
            viewport.style().restrict_scroll_to_axis = Some(true);
            viewport
        })
        // 内层随表格的最小宽撑开:gpui 只按直接子元素算可滚动的范围。
        .flex()
        .items_start()
        .child(div().flex_1().flex().flex_col().child(content));

    // 右键与 Shift+F10 打开当前行的操作。
    let viewport: AnyElement = match &actions {
        Some(actions) => {
            let menu_row = view.read(cx).menu_row.clone();
            let items = menu_row
                .as_ref()
                .and_then(|id| table.read(cx).node(id))
                .map(|node| actions(&*node.row))
                .unwrap_or_default();
            let mut content = ContextMenuContent::new().width(px(224.));
            for item in menu_items(items) {
                content = content.child(item);
            }
            let anchor = ctx.clone();
            let closed = view.clone();
            ContextMenu::new("zx-dt-context")
                .size(size)
                .content(content)
                .on_open_change(move |open, _, cx| {
                    if !open {
                        closed.update(cx, |view, cx| {
                            view.menu_row = None;
                            cx.notify();
                        });
                    }
                })
                .child(
                    ContextMenuTrigger::new("zx-dt-context-area")
                        .when(props.fill, |area| {
                            area.flex_1().min_h_0().flex().flex_col()
                        })
                        .key_anchor(move |_, cx| {
                            let id = anchor.view.read(cx).focused_row.clone()?;
                            let geometry = anchor.grid.read(cx).geometry.borrow().clone();
                            let (top, height) = geometry.row(key_of(&id))?;
                            anchor.view.update(cx, |view, cx| {
                                view.menu_row = Some(id);
                                cx.notify();
                            });
                            // 键盘打开:贴着行的下缘(同 React 的 ContextMenu)。
                            Some(point(geometry.viewport.left() + px(8.), px(top + height)))
                        })
                        .child(viewport),
                )
                .into_any_element()
        }
        None => viewport.into_any_element(),
    };

    let prompt_open = view.read(cx).prompt.is_some();
    let dialog = movable_rows.then(|| sort_dialog(&ctx, prompt_open));
    let ghost = drag_ghost(&ctx, &layout, &columns, window, cx);
    // 按过编辑器的下一次松手把整格滚进来。挂在窗口上:文本框按下后会独占指针,单元格收不到。
    let release = layout.editable.then(|| {
        let ctx = ctx.clone();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                    if !phase.capture() {
                        return;
                    }
                    let pressed = ctx.view.update(cx, |view, _| view.pressed_editor.take());
                    if let Some(at) = pressed {
                        ctx.reveal_column(at, window, cx);
                    }
                });
            },
        )
        .absolute()
        .size_0()
    });
    let dragging = view.read(cx).drag.is_some();
    let listeners = dragging.then(|| {
        let ctx = ctx.clone();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moving = ctx.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase.bubble() {
                        moving.pointer_move(event.position, window, cx);
                    }
                });
                let up = ctx.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                    if phase.capture() {
                        up.finish_drag(true, window, cx);
                    }
                });
            },
        )
        .absolute()
        .size_0()
    });
    let grabbing = matches!(
        view.read(cx).drag,
        Some(Drag::Row { started: true, .. } | Drag::Column { started: true, .. })
    );

    // 选择栏与搜索框要用的位置和行焦点。
    let (first_focus, stop_focus) = {
        let view = view.read(cx);
        let shown = ctx.shown.borrow();
        let first = shown.first().and_then(|id| view.rows.get(id)).cloned();
        let stop = view
            .stop
            .as_ref()
            .filter(|stop| shown.contains(stop))
            .and_then(|stop| view.rows.get(stop))
            .cloned();
        (first.clone(), stop.or(first))
    };
    let bounds = table.update(cx, |state, _| {
        state.first_focus = first_focus;
        state.stop_focus = stop_focus;
        state.bounds.clone()
    });
    let observer = table.clone();
    let measure = canvas(
        move |area, window, cx| {
            if bounds.replace(area) != area {
                observer.update(cx, |_, cx| cx.notify());
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();

    let root_ctx = ctx.clone();
    let leave_view = view.clone();
    div()
        .id(id)
        .role(if focusable {
            if tree { Role::TreeGrid } else { Role::Grid }
        } else {
            Role::Table
        })
        .when_some(props.label.clone(), |root, label| root.aria_label(label))
        .debug_selector(|| "zx-data-table".into())
        .track_focus(&table_focus.clone().tab_stop(false))
        .relative()
        .w_full()
        .min_w_0()
        .when(props.fill, |root| root.flex().flex_col().flex_1().min_h_0())
        .on_hover(move |over, _, cx| {
            if !over {
                leave_view.update(cx, |view, _| view.hovered = None);
            }
        })
        .on_key_down(move |event, window, cx| {
            let key = &event.keystroke;
            if root_ctx.selection_key(key, cx) || root_ctx.history_key(key, window, cx) {
                cx.stop_propagation();
            }
        })
        .child(viewport)
        .child(measure)
        // 表宽超出时滚轮归应用(web 预览默认交给页面)。
        .child(wheel_area(&scroll))
        .children(listeners)
        .children(release)
        .children(ghost)
        // 拖动中盖住整个窗口:别的行不亮、别处的 tooltip 不弹,指针停在哪都是抓取手势。
        // 拖动本身走窗口级监听,不受遮挡影响。
        .children(grabbing.then(|| {
            let viewport = window.viewport_size();
            deferred(
                anchored().position(point(px(0.), px(0.))).child(
                    div()
                        .debug_selector(|| "zx-dt-drag-mask".into())
                        .w(viewport.width)
                        .h(viewport.height)
                        .occlude()
                        .cursor(CursorStyle::ClosedHand),
                ),
            )
        }))
        .children(dialog)
        .into_any_element()
}

/// 每帧维护:编辑冻结行序、行焦点跟高亮、子行开合、加载交接。
fn update_frame_state(
    ctx: &Rc<Ctx>,
    nodes: &[Node],
    loading: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let view = ctx.view.read(cx);
    let editing = view
        .edits
        .iter()
        .find(|(_, focus)| focus.contains_focused(window, cx))
        .map(|(key, _)| key.clone());
    let focused_row = view
        .rows
        .iter()
        .find(|(_, focus)| focus.is_focused(window))
        .map(|(id, _)| id.clone());
    let holding = view.holding.clone();
    let order: Vec<String> = nodes.iter().map(|node| node.id.clone()).collect();

    match (&editing, &holding) {
        (Some(cell), _) if holding.as_ref() != Some(cell) => {
            let cell = cell.clone();
            ctx.view.update(cx, |view, cx| {
                // 焦点换到另一个单元格:上一次编辑结束,行先归位再按现在的顺序冻结。
                if view.holding.take().is_some() {
                    view.held = None;
                    view.epoch += 1;
                } else {
                    view.held = Some(order);
                }
                view.holding = Some(cell);
                view.release = None;
                cx.notify();
            });
        }
        (None, Some(_)) if view_release_pending(ctx, cx) => {}
        (None, Some(_)) => {
            // 弹层关闭把焦点还给触发器需要一点时间。
            let view = ctx.view.clone();
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(60))
                    .await;
                let _ = view.update(cx, |view, cx| {
                    view.holding = None;
                    view.held = None;
                    view.release = None;
                    view.epoch += 1;
                    cx.notify();
                });
            });
            ctx.view.update(cx, |view, _| view.release = Some(task));
        }
        (Some(_), Some(_)) => {
            ctx.view.update(cx, |view, _| {
                view.release = None;
                if view.held.is_none() {
                    view.held = Some(order);
                }
            });
        }
        _ => {}
    }

    // 子行开合。
    let subrows: Vec<(String, f32, f32)> = {
        let geometry = ctx.grid.read(cx).geometry.borrow().clone();
        nodes
            .iter()
            .filter(|node| node.depth > 0)
            .map(|node| {
                let (top, height) = geometry.row(key_of(&node.id)).unwrap_or_default();
                (
                    node.id.clone(),
                    top - f32::from(geometry.bounds.top()),
                    height,
                )
            })
            .collect()
    };
    let now = cx.background_executor().now();
    ctx.view.update(cx, |view, cx| {
        if view.focused_row != focused_row {
            view.focused_row = focused_row;
        }
        let before: HashSet<&String> = view.subrows.iter().map(|row| &row.0).collect();
        let current: HashSet<&String> = subrows.iter().map(|row| &row.0).collect();
        let revealed: Vec<String> = subrows
            .iter()
            .filter(|row| !before.contains(&row.0))
            .map(|row| row.0.clone())
            .collect();
        let gone: Vec<(String, f32, f32)> = view
            .subrows
            .iter()
            .filter(|row| !current.contains(&row.0) && row.2 > 0.0)
            .cloned()
            .collect();
        if !cx.reduce_motion() {
            let count = revealed.len() as f32;
            for (at, id) in revealed.into_iter().enumerate() {
                let mut tween = Tween::new(0.0, cx);
                tween.set(
                    1.0,
                    Timing {
                        duration: Spring::MODERATE.exit,
                        curve: Timing::COLOR.curve,
                    },
                    cx,
                );
                view.reveal
                    .insert(id, (tween, at as f32 / count, 1.0 / count));
            }
            if !gone.is_empty() {
                let mut tween = Tween::new(1.0, cx);
                tween.set(
                    0.0,
                    Timing {
                        duration: Spring::MODERATE.exit,
                        curve: Timing::COLOR.curve,
                    },
                    cx,
                );
                view.fold = Some((gone, tween));
            }
        }
        view.subrows = subrows;

        // 骨架换成数据。
        if loading {
            view.loading_since.get_or_insert(now);
            view.loaded_at = None;
        } else if let Some(since) = view.loading_since.take()
            && now.duration_since(since) > Spring::SLOW.exit
        {
            view.loaded_at = Some(now);
        }
    });

    // 键盘焦点带着高亮走。
    if window.last_input_was_keyboard()
        && let Some(id) = ctx.view.read(cx).focused_row.clone()
        && let Some(index) = ctx.index_of(&id)
    {
        let group = Group::new("zx-dt-rows", window, cx);
        group.set_active(Some(index), cx);
    }
}

fn is_pinned(pinning: &DataTablePinning, column: &str) -> bool {
    pinning.left.iter().chain(&pinning.right).any(|id| id == column)
}

fn view_release_pending(ctx: &Ctx, cx: &App) -> bool {
    ctx.view.read(cx).release.is_some()
}

/// 悬停即响应按键、拖动中的 `Esc`、指针在表上时的 `⌘A`。
fn install_keys(ctx: &Rc<Ctx>, window: &mut Window, cx: &mut App) {
    let handle = window.window_handle();
    let weak_ctx = ctx.clone();
    let subscription = cx.intercept_keystrokes(move |event, window, cx| {
        if window.window_handle() != handle {
            return;
        }
        let ctx = &weak_ctx;
        let key = &event.keystroke;
        if ctx.view.read(cx).drag.is_some() {
            if key.key == "escape" {
                cx.stop_propagation();
                ctx.finish_drag(false, window, cx);
            }
            return;
        }
        if window.focused(cx).is_some() {
            return;
        }
        let hovered = ctx.view.read(cx).hovered.clone();
        let Some(id) = hovered else { return };
        if !ctx.focusable {
            if ctx.selection_key(key, cx) {
                cx.stop_propagation();
            }
            return;
        }
        let used = matches!(
            key.key.as_str(),
            "up" | "down" | "home" | "end" | "x" | "enter" | "space" | "escape" | "left" | "right"
        ) || ((key.modifiers.platform || key.modifiers.control)
            && matches!(key.key.as_str(), "a" | "z" | "y"));
        if used {
            ctx.focus_row(&id, window, cx);
            if ctx.row_key(&id, true, key, window, cx) {
                cx.stop_propagation();
            }
        }
    });
    ctx.view
        .update(cx, |view, _| view.keys = Some(subscription));
}

/* ── 表头 ── */

struct HeadState {
    all_selected: bool,
    some_selected: bool,
    total: usize,
    resizable: bool,
    movable: bool,
    chips_mounted: bool,
}

/// 单元格左右内边距。
fn cell_insets(layout: &Layout, column: &Column) -> (f32, f32) {
    let px_ = cell_padding(layout.size).1;
    match column.helper {
        Some(Helper::Select) => (8.0, 4.0),
        Some(Helper::Handle) => (4.0, 0.0),
        Some(Helper::Actions) => (4.0, 4.0),
        None if layout.after_select.as_ref() == Some(&column.id) => (8.0, px_),
        None => (px_, px_),
    }
}

/// 整格内容盒。
fn cell_frame(layout: &Layout, align: TableAlign, column: &Column) -> gpui_kit::Div {
    let py = cell_padding(layout.size).0;
    let numeric = matches!(column.kind, Some(ColumnType::Number | ColumnType::Date));
    let (left, right) = cell_insets(layout, column);
    div()
        .when(numeric, |cell| cell.font_features(tabular_nums()))
        .relative()
        .w_full()
        .h_full()
        .min_w_0()
        .flex()
        .flex_col()
        .py(px(py))
        .pl(px(left))
        .pr(px(right))
        .map(|cell| {
            if layout.align_top {
                cell.justify_start()
            } else {
                cell.justify_center()
            }
        })
        .map(|cell| match align {
            TableAlign::Start => cell,
            TableAlign::Center => cell.text_center(),
            TableAlign::End => cell.text_right(),
        })
        .zx_text(TextRole::Body, layout.size)
}

#[allow(clippy::too_many_arguments)]
fn head_cell(
    ctx: &Rc<Ctx>,
    layout: &Layout,
    column: &Column,
    at: usize,
    head: HeadState,
    head_group: &Group,
    window: &mut Window,
    cx: &mut App,
) -> Cell {
    let size = layout.size;
    let key = column.id.clone();
    let cell_id = ElementId::Name(format!("zx-dt-head-{key}").into());
    if let Some(helper) = column.helper {
        let mut frame = cell_frame(layout, TableAlign::Start, column);
        if helper == Helper::Select {
            let focus = ctx.view.update(cx, |view, cx| {
                view.heads
                    .entry(key.clone())
                    .or_insert_with(|| cx.focus_handle())
                    .clone()
            });
            // 焦点在框上时也要看得见,否则键盘用户对着空白按键。
            let visible = head.all_selected
                || head.some_selected
                || focus.is_focused(window)
                || head_group.active(cx).is_some()
                || ctx.view.read(cx).hovered.as_deref() == Some("");
            let label = format!(
                "{} all {}",
                if head.all_selected {
                    "Unselect"
                } else {
                    "Select"
                },
                head.total
            );
            let table = ctx.table.clone();
            let hovering = ctx.view.clone();
            frame = frame.child(
                line_box(size, TableAlign::Start)
                    .id("zx-dt-select-all")
                    .on_hover(move |over, _, cx| {
                        hovering.update(cx, |view, cx| {
                            view.hovered = over.then(String::new);
                            cx.notify();
                        })
                    })
                    .child(
                        Tooltip::new("zx-dt-select-all-tip")
                            .content(label)
                            .hoverable(false)
                            .child(
                                div()
                                    .id("zx-dt-select-all-box")
                                    .opacity(if visible { 1.0 } else { 0.0 })
                                    // 框自己吃掉点击,回调要挂在它身上,指针和 `Space` 才都能到。
                                    .child(
                                        Checkbox::new("zx-dt-select-all-check")
                                            .size(size)
                                            .checked(head.all_selected)
                                            .indeterminate(head.some_selected)
                                            .aria_label("Select all rows")
                                            .track_focus(&focus)
                                            .on_checked_change(move |next, _, cx| {
                                                table.update(cx, |table, cx| {
                                                    if next {
                                                        table.select_all(cx)
                                                    } else {
                                                        table.clear_selection(cx)
                                                    }
                                                })
                                            }),
                                    ),
                            ),
                    ),
            );
        }
        let mut cell = Cell::new(frame.id(cell_id));
        cell.rule = helper == Helper::Actions;
        return cell;
    }

    let table = ctx.table.read(cx);
    let sort = table.sort().iter().find(|sort| sort.id == column.id).cloned();
    let sortable = column.sortable;
    let filterable = column.filterable && head.chips_mounted;
    let movable_ids: Vec<String> = table
        .visible_columns()
        .iter()
        .filter(|each| each.is_data() && !table.pinned().right.contains(&each.id))
        .map(|each| each.id.clone())
        .collect();
    let position = movable_ids.iter().position(|each| *each == column.id);
    let pinnable = table.pinning_enabled()
        && column.pinnable
        && !table.pinned().right.contains(&column.id);
    let frozen: Vec<&String> = table
        .pinned()
        .left
        .iter()
        .filter(|id| movable_ids.contains(id))
        .collect();
    let last_frozen = frozen.last().is_some_and(|id| **id == column.id);
    let hoverable = head.movable || sortable || filterable || pinnable;
    let open = ctx.view.read(cx).open_head.as_deref() == Some(column.id.as_str());
    let palette = cx.zx().colors();
    let (foreground, muted, ring) = (
        color(palette.foreground),
        color(palette.muted_foreground),
        color(palette.focus_ring),
    );
    let lit = sort.is_some()
        || open
        || (hoverable && head_group.active(cx) == Some(at));
    let label: SharedString = column
        .header
        .clone()
        .unwrap_or_else(|| column.label_text())
        .into();

    // 排序箭头:淡入,降序转 180°。
    let arrow = sortable.then(|| {
        let shown = window.use_keyed_state(
            ElementId::Name(format!("zx-dt-sort-{key}").into()),
            cx,
            |_, cx| Tween::new(if sort.is_some() { 1.0 } else { 0.0 }, cx),
        );
        let target = if sort.is_some() { 1.0 } else { 0.0 };
        let alpha = shown.update(cx, |tween, cx| {
            tween.set(target, Timing::COLOR, cx);
            tween.step(cx)
        });
        if !shown.read(cx).is_resting() {
            window.request_animation_frame();
        }
        let down = sort.as_ref().is_some_and(|sort| sort.desc);
        div()
            .flex_none()
            .size(px(14.))
            .opacity(alpha)
            .text_color(foreground)
            .child(
                glyph(Glyph::ArrowUp)
                    .rotate(if down { 180.0 } else { 0.0 })
                    .size(px(14.)),
            )
    });
    let content = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .h(px(line_height(size)))
        .whitespace_nowrap()
        .map(|content| match column.align {
            TableAlign::Start => content,
            TableAlign::Center => content.justify_center(),
            TableAlign::End => content.justify_end(),
        })
        .children(column.icon.map(|icon| {
            div()
                .flex_none()
                .child(glyph(icon).size(px(14.)))
        }))
        .child(div().min_w_0().truncate().child(label.clone()))
        .children(arrow);

    let focus = ctx
        .view
        .update(cx, |view, cx| {
            view.heads
                .entry(key.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        })
        .tab_stop(hoverable);
    let focused = focus.is_focused(window) && window.last_input_was_keyboard();
    let mut frame = cell_frame(layout, column.align, column)
        .zx_weight(Weight::Semibold)
        .text_color(if lit { foreground } else { muted })
        .child(content);
    if focused {
        let radius = cx.zx().radii().item;
        frame = frame.child(
            div()
                .absolute()
                .inset_0()
                .border_1()
                .border_color(ring)
                .rounded(px(radius)),
        );
    }

    let element: AnyElement = if hoverable {
        let mut menu = DropdownContent::new()
            .width(px(208.))
            .align(Align::Start)
            .side_offset(px(2.));
        let set_sort = |desc: bool| {
            let table = ctx.table.clone();
            let id = key.clone();
            move |_: &mut Window, cx: &mut App| {
                table.update(cx, |table, cx| {
                    table.set_sorting(
                        vec![DataTableSort {
                            id: id.clone(),
                            desc,
                        }],
                        cx,
                    )
                })
            }
        };
        if sortable {
            menu = menu
                .child(
                    MenuItem::new("asc")
                        .label("Sort ascending")
                        .icon(Glyph::ArrowUp)
                        .on_select(set_sort(false)),
                )
                .child(
                    MenuItem::new("desc")
                        .label("Sort descending")
                        .icon(Glyph::ArrowDown)
                        .on_select(set_sort(true)),
                );
            if sort.is_some() {
                let table = ctx.table.clone();
                let id = key.clone();
                menu = menu.child(
                    MenuItem::new("clear")
                        .label("Clear sort")
                        .icon(Glyph::Close)
                        .on_select(move |_, cx| {
                            table.update(cx, |table, cx| {
                                let next = table
                                    .sort()
                                    .iter()
                                    .filter(|sort| sort.id != id)
                                    .cloned()
                                    .collect();
                                table.set_sorting(next, cx);
                            })
                        }),
                );
            }
        }
        if filterable {
            let table = ctx.table.clone();
            let id = key.clone();
            menu = menu.child(
                MenuItem::new("filter")
                    .label("Filter")
                    .icon(Glyph::Filter)
                    .on_select(move |_, cx| {
                        table.update(cx, |table, cx| {
                            if table.filters().iter().any(|filter| filter.id == id) {
                                table.set_filters_hidden(false, cx);
                                table.request_filter(Some(id.clone()), cx);
                            } else {
                                table.add_filter(&id, cx);
                            }
                        })
                    }),
            );
        }
        if head.movable {
            for (value, label, icon, arrow, step) in [
                ("left", "Move left", Glyph::ArrowLeft, "arrowleft", -1isize),
                ("right", "Move right", Glyph::ArrowRight, "arrowright", 1),
            ] {
                let ctx = ctx.clone();
                let id = key.clone();
                let blocked = position.is_none_or(|at| {
                    if step < 0 {
                        at == 0
                    } else {
                        at + 1 >= movable_ids.len()
                    }
                });
                menu = menu.child(
                    MenuItem::new(value)
                        .label(label)
                        .icon(icon)
                        .shortcut(KbdKeys::from(format!("alt+{arrow}")))
                        .disabled(blocked)
                        .on_select(move |_, cx| ctx.move_column_by(&id, step, cx)),
                );
            }
        }
        if pinnable {
            let table = ctx.table.clone();
            let id = key.clone();
            menu = menu.child(
                MenuItem::new("freeze")
                    .label(if last_frozen {
                        "Unfreeze columns"
                    } else {
                        "Freeze up to here"
                    })
                    .icon(Glyph::Sidebar)
                    .on_select(move |_, cx| {
                        table.update(cx, |table, cx| {
                            let visible = table.visible_columns();
                            let end = visible.iter().position(|each| each.id == id);
                            let left = visible
                                .iter()
                                .enumerate()
                                .filter(|(at, each)| {
                                    if last_frozen {
                                        matches!(
                                            each.helper,
                                            Some(Helper::Handle | Helper::Select)
                                        )
                                    } else {
                                        end.is_some_and(|end| *at <= end)
                                    }
                                })
                                .map(|(_, each)| each.id.clone())
                                .collect();
                            let right = table.pinned().right.clone();
                            table.set_column_pinning(
                                super::model::DataTablePinning { left, right },
                                cx,
                            );
                        })
                    }),
            );
        }

        let open_view = ctx.view.clone();
        let open_id = key.clone();
        let press_view = ctx.view.clone();
        let press_id = key.clone();
        let movable = head.movable;
        let key_ctx = ctx.clone();
        let key_id = key.clone();
        let shift_table = ctx.table.clone();
        let shift_id = key.clone();
        div()
            .id(cell_id)
            .w_full()
            .h_full()
            .on_key_down(move |event, window, cx| {
                let keystroke = &event.keystroke;
                match keystroke.key.as_str() {
                    "left" | "right" if keystroke.modifiers.alt && movable => {
                        cx.stop_propagation();
                        key_ctx.move_column_by(
                            &key_id,
                            if keystroke.key == "left" { -1 } else { 1 },
                            cx,
                        );
                    }
                    // 多列排序:trigger 不接带修饰键的回车,菜单不会打开。
                    "enter" if keystroke.modifiers.shift && sortable => {
                        cx.stop_propagation();
                        key_ctx.table.update(cx, |table, cx| {
                            table.set_sorting(cycle_sort(table.sort(), &key_id), cx)
                        });
                    }
                    "down" if !keystroke.modifiers.alt && key_ctx.focusable => {
                        let first = key_ctx.shown.borrow().first().cloned();
                        if let Some(first) = first {
                            cx.stop_propagation();
                            key_ctx.focus_row(&first, window, cx);
                        }
                    }
                    _ => {}
                }
            })
            // Shift + 点击或回车:多列排序,不开菜单。
            .when(sortable, |cell| {
                cell.capture_any_mouse_down(move |event, window, cx| {
                    if event.button == MouseButton::Left && event.modifiers.shift {
                        cx.stop_propagation();
                        window.prevent_default();
                        shift_table.update(cx, |table, cx| {
                            table.set_sorting(cycle_sort(table.sort(), &shift_id), cx)
                        });
                    }
                })
            })
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .capture_any_mouse_down(move |event, _, cx| {
                if event.button == MouseButton::Left && movable && !event.modifiers.shift {
                    press_view.update(cx, |view, cx| {
                        view.head_press = Some(press_id.clone());
                        view.drag = Some(Drag::Column {
                            id: press_id.clone(),
                            origin: event.position,
                            pointer: event.position,
                            started: false,
                            before: None,
                            line: 0.0,
                        });
                        cx.notify();
                    });
                }
            })
            .child(
                DropdownMenu::new(ElementId::Name(format!("zx-dt-menu-{key}").into()))
                    .size(size)
                    .open(open)
                    .on_open_change(move |open, _, cx| {
                        open_view.update(cx, |view, cx| {
                            // 按下可移动表头时等松手,免得拖动前闪一下菜单。
                            if open && view.head_press.is_some() {
                                return;
                            }
                            view.open_head = open.then(|| open_id.clone());
                            cx.notify();
                        })
                    })
                    .trigger_focus(&focus)
                    // 触发器占满整格,右对齐与居中的表头才对得上单元格。
                    .fill_trigger()
                    .child(DropdownTrigger::element(frame.w_full().h_full()))
                    .child(menu),
            )
            .into_any_element()
    } else {
        frame.w_full().h_full().id(cell_id).into_any_element()
    };
    let element = if head.resizable {
        let resizer = resize_handle(ctx, column, window, cx);
        div()
            .relative()
            .w_full()
            .h_full()
            .child(element)
            .child(resizer)
            .into_any_element()
    } else {
        element
    };
    let mut cell = Cell::new(element);
    cell.hover = hoverable.then_some(at);
    cell
}

/// 右缘 8px 的调宽条:拖动、`← →`、双击复位。
fn resize_handle(
    ctx: &Rc<Ctx>,
    column: &Column,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = column.id.clone();
    let focus = ctx.view.update(cx, |view, cx| {
        view.resizers
            .entry(id.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone()
    });
    let hovered = window.use_keyed_state(
        ElementId::Name(format!("zx-dt-resize-{id}").into()),
        cx,
        |_, _| false,
    );
    let dragging = matches!(&ctx.view.read(cx).drag, Some(Drag::Resize { id: each, .. }) if *each == id);
    let focused = focus.is_focused(window) && window.last_input_was_keyboard();
    let palette = cx.zx().colors();
    let tone = if *hovered.read(cx) || dragging {
        color(palette.accent)
    } else if focused {
        color(palette.focus_ring)
    } else {
        gpui_kit::transparent_black()
    };
    let width_of = {
        let ctx = ctx.clone();
        let id = id.clone();
        move |cx: &App| {
            let columns = ctx.table.read(cx).visible_columns();
            let at = columns.iter().position(|column| column.id == id)?;
            ctx.grid
                .read(cx)
                .geometry
                .borrow()
                .columns
                .get(at)
                .map(|c| c.1)
        }
    };
    let press = ctx.clone();
    let press_id = id.clone();
    let press_width = width_of.clone();
    let keys = ctx.clone();
    let key_id = id.clone();
    div()
        .id(ElementId::Name(format!("zx-dt-resizer-{id}").into()))
        .role(Role::Splitter)
        .aria_label(format!("Resize {}", column.label_text()))
        .debug_selector(move || format!("zx-dt-resizer-{id}"))
        .track_focus(&focus.tab_stop(true))
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(px(8.))
        .flex()
        .justify_center()
        .cursor_col_resize()
        .on_hover(move |over, _, cx| {
            hovered.update(cx, |state, cx| {
                *state = *over;
                cx.notify();
            })
        })
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
            if event.click_count > 1 {
                press.table.update(cx, |table, cx| {
                    let mut sizing = table.sizing().clone();
                    sizing.remove(&press_id);
                    table.set_column_sizing(sizing, cx);
                });
                return;
            }
            let Some(width) = press_width(cx) else { return };
            press.view.update(cx, |view, cx| {
                view.head_press = None;
                view.drag = Some(Drag::Resize {
                    id: press_id.clone(),
                    start: f32::from(event.position.x),
                    width,
                });
                cx.notify();
            });
        })
        .on_click(|_, _, cx| cx.stop_propagation())
        .on_key_down(move |event, _, cx| {
            let keystroke = &event.keystroke;
            if keystroke.modifiers.modified() {
                return;
            }
            let delta = match keystroke.key.as_str() {
                "left" => -16.0,
                "right" => 16.0,
                _ => return,
            };
            cx.stop_propagation();
            if let Some(width) = width_of(cx) {
                keys.resize_to(&key_id, (width + delta).max(width.min(64.0)), cx);
            }
        })
        .child(div().w(px(1.)).h_full().bg(tone))
        .into_any_element()
}

/* ── 表体 ── */

fn menu_items(actions: Vec<super::model::RowAction>) -> Vec<MenuItem> {
    actions
        .into_iter()
        .map(|action| {
            let on_select = action.on_select.clone();
            let mut item = MenuItem::new(action.label.clone())
                .label(action.label.clone())
                .destructive(action.destructive)
                .disabled(action.disabled)
                .on_select(move |window, cx| on_select(window, cx));
            if let Some(icon) = action.icon {
                item = item.icon(icon);
            }
            item
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn body_row(
    ctx: &Rc<Ctx>,
    layout: &Layout,
    columns: &[Column],
    node: &Node,
    index: usize,
    in_group: bool,
    props: &DataTable,
    rows_group: &Group,
    window: &mut Window,
    cx: &mut App,
) -> Row {
    let size = layout.size;
    let id = node.id.clone();
    let table = ctx.table.read(cx);
    let selected = table.is_selected(&id);
    let expandable = !node.children.is_empty();
    let expanded = expandable && table.open_rows().contains(&id);
    let partial = !selected && expandable && {
        let mut ids = Vec::new();
        super::model::subtree_ids(node, &mut ids);
        ids.iter().any(|each| table.is_selected(each))
    };
    let view = ctx.view.read(cx);
    let highlighted = rows_group.active(cx) == Some(index);
    let focused = view.focused_row.as_deref() == Some(id.as_str());
    let menu_open = view.menu_row.as_deref() == Some(id.as_str());
    let button_menu = view.button_menu.as_deref() == Some(id.as_str());
    // 指针在选择格上任意处、键盘焦点在本行时,勾选框描边加深。
    let box_lit = view.box_over.as_deref() == Some(id.as_str())
        || focused && window.last_input_was_keyboard();
    let is_stop = match &view.stop {
        Some(stop) if ctx.index_of(stop).is_some() => *stop == id,
        _ => index == 0,
    };
    // 加载刚结束:内容淡入、骨架淡出。
    let since_loaded = view.loaded_at.map(|at| cx.background_executor().now().duration_since(at));

    let cells = columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let cell_key = format!("{id}\u{1f}{}", column.id);
            let cell_id = ElementId::Name(format!("zx-dt-cell-{cell_key}").into());
            let align = column.align;
            let mut frame = cell_frame(layout, align, column);
            let mut probe = None;
            let mut content_id = None;
            match column.helper {
                Some(Helper::Select) => {
                    let visible = selected || partial || highlighted || focused || button_menu;
                    let tip = if selected { "Unselect" } else { "Select" };
                    frame = frame.child(
                        line_box(size, TableAlign::Start).child(
                            Tooltip::new(ElementId::Name(format!("{cell_key}-tip").into()))
                                .content(tip)
                                .shortcut(KbdKeys::from("x"))
                                .hoverable(false)
                                .child(
                                    div()
                                        .id(ElementId::Name(format!("{cell_key}-box").into()))
                                        .opacity(if visible { 1.0 } else { 0.0 })
                                        .child(
                                            Checkbox::new(ElementId::Name(
                                                format!("{cell_key}-check").into(),
                                            ))
                                            .size(size)
                                            .checked(selected)
                                            .indeterminate(partial)
                                            .lit(box_lit)
                                            .aria_label("Select row"),
                                        ),
                                ),
                        ),
                    );
                }
                Some(Helper::Handle) => {
                    if ctx.movable_rows && node.depth == 0 {
                        let visible = highlighted || focused || button_menu;
                        let muted = color(cx.zx().colors().muted_foreground);
                        let check = if size == ZxSize::Compact { 14.0 } else { 16.0 };
                        frame = frame.child(
                            line_box(size, TableAlign::Center).child(
                                Tooltip::new(ElementId::Name(format!("{cell_key}-tip").into()))
                                    .content("Drag to move")
                                    .shortcut(KbdKeys::from("alt+arrowup+arrowdown"))
                                    .hoverable(false)
                                    .child(
                                        div()
                                            .id(ElementId::Name(
                                                format!("{cell_key}-grip").into(),
                                            ))
                                            .flex()
                                            .justify_center()
                                            .w(px(16.))
                                            .text_color(muted)
                                            .cursor(CursorStyle::OpenHand)
                                            .opacity(if visible { 1.0 } else { 0.0 })
                                            .child(glyph(Glyph::Grip).size(px(check))),
                                    ),
                            ),
                        );
                    }
                }
                Some(Helper::Actions) => {
                    let actions = column
                        .actions
                        .as_ref()
                        .map(|actions| actions(&*node.row))
                        .unwrap_or_default();
                    let mut menu = DropdownContent::new().width(px(224.)).align(Align::End);
                    for item in menu_items(actions) {
                        menu = menu.child(item);
                    }
                    let button = if size == ZxSize::Compact {
                        ButtonSize::IconCompact
                    } else {
                        ButtonSize::Icon
                    };
                    let label = column.label.clone().unwrap_or_else(|| "Row actions".into());
                    let (menu_view, menu_id) = (ctx.view.clone(), id.clone());
                    frame = frame.child(
                        line_box(size, TableAlign::End).child(
                            DropdownMenu::new(ElementId::Name(format!("{cell_key}-menu").into()))
                                .size(size)
                                // 菜单开着的行保持底色。
                                .on_open_change(move |open, _, cx| {
                                    menu_view.update(cx, |view, cx| {
                                        view.menu_row = open.then(|| menu_id.clone());
                                        view.button_menu = view.menu_row.clone();
                                        cx.notify();
                                    })
                                })
                                .child(DropdownTrigger::new(
                                    Button::new(ElementId::Name(
                                        format!("{cell_key}-actions").into(),
                                    ))
                                    .variant(ButtonVariant::Ghost)
                                    .size(button)
                                    .label(label)
                                    .child(glyph(Glyph::Dots).size(px(size.sizes().icon))),
                                ))
                                .child(menu),
                        ),
                    );
                }
                None => {
                    let lines = ctx.table.read(cx).lines_of(column);
                    let editing = column.editable && layout.editable;
                    let width = ctx
                        .grid
                        .read(cx)
                        .geometry
                        .borrow()
                        .columns
                        .get(at)
                        .map_or(0.0, |c| c.1)
                        - (cell_insets(layout, column).0 + cell_insets(layout, column).1);
                    let content: AnyElement = if editing {
                        let focus = ctx.view.update(cx, |view, cx| {
                            view.edits
                                .entry((id.clone(), column.id.clone()))
                                .or_insert_with(|| cx.focus_handle())
                                .clone()
                        });
                        // 键盘走进编辑器时把整格滚进来;指针按下的要等松手(见单元格上的监听)。
                        if window.last_input_was_keyboard() {
                            let key = (id.clone(), column.id.clone());
                            let inside = focus.contains_focused(window, cx);
                            let seen = ctx.view.read(cx).revealed.as_ref() == Some(&key);
                            if inside != seen {
                                ctx.view.update(cx, |view, _| {
                                    view.revealed = inside.then_some(key);
                                });
                                if inside && !is_pinned(ctx.table.read(cx).pinned(), &column.id) {
                                    ctx.reveal_column(at, window, cx);
                                }
                            }
                        }
                        // 列宽按只读的样子量;日期控件的写法比只读长(带星期),量它自己。
                        probe = (column.kind != Some(ColumnType::Date))
                            .then(|| display(column, &*node.row, lines, size, None, window, cx));
                        let on_edit = props.on_cell_edit.clone();
                        let row = node.row.clone();
                        let row_id = id.clone();
                        let column_id = column.id.clone();
                        let finish_ctx = ctx.clone();
                        let finish_id = id.clone();
                        let finish: Handler = Rc::new(move |window, cx| {
                            finish_ctx.finish_edit(&finish_id, window, cx)
                        });
                        // 浮起的文本框起点比本列文字靠前 9px。
                        let room = {
                            let geometry = ctx.grid.read(cx).geometry.borrow();
                            geometry.columns.get(at).map_or(f32::INFINITY, |&(left, _)| {
                                f32::from(geometry.viewport.right())
                                    - geometry.pins.1
                                    - (left + cell_insets(layout, column).0 - 9.)
                                    - 4.
                            })
                        };
                        let editor = cells::editor(
                            Editor {
                                id: cell_id.clone(),
                                column,
                                row: &*node.row,
                                lines,
                                size,
                                width,
                                room,
                                focus: focus.clone(),
                                on_change: Rc::new(move |value, window, cx| {
                                    if let Some(on_edit) = &on_edit {
                                        on_edit(
                                            &DataTableCellEdit {
                                                row_id: row_id.clone(),
                                                column_id: column_id.clone(),
                                                value,
                                                row: row.clone(),
                                            },
                                            window,
                                            cx,
                                        );
                                    }
                                }),
                                finish: finish.clone(),
                            },
                            window,
                            cx,
                        );
                        // 弹层和浮起的文本框自己先处理 `Esc`;传到这里的结束编辑、保留值,
                        // 不再往外传(不清除选择)。
                        let on_escape = finish.clone();
                        let on_escape_key = finish;
                        div()
                            .id(ElementId::Name(format!("{cell_key}-scope").into()))
                            .track_focus(&focus.tab_stop(false))
                            .w_full()
                            .min_w_0()
                            .on_action(move |_: &Escape, window, cx| {
                                cx.stop_propagation();
                                on_escape(window, cx);
                            })
                            .on_key_down(move |event, window, cx| {
                                if event.keystroke.key == "escape" {
                                    cx.stop_propagation();
                                    on_escape_key(window, cx);
                                }
                            })
                            .child(editor)
                            .into_any_element()
                    } else {
                        let link = (column.kind == Some(ColumnType::Link)).then(|| {
                            let focus = ctx.view.update(cx, |view, cx| {
                                view.edits
                                    .entry((id.clone(), column.id.clone()))
                                    .or_insert_with(|| cx.focus_handle())
                                    .clone()
                            });
                            content_id = Some(cell_id.clone());
                            focus
                        });
                        display(
                            column,
                            &*node.row,
                            lines,
                            size,
                            link.as_ref().map(|focus| (&cell_id, focus)),
                            window,
                            cx,
                        )
                    };
                    if layout.tree && Some(at) == layout.first_data {
                        let guide_x = cell_insets(layout, column).0 + 11.5;
                        let border = color(cx.zx().colors().border);
                        let lh = line_height(size);
                        let cell_py = cell_padding(size).0;
                        let line = div().absolute().left(px(guide_x)).w(px(1.)).bg(border);
                        if expanded {
                            frame = frame.child(line.top(px(cell_py + lh / 2.0 + 18.)).bottom_0());
                        } else if node.depth > 0 {
                            frame = frame.child(if in_group {
                                line.top_0().bottom_0()
                            } else {
                                line.top_0().bottom(px(8.))
                            });
                        }
                        let expander = expandable.then(|| {
                            expander(ctx, &cell_key, &id, expanded, node.children.len(), window, cx)
                        });
                        frame = frame.child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(4.))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_none()
                                        .w(px(24.))
                                        .h(px(lh))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .children(expander),
                                )
                                .child(div().flex_1().min_w_0().child(content)),
                        );
                        probe = probe.map(|probe| {
                            div().flex().pl(px(28.)).child(probe).into_any_element()
                        });
                    } else {
                        frame = frame.child(content);
                    }
                }
            }
            let _ = content_id;

            // 骨架盖在刚到的数据上淡出,内容在下面淡入。
            if let Some(elapsed) = since_loaded
                && column.helper.is_none()
                && elapsed < Spring::MODERATE.duration
            {
                window.request_animation_frame();
                let out = 1.0
                    - (elapsed.as_secs_f32() / Spring::MODERATE.exit.as_secs_f32()).min(1.0);
                let appear = elapsed.as_secs_f32() / Spring::MODERATE.duration.as_secs_f32();
                let hover = color(cx.zx().colors().hover);
                let py = cell_padding(size).0;
                let left = cell_insets(layout, column).0;
                frame = frame.opacity(appear).child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(py + (line_height(size) - 10.) / 2.))
                        .h(px(10.))
                        .w(relative(skeleton_width(index, at)))
                        .rounded(px(cx.zx().radii().item))
                        .bg(hover)
                        .opacity(out),
                );
            }

            // 整格指针与按键。
            let helper = column.helper;
            let press_ctx = ctx.clone();
            let press_id = id.clone();
            let key_ctx = ctx.clone();
            let key_id = id.clone();
            let hover_view = ctx.view.clone();
            let hover_id = id.clone();
            let menu_view = ctx.view.clone();
            let menu_id = id.clone();
            let click_ctx = ctx.clone();
            let click_id = id.clone();
            let editor_focus = ctx
                .view
                .read(cx)
                .edits
                .get(&(id.clone(), column.id.clone()))
                .cloned();
            let editing = column.editable && layout.editable && helper.is_none();
            let element = frame
                .id(cell_id)
                .role(Role::Cell)
                .debug_selector({
                    let name = format!("zx-dt-cell-{}-{}", node.id, column.id);
                    move || name
                })
                .on_mouse_move(move |_, _, cx| {
                    if hover_view.read(cx).hovered.as_deref() != Some(hover_id.as_str()) {
                        hover_view.update(cx, |view, cx| {
                            view.hovered = Some(hover_id.clone());
                            cx.notify();
                        });
                    }
                })
                .when(ctx.has_menu, |cell| {
                    cell.capture_any_mouse_down(move |event, _, cx| {
                        if event.button == MouseButton::Right {
                            menu_view.update(cx, |view, cx| {
                                view.menu_row = Some(menu_id.clone());
                                cx.notify();
                            });
                        }
                    })
                })
                .on_key_down(move |event, window, cx| {
                    if key_ctx.row_key(&key_id, false, &event.keystroke, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .when(helper == Some(Helper::Select), |cell| {
                    let view = ctx.view.clone();
                    let over_id = id.clone();
                    cell.on_hover(move |over, _, cx| {
                        view.update(cx, |view, cx| {
                            if *over {
                                view.box_over = Some(over_id.clone());
                            } else if view.box_over.as_deref() == Some(over_id.as_str()) {
                                view.box_over = None;
                            }
                            cx.notify();
                        })
                    })
                    .capture_any_mouse_down(move |event, window, cx| {
                        if event.button == MouseButton::Left {
                            cx.stop_propagation();
                            window.prevent_default();
                            press_ctx.press_select(&press_id, event, cx);
                        }
                    })
                })
                .when(
                    helper == Some(Helper::Handle) && ctx.movable_rows && node.depth == 0,
                    |cell| {
                        let press_ctx = ctx.clone();
                        let press_id = id.clone();
                        cell.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            cx.stop_propagation();
                            window.prevent_default();
                            press_ctx.view.update(cx, |view, cx| {
                                view.drag = Some(Drag::Row {
                                    id: press_id.clone(),
                                    origin: event.position,
                                    pointer: event.position,
                                    moving: Vec::new(),
                                    started: false,
                                    drop: None,
                                    line: 0.0,
                                });
                                cx.notify();
                            });
                        })
                    },
                )
                .when(helper.is_none() && ctx.on_row_click.is_some(), |cell| {
                    cell.cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| {
                            click_ctx.open(&click_id, window, cx)
                        })
                })
                .when(editing, |cell| {
                    // 松手时才滚(见表根上的监听):按下和松开之间挪动内容,控件会收不到这次点击。
                    let pinned = is_pinned(ctx.table.read(cx).pinned(), &column.id);
                    let view = (!pinned).then(|| ctx.view.clone());
                    cell.when_some(view, |cell, view| {
                        cell.capture_any_mouse_down(move |event, _, cx| {
                            if event.button == MouseButton::Left {
                                view.update(cx, |view, _| view.pressed_editor = Some(at));
                            }
                        })
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if window.default_prevented() {
                            return;
                        }
                        if let Some(focus) = &editor_focus {
                            window.prevent_default();
                            focus.focus(window, cx);
                        }
                    })
                });
            let mut cell = Cell::new(element);
            cell.rule = !(in_group
                || matches!(helper, Some(Helper::Select | Helper::Handle)));
            cell.probe = probe.map(|probe| {
                cell_frame(layout, align, column)
                    .child(probe)
                    .into_any_element()
            });
            cell
        })
        .collect();

    let mut row = Row::new(key_of(&id), cells);
    row.item = Some((index, selected));
    row.tinted = menu_open;
    let table = ctx.table.read(cx);
    row.rule_hidden = selected
        || ctx
            .shown
            .borrow()
            .get(index + 1)
            .is_some_and(|next| table.is_selected(next));
    if let Some(reveal) = ctx.view.update(cx, |view, cx| {
        let (tween, from, share) = view.reveal.get_mut(&id)?;
        let t = tween.step(cx);
        let value = ((t - *from) / *share).clamp(0.0, 1.0);
        if tween.is_resting() {
            view.reveal.remove(&id);
            return None;
        }
        Some(value)
    }) {
        window.request_animation_frame();
        row.reveal = reveal;
    }
    if ctx.focusable {
        let focus = ctx.view.update(cx, |view, cx| {
            view.rows
                .entry(id.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        let key_ctx = ctx.clone();
        let key_id = id.clone();
        row.frame = Some(Box::new(move |width, height| {
            div()
                .id(ElementId::Name(format!("zx-dt-row-{key_id}").into()))
                .role(Role::Row)
                .aria_selected(selected)
                .track_focus(&focus.tab_stop(is_stop).tab_index(0))
                .w(px(width))
                .h(px(height))
                .on_key_down(move |event, window, cx| {
                    if key_ctx.row_key(&key_id, true, &event.keystroke, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .into_any_element()
        }));
    }
    let _ = window;
    row
}

fn expander(
    ctx: &Rc<Ctx>,
    cell_key: &str,
    id: &str,
    expanded: bool,
    children: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let turn = window.use_keyed_state(
        ElementId::Name(format!("{cell_key}-turn").into()),
        cx,
        |_, cx| Tween::new(if expanded { 90.0 } else { 0.0 }, cx),
    );
    let angle = turn.update(cx, |tween, cx| {
        tween.set(
            if expanded { 90.0 } else { 0.0 },
            Timing {
                duration: Spring::MODERATE.duration,
                curve: Timing::COLOR.curve,
            },
            cx,
        );
        tween.step(cx)
    });
    if !turn.read(cx).is_resting() {
        window.request_animation_frame();
    }
    let palette = cx.zx().colors();
    let (muted, foreground, hover) = (
        color(palette.muted_foreground),
        color(palette.foreground),
        color(palette.hover),
    );
    let verb = if expanded { "Collapse" } else { "Expand" };
    let label = format!(
        "{verb} {children} {}",
        if children == 1 { "sub-row" } else { "sub-rows" }
    );
    let table = ctx.table.clone();
    let row = id.to_owned();
    Tooltip::new(ElementId::Name(format!("{cell_key}-expand-tip").into()))
        .content(format!("{verb} {children}"))
        .hoverable(false)
        .child(
            div()
                .id(ElementId::Name(format!("{cell_key}-expander").into()))
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(expanded)
                .debug_selector({
                    let name = format!("zx-dt-expander-{id}");
                    move || name
                })
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(muted)
                .cursor(CursorStyle::PointingHand)
                .hover(move |style| style.bg(hover).text_color(foreground))
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                })
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    table.update(cx, |table, cx| table.set_expanded(&row, !expanded, cx));
                })
                .child(glyph(Glyph::ChevronRight).rotate(angle).size(px(14.))),
        )
        .into_any_element()
}

/// 被收起的子行:原位画一份静态副本,自下而上裁掉并淡出。
fn ghost_rows(
    ctx: &Rc<Ctx>,
    layout: &Layout,
    columns: &[Column],
    window: &mut Window,
    cx: &mut App,
) -> Vec<GhostRow> {
    let Some((rows, progress)) = ctx.view.update(cx, |view, cx| {
        let (rows, tween) = view.fold.as_mut()?;
        let progress = tween.step(cx);
        if tween.is_resting() {
            view.fold = None;
            return None;
        }
        Some((rows.clone(), progress))
    }) else {
        return Vec::new();
    };
    window.request_animation_frame();
    rows.iter()
        .filter_map(|(id, top, height)| {
            let node = ctx.table.read(cx).node(id)?.clone();
            let cells = columns
                .iter()
                .enumerate()
                .map(|(at, column)| {
                    let mut frame = cell_frame(layout, column.align, column);
                    if column.is_data() {
                        let lines = ctx.table.read(cx).lines_of(column);
                        let content =
                            display(column, &*node.row, lines, layout.size, None, window, cx);
                        frame = frame.child(
                            div()
                                .when(layout.tree && Some(at) == layout.first_data, |d| {
                                    d.pl(px(28.))
                                })
                                .child(content),
                        );
                    }
                    frame.into_any_element()
                })
                .collect();
            Some(GhostRow {
                top: *top,
                height: *height,
                cells,
                progress,
            })
        })
        .collect()
}

/// 脉冲:周期中点降到一半不透明度。
fn pulse(cx: &App) -> f32 {
    thread_local!(static START: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) });
    let now = cx.background_executor().now();
    let start = START.get().unwrap_or(now);
    START.set(Some(start));
    let period = Timing::LOOP_PULSE.duration.as_secs_f32();
    let turn = now.saturating_duration_since(start).as_secs_f32() % period / period;
    let half = 1.0 - (2.0 * turn - 1.0).abs();
    let eased = match Timing::LOOP_PULSE.curve {
        Curve::Bezier([x1, y1, x2, y2]) => {
            gpui_kit::base::animation::cubic_bezier(x1, y1, x2, y2)(half)
        }
        _ => half,
    };
    1.0 - 0.5 * eased
}

fn skeleton_width(row: usize, column: usize) -> f32 {
    const WIDTHS: [f32; 6] = [0.72, 0.48, 0.64, 0.56, 0.8, 0.4];
    WIDTHS[(row * 3 + column) % WIDTHS.len()]
}

fn skeleton_row(
    ctx: &Rc<Ctx>,
    columns: &[Column],
    line: usize,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> Row {
    // 先等一个进场延迟再淡入,马上加载完的不露面;之后脉动。
    let elapsed = ctx.view.read(cx).loading_since.map_or(Duration::ZERO, |since| {
        cx.background_executor().now().duration_since(since)
    });
    let appear = (elapsed.saturating_sub(Spring::SLOW.exit).as_secs_f32()
        / Spring::SLOW.duration.as_secs_f32())
    .min(1.0);
    let beat = if cx.reduce_motion() {
        1.0
    } else {
        window.request_animation_frame();
        pulse(cx)
    };
    let fill = color(cx.zx().colors().hover);
    let radius = cx.zx().radii().item;
    let layout = Layout {
        size,
        align_top: false,
        tree: false,
        first_data: None,
        after_select: after_select(columns),
        editable: false,
    };
    let check = if size == ZxSize::Compact { 14.0 } else { 16.0 };
    let cells = columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let bar = match column.helper {
                Some(Helper::Select) => Some(div().size(px(check)).rounded(px(5.))),
                Some(_) => None,
                None => Some(
                    div()
                        .h(px(10.))
                        .w(relative(skeleton_width(line, at)))
                        .rounded(px(radius)),
                ),
            };
            let frame = cell_frame(&layout, column.align, column).child(
                line_box(size, TableAlign::Start)
                    .children(bar.map(|bar| bar.bg(fill).opacity(appear * beat))),
            );
            let mut cell = Cell::new(frame);
            cell.probe = Some(div().into_any_element());
            cell
        })
        .collect();
    Row::new(1 + line as u64, cells)
}

fn empty_row(
    props: &DataTable,
    ctx: &Rc<Ctx>,
    columns: usize,
    size: ZxSize,
    cx: &mut App,
) -> Row {
    let table = ctx.table.read(cx);
    let filtered = table.filters().len();
    let clear = filtered > 0 && props.empty_description.is_none() && props.empty_action.is_none();
    let mut empty = TableEmpty::new(columns)
        .title(props.empty_title.clone().unwrap_or_else(|| "No results".into()))
        .rows(table.current_page_size().min(table.total_unfiltered()).max(1));
    if clear {
        empty = empty.description("Remove a filter to see more.");
    } else if let Some(description) = &props.empty_description {
        empty = empty.description(description.clone());
    }
    if clear {
        let state = ctx.table.clone();
        empty = empty.action(
            Button::new("zx-dt-clear")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .text(if filtered == 1 {
                    "Clear filter"
                } else {
                    "Clear filters"
                })
                .on_click(move |_, _, cx| {
                    state.update(cx, |table, cx| table.set_column_filters(Vec::new(), cx))
                }),
        );
    } else if let Some((label, on_select)) = &props.empty_action {
        let on_select = on_select.clone();
        empty = empty.action(
            Button::new("zx-dt-empty-action")
                .variant(ButtonVariant::Tertiary)
                .size(ButtonSize::Compact)
                .text(label.clone())
                .on_click(move |_, window, cx| on_select(window, cx)),
        );
    }
    let mut cell = Cell::new(empty.element(size, cx));
    cell.span = columns.max(1);
    cell.follow_viewport = true;
    Row::new(u64::MAX, vec![cell])
}

/// 列宽约束:功能列定宽;树的首列把收起的子行也算进内容宽。
fn column_specs(
    ctx: &Rc<Ctx>,
    layout: &Layout,
    columns: &[Column],
    pins: &[Option<Pin>],
    window: &mut Window,
    cx: &mut App,
) -> Vec<ColumnSpec> {
    let size = layout.size;
    let actions = if size == ZxSize::Compact { 32.0 } else { 36.0 };
    columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let width = match column.helper {
                Some(Helper::Select) => Some(28.0),
                Some(Helper::Handle) => Some(20.0),
                Some(Helper::Actions) => Some(actions),
                None => column.width,
            };
            let mut hidden = (0.0f32, 0.0f32);
            if layout.tree && Some(at) == layout.first_data {
                let font = TextRole::Body.metrics(size).size;
                // 单元格内边距加 24px 的箭头与 4px 间距。
                let (left, right) = cell_insets(layout, column);
                let chrome = left + right + 28.0;
                let table = ctx.table.read(cx);
                for node in table.derived.by_id.values() {
                    let text: SharedString = column.value_of(&*node.row).text().into();
                    hidden.0 = hidden
                        .0
                        .max(text_width(&text, font, Weight::Normal, window).ceil() + chrome);
                    for word in text.split_whitespace() {
                        let word: SharedString = word.to_owned().into();
                        hidden.1 = hidden
                            .1
                            .max(text_width(&word, font, Weight::Normal, window).ceil() + chrome);
                    }
                }
            }
            ColumnSpec {
                width,
                min_width: column.min_width,
                resizable: column.helper.is_none() && column.resizable,
                pinned: pins[at].is_some(),
                rigid: layout.editable && column.editable && column.kind == Some(ColumnType::Date),
                hidden,
            }
        })
        .collect()
}

/* ── 拖动副本与排序确认 ── */

fn drag_ghost(
    ctx: &Rc<Ctx>,
    layout: &Layout,
    columns: &[Column],
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let geometry = ctx.grid.read(cx).geometry.borrow().clone();
    let size = layout.size;
    let palette = cx.zx().colors();
    let (background, active, foreground, inverse) = (
        color(palette.background),
        color(palette.active),
        color(palette.foreground),
        color(palette.background),
    );
    let radius = cx.zx().radii().item;
    let shell = move || div().bg(background).rounded(px(radius)).overflow_hidden();
    let drag = ctx.view.read(cx).drag.clone();
    match &drag {
        Some(Drag::Column {
            id,
            origin,
            pointer,
            started: true,
            ..
        }) => {
            let at = columns.iter().position(|column| column.id == *id)?;
            let column = &columns[at];
            let (left, width) = *geometry.columns.get(at)?;
            let dx = f32::from(pointer.x - origin.x).clamp(
                (f32::from(geometry.viewport.left()) - left).min(0.0),
                (f32::from(geometry.viewport.right()) - left - width).max(0.0),
            );
            let label: SharedString = column
                .header
                .clone()
                .unwrap_or_else(|| column.label_text())
                .into();
            let height = geometry.header_height - 1.0;
            let chip = shell().w(px(width)).h(px(height)).opacity(0.8).child(
                div()
                    .size_full()
                    .bg(active)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(cell_padding(size).1))
                    .zx_text(TextRole::Body, size)
                    .zx_weight(Weight::Semibold)
                    .text_color(foreground)
                    .whitespace_nowrap()
                    .children(column.icon.map(|icon| glyph(icon).size(px(14.))))
                    .child(label),
            );
            Some(
                deferred(
                    anchored()
                        .position(point(px(left + dx), geometry.bounds.top()))
                        .child(chip),
                )
                .with_priority(3)
                .into_any_element(),
            )
        }
        Some(Drag::Row {
            id,
            origin,
            pointer,
            moving,
            started: true,
            ..
        }) => {
            let pointer_delta = f32::from(pointer.y - origin.y);
            let (first_top, first_height) = geometry.row(key_of(id))?;
            let total: f32 = moving
                .iter()
                .filter_map(|id| geometry.row(key_of(id)))
                .map(|row| row.1)
                .sum();
            let limit = first_height.max(f32::from(window.viewport_size().height) * 0.6);
            let stacked = total > limit;
            let mut order: Vec<&String> = moving.iter().collect();
            if stacked {
                order.sort_by_key(|each| *each != id);
            }
            let top = if stacked {
                first_top
            } else {
                moving
                    .first()
                    .and_then(|id| geometry.row(key_of(id)))
                    .map_or(first_top, |row| row.0)
            };
            let mut body = div().flex().flex_col();
            for each in order {
                let Some(node) = ctx.table.read(cx).node(each).cloned() else {
                    continue;
                };
                let height = geometry.row(key_of(each)).map_or(first_height, |row| row.1);
                let mut line = div().flex().h(px(height));
                for (at, column) in columns.iter().enumerate() {
                    let width = geometry.columns.get(at).map_or(0.0, |c| c.1);
                    let mut frame = cell_frame(layout, column.align, column).w(px(width)).flex_none();
                    match column.helper {
                        Some(Helper::Select) => {
                            frame = frame.child(
                                line_box(size, TableAlign::Start).child(
                                    Checkbox::new(ElementId::Name(format!("ghost-{each}").into()))
                                        .size(size)
                                        .checked(ctx.selected(each, cx)),
                                ),
                            );
                        }
                        Some(Helper::Handle) => {
                            frame = frame.child(
                                line_box(size, TableAlign::Center)
                                    .child(glyph(Glyph::Grip).size(px(16.))),
                            );
                        }
                        Some(Helper::Actions) => {}
                        None => {
                            let lines = ctx.table.read(cx).lines_of(column);
                            frame = frame.child(
                                clamp_box(lines, column.align, size).child(display(
                                    column, &*node.row, lines, size, None, window, cx,
                                )),
                            );
                        }
                    }
                    line = line.child(frame);
                }
                body = body.child(line);
            }
            let ghost = shell()
                .w(geometry.viewport.size.width.min(geometry.bounds.size.width))
                .max_h(px(limit))
                .opacity(0.8)
                .text_color(foreground)
                .child(div().relative().bg(active).child(body))
                .when(stacked, |ghost| {
                    ghost.relative().child(
                        div()
                            .absolute()
                            .right(px(8.))
                            .bottom(px(8.))
                            .px(px(8.))
                            .rounded_full()
                            .bg(foreground)
                            .text_color(inverse)
                            .zx_text(TextRole::Caption, size)
                            .child(format!("{} rows", moving.len())),
                    )
                });
            let y = (top + pointer_delta).clamp(
                f32::from(geometry.bounds.top()) + geometry.header_height,
                (f32::from(geometry.bounds.bottom()) - total.min(limit))
                    .max(f32::from(geometry.bounds.top()) + geometry.header_height),
            );
            Some(
                deferred(
                    anchored()
                        .position(point(geometry.viewport.left(), px(y)))
                        .child(ghost),
                )
                .with_priority(3)
                .into_any_element(),
            )
        }
        _ => None,
    }
}

fn sort_dialog(ctx: &Rc<Ctx>, open: bool) -> AnyElement {
    let close = ctx.view.clone();
    let cancel = ctx.view.clone();
    let confirm = ctx.clone();
    Dialog::new("zx-dt-sort-prompt")
        .open(open)
        .on_open_change(move |open, _, cx| {
            if !open {
                close.update(cx, |view, cx| {
                    view.prompt = None;
                    cx.notify();
                });
            }
        })
        .child(
            DialogContent::new()
                .size(DialogSize::Sm)
                .child(
                    DialogHeader::new()
                        .child(DialogTitle::new("Remove sorting?"))
                        .child(DialogDescription::new(
                            "Rows can only be moved while the table isn’t sorted.",
                        )),
                )
                .child(
                    DialogFooter::new()
                        .child(
                            Button::new("zx-dt-sort-cancel")
                                .variant(ButtonVariant::Ghost)
                                .text("Cancel")
                                .on_click(move |_, _, cx| {
                                    cancel.update(cx, |view, cx| {
                                        view.prompt = None;
                                        cx.notify();
                                    })
                                }),
                        )
                        .child(
                            Button::new("zx-dt-sort-remove")
                                .text("Remove sorting")
                                .on_click(move |_, window, cx| {
                                    confirm
                                        .table
                                        .update(cx, |table, cx| table.set_sorting(Vec::new(), cx));
                                    let step = confirm.view.update(cx, |view, cx| {
                                        view.epoch += 1;
                                        cx.notify();
                                        view.prompt.take().flatten()
                                    });
                                    if let Some(step) = step {
                                        confirm.commit_move(step, window, cx);
                                    }
                                }),
                        ),
                ),
        )
        .into_any_element()
}

