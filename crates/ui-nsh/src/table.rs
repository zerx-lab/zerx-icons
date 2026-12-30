//! 表格:行间滑动的单一悬停高亮、合并选中背景、空状态。手感记录见 `components/table/craft.md`。
//!
//! 没有原生 `table`:每行是一个横向 flex,列宽按 HTML 自动布局的算法分配。单元格内容先按
//! 单行量出自然宽度,列的 flex basis 与 grow 都取本列最大值,富余宽度因此按内容比例分给各列;
//! 容器放不下时内容改为换行。

use std::collections::{BTreeMap, BTreeSet};
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, StyleRefinement, TsTypes};
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use crate::primitives::{
    Group, Highlight, Item, color_transition, group, highlight, merge,
};
use crate::theme::{Size, color, palette, radii, radius, scope_size};
use crate::tokens::{self, FontWeight as Weight, Palette};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 文字与控件的水平对齐(逻辑方向)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TableAlign {
    #[default]
    Start,
    Center,
    End,
}

/// 值本身没有含义,变化即通知:字符串或数字。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SnapKey(SharedString);

impl<T: std::fmt::Display> From<T> for SnapKey {
    fn from(value: T) -> Self {
        SnapKey(value.to_string().into())
    }
}

impl JsValue for SnapKey {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | number".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string() {
            Some(text) => Ok(SnapKey(text.into())),
            None => f64::from_js(value).map(SnapKey::from),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// 单元格内边距(纵向, 横向)。
pub(crate) fn cell_padding(size: Size) -> (f32, f32) {
    match size {
        Size::Default => (8.0, 12.0),
        Size::Compact => (5.0, 10.0),
    }
}

/// 当前尺寸下单元格盒高(不含 1px 底边)。
pub(crate) fn row_height(size: Size) -> f32 {
    let sizes = match size {
        Size::Default => &tokens::Sizes::DEFAULT,
        Size::Compact => &tokens::Sizes::COMPACT,
    };
    sizes.body.line_height + 2.0 * cell_padding(size).0
}

/// 分隔线颜色:`--zx-neutral` 40%。
pub(crate) fn rule_color(palette: &Palette) -> u32 {
    let [r, g, b, a] = palette.neutral.to_be_bytes();
    u32::from_be_bytes([r, g, b, (f32::from(a) * 0.4).round() as u8])
}

/// 行底边:被高亮或选中盖住时当帧隐藏,离开后按颜色过渡淡回。
pub(crate) fn rule(hidden: impl Fn() -> bool + Copy + 'static) -> View {
    color_transition(view())
        .h(px(1.0))
        .flex_shrink_0()
        .bg(move || -> AdaptiveColor {
            rgba(if hidden() { 0 } else { rule_color(&palette()) }).into()
        })
        .app_class(move || hidden().then(|| SharedString::from("transition-none")))
}

/// 列宽:各单元格上报的自然宽度(含内边距)取最大值。
#[derive(Clone, Copy)]
struct Columns {
    natural: Stored<BTreeMap<(usize, u64), f32>>,
    widths: Signal<BTreeMap<usize, f32>>,
    fixed: Signal<BTreeMap<usize, f32>>,
    available: Signal<f32>,
    next: Stored<u64>,
}

impl Columns {
    fn new() -> Self {
        Self {
            natural: stored(BTreeMap::new()),
            widths: signal(BTreeMap::new()),
            fixed: signal(BTreeMap::new()),
            available: signal(0.0),
            next: stored(0),
        }
    }

    fn claim(&self) -> u64 {
        self.next.with(|next| {
            *next += 1;
            *next
        })
    }

    fn report(&self, column: usize, cell: u64, width: Option<f32>) {
        let max = self.natural.try_with(|all| {
            match width {
                Some(width) => all.insert((column, cell), width),
                None => all.remove(&(column, cell)),
            };
            all.range((column, 0)..=(column, u64::MAX))
                .map(|(_, &width)| width)
                .fold(0.0_f32, f32::max)
        });
        let Some(max) = max else {
            return;
        };
        // `natural` 还活着,`widths` 就还活着
        if self.widths.with_untracked(|w| w.get(&column).copied()) != Some(max) {
            self.widths.update(|widths| {
                widths.insert(column, max);
            });
        }
    }

    /// 各列自然宽度之和超过容器:改为换行。
    fn wrapping(&self) -> bool {
        let available = self.available.get();
        if available <= 0.0 {
            return false;
        }
        let fixed = self.fixed.get();
        let total: f32 = self.widths.with(|widths| {
            widths
                .iter()
                .map(|(column, &width)| fixed.get(column).copied().unwrap_or(width))
                .sum()
        });
        total > available + 0.5
    }
}

#[derive(Clone)]
struct TableContext {
    size: Memo<Size>,
    selected: Memo<BTreeSet<usize>>,
    rows: Group,
    highlight: Highlight,
    columns: Columns,
    wrapping: Memo<bool>,
}

/// 表头的横向高亮,和表体行的高亮各一套。
#[derive(Clone)]
struct HeadContext {
    group: Group,
    highlight: Highlight,
    pressed: Signal<Option<usize>>,
}

#[derive(Clone, Copy)]
struct SectionContext {
    header: bool,
}

#[derive(Clone, Copy)]
struct RowContext {
    index: Option<usize>,
    next_column: Stored<usize>,
}

/// The props of [`Table`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableProps {
    /// Pins every row to 36px or 28px. Omitted, the table follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Indices of the selected body rows. Contiguous rows share one merged background under the
    /// hover highlight, and the rules through and above them are hidden.
    #[prop(default)]
    pub selected_indices: Prop<Vec<u32>>,
    /// Change it in the same render that adds or removes rows above others, so the selection fill
    /// and highlight jump with the rows.
    #[prop(default)]
    pub snap_key: Prop<SnapKey>,
    /// TableHeader and TableBody.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Semantic table with one highlight that slides between rows.
#[component]
pub fn Table(props: TableProps) -> impl IntoElement {
    let own = scope_size(move || props.size.get());
    let size = computed(own);
    let selected = computed(move || {
        props
            .selected_indices
            .get()
            .into_iter()
            .map(|index| index as usize)
            .collect::<BTreeSet<_>>()
    });
    let rows = group();
    let highlight = highlight(rows.clone()).over_selected();
    let columns = Columns::new();
    let wrapping = computed(move || columns.wrapping());
    let merged = merge(rows.clone(), move || {
        selected.get().into_iter().collect()
    })
    .styled(|p| p.active, || radii().merged);
    let snap_key = props.snap_key;
    effect(move || {
        snap_key.get();
        merged.snap();
    });
    provide_context(TableContext {
        size,
        selected,
        rows,
        highlight: highlight.clone(),
        columns,
        wrapping,
    });
    typed(
        highlight.attach(view(), |_| {}),
        TextRole::Body,
        Weight::NORMAL,
    )
    .relative()
    .w_full()
    .role(AccessibilityRole::Table)
    .child(merged.layer())
    .child(highlight.layer())
    .child(
        view()
            .w_full()
            .on_layout(move |bounds: &Bounds<Points>| columns.available.set(bounds.size.width.0))
            .child(props.children),
    )
}

/// The props of [`TableHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableHeaderProps {
    /// Header rows: TableRow without an index.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The header rows.
#[component]
pub fn TableHeader(props: TableHeaderProps) -> impl IntoElement {
    provide_context(SectionContext { header: true });
    let heads = group();
    let lit = highlight(heads.clone());
    let pressed = signal(None::<usize>);
    provide_context(HeadContext {
        group: heads,
        highlight: lit.clone(),
        pressed,
    });
    let shown = lit.clone();
    lit.attach(view(), |_| {})
        .relative()
        .w_full()
        .role(AccessibilityRole::RowGroup)
        .child(head_fill(
            shown,
            move || pressed.get(),
            || None,
        ))
        .child(props.children)
}

/// 表头格高亮:按下或弹层打开时用 `active`。
pub(crate) fn head_fill(
    highlight: Highlight,
    pressed: impl Fn() -> Option<usize> + 'static,
    open: impl Fn() -> Option<usize> + 'static,
) -> View {
    let lit = highlight.clone();
    color_transition(highlight.follower_view())
        .rounded(radius(|r| r.item))
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            let active = lit.active();
            let held = open().is_some() || (active.is_some() && pressed() == active);
            rgba(if held { palette.active } else { palette.hover }).into()
        })
}

/// The props of [`TableBody`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableBodyProps {
    /// Body rows, or TableEmpty.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The body rows.
#[component]
pub fn TableBody(props: TableBodyProps) -> impl IntoElement {
    provide_context(SectionContext { header: false });
    view()
        .w_full()
        .role(AccessibilityRole::RowGroup)
        .child(props.children)
}

/// The props of [`TableRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableRowProps {
    /// Position among body rows; rows that have one join the hover highlight. Omit on header rows.
    pub index: Prop<Option<u32>>,
    /// On a header row, keeps its bottom rule when the first body row is selected.
    #[prop(default)]
    pub keep_rule: Prop<bool>,
    /// TableHead or TableCell elements.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A row.
#[component]
pub fn TableRow(props: TableRowProps) -> impl IntoElement {
    let table = use_context::<TableContext>().expect("TableRow 要放在 Table 里");
    let header = use_context::<SectionContext>().is_some_and(|section| section.header);
    let index = props.index.get_untracked().map(|index| index as usize);
    provide_context(RowContext {
        index,
        next_column: stored(0),
    });
    let (selected, keep) = (table.selected, props.keep_rule);
    let lit = table.highlight.clone();
    let hidden = computed(move || match index {
        Some(index) => {
            let active = lit.active();
            selected.with(|s| s.contains(&index) || s.contains(&(index + 1)))
                || active == Some(index)
                || active == Some(index + 1)
        }
        None => {
            header
                && (lit.active() == Some(0)
                    || (!keep.get() && selected.with(|s| s.contains(&0))))
        }
    });

    let mut cells = view().flex_row().items_stretch().w_full().child(props.children);
    if let Some(index) = index {
        let item: Item = table
            .rows
            .item(index, || false, move || selected.with(|s| s.contains(&index)));
        // 键盘焦点进入行内控件时,高亮就是焦点标记
        let (focused, blurred) = (table.highlight.clone(), table.highlight.clone());
        let node = item.node();
        node.on_focus_in(move || {
            if input_modality() == Some(InputModality::Keyboard) {
                focused.set(Some(index));
            }
        });
        node.on_focus_out(move || {
            if blurred.active() == Some(index) {
                blurred.set(None);
            }
        });
        cells = item.attach(cells);
    }
    view()
        .w_full()
        .role(AccessibilityRole::Row)
        .child(cells)
        .child(rule(move || hidden.get()))
}

/// 单元格:固定宽度,或按自然宽度分配。`content` 是放进去的内容。
fn cell(
    table: &TableContext,
    column: usize,
    align: Prop<TableAlign>,
    content: Prop<Children>,
) -> View {
    let columns = table.columns;
    let (size, wrapping) = (table.size, table.wrapping);
    let id = columns.claim();
    cleanup(move || columns.report(column, id, None));
    let width = computed(move || columns.fixed.with(|all| all.get(&column).copied()));
    let natural = computed(move || {
        columns
            .widths
            .with(|all| all.get(&column).copied())
            .unwrap_or(0.0)
    });
    let px_h = move || cell_padding(size.get()).1;
    let reflows = move || wrapping.get() || width.get().is_some();
    let wrapper = view()
        .on_layout(move |bounds: &Bounds<Points>| {
            // 换行时量到的不是自然宽度
            if !reflows() {
                columns.report(column, id, Some(bounds.size.width.0 + 2.0 * px_h()));
            }
        })
        .flex_row()
        .flex_wrap()
        .items_center()
        .style_when(
            move || !reflows(),
            |style: StyleRefinement| style.whitespace_nowrap(),
        )
        .style_when(reflows, |style: StyleRefinement| style.max_w_full())
        .style_when(
            move || align.get() == TableAlign::Start,
            |style: StyleRefinement| style.self_start(),
        )
        .style_when(
            move || align.get() == TableAlign::Center,
            |style: StyleRefinement| style.self_center().justify_center().text_center(),
        )
        .style_when(
            move || align.get() == TableAlign::End,
            |style: StyleRefinement| style.self_end().justify_end().text_right(),
        )
        // 纯字符串子节点要包进 `text` 才显示
        .children_each(content, |child, _| {
            if child.__is_string() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        });
    view()
        .justify_center()
        .min_w(px(0.0))
        .overflow_hidden()
        .px(move || -> Length { px(px_h()).into() })
        .py(move || -> Length { px(cell_padding(size.get()).0).into() })
        .min_h(move || -> Length { px(row_height(size.get())).into() })
        .basis(move || -> Length { px(width.get().unwrap_or_else(|| natural.get())).into() })
        .flex_grow(move || {
            if width.get().is_some() {
                0.0_f32
            } else {
                natural.get().max(1.0)
            }
        })
        .flex_shrink(move || if width.get().is_some() { 0.0_f32 } else { 1.0 })
        .child(wrapper)
}

fn claim_column() -> (usize, Option<usize>) {
    let row = use_context::<RowContext>().expect("单元格要放在 TableRow 里");
    let column = row.next_column.with(|next| {
        *next += 1;
        *next - 1
    });
    (column, row.index)
}

/// The props of [`TableHead`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableHeadProps {
    /// Joins the header cell highlight; give the column's position.
    pub hover_index: Prop<Option<u32>>,
    /// Horizontal alignment.
    #[prop(default)]
    pub align: Prop<TableAlign>,
    /// Fixed column width in px. Omitted, the column sizes to its content and shares the spare room.
    pub width: Prop<Option<f32>>,
    /// The column's title.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A column title.
#[component]
pub fn TableHead(props: TableHeadProps) -> impl IntoElement {
    let table = use_context::<TableContext>().expect("TableHead 要放在 Table 里");
    let (column, _) = claim_column();
    let columns = table.columns;
    let width = props.width;
    effect(move || {
        let next = width.get();
        columns.fixed.update(|all| match next {
            Some(width) => {
                all.insert(column, width);
            }
            None => {
                all.remove(&column);
            }
        });
    });
    let mut head = typed(
        cell(&table, column, props.align, props.children),
        TextRole::Body,
        Weight::SEMIBOLD,
    )
    .role(AccessibilityRole::ColumnHeader)
    .text_color(color(|p| p.foreground));
    if let (Some(heads), Some(index)) = (
        use_context::<HeadContext>(),
        props.hover_index.get_untracked(),
    ) {
        let index = index as usize;
        let item = heads.group.item(index, || false, || false);
        let pressed = heads.pressed;
        let lit = heads.highlight.clone();
        head = item
            .attach(head)
            .on_press_down(move |_: &PressEvent| pressed.set(Some(index)))
            .on_press_up(move |_: &PressEvent| pressed.set(None))
            .on_mouse_leave(move |_: &MouseEvent| {
                if lit.active().is_none() {
                    pressed.set(None);
                }
            });
    }
    head
}

/// The props of [`TableCell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCellProps {
    /// Horizontal alignment.
    #[prop(default)]
    pub align: Prop<TableAlign>,
    /// The content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A body cell.
#[component]
pub fn TableCell(props: TableCellProps) -> impl IntoElement {
    let table = use_context::<TableContext>().expect("TableCell 要放在 Table 里");
    let (column, row) = claim_column();
    let lit = table.highlight.clone();
    let highlighted = computed(move || row.is_some() && lit.active() == row);
    color_transition(cell(&table, column, props.align, props.children))
    .role(AccessibilityRole::Cell)
    .text_color(move || -> AdaptiveColor {
        let palette = palette();
        rgba(if highlighted.get() {
            palette.foreground
        } else {
            palette.muted_foreground
        })
        .into()
    })
}

/// 空状态的内容:标题、说明、额外内容和操作。高度占 `rows` 行。
pub(crate) fn empty_body(
    size: impl Fn() -> Size + Copy + 'static,
    rows: impl Fn() -> u32 + 'static,
    title: Prop<SharedString>,
    description: Prop<SharedString>,
    children: Prop<Children>,
    action: Prop<Option<Slot>>,
) -> View {
    let line = move |role: fn() -> u32, weight: Weight, text_of: Prop<SharedString>| {
        let content = text_of.clone();
        when(
            move || !text_of.get().is_empty(),
            move || {
                typed(text(content.clone()), TextRole::Body, weight)
                    .text_center()
                    .text_color(move || -> AdaptiveColor { rgba(role()).into() })
            },
        )
    };
    view()
        .w_full()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(16.0))
        .min_h(move || -> Length {
            let size = size();
            px(rows() as f32 * (row_height(size) + 1.0)).into()
        })
        .child(line(|| palette().foreground, Weight::SEMIBOLD, title))
        .child(line(
            || palette().muted_foreground,
            Weight::NORMAL,
            description,
        ))
        .children_each(children, |child, _| {
            if child.__is_string() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
        .child(action.place(|place| place.mt(px(8.0))))
}

/// The props of [`TableEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableEmptyProps {
    /// Number of columns the empty state spans.
    #[prop(default)]
    pub columns: Prop<u32>,
    /// Heading.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// A line on how rows arrive.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// A button below the text.
    pub action: Prop<Option<Slot>>,
    /// Holds the height of this many rows.
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    /// Extra content between the description and the action.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Shown in an empty body.
#[component]
pub fn TableEmpty(props: TableEmptyProps) -> impl IntoElement {
    let table = use_context::<TableContext>().expect("TableEmpty 要放在 Table 里");
    let size = table.size;
    let rows = props.rows;
    view()
        .w_full()
        .child(
            empty_body(
                move || size.get(),
                move || rows.get(),
                props.title,
                props.description,
                props.children,
                props.action,
            ),
        )
        .child(rule(|| false))
}
