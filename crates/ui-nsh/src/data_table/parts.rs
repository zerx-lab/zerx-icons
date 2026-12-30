//! 表外的部件:标题与分页。

use nsh_core::prelude::*;

use super::model::{ColumnHelper, page_size_choices, row_count_text};
use super::state::TableState;
use super::table_state;
use crate::button::{ButtonSize, ButtonVariant, button};
use crate::glyphs::{Glyph, glyph};
use crate::select::{SelectVariant, select, select_content, select_item, select_trigger};
use crate::theme::{Size, color, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::{tooltip, tooltip_group};
use crate::typography::{TextRole, typed};

/// 有功能列时标题、chip 行和视图标签缩进到第一个数据列的起点。
pub(super) fn gutter(state: &TableState) -> f32 {
    state
        .visible
        .get()
        .iter()
        .map(|column| match column.helper {
            ColumnHelper::Select => 28.0,
            ColumnHelper::Handle => 20.0,
            _ => 0.0,
        })
        .sum()
}

/// 标题的语义级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DataTableTitleLevel {
    #[default]
    H1,
    H2,
    H3,
}

/// The props of [`DataTableTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableTitleProps {
    /// Heading level.
    #[prop(default)]
    pub r#as: Prop<DataTableTitleLevel>,
    /// Density.
    pub size: Prop<Option<Size>>,
    /// The title text.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The heading of a table, aligned with its first data column.
#[component]
pub fn DataTableTitle(props: DataTableTitleProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    typed(view(), TextRole::Display, Weight::SEMIBOLD)
        .flex_row()
        .role(AccessibilityRole::Header)
        .text_color(color(|p| p.foreground))
        .pl(move || -> Length { px(gutter(&state)).into() })
        .children_each(props.children, |child, _| {
            if child.__is_string() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`DataTablePagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTablePaginationProps {
    /// Choices of "Rows per page"; empty hides it.
    #[prop(default = vec![10, 20, 50])]
    pub page_sizes: Prop<Vec<u32>>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// Row count, page size and previous / next.
#[component]
pub fn DataTablePagination(props: DataTablePaginationProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let count = {
        let state = state.clone();
        computed(move || -> SharedString {
            row_count_text(
                state.selected_nodes().len(),
                state.page_nodes.get().len(),
                state.total(),
                state.page_count.get(),
            )
            .into()
        })
    };
    let sizes = props.page_sizes;
    let chooser = {
        let state = state.clone();
        // 只在选项变了时重建:在自己的选项回调里换掉整个 Select,弹层会卡在半开状态
        let choices = {
            let state = state.clone();
            computed(move || page_size_choices(&sizes.get(), state.page_size.get()))
        };
        dynamic(move || {
            let choices = choices.get();
            if choices.is_empty() {
                return view().into_element();
            }
            let items: Vec<_> = choices
                .iter()
                .map(|choice| {
                    select_item()
                        .value(choice.to_string())
                        .label(choice.to_string())
                })
                .collect();
            let (state, current) = (state.clone(), state.page_size.clone());
            group_row()
                .child(text("Rows per page").whitespace_nowrap())
                .child(
                    select()
                        .value(move || Some(SharedString::from(current.get().to_string())))
                        .on_value_change(move |next: &SharedString| {
                            if let Ok(size) = next.parse() {
                                state.set_page_size(size);
                            }
                        })
                        .child(
                            select_trigger()
                                .variant(SelectVariant::Borderless)
                                .aria_label("Rows per page"),
                        )
                        .child(select_content().child(items)),
                )
                .into_element()
        })
    };
    let page = {
        let state = state.clone();
        move || -> SharedString {
            format!(
                "Page {} of {}",
                state.page_index.get() + 1,
                state.page_count.get()
            )
            .into()
        }
    };
    let nav = |label: &'static str, icon: Glyph, delta: isize| {
        let (state, moved) = (state.clone(), state.clone());
        tooltip().content(label).child(
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .label(label)
                .disabled(move || {
                    let at = state.page_index.get() as isize + delta;
                    at < 0 || at >= state.page_count.get() as isize
                })
                .on_click(move || {
                    let at = moved.page_index.get_untracked() as isize + delta;
                    moved.set_page(at.max(0) as usize);
                })
                .child(glyph(icon)),
        )
    };
    let previous = nav("Previous page", Glyph::ChevronLeft, -1);
    let next = nav("Next page", Glyph::ChevronRight, 1);
    typed(view(), TextRole::Body, Weight::NORMAL)
        .flex_row()
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(8.0))
        .w_full()
        .text_color(color(|p| p.muted_foreground))
        .tabular_nums()
        .child(view().pl(px(8.0)).child(text(count)))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_x(px(16.0))
                .gap_y(px(8.0))
                .ml(auto())
                .min_w(px(0.0))
                .max_w(relative(1.0))
                .child(chooser)
                .child(
                    group_row().child(text(page).whitespace_nowrap()).child(
                        tooltip_group().child(view().flex_row().gap(px(4.0)).child(previous).child(next)),
                    ),
                ),
        )
}

fn group_row() -> View {
    view().flex_row().items_center().gap(px(4.0))
}
