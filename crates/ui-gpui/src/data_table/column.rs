//! 列定义的类型化构造器与三种功能列。行类型只在构造器里出现,存下来的 [`Column`] 已擦除,
//! 渲染代码不随行类型单态化。

use std::any::Any;
use std::marker::PhantomData;
use std::rc::Rc;

use gpui_kit::{AnyElement, App, IntoElement, Window};

use super::model::{
    Column, ColumnType, DataTableOption, FilterKind, Helper, Lines, RowAction, Value,
};
use crate::glyphs::Glyph;
use crate::table::TableAlign;

/// 一列。`R` 是行类型。
pub struct DataTableColumn<R> {
    pub(crate) column: Column,
    row: PhantomData<fn(&R)>,
}

impl<R> Clone for DataTableColumn<R> {
    fn clone(&self) -> Self {
        Self {
            column: self.column.clone(),
            row: PhantomData,
        }
    }
}

/// 取回擦除前的行。类型不符说明调用方混用了两张表的列和数据。
pub(crate) fn typed<R: 'static>(row: &dyn Any) -> &R {
    row.downcast_ref::<R>()
        .expect("DataTable 的行类型与列定义不一致")
}

macro_rules! setters {
    ($($(#[$doc:meta])* $name:ident: $type:ty),* $(,)?) => {$(
        $(#[$doc])*
        pub fn $name(mut self, $name: $type) -> Self {
            self.column.$name = $name;
            self
        }
    )*};
}

impl<R: 'static> DataTableColumn<R> {
    /// `id` 在表内唯一。
    pub fn new(id: impl Into<String>) -> Self {
        Self::wrap(Column::new(id))
    }

    fn wrap(column: Column) -> Self {
        Self {
            column,
            row: PhantomData,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.column.header = Some(header.into());
        self
    }

    /// 菜单和拖动副本里用的名字;和 `header` 不同时才需要。
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.column.label = Some(label.into());
        self
    }

    /// 表头文字前的 14px 图标。
    pub fn icon(mut self, icon: Glyph) -> Self {
        self.column.icon = Some(icon);
        self
    }

    /// 值的类型:决定渲染、编辑器和筛选方式。
    pub fn kind(mut self, kind: ColumnType) -> Self {
        self.column.kind = Some(kind);
        self
    }

    /// 用于显示、排序、搜索和筛选的值。
    pub fn value<V: Into<Value>>(mut self, value: impl Fn(&R) -> V + 'static) -> Self {
        self.column.value = Some(Rc::new(move |row| value(typed::<R>(row)).into()));
        self
    }

    /// 自定义单元格内容。
    pub fn cell<E: IntoElement>(
        mut self,
        cell: impl Fn(&R, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.column.cell = Some(Rc::new(move |row, window, cx| -> AnyElement {
            cell(typed::<R>(row), window, cx).into_any_element()
        }));
        self
    }

    /// select 与 tags 编辑器的选项、number 编辑器的建议值、options 筛选的取值。
    pub fn options<O: Into<DataTableOption>>(
        mut self,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        self.column.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// 空编辑器里的提示。
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.column.placeholder = Some(placeholder.into());
        self
    }

    /// `ColumnType::Link` 的网址模板,`{value}` 换成单元格的值。
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.column.href = Some(href.into());
        self
    }

    pub fn filter(mut self, filter: FilterKind) -> Self {
        self.column.filter = Some(filter);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.column.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.column.min_width = Some(width);
        self
    }

    pub fn lines(mut self, lines: Lines) -> Self {
        self.column.lines = Some(lines);
        self
    }

    setters! {
        /// tags 编辑器可以新建输入的内容。
        creatable: bool,
        /// 给了 `DataTable::on_cell_edit` 时原地编辑。
        editable: bool,
        sortable: bool,
        filterable: bool,
        hideable: bool,
        resizable: bool,
        /// 表头菜单可以把列固定到这里为止。
        pinnable: bool,
        /// 吃掉剩余空间;没有时由最后一列吃。
        grow: bool,
        align: TableAlign,
    }
}

/// 28px 的选择框列。表头的框选中搜索和筛选后剩下的全部行(跨页)。
pub fn select_column<R: 'static>() -> DataTableColumn<R> {
    DataTableColumn::wrap(Column::helper(Helper::Select))
}

/// 20px 的拖动手柄列。给了 `DataTable::on_row_reorder` 才能移动行。
pub fn row_handle_column<R: 'static>() -> DataTableColumn<R> {
    DataTableColumn::wrap(Column::helper(Helper::Handle))
}

/// ⋯ 按钮、右键菜单与 `Shift + F10` 共用的行操作。
pub fn row_actions_column<R: 'static>(
    items: impl Fn(&R) -> Vec<RowAction> + 'static,
) -> DataTableColumn<R> {
    let mut column = Column::helper(Helper::Actions);
    column.label = Some("Row actions".to_owned());
    column.actions = Some(Rc::new(move |row| items(typed::<R>(row))));
    DataTableColumn::wrap(column)
}
