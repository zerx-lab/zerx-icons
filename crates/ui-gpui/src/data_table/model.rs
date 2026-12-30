//! DataTable 的纯数据部分:取值、排序、搜索、筛选、子行、分页、列顺序与固定、列宽、撤销、视图。
//! 移植自 `packages/ui-core/src/components/data-table-model.ts`,不碰 DOM。
//! 行类型在列定义里擦除成 `Rc<dyn Any>`,渲染代码因此不随行类型单态化。

use std::{
    any::Any,
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    rc::Rc,
};

use gpui_kit::{AnyElement, App, Window};

use crate::{badge::BadgeColor, glyphs::Glyph, table::TableAlign};

#[cfg(test)]
mod tests;

/// 擦除类型后的一行。
pub type RowData = Rc<dyn Any>;

/// 一个单元格的值。日期是 `YYYY-MM-DD` 开头的文本。
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Empty,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<String>),
}

impl Value {
    /// 空值:没有值、空串、空列表。
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(text) => text.is_empty(),
            Self::List(list) => list.is_empty(),
            Self::Bool(_) | Self::Number(_) => false,
        }
    }

    /// 给人看和给搜索匹配的文本。
    pub fn text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Bool(value) => if *value { "Yes" } else { "No" }.to_owned(),
            Self::Number(value) => number_text(*value),
            Self::Text(text) => text.clone(),
            Self::List(list) => list.join(" "),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_list(&self) -> &[String] {
        match self {
            Self::List(list) => list,
            _ => &[],
        }
    }
}

/// 整数不带小数点,与 JS 的 `String(number)` 一致。
pub fn number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

macro_rules! value_from {
    ($($from:ty => $variant:ident $(as $cast:ty)?),* $(,)?) => {$(
        impl From<$from> for Value {
            fn from(value: $from) -> Self {
                Self::$variant(value $(as $cast)?.into())
            }
        }
    )*};
}

value_from!(bool => Bool, f64 => Number, f32 => Number, i32 => Number, u32 => Number, String => Text, &str => Text, Vec<String> => List);

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<usize> for Value {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Into::into)
    }
}

/// 值的类型:决定单元格渲染、编辑器和筛选方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    Text,
    Number,
    Date,
    Boolean,
    Tags,
    Select,
    Link,
}

impl ColumnType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Date => "date",
            Self::Boolean => "boolean",
            Self::Tags => "tags",
            Self::Select => "select",
            Self::Link => "link",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    Text,
    Number,
    Date,
    Options,
}

/// 单行截断、最多两行、或任意换行。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lines {
    One,
    Two,
    Wrap,
}

impl Lines {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Two => "2",
            Self::Wrap => "wrap",
        }
    }
}

/// 功能列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helper {
    Handle,
    Select,
    Actions,
}

impl Helper {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Handle => "__handle",
            Self::Select => "__select",
            Self::Actions => "__actions",
        }
    }
}

/// select / tags 的一个选项。
#[derive(Clone, Debug, PartialEq)]
pub struct DataTableOption {
    pub value: String,
    pub label: String,
    pub color: Option<BadgeColor>,
}

impl DataTableOption {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        Self { label: value.clone(), value, color: None }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl From<&str> for DataTableOption {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for DataTableOption {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// 行的一个操作,出现在 ⋯ 菜单和右键菜单里。
#[derive(Clone)]
pub struct RowAction {
    pub label:       String,
    pub icon: Option<Glyph>,
    pub destructive: bool,
    pub disabled:    bool,
    pub on_select:   Rc<dyn Fn(&mut Window, &mut App)>,
}

impl RowAction {
    pub fn new(
        label: impl Into<String>,
        on_select: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label:       label.into(),
            icon:        None,
            destructive: false,
            disabled:    false,
            on_select:   Rc::new(on_select),
        }
    }

    pub fn icon(mut self, icon: Glyph) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub type ValueFn = Rc<dyn Fn(&dyn Any) -> Value>;
pub type CellFn = Rc<dyn Fn(&dyn Any, &mut Window, &mut App) -> AnyElement>;
pub type ActionsFn = Rc<dyn Fn(&dyn Any) -> Vec<RowAction>>;

/// 一列,行类型已擦除。用 [`DataTableColumn`](super::DataTableColumn) 构造。
#[derive(Clone)]
pub struct Column {
    pub id:          String,
    pub header:      Option<String>,
    pub label:       Option<String>,
    pub icon: Option<Glyph>,
    pub kind:        Option<ColumnType>,
    pub value:       Option<ValueFn>,
    pub cell:        Option<CellFn>,
    pub options:     Option<Vec<DataTableOption>>,
    pub creatable:   bool,
    pub placeholder: Option<String>,
    pub href:        Option<String>,
    pub editable:    bool,
    pub sortable:    bool,
    pub filterable:  bool,
    pub filter:      Option<FilterKind>,
    pub hideable:    bool,
    pub resizable:   bool,
    pub pinnable:    bool,
    pub width:       Option<f32>,
    pub min_width:   Option<f32>,
    pub grow:        bool,
    pub align:       TableAlign,
    pub lines:       Option<Lines>,
    pub helper:      Option<Helper>,
    pub actions:     Option<ActionsFn>,
}

impl Column {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id:          id.into(),
            header:      None,
            label:       None,
            icon:        None,
            kind:        None,
            value:       None,
            cell:        None,
            options:     None,
            creatable:   false,
            placeholder: None,
            href:        None,
            editable:    false,
            sortable:    true,
            filterable:  true,
            filter:      None,
            hideable:    true,
            resizable:   true,
            pinnable:    true,
            width:       None,
            min_width:   None,
            grow:        false,
            align:       TableAlign::Start,
            lines:       None,
            helper:      None,
            actions:     None,
        }
    }

    pub fn helper(helper: Helper) -> Self {
        let mut column = Self::new(helper.id());
        column.helper = Some(helper);
        column.sortable = false;
        column.filterable = false;
        column.hideable = false;
        column.resizable = false;
        column
    }

    pub fn value_of(&self, row: &dyn Any) -> Value {
        self.value.as_ref().map_or(Value::Empty, |value| value(row))
    }

    /// `label` → `header` → 把 id 按驼峰和 `_`/`-` 拆词后首字母大写。
    pub fn label_text(&self) -> String {
        if let Some(label) = self.label.as_ref().or(self.header.as_ref())
            && !label.is_empty()
        {
            return label.clone();
        }
        let mut words = String::with_capacity(self.id.len() + 4);
        let mut previous: Option<char> = None;
        for ch in self.id.chars() {
            if ch.is_uppercase() && previous.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit()) {
                words.push(' ');
            }
            if ch == '_' || ch == '-' || ch.is_whitespace() {
                words.push(' ');
            } else {
                words.extend(ch.to_lowercase());
            }
            previous = Some(ch);
        }
        let joined = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut chars = joined.chars();
        chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
    }

    pub fn option(&self, value: &str) -> Option<&DataTableOption> {
        self.options.as_ref()?.iter().find(|option| option.value == value)
    }

    pub fn is_data(&self) -> bool {
        self.helper.is_none()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFilterOp {
    Is,
    IsNot,
    #[default]
    Contains,
    DoesNotContain,
    StartsWith,
    EndsWith,
    IsEmpty,
    IsNotEmpty,
}

impl TextFilterOp {
    pub const ALL: [Self; 8] = [
        Self::Is,
        Self::IsNot,
        Self::Contains,
        Self::DoesNotContain,
        Self::StartsWith,
        Self::EndsWith,
        Self::IsEmpty,
        Self::IsNotEmpty,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::IsNot => "is not",
            Self::Contains => "contains",
            Self::DoesNotContain => "does not contain",
            Self::StartsWith => "starts with",
            Self::EndsWith => "ends with",
            Self::IsEmpty => "is empty",
            Self::IsNotEmpty => "is not empty",
        }
    }

    pub const fn needs_query(self) -> bool {
        !matches!(self, Self::IsEmpty | Self::IsNotEmpty)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OptionsFilterOp {
    #[default]
    Is,
    IsNot,
}

impl OptionsFilterOp {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::IsNot => "is not",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateFilterOp {
    #[default]
    Between,
    Before,
    After,
}

impl DateFilterOp {
    pub const ALL: [Self; 3] = [Self::Between, Self::Before, Self::After];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Between => "between",
            Self::Before => "before",
            Self::After => "after",
        }
    }
}

/// 一列的筛选值。
#[derive(Clone, Debug, PartialEq)]
pub enum DataTableFilterValue {
    Text { query: String, op: TextFilterOp },
    Options { values: Vec<String>, op: OptionsFilterOp },
    Number { min: Option<f64>, max: Option<f64> },
    Date { op: DateFilterOp, from: Option<String>, to: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataTableFilter {
    pub id:    String,
    pub value: DataTableFilterValue,
}

impl DataTableFilter {
    pub fn new(id: impl Into<String>, value: DataTableFilterValue) -> Self {
        Self { id: id.into(), value }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableSort {
    pub id:   String,
    pub desc: bool,
}

impl DataTableSort {
    pub fn asc(id: impl Into<String>) -> Self {
        Self { id: id.into(), desc: false }
    }

    pub fn desc(id: impl Into<String>) -> Self {
        Self { id: id.into(), desc: true }
    }
}

/// 搜索内容:`column` 为 `None` 时搜全部列。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTableSearchValue {
    pub column: Option<String>,
    pub query:  String,
}

impl From<&str> for DataTableSearchValue {
    fn from(query: &str) -> Self {
        Self { column: None, query: query.to_owned() }
    }
}

/// 认出 `YYYY-MM-DD` 且是真实日期。
pub fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| {
        let part = &text.as_bytes()[range];
        part.iter()
            .all(u8::is_ascii_digit)
            .then(|| part.iter().fold(0_u32, |sum, d| sum * 10 + u32::from(d - b'0')))
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// 日期值的日历日 `YYYY-MM-DD`;认不出返回 `None`。
pub fn date_key(value: &Value) -> Option<&str> {
    let head = value.as_str()?.get(..10)?;
    is_date(head).then_some(head)
}

/// 编辑日期后回写:保持原值的形态(ISO 串保留时间部分)。
pub fn write_date(previous: &Value, next: Option<&str>) -> Value {
    let Some(next) = next else { return Value::Empty };
    match previous {
        Value::Text(text) if text.len() > 10 => {
            Value::Text(format!("{next}{}", text.get(10..).unwrap_or_default()))
        },
        _ => Value::Text(next.to_owned()),
    }
}

/// 不区分大小写、数字按数值比较(`Intl.Collator` 的 `numeric` + `base`)。
pub fn natural_compare(a: &str, b: &str) -> Ordering {
    let (mut left, mut right) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut digits = String::new();
                    while let Some(c) = chars.next_if(char::is_ascii_digit) {
                        digits.push(c);
                    }
                    digits.trim_start_matches('0').to_owned()
                };
                let (x, y) = (take(&mut left), take(&mut right));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order != Ordering::Equal {
                    return order;
                }
            },
            (Some(x), Some(y)) => {
                // 符号排在数字和字母前面。
                let rank = |c: char| (c.is_alphanumeric(), c.to_lowercase().next().unwrap_or(c));
                let order = rank(x).cmp(&rank(y));
                if order != Ordering::Equal {
                    return order;
                }
                left.next();
                right.next();
            },
        }
    }
}

fn compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.total_cmp(b),
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (Value::Text(a), Value::Text(b)) => natural_compare(a, b),
        _ => natural_compare(&a.text(), &b.text()),
    }
}

fn column<'a>(columns: &'a [Column], id: &str) -> Option<&'a Column> {
    columns.iter().find(|column| column.id == id)
}

/// 空值无论升降都排最后;相等保持原顺序。
pub fn sort_items<T>(
    items: &mut [T],
    row_of: impl Fn(&T) -> &dyn Any,
    sorting: &[DataTableSort],
    columns: &[Column],
) {
    let rules: Vec<(&Column, bool)> = sorting
        .iter()
        .filter_map(|sort| column(columns, &sort.id).map(|column| (column, sort.desc)))
        .collect();
    if rules.is_empty() {
        return;
    }
    items.sort_by(|left, right| {
        for &(column, desc) in &rules {
            let a = column.value_of(row_of(left));
            let b = column.value_of(row_of(right));
            let (empty_a, empty_b) = (a.is_empty(), b.is_empty());
            if empty_a || empty_b {
                if empty_a && empty_b {
                    continue;
                }
                return if empty_a { Ordering::Greater } else { Ordering::Less };
            }
            let order = compare(&a, &b);
            if order != Ordering::Equal {
                return if desc { order.reverse() } else { order };
            }
        }
        Ordering::Equal
    });
}

/// Shift + 点击表头:该列按 升序 → 降序 → 移除 循环,其他列保留。
pub fn cycle_sort(sorting: &[DataTableSort], id: &str) -> Vec<DataTableSort> {
    let mut next = sorting.to_vec();
    match next.iter().position(|sort| sort.id == id) {
        None => next.push(DataTableSort::asc(id)),
        Some(at) if !next[at].desc => next[at].desc = true,
        Some(at) => {
            next.remove(at);
        },
    }
    next
}

fn fold(value: &str) -> String {
    value.trim().to_lowercase()
}

pub fn matches_search(row: &dyn Any, columns: &[Column], search: &DataTableSearchValue) -> bool {
    let query = fold(&search.query);
    if query.is_empty() {
        return true;
    }
    columns.iter().any(|column| {
        column.is_data()
            && search.column.as_ref().is_none_or(|only| column.id == *only)
            && column.value_of(row).text().to_lowercase().contains(&query)
    })
}

pub fn matches_filter(value: &Value, filter: &DataTableFilterValue) -> bool {
    match filter {
        DataTableFilterValue::Text { query, op } => {
            let text = fold(&value.text());
            match op {
                TextFilterOp::IsEmpty => return text.is_empty(),
                TextFilterOp::IsNotEmpty => return !text.is_empty(),
                _ => {},
            }
            let query = fold(query);
            if query.is_empty() {
                return true;
            }
            match op {
                TextFilterOp::Is => text == query,
                TextFilterOp::IsNot => text != query,
                TextFilterOp::DoesNotContain => !text.contains(&query),
                TextFilterOp::StartsWith => text.starts_with(&query),
                TextFilterOp::EndsWith => text.ends_with(&query),
                _ => text.contains(&query),
            }
        },
        DataTableFilterValue::Options { values, op } => {
            if values.is_empty() {
                return true;
            }
            let hit = match value {
                Value::List(cells) => cells.iter().any(|cell| !cell.is_empty() && values.contains(cell)),
                _ => !value.is_empty() && values.contains(&value.text()),
            };
            if *op == OptionsFilterOp::IsNot { !hit } else { hit }
        },
        DataTableFilterValue::Number { min, max } => {
            if min.is_none() && max.is_none() {
                return true;
            }
            let number = match value {
                Value::Number(number) => Some(*number),
                Value::Bool(flag) => Some(f64::from(u8::from(*flag))),
                _ if value.is_empty() => None,
                _ => value.text().trim().parse().ok(),
            };
            number.is_some_and(|n: f64| {
                !n.is_nan() && min.is_none_or(|min| n >= min) && max.is_none_or(|max| n <= max)
            })
        },
        DataTableFilterValue::Date { op, from, to } => {
            let bound = if *op == DateFilterOp::Between {
                from.as_ref().or(to.as_ref())
            } else {
                from.as_ref()
            };
            let Some(bound) = bound.filter(|bound| !bound.is_empty()) else { return true };
            let Some(day) = date_key(value) else { return false };
            match op {
                DateFilterOp::Before => day < bound.as_str(),
                DateFilterOp::After => day > bound.as_str(),
                DateFilterOp::Between => {
                    from.as_ref().is_none_or(|from| day >= from.as_str())
                        && to.as_ref().is_none_or(|to| day <= to.as_str())
                },
            }
        },
    }
}

pub fn matches_filters(row: &dyn Any, columns: &[Column], filters: &[DataTableFilter]) -> bool {
    filters.iter().all(|filter| {
        column(columns, &filter.id)
            .is_none_or(|column| matches_filter(&column.value_of(row), &filter.value))
    })
}

/// 列的 `filter` → `type`/`options` → 前 500 行的值。
pub fn filter_kind<'a>(column: &Column, rows: impl IntoIterator<Item = &'a RowData>) -> FilterKind {
    if let Some(kind) = column.filter {
        return kind;
    }
    match column.kind {
        Some(ColumnType::Number) => return FilterKind::Number,
        Some(ColumnType::Date) => return FilterKind::Date,
        Some(ColumnType::Boolean | ColumnType::Select | ColumnType::Tags) => return FilterKind::Options,
        _ => {},
    }
    if column.options.is_some() {
        return FilterKind::Options;
    }
    if column.kind.is_some() {
        return FilterKind::Text;
    }
    let values: Vec<Value> = rows
        .into_iter()
        .take(500)
        .map(|row| column.value_of(&**row))
        .filter(|value| !value.is_empty())
        .collect();
    if values.is_empty() {
        return FilterKind::Text;
    }
    if values.iter().all(|value| matches!(value, Value::Number(_))) {
        return FilterKind::Number;
    }
    if values.iter().all(|value| matches!(value, Value::Bool(_))) {
        return FilterKind::Options;
    }
    if values.iter().all(|value| date_key(value).is_some()) {
        return FilterKind::Date;
    }
    if values.iter().all(|value| matches!(value, Value::Text(_))) {
        let unique: HashSet<&str> = values.iter().filter_map(Value::as_str).collect();
        if unique.len() <= 12 && unique.len() < values.len() {
            return FilterKind::Options;
        }
    }
    FilterKind::Text
}

/// options 筛选的候选项:列声明的,否则按字母排序的实际值。
pub fn filter_options<'a>(
    column: &Column,
    rows: impl IntoIterator<Item = &'a RowData>,
) -> Vec<DataTableOption> {
    if let Some(options) = &column.options {
        return options.clone();
    }
    let mut seen = BTreeSet::new();
    for row in rows {
        match column.value_of(&**row) {
            Value::List(values) => seen.extend(values.into_iter().filter(|v| !v.is_empty())),
            value if !value.is_empty() => {
                seen.insert(value.text());
            },
            _ => {},
        }
    }
    let mut values: Vec<String> = seen.into_iter().collect();
    if column.kind == Some(ColumnType::Boolean) {
        values.reverse();
    } else {
        values.sort_by(|a, b| natural_compare(a, b));
    }
    values.into_iter().map(DataTableOption::new).collect()
}

pub fn empty_filter(kind: FilterKind) -> DataTableFilterValue {
    match kind {
        FilterKind::Options => {
            DataTableFilterValue::Options { values: Vec::new(), op: OptionsFilterOp::Is }
        },
        FilterKind::Number => DataTableFilterValue::Number { min: None, max: None },
        FilterKind::Date => {
            DataTableFilterValue::Date { op: DateFilterOp::Between, from: None, to: None }
        },
        FilterKind::Text => {
            DataTableFilterValue::Text { query: String::new(), op: TextFilterOp::Contains }
        },
    }
}

/// 行树上的一个节点。
#[derive(Clone)]
pub struct Node {
    pub id:       String,
    pub row:      RowData,
    pub depth:    usize,
    pub parent:   Option<String>,
    pub children: Vec<Node>,
}

pub type RowIdFn = Rc<dyn Fn(&dyn Any, usize) -> String>;
pub type SubRowsFn = Rc<dyn Fn(&dyn Any) -> Vec<RowData>>;

pub fn build_nodes(
    data: &[RowData],
    row_id: Option<&RowIdFn>,
    sub_rows: Option<&SubRowsFn>,
) -> Vec<Node> {
    fn walk(
        rows: &[RowData],
        depth: usize,
        parent: Option<&str>,
        row_id: Option<&RowIdFn>,
        sub_rows: Option<&SubRowsFn>,
    ) -> Vec<Node> {
        rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let id = match (row_id, parent) {
                    (Some(row_id), _) => row_id(&**row, index),
                    (None, None) => index.to_string(),
                    (None, Some(parent)) => format!("{parent}.{index}"),
                };
                let children = sub_rows.map_or_else(Vec::new, |sub| {
                    walk(&sub(&**row), depth + 1, Some(&id), row_id, Some(sub))
                });
                Node {
                    id,
                    row: row.clone(),
                    depth,
                    parent: parent.map(str::to_owned),
                    children,
                }
            })
            .collect()
    }
    walk(data, 0, None, row_id, sub_rows)
}

/// 过滤并排序整棵树。父行匹配时保留全部子行;只有子行匹配时保留父行和匹配的子行。
pub fn shape_nodes(
    nodes: &[Node],
    matches: Option<&dyn Fn(&dyn Any) -> bool>,
    sorting: &[DataTableSort],
    columns: &[Column],
) -> Vec<Node> {
    let mut kept: Vec<Node> = match matches {
        Some(matches) => nodes
            .iter()
            .filter_map(|node| {
                if matches(&*node.row) {
                    return Some(node.clone());
                }
                let children = shape_nodes(&node.children, Some(matches), &[], columns);
                (!children.is_empty()).then(|| Node { children, ..node.clone() })
            })
            .collect(),
        None => nodes.to_vec(),
    };
    if sorting.is_empty() {
        return kept;
    }
    sort_items(&mut kept, |node| &*node.row, sorting, columns);
    for node in &mut kept {
        if !node.children.is_empty() {
            node.children = shape_nodes(&node.children, None, sorting, columns);
        }
    }
    kept
}

/// 已展开的行。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expanded {
    All,
    Ids(Vec<String>),
}

impl Default for Expanded {
    fn default() -> Self {
        Self::Ids(Vec::new())
    }
}

impl Expanded {
    pub fn contains(&self, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Ids(ids) => ids.iter().any(|each| each == id),
        }
    }
}

pub fn flatten_nodes(nodes: &[Node], expanded: &Expanded) -> Vec<Node> {
    fn walk(nodes: &[Node], expanded: &Expanded, into: &mut Vec<Node>) {
        for node in nodes {
            into.push(node.clone());
            if !node.children.is_empty() && expanded.contains(&node.id) {
                walk(&node.children, expanded, into);
            }
        }
    }
    let mut into = Vec::new();
    walk(nodes, expanded, &mut into);
    into
}

/// 节点连同所有后代的 id。
pub fn subtree_ids(node: &Node, into: &mut Vec<String>) {
    into.push(node.id.clone());
    for child in &node.children {
        subtree_ids(child, into);
    }
}

/// id → 节点。
pub fn index_nodes(nodes: &[Node]) -> HashMap<String, Node> {
    fn walk(nodes: &[Node], map: &mut HashMap<String, Node>) {
        for node in nodes {
            map.insert(node.id.clone(), node.clone());
            walk(&node.children, map);
        }
    }
    let mut map = HashMap::new();
    walk(nodes, &mut map);
    map
}

pub fn page_count(total: usize, page_size: usize) -> usize {
    total.div_ceil(page_size.max(1)).max(1)
}

/// 改每页行数时,原来最上面那一行仍在所到的页里。
pub fn page_after_resize(page_index: usize, page_size: usize, next: usize) -> usize {
    page_index * page_size / next.max(1)
}

pub fn row_count_text(selected: usize, on_page: usize, total: usize, pages: usize) -> String {
    if selected > 0 {
        return format!("{selected} of {total} rows selected");
    }
    if pages > 1 {
        return format!("{on_page} / {total} rows");
    }
    format!("{total} {}", if total == 1 { "row" } else { "rows" })
}

/// 选项并入当前值并排序。
pub fn page_size_choices(sizes: &[usize], current: usize) -> Vec<usize> {
    if sizes.is_empty() {
        return Vec::new();
    }
    let set: BTreeSet<usize> = sizes.iter().copied().chain([current]).collect();
    set.into_iter().collect()
}

/// 移动的落点。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Before,
    After,
}

/// 把 `moving` 里的行按原顺序插到 `target` 前或后;`target` 不在剩下的行里时原样返回。
pub fn move_rows<R: Clone>(
    data: &[R],
    id_of: impl Fn(&R) -> String,
    moving: &[String],
    target: &str,
    place: Place,
) -> Vec<R> {
    let moving: HashSet<&str> = moving.iter().map(String::as_str).collect();
    let (moved, mut rest): (Vec<R>, Vec<R>) =
        data.iter().cloned().partition(|row| moving.contains(id_of(row).as_str()));
    let Some(at) = rest.iter().position(|row| id_of(row) == target) else {
        return data.to_vec();
    };
    let at = at + usize::from(place == Place::After);
    rest.splice(at..at, moved);
    rest
}

/// 键盘移动:选中行一起越过第一个之前(或最后一个之后)的那一行,中间空隙合拢。
/// `ids` 是当前顺序;到头返回 `None`。
pub fn keyboard_move(ids: &[String], moving: &[String], down: bool) -> Option<(String, Place)> {
    let set: HashSet<&str> = moving.iter().map(String::as_str).collect();
    let indexes: Vec<usize> =
        (0..ids.len()).filter(|&index| set.contains(ids[index].as_str())).collect();
    let (&first, &last) = (indexes.first()?, indexes.last()?);
    let target = if down { ids.get(last + 1) } else { first.checked_sub(1).and_then(|at| ids.get(at)) };
    target.map(|id| (id.clone(), if down { Place::After } else { Place::Before }))
}

/// 功能列固定在两端:手柄、选择在最前,操作在最后;数据列按 `order`,没列出的按定义顺序补在后面。
pub fn order_columns(columns: &[Column], order: &[String]) -> Vec<Column> {
    let rank = |column: &Column, index: usize| {
        order.iter().position(|id| *id == column.id).unwrap_or(order.len() + index)
    };
    let mut data: Vec<(usize, &Column)> = columns
        .iter()
        .filter(|column| column.is_data())
        .enumerate()
        .map(|(index, column)| (rank(column, index), column))
        .collect();
    data.sort_by_key(|&(key, _)| key);
    let helpers =
        |helper: Helper| columns.iter().filter(move |column| column.helper == Some(helper));
    helpers(Helper::Handle)
        .chain(helpers(Helper::Select))
        .chain(data.into_iter().map(|(_, column)| column))
        .chain(helpers(Helper::Actions))
        .cloned()
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTablePinning {
    pub left:  Vec<String>,
    pub right: Vec<String>,
}

pub fn default_pinning(columns: &[Column]) -> DataTablePinning {
    let mut left: Vec<String> = columns
        .iter()
        .filter(|column| matches!(column.helper, Some(Helper::Handle | Helper::Select)))
        .map(|column| column.id.clone())
        .collect();
    if let Some(first) = columns.iter().find(|column| column.is_data()) {
        left.push(first.id.clone());
    }
    let right = columns
        .iter()
        .filter(|column| column.helper == Some(Helper::Actions))
        .map(|column| column.id.clone())
        .collect();
    DataTablePinning { left, right }
}

/// 移动后左固定的数据列数量不变:取新顺序里最前面的同样多个。
pub fn repin_after_move(pinning: &DataTablePinning, columns: &[Column]) -> DataTablePinning {
    let is_helper = |id: &String| columns.iter().any(|c| c.helper.is_some() && c.id == *id);
    let count = pinning.left.iter().filter(|id| !is_helper(id)).count();
    let data = columns
        .iter()
        .filter(|column| column.is_data() && !pinning.right.contains(&column.id))
        .take(count)
        .map(|column| column.id.clone());
    DataTablePinning {
        left:  pinning.left.iter().filter(|id| is_helper(id)).cloned().chain(data).collect(),
        right: pinning.right.clone(),
    }
}

/// 把 `id` 移到 `before` 之前;`None` 表示移到最后。
pub fn move_id(ids: &[String], id: &str, before: Option<&str>) -> Vec<String> {
    if before == Some(id) {
        return ids.to_vec();
    }
    let mut rest: Vec<String> = ids.iter().filter(|each| *each != id).cloned().collect();
    let at = before
        .and_then(|before| rest.iter().position(|each| each == before))
        .unwrap_or(rest.len());
    rest.insert(at, id.to_owned());
    rest
}

/// 一列量出的宽度。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColumnMeasure {
    /// 表头内容宽加内边距。
    pub head:      f32,
    /// max-content 宽(含表头)。
    pub content:   f32,
    /// 表头和 `minWidth` 之外的下限,超过 [`CONTENT_CAP`] 的部分不算。
    pub floor:     f32,
    pub width:     Option<f32>,
    pub min_width: Option<f32>,
    pub resizable: bool,
    pub pinned:    bool,
}

pub const CONTENT_CAP: f32 = 240.0;

/// 第 1 步求每列的自然宽与下限,第 2 步按比例压缩到容器里。顺序不能换。
pub fn fit_column_widths(measures: &[ColumnMeasure], available: f32) -> Vec<f32> {
    let columns: Vec<(f32, f32, bool)> = measures
        .iter()
        .map(|m| {
            let floor = m
                .head
                .max(m.min_width.unwrap_or(0.0))
                .max(m.floor.min(CONTENT_CAP))
                .ceil();
            if let Some(width) = m.width {
                return (width, floor, true);
            }
            if !m.resizable {
                return (m.content.ceil(), floor, true);
            }
            (m.content.min(CONTENT_CAP).max(floor).ceil(), floor, m.pinned)
        })
        .collect();
    let total: f32 = columns.iter().map(|c| c.0).sum();
    let give: f32 = columns.iter().filter(|c| !c.2).map(|c| c.0 - c.1).sum();
    let deficit = total - available;
    let share = if deficit > 0.0 && give > 0.0 { (deficit / give).min(1.0) } else { 0.0 };
    columns
        .iter()
        .map(|&(width, floor, fixed)| {
            if fixed { width } else { width - (width - floor) * share }.round()
        })
        .collect()
}

/// 不设宽度、吃掉剩余空间的那一列。
pub fn slack_column(columns: &[Column], resize_columns: bool) -> Option<usize> {
    let mut data = columns.iter().enumerate().filter(|(_, column)| column.is_data());
    if resize_columns {
        return data.filter(|(_, column)| column.resizable).last().map(|(at, _)| at);
    }
    let grow = data.clone().find(|(_, column)| column.grow);
    grow.or_else(|| data.next_back()).map(|(at, _)| at)
}

/// 视图记下的表格状态。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataTableViewState {
    pub column_filters:    Vec<DataTableFilter>,
    pub search:            DataTableSearchValue,
    pub sorting:           Vec<DataTableSort>,
    pub column_visibility: BTreeMap<String, bool>,
}

impl DataTableViewState {
    /// 列可见性只比较隐藏了哪些列。
    pub fn same(&self, other: &Self) -> bool {
        let hidden = |state: &Self| {
            state
                .column_visibility
                .iter()
                .filter(|&(_, &visible)| !visible)
                .map(|(id, _)| id.clone())
                .collect::<Vec<_>>()
        };
        self.column_filters == other.column_filters
            && self.search == other.search
            && self.sorting == other.sorting
            && hidden(self) == hidden(other)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataTableView {
    pub id:    String,
    pub name:  String,
    pub state: DataTableViewState,
}

pub fn next_view_name(views: &[DataTableView]) -> String {
    let mut index = views.len() + 1;
    loop {
        let name = format!("View {index}");
        if !views.iter().any(|view| view.name == name) {
            return name;
        }
        index += 1;
    }
}

#[derive(Clone)]
pub struct UndoStep<R> {
    pub label:     String,
    pub before:    Vec<R>,
    pub after:     Vec<R>,
    pub merge_key: Option<String>,
    /// 记下时刻(ms)。
    pub time:      f64,
}

#[derive(Clone)]
pub struct UndoState<R> {
    pub rows:    Vec<R>,
    pub past:    Vec<UndoStep<R>>,
    pub future:  Vec<UndoStep<R>>,
    /// 被上限裁掉的步数。
    pub dropped: usize,
}

impl<R: Clone> UndoState<R> {
    pub fn new(rows: Vec<R>) -> Self {
        Self { rows, past: Vec::new(), future: Vec::new(), dropped: 0 }
    }

    pub fn step_count(&self) -> usize {
        self.dropped + self.past.len()
    }

    /// 记一步。同一个 `merge_key` 在 1 秒内并进上一步;新改动清空重做。
    pub fn record(
        &mut self,
        label: impl Into<String>,
        merge_key: Option<String>,
        after: Vec<R>,
        time: f64,
        limit: usize,
    ) {
        let merge = merge_key.is_some()
            && self
                .past
                .last()
                .is_some_and(|last| last.merge_key == merge_key && time - last.time <= 1000.0);
        let before = match (merge, self.past.pop_if(|_| merge)) {
            (true, Some(last)) => last.before,
            _ => std::mem::take(&mut self.rows),
        };
        self.rows = after.clone();
        self.past.push(UndoStep { label: label.into(), before, after, merge_key, time });
        let excess = self.past.len().saturating_sub(limit);
        self.past.drain(..excess);
        self.dropped += excess;
        self.future.clear();
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.past.pop() else { return false };
        self.rows = step.before.clone();
        self.future.push(step);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.future.pop() else { return false };
        self.rows = step.after.clone();
        self.past.push(step);
        true
    }

    pub fn undo_to(&mut self, count: usize) -> bool {
        let mut changed = false;
        while self.step_count() > count && self.undo() {
            changed = true;
        }
        changed
    }
}
