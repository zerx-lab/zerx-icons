//! `Table`:语义化表格外观——单一的行悬停高亮、高亮经过处让开的行线、连续选中行的合并背景与
//! 空状态。手感记录见 `components/table/craft.md`;排版在 [`grid`](self::grid)。
//!
//! ```ignore
//! Table::new("members")
//!     .child(TableHeader::new().child(TableRow::new().child(TableHead::new().text("Name"))))
//!     .child(TableBody::new().child(TableRow::new().index(0).child(TableCell::new().text("Ada"))))
//! ```

pub(crate) mod grid;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, IntoElement, MouseButton, Pixels, Role, SharedString,
    Window, div, px,
};

use crate::primitives::{Group, Highlight, Merge, TextExt as _, TextRole, Tier, Weight, ease};
use crate::selection::{child_id, text_width};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};
use grid::{Cell, Columns, Decor, Grid, GridState, Row};

/// 单元格内容的水平对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableAlign {
    #[default]
    Start,
    Center,
    End,
}

/// 单元格的内边距(纵、横)。
pub(crate) fn cell_padding(size: ZxSize) -> (f32, f32) {
    match size {
        ZxSize::Default => (8.0, 12.0),
        ZxSize::Compact => (5.0, 10.0),
    }
}

/// 单元格盒高(内边距加一行),不含底边。
pub(crate) fn cell_height(size: ZxSize) -> f32 {
    TextRole::Body.metrics(size).line_height + 2.0 * cell_padding(size).0
}

/// 表格。默认跟随 `data-zx-size`,[`Table::size`] 固定到一档。
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    size: Option<ZxSize>,
    selected: Vec<usize>,
    snap_key: SharedString,
    header: Vec<TableRow>,
    body: Vec<TableRow>,
    empty: Option<TableEmpty>,
}

/// [`Table`] 的子部件。
pub enum TablePart {
    Header(TableHeader),
    Body(TableBody),
}

impl From<TableHeader> for TablePart {
    fn from(header: TableHeader) -> Self {
        Self::Header(header)
    }
}

impl From<TableBody> for TablePart {
    fn from(body: TableBody) -> Self {
        Self::Body(body)
    }
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: None,
            selected: Vec::new(),
            snap_key: SharedString::default(),
            header: Vec::new(),
            body: Vec::new(),
            empty: None,
        }
    }

    /// 把所有行固定为 36px 或 28px。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 选中的表体行序号。
    pub fn selected_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.selected = indices.into_iter().collect();
        self
    }

    /// 在增删上方行的同一次渲染里改变它,选中背景和高亮当帧跳到位。
    pub fn snap_key(mut self, key: impl ToString) -> Self {
        self.snap_key = key.to_string().into();
        self
    }

    pub fn child(mut self, part: impl Into<TablePart>) -> Self {
        match part.into() {
            TablePart::Header(header) => self.header.extend(header.rows),
            TablePart::Body(body) => {
                self.body.extend(body.rows);
                self.empty = body.empty.or(self.empty.take());
            }
        }
        self
    }
}

/// 表头行的容器。
#[derive(Default)]
pub struct TableHeader {
    rows: Vec<TableRow>,
}

impl TableHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }
}

/// 表体:若干行,或一个 [`TableEmpty`]。
#[derive(Default)]
pub struct TableBody {
    rows: Vec<TableRow>,
    empty: Option<TableEmpty>,
}

/// [`TableBody`] 的子部件。
pub enum TableBodyPart {
    Row(TableRow),
    Empty(TableEmpty),
}

impl From<TableRow> for TableBodyPart {
    fn from(row: TableRow) -> Self {
        Self::Row(row)
    }
}

impl From<TableEmpty> for TableBodyPart {
    fn from(empty: TableEmpty) -> Self {
        Self::Empty(empty)
    }
}

impl TableBody {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, part: impl Into<TableBodyPart>) -> Self {
        match part.into() {
            TableBodyPart::Row(row) => self.rows.push(row),
            TableBodyPart::Empty(empty) => self.empty = Some(empty),
        }
        self
    }

    pub fn children(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }
}

/// 一行。带 [`TableRow::index`] 的行参与悬停高亮与选中。
#[derive(Default)]
pub struct TableRow {
    index: Option<usize>,
    keep_rule: bool,
    cells: Vec<TableRowCell>,
}

/// 行里的一格。
pub enum TableRowCell {
    Head(TableHead),
    Cell(TableCell),
}

impl From<TableHead> for TableRowCell {
    fn from(head: TableHead) -> Self {
        Self::Head(head)
    }
}

impl From<TableCell> for TableRowCell {
    fn from(cell: TableCell) -> Self {
        Self::Cell(cell)
    }
}

impl TableRow {
    pub fn new() -> Self {
        Self::default()
    }

    /// 表体行的序号。
    pub fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// 表头行:首个表体行被选中时仍保留底线(吸顶表头)。
    pub fn keep_rule(mut self, keep: bool) -> Self {
        self.keep_rule = keep;
        self
    }

    pub fn child(mut self, cell: impl Into<TableRowCell>) -> Self {
        self.cells.push(cell.into());
        self
    }

    pub fn children(mut self, cells: impl IntoIterator<Item = impl Into<TableRowCell>>) -> Self {
        self.cells.extend(cells.into_iter().map(Into::into));
        self
    }
}

#[derive(Default)]
struct Content {
    text: Option<SharedString>,
    children: Vec<AnyElement>,
    align: TableAlign,
}

/// 表头格。
#[derive(Default)]
pub struct TableHead {
    content: Content,
    hover_index: Option<usize>,
    width: Option<Pixels>,
}

impl TableHead {
    pub fn new() -> Self {
        Self::default()
    }

    /// 列标题。
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.content.text = Some(text.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.children.push(child.into_any_element());
        self
    }

    /// 给了就参与表头格高亮。
    pub fn hover_index(mut self, index: usize) -> Self {
        self.hover_index = Some(index);
        self
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.content.align = align;
        self
    }

    /// 固定列宽。
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

/// 表体格。
#[derive(Default)]
pub struct TableCell {
    content: Content,
}

impl TableCell {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.content.text = Some(text.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.children.push(child.into_any_element());
        self
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.content.align = align;
        self
    }
}

/// 空状态:整行提示,按 `rows` 行占位。
pub struct TableEmpty {
    columns: usize,
    title: Option<SharedString>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    rows: usize,
    children: Vec<AnyElement>,
}

impl TableEmpty {
    pub fn new(columns: usize) -> Self {
        Self {
            columns,
            title: None,
            description: None,
            action: None,
            rows: 3,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// 占位高度按表体行数计,默认 3。
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 铺在整行里的内容盒;`min-height` 不含 1px 底边。
    pub(crate) fn element(self, size: ZxSize, cx: &App) -> Div {
        let colors = cx.zx().colors();
        let height = self.rows as f32 * (cell_height(size) + 1.0) - 1.0;
        div()
            .debug_selector(|| "zx-table-empty".into())
            .w_full()
            .min_h(px(height))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .px(px(12.))
            .py(px(16.))
            .zx_text(TextRole::Body, size)
            .text_center()
            .children(self.title.map(|title| {
                div()
                    .zx_weight(Weight::Semibold)
                    .text_color(color(colors.foreground))
                    .child(title)
            }))
            .children(self.description.map(|description| {
                div()
                    .text_color(color(colors.muted_foreground))
                    .child(description)
            }))
            .children(self.children)
            .children(self.action.map(|action| div().mt(px(8.)).child(action)))
    }
}

/// 单元格盒:内边距、字号与对齐。`w_full().h_full()` 供 [`Grid`] 按列宽排版。
pub(crate) fn cell_box(size: ZxSize, align: TableAlign) -> Div {
    let (py, px_) = cell_padding(size);
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .px(px(px_))
        .py(px(py))
        .zx_text(TextRole::Body, size)
        .map(|this| match align {
            TableAlign::Start => this.items_start(),
            TableAlign::Center => this.items_center().text_center(),
            TableAlign::End => this.items_end().text_right(),
        })
}

/// 最长单词的宽度,自动列宽收缩的下限。
fn longest_word(text: &str, size: ZxSize, weight: Weight, window: &Window) -> f32 {
    let font_size = TextRole::Body.metrics(size).size;
    text.split_whitespace()
        .map(|word| text_width(&SharedString::from(word.to_owned()), font_size, weight, window))
        .fold(0.0, f32::max)
}

struct TableState {
    snap_key: SharedString,
    /// 按着的表头格。
    pressed: Option<usize>,
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let id = self.id;
        let rows_group = Group::new(child_id(&id, "rows"), window, cx);
        let head_group = Group::new(child_id(&id, "head"), window, cx);
        let snap_key = self.snap_key;
        let state: Entity<TableState> =
            window.use_keyed_state(child_id(&id, "state"), cx, |_, _| TableState {
                snap_key: snap_key.clone(),
                pressed: None,
            });
        if state.read(cx).snap_key != snap_key {
            state.update(cx, |state, _| state.snap_key = snap_key.clone());
            rows_group.jump(cx);
            head_group.jump(cx);
        }
        let grid_state =
            window.use_keyed_state(child_id(&id, "grid"), cx, |_, _| GridState::default());

        let colors = cx.zx().colors();
        let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
        let (hover, active_color) = (color(colors.hover), color(colors.active));
        let background = color(colors.background);
        let active = rows_group.active(cx);
        let selected = self.selected;
        let (_, padding_x) = cell_padding(size);

        let columns = self
            .empty
            .as_ref()
            .map(|empty| empty.columns)
            .into_iter()
            .chain(self.header.iter().chain(&self.body).map(|row| row.cells.len()))
            .max()
            .unwrap_or(0);
        let mut fixed = vec![None; columns];
        let mut rows = Vec::with_capacity(self.header.len() + self.body.len() + 1);
        let first_selected = selected.contains(&0);
        let header_len = self.header.len();
        let body_indices: Vec<Option<usize>> = self.body.iter().map(|row| row.index).collect();
        let is_selected =
            |index: Option<usize>| index.is_some_and(|index| selected.contains(&index));
        let empty_body = self.empty.is_some();

        for (r, row) in self.header.into_iter().chain(self.body).enumerate() {
            let header = r < header_len;
            let index = if header { None } else { row.index };
            let lit = index.is_some() && active == index;
            let color_target = if lit { foreground } else { muted };
            let text_color = (!header).then(|| {
                ease(
                    (child_id(&id, "color"), r.to_string()),
                    color_target,
                    Tier::Fast,
                    window,
                    cx,
                )
            });
            let mut cells = Vec::with_capacity(row.cells.len());
            for (c, cell) in row.cells.into_iter().enumerate() {
                let (content, head) = match cell {
                    TableRowCell::Head(head) => {
                        if let Some(width) = head.width {
                            fixed[c] = Some(f32::from(width));
                        }
                        (head.content, Some(head.hover_index))
                    }
                    TableRowCell::Cell(cell) => (cell.content, None),
                };
                let weight = if head.is_some() {
                    Weight::Semibold
                } else {
                    Weight::Normal
                };
                let min = content
                    .text
                    .as_ref()
                    .filter(|_| content.children.is_empty())
                    .map(|text| px(longest_word(text, size, weight, window) + 2.0 * padding_x));
                let cell_id = child_id(&id, "cell");
                let hover_index = head.flatten();
                let pressed_state = state.clone();
                let element = cell_box(size, content.align)
                    .id((cell_id, ((r << 12) | c).to_string()))
                    .role(if head.is_some() {
                        Role::ColumnHeader
                    } else {
                        Role::Cell
                    })
                    .debug_selector(move || format!("zx-table-cell-{r}-{c}"))
                    .zx_weight(weight)
                    .text_color(if head.is_some() {
                        foreground
                    } else {
                        text_color.unwrap_or(muted)
                    })
                    .when_some(hover_index, |this, index| {
                        let down = pressed_state.clone();
                        let up = pressed_state.clone();
                        let out = pressed_state.clone();
                        this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                            down.update(cx, |state, cx| {
                                state.pressed = Some(index);
                                cx.notify();
                            });
                        })
                        .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&up, cx))
                        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&out, cx))
                    })
                    .children(content.text.map(|text| div().max_w_full().child(text)))
                    .children(content.children);
                let mut cell = Cell::new(element);
                cell.min = min;
                cell.hover = hover_index;
                cells.push(cell);
            }
            let mut out = Row::new(r as u64, cells);
            out.header = header;
            out.item = index.map(|index| (index, selected.contains(&index)));
            out.rule_hidden = if header {
                r + 1 == header_len && first_selected && !row.keep_rule && !empty_body
            } else {
                let next = body_indices.get(r - header_len + 1).copied().flatten();
                is_selected(index) || is_selected(next)
            };
            rows.push(out);
        }
        if let Some(empty) = self.empty {
            let span = empty.columns.max(1);
            let mut cell = Cell::new(empty.element(size, cx));
            cell.span = span;
            cell.follow_viewport = true;
            rows.push(Row::new(u64::MAX, vec![cell]));
        }

        let grid = Grid {
            id: child_id(&id, "layout"),
            state: grid_state,
            rows,
            ghosts: Vec::new(),
            columns: Columns::Auto(fixed),
            pins: vec![None; columns],
            column_keys: (0..columns as u64).collect(),
            column_dim: Vec::new(),
            rows_group: rows_group.clone(),
            head_group: Some(head_group.clone()),
            background,
            decor: Decor::default(),
            epoch: 0,
            marker: None,
            lines: Vec::new(),
        };

        let pressed = state.read(cx).pressed;
        let head_fill = if pressed.is_some() && pressed == head_group.active(cx) {
            active_color
        } else {
            hover
        };
        let touch = window.last_input_was_touch();
        let body = rows_group
            .container()
            .w_full()
            .merge(Merge::new().color(active_color))
            .child(grid);
        let body = if touch {
            body
        } else {
            body.highlight(
                Highlight::new()
                    .follow_scroll()
                    .over_selected()
                    .glide_selected(),
            )
        };
        let head = head_group.container().w_full();
        let head = if touch {
            head
        } else {
            head.highlight(Highlight::new().color(head_fill).over_selected().glide_selected())
        };
        div()
            .id(id)
            .role(Role::Table)
            .relative()
            .w_full()
            .child(head.child(body))
    }
}

fn release(state: &Entity<TableState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        if state.pressed.take().is_some() {
            cx.notify();
        }
    });
}
