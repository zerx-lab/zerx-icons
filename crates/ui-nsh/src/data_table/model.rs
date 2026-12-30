//! DataTable 的纯数据部分:取值、排序、搜索、筛选、子行、分页、列顺序与固定、列宽、撤销、视图。
//! 移植自 `packages/ui-core/src/components/data-table-model.ts`。行是 JS 传来的 JSON 对象,
//! 日期是 `YYYY-MM-DD` 开头的字符串。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_core::prelude::*;

/// 列的数据类型,决定默认显示、编辑器和筛选类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColumnType {
    #[default]
    Auto,
    Text,
    Number,
    Date,
    Boolean,
    Tags,
    Select,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterKind {
    #[default]
    Auto,
    Text,
    Number,
    Date,
    Options,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColumnAlign {
    #[default]
    Start,
    Center,
    End,
}

/// 单元格换行:一行省略号、两行后截断、任意换行。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColumnLines {
    #[default]
    Auto,
    One,
    Two,
    Wrap,
}

/// 功能列。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColumnHelper {
    #[default]
    None,
    Handle,
    Select,
    Actions,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnOption {
    pub value: SharedString,
    pub label: SharedString,
    pub color: Option<SharedString>,
}

/// 模型用到的列定义。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Column {
    pub id: SharedString,
    pub header: SharedString,
    pub label: SharedString,
    pub kind: ColumnType,
    pub filter: FilterKind,
    pub helper: ColumnHelper,
    pub options: Vec<ColumnOption>,
    pub sortable: bool,
    pub filterable: bool,
    pub hideable: bool,
    pub resizable: bool,
    pub pinnable: bool,
    pub grow: bool,
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub lines: ColumnLines,
}

impl Column {
    pub fn helper(helper: ColumnHelper) -> Self {
        let id = match helper {
            ColumnHelper::Handle => "__handle",
            ColumnHelper::Select => "__select",
            ColumnHelper::Actions => "__actions",
            ColumnHelper::None => "",
        };
        Column {
            id: id.into(),
            helper,
            ..Column::default()
        }
    }

    pub fn is_helper(&self) -> bool {
        self.helper != ColumnHelper::None
    }

    /// `label` → `header` → 把 id 按驼峰和 `_`/`-` 拆词后首字母大写。
    pub fn display_label(&self) -> SharedString {
        if !self.label.is_empty() {
            return self.label.clone();
        }
        if !self.header.is_empty() {
            return self.header.clone();
        }
        let mut words = String::new();
        let mut previous = ' ';
        for c in self.id.chars() {
            if c == '_' || c == '-' || c.is_whitespace() {
                previous = ' ';
                continue;
            }
            let boundary = previous == ' ' || (c.is_uppercase() && !previous.is_uppercase());
            if boundary && !words.is_empty() {
                words.push(' ');
            }
            words.extend(c.to_lowercase());
            previous = c;
        }
        let mut chars = words.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect::<String>().into(),
            None => SharedString::default(),
        }
    }
}

/* ── 取值 ── */

pub fn value_of<'a>(row: &'a JsonValue, id: &str) -> &'a JsonValue {
    row.get(id).unwrap_or(&JsonValue::Null)
}

pub fn is_empty_value(value: &JsonValue) -> bool {
    match value {
        JsonValue::Null => true,
        JsonValue::String(text) => text.is_empty(),
        JsonValue::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// 数字转文字:整数不带 `.0`。
pub fn number_text(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        number.to_string()
    }
}

/// 给人看和给搜索匹配的文本。
pub fn value_text(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => String::new(),
        JsonValue::String(text) => text.clone(),
        JsonValue::Bool(true) => "Yes".into(),
        JsonValue::Bool(false) => "No".into(),
        JsonValue::Number(number) => number.as_f64().map(number_text).unwrap_or_default(),
        JsonValue::Array(items) => items
            .iter()
            .map(value_text)
            .collect::<Vec<_>>()
            .join(" "),
        JsonValue::Object(_) => String::new(),
    }
}

fn is_date(head: &str) -> bool {
    let bytes = head.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        let part = &head[range];
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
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
pub fn date_key(value: &JsonValue) -> Option<&str> {
    let text = value.as_str()?;
    let head = text.get(..10)?;
    is_date(head).then_some(head)
}

/// 编辑日期后回写:ISO 串保留时间部分。
pub fn write_date(previous: &JsonValue, next: Option<&str>) -> JsonValue {
    let Some(next) = next else {
        return JsonValue::Null;
    };
    match previous.as_str().and_then(|text| text.get(10..)) {
        Some(tail) => JsonValue::String(format!("{next}{tail}")),
        None => JsonValue::String(next.to_string()),
    }
}

/* ── 排序 ── */

/// 忽略大小写,数字段按数值比。
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut left = a.chars().peekable();
    let mut right = b.chars().peekable();
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut run = String::new();
                    while let Some(c) = chars.next_if(char::is_ascii_digit) {
                        run.push(c);
                    }
                    run
                };
                let (x, y) = (take(&mut left), take(&mut right));
                let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                match x.len().cmp(&y.len()).then_with(|| x.cmp(y)) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            (Some(x), Some(y)) => {
                match x.to_lowercase().cmp(y.to_lowercase()) {
                    Ordering::Equal => {
                        left.next();
                        right.next();
                    }
                    other => return other,
                }
            }
        }
    }
}

fn compare(a: &JsonValue, b: &JsonValue) -> Ordering {
    match (a, b) {
        (JsonValue::Number(a), JsonValue::Number(b)) => a
            .as_f64()
            .partial_cmp(&b.as_f64())
            .unwrap_or(Ordering::Equal),
        (JsonValue::Bool(a), JsonValue::Bool(b)) => a.cmp(b),
        _ => natural_cmp(&value_text(a), &value_text(b)),
    }
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct SortRule {
    pub id: SharedString,
    #[prop(default)]
    pub desc: bool,
}

/// 空值无论升降都排最后;相等保持原顺序。
fn sort_nodes(nodes: &mut [Node], sorting: &[SortRule], columns: &[Column]) {
    let rules: Vec<(&str, bool)> = sorting
        .iter()
        .filter(|rule| columns.iter().any(|column| column.id == rule.id))
        .map(|rule| (&*rule.id, rule.desc))
        .collect();
    if rules.is_empty() {
        return;
    }
    nodes.sort_by(|left, right| {
        for &(id, desc) in &rules {
            let (a, b) = (value_of(&left.row, id), value_of(&right.row, id));
            match (is_empty_value(a), is_empty_value(b)) {
                (true, true) => continue,
                (true, false) => return Ordering::Greater,
                (false, true) => return Ordering::Less,
                (false, false) => {}
            }
            let order = compare(a, b);
            if order != Ordering::Equal {
                return if desc { order.reverse() } else { order };
            }
        }
        Ordering::Equal
    });
}

/// Shift + 点击表头:该列按 升序 → 降序 → 移除 循环,其他列保留。
pub fn cycle_sort(sorting: &[SortRule], id: &str) -> Vec<SortRule> {
    let mut next = sorting.to_vec();
    match next.iter().position(|rule| &*rule.id == id) {
        None => next.push(SortRule {
            id: id.to_string().into(),
            desc: false,
        }),
        Some(at) if !next[at].desc => next[at].desc = true,
        Some(at) => {
            next.remove(at);
        }
    }
    next
}

/* ── 搜索与筛选 ── */

fn fold(text: &str) -> String {
    text.trim().to_lowercase()
}

/// `only` 指定单列,否则搜所有数据列。
pub fn matches_search(
    row: &JsonValue,
    columns: &[Column],
    query: &str,
    only: Option<&str>,
) -> bool {
    let query = fold(query);
    query.is_empty()
        || columns.iter().any(|column| {
            !column.is_helper()
                && only.is_none_or(|only| &*column.id == only)
                && value_text(value_of(row, &column.id))
                    .to_lowercase()
                    .contains(&query)
        })
}

pub const TEXT_OPS: [&str; 8] = [
    "is",
    "is not",
    "contains",
    "does not contain",
    "starts with",
    "ends with",
    "is empty",
    "is not empty",
];
pub const DATE_OPS: [&str; 3] = ["between", "before", "after"];

/// 一列上的筛选值。`kind` 决定看哪些字段。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FilterValue {
    pub kind: FilterKind,
    #[prop(default)]
    pub query: SharedString,
    /// 空串是该类型的默认运算符。
    #[prop(default)]
    pub op: SharedString,
    #[prop(default)]
    pub values: Vec<SharedString>,
    #[prop(skip_none)]
    pub min: Option<f64>,
    #[prop(skip_none)]
    pub max: Option<f64>,
    #[prop(skip_none)]
    pub from: Option<SharedString>,
    #[prop(skip_none)]
    pub to: Option<SharedString>,
}

impl FilterValue {
    pub fn empty(kind: FilterKind) -> Self {
        FilterValue {
            kind,
            ..FilterValue::default()
        }
    }

    /// 实际生效的运算符。
    pub fn operator(&self) -> &str {
        if !self.op.is_empty() {
            return &self.op;
        }
        match self.kind {
            FilterKind::Date => "between",
            FilterKind::Options => "is",
            _ => "contains",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct Filter {
    pub id: SharedString,
    pub value: FilterValue,
}

pub fn matches_filter(value: &JsonValue, filter: &FilterValue) -> bool {
    let op = filter.operator();
    match filter.kind {
        FilterKind::Options => {
            if filter.values.is_empty() {
                return true;
            }
            let hit = |cell: &JsonValue| {
                !is_empty_value(cell) && {
                    let text = value_text(cell);
                    filter.values.iter().any(|value| **value == *text)
                }
            };
            let found = match value {
                JsonValue::Array(cells) => cells.iter().any(hit),
                cell => hit(cell),
            };
            found != (op == "is not")
        }
        FilterKind::Number => {
            if filter.min.is_none() && filter.max.is_none() {
                return true;
            }
            let number = match value {
                JsonValue::Number(number) => number.as_f64(),
                JsonValue::String(text) => text.trim().parse().ok(),
                _ => None,
            };
            number.is_some_and(|number| {
                filter.min.is_none_or(|min| number >= min)
                    && filter.max.is_none_or(|max| number <= max)
            })
        }
        FilterKind::Date => {
            let (from, to) = (filter.from.as_deref(), filter.to.as_deref());
            let bound = if op == "between" { from.or(to) } else { from };
            let Some(bound) = bound.filter(|bound| !bound.is_empty()) else {
                return true;
            };
            let Some(day) = date_key(value) else {
                return false;
            };
            match op {
                "before" => day < bound,
                "after" => day > bound,
                _ => from.is_none_or(|from| day >= from) && to.is_none_or(|to| day <= to),
            }
        }
        FilterKind::Text | FilterKind::Auto => {
            let text = fold(&value_text(value));
            match op {
                "is empty" => return text.is_empty(),
                "is not empty" => return !text.is_empty(),
                _ => {}
            }
            let query = fold(&filter.query);
            if query.is_empty() {
                return true;
            }
            match op {
                "is" => text == query,
                "is not" => text != query,
                "does not contain" => !text.contains(&query),
                "starts with" => text.starts_with(&query),
                "ends with" => text.ends_with(&query),
                _ => text.contains(&query),
            }
        }
    }
}

pub fn matches_filters(row: &JsonValue, columns: &[Column], filters: &[Filter]) -> bool {
    filters.iter().all(|filter| {
        !columns.iter().any(|column| column.id == filter.id)
            || matches_filter(value_of(row, &filter.id), &filter.value)
    })
}

/// 列的 `filter` → `type`/`options` → 前 500 行的值。
pub fn filter_kind<'a>(column: &Column, rows: impl Iterator<Item = &'a JsonValue>) -> FilterKind {
    if column.filter != FilterKind::Auto {
        return column.filter;
    }
    match column.kind {
        ColumnType::Number => return FilterKind::Number,
        ColumnType::Date => return FilterKind::Date,
        ColumnType::Boolean | ColumnType::Select | ColumnType::Tags => return FilterKind::Options,
        _ if !column.options.is_empty() => return FilterKind::Options,
        ColumnType::Text | ColumnType::Link => return FilterKind::Text,
        ColumnType::Auto => {}
    }
    let values: Vec<&JsonValue> = rows
        .take(500)
        .map(|row| value_of(row, &column.id))
        .filter(|value| !is_empty_value(value))
        .collect();
    if values.is_empty() {
        return FilterKind::Text;
    }
    if values.iter().all(|value| value.is_number()) {
        return FilterKind::Number;
    }
    if values.iter().all(|value| value.is_boolean()) {
        return FilterKind::Options;
    }
    if values.iter().all(|value| date_key(value).is_some()) {
        return FilterKind::Date;
    }
    if values.iter().all(|value| value.is_string()) {
        let unique: BTreeSet<&str> = values.iter().filter_map(|value| value.as_str()).collect();
        if unique.len() <= 12 && unique.len() < values.len() {
            return FilterKind::Options;
        }
    }
    FilterKind::Text
}

/// options 筛选的候选项:列声明的,否则按字母排序的实际值。
pub fn filter_options<'a>(
    column: &Column,
    rows: impl Iterator<Item = &'a JsonValue>,
) -> Vec<ColumnOption> {
    if !column.options.is_empty() {
        return column.options.clone();
    }
    let mut seen = BTreeSet::new();
    for row in rows {
        match value_of(row, &column.id) {
            JsonValue::Array(cells) => seen.extend(
                cells
                    .iter()
                    .filter(|cell| !is_empty_value(cell))
                    .map(value_text),
            ),
            cell if !is_empty_value(cell) => {
                seen.insert(value_text(cell));
            }
            _ => {}
        }
    }
    let mut seen: Vec<String> = seen.into_iter().collect();
    if column.kind == ColumnType::Boolean {
        seen.reverse();
    } else {
        seen.sort_by(|a, b| natural_cmp(a, b));
    }
    seen.into_iter()
        .map(|value| ColumnOption {
            value: value.clone().into(),
            label: value.into(),
            color: None,
        })
        .collect()
}

/* ── 行树与分页 ── */

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: SharedString,
    pub row: Rc<JsonValue>,
    pub depth: usize,
    pub parent: Option<SharedString>,
    pub children: Vec<Node>,
}

/// `id_key` 是行里作 id 的字段,缺了就用序号;`sub_key` 是子行字段(空串表示没有子行)。
pub fn build_nodes(data: &[Rc<JsonValue>], id_key: &str, sub_key: &str) -> Vec<Node> {
    fn walk(
        rows: Vec<Rc<JsonValue>>,
        depth: usize,
        parent: Option<&SharedString>,
        id_key: &str,
        sub_key: &str,
    ) -> Vec<Node> {
        rows.into_iter()
            .enumerate()
            .map(|(index, row)| {
                let own = value_text(value_of(&row, id_key));
                let id: SharedString = if !own.is_empty() {
                    own.into()
                } else {
                    match parent {
                        Some(parent) => format!("{parent}.{index}").into(),
                        None => index.to_string().into(),
                    }
                };
                let children = match row.get(sub_key).and_then(JsonValue::as_array) {
                    Some(children) if !sub_key.is_empty() => walk(
                        children.iter().cloned().map(Rc::new).collect(),
                        depth + 1,
                        Some(&id),
                        id_key,
                        sub_key,
                    ),
                    _ => Vec::new(),
                };
                Node {
                    id,
                    row,
                    depth,
                    parent: parent.cloned(),
                    children,
                }
            })
            .collect()
    }
    walk(data.to_vec(), 0, None, id_key, sub_key)
}

/// 过滤并排序整棵树。父行匹配时保留全部子行;只有子行匹配时保留父行和匹配的子行。
pub fn shape_nodes(
    nodes: &[Node],
    matches: Option<&dyn Fn(&JsonValue) -> bool>,
    sorting: &[SortRule],
    columns: &[Column],
) -> Vec<Node> {
    let mut kept: Vec<Node> = match matches {
        None => nodes.to_vec(),
        Some(matches) => nodes
            .iter()
            .filter_map(|node| {
                if matches(&node.row) {
                    return Some(node.clone());
                }
                let children = shape_nodes(&node.children, Some(matches), &[], columns);
                (!children.is_empty()).then(|| Node {
                    children,
                    ..node.clone()
                })
            })
            .collect(),
    };
    if sorting.is_empty() {
        return kept;
    }
    sort_nodes(&mut kept, sorting, columns);
    for node in &mut kept {
        if !node.children.is_empty() {
            node.children = shape_nodes(&node.children, None, sorting, columns);
        }
    }
    kept
}

/// 展开的行。`All` 是全部展开。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expanded {
    pub all: bool,
    pub ids: HashSet<SharedString>,
}

impl Expanded {
    pub fn contains(&self, id: &SharedString) -> bool {
        self.all || self.ids.contains(id)
    }
}

pub fn flatten_nodes(nodes: &[Node], expanded: &Expanded, into: &mut Vec<Node>) {
    for node in nodes {
        into.push(node.clone());
        if !node.children.is_empty() && expanded.contains(&node.id) {
            flatten_nodes(&node.children, expanded, into);
        }
    }
}

/// 节点连同所有后代的 id。
pub fn subtree_ids(node: &Node, into: &mut Vec<SharedString>) {
    into.push(node.id.clone());
    for child in &node.children {
        subtree_ids(child, into);
    }
}

pub fn index_nodes<'a>(nodes: &'a [Node], into: &mut HashMap<SharedString, &'a Node>) {
    for node in nodes {
        into.insert(node.id.clone(), node);
        index_nodes(&node.children, into);
    }
}

/// 把这些行(连同子行)设成 `value`;子行全选上时父行也算选中,否则父行取消。
pub fn select_ids(
    nodes: &[Node],
    selection: &HashSet<SharedString>,
    ids: &[SharedString],
    value: bool,
) -> HashSet<SharedString> {
    let mut by_id = HashMap::new();
    index_nodes(nodes, &mut by_id);
    let mut next = selection.clone();
    for id in ids {
        let mut tree = Vec::new();
        match by_id.get(id) {
            Some(node) => subtree_ids(node, &mut tree),
            None => tree.push(id.clone()),
        }
        for id in tree {
            if value {
                next.insert(id);
            } else {
                next.remove(&id);
            }
        }
    }
    let mut parents: Vec<&&Node> = by_id.values().filter(|n| !n.children.is_empty()).collect();
    parents.sort_by_key(|node| std::cmp::Reverse(node.depth));
    for node in parents {
        if node.children.iter().all(|child| next.contains(&child.id)) {
            next.insert(node.id.clone());
        } else {
            next.remove(&node.id);
        }
    }
    next
}

/// 选中的节点 id;父行整棵选中时只算父行。
pub fn selected_top(nodes: &[Node], selection: &HashSet<SharedString>) -> Vec<Node> {
    fn walk(nodes: &[Node], selection: &HashSet<SharedString>, into: &mut Vec<Node>) {
        for node in nodes {
            if selection.contains(&node.id) {
                into.push(node.clone());
            } else {
                walk(&node.children, selection, into);
            }
        }
    }
    let mut result = Vec::new();
    walk(nodes, selection, &mut result);
    result
}

pub fn page_count(total: usize, page_size: usize) -> usize {
    total.div_ceil(page_size.max(1)).max(1)
}

/// 改每页行数时,原来最上面那一行仍在所到的页里。
pub fn page_after_resize(page: usize, size: usize, next: usize) -> usize {
    page * size / next.max(1)
}

pub fn row_count_text(selected: usize, on_page: usize, total: usize, pages: usize) -> String {
    if selected > 0 {
        format!("{selected} of {total} rows selected")
    } else if pages > 1 {
        format!("{on_page} / {total} rows")
    } else {
        format!("{total} {}", if total == 1 { "row" } else { "rows" })
    }
}

/// 选项并入当前值并排序。
pub fn page_size_choices(sizes: &[u32], current: u32) -> Vec<u32> {
    if sizes.is_empty() {
        return Vec::new();
    }
    let mut all: BTreeSet<u32> = sizes.iter().copied().collect();
    all.insert(current);
    all.into_iter().collect()
}

/* ── 移动行与列 ── */

/// 把 `moving` 移到 `target` 的前面或后面,按行 id。
pub fn move_rows(
    data: &[Rc<JsonValue>],
    id_key: &str,
    moving: &[SharedString],
    target: &str,
    after: bool,
) -> Vec<Rc<JsonValue>> {
    let is_moving = |row: &JsonValue| {
        let id = value_text(value_of(row, id_key));
        moving.iter().any(|m| **m == *id)
    };
    let mut rest: Vec<Rc<JsonValue>> = data.iter().filter(|r| !is_moving(r)).cloned().collect();
    let Some(at) = rest
        .iter()
        .position(|row| value_text(value_of(row, id_key)) == target)
    else {
        return data.to_vec();
    };
    let moved: Vec<_> = data.iter().filter(|r| is_moving(r)).cloned().collect();
    let at = at + usize::from(after);
    rest.splice(at..at, moved);
    rest
}

/// 键盘移动:选中行一起越过第一个之前(或最后一个之后)的那一行。返回 (目标 id, 放在后面)。
pub fn keyboard_move(
    ids: &[SharedString],
    moving: &[SharedString],
    down: bool,
) -> Option<(SharedString, bool)> {
    let mut indexes = ids
        .iter()
        .enumerate()
        .filter(|(_, id)| moving.contains(id))
        .map(|(index, _)| index);
    let first = indexes.next()?;
    let last = indexes.next_back().unwrap_or(first);
    let target = if down {
        ids.get(last + 1)
    } else {
        first.checked_sub(1).and_then(|at| ids.get(at))
    }?;
    Some((target.clone(), down))
}

/// 功能列固定在两端:手柄、选择在最前,操作在最后;数据列按 `order`,没列出的按定义顺序补在后面。
/// 返回列在 `columns` 里的下标。
pub fn order_columns(columns: &[Column], order: &[SharedString]) -> Vec<usize> {
    let mut data: Vec<(usize, usize)> = columns
        .iter()
        .enumerate()
        .filter(|(_, column)| !column.is_helper())
        .enumerate()
        .map(|(position, (index, column))| {
            let rank = order
                .iter()
                .position(|id| *id == column.id)
                .unwrap_or(order.len() + position);
            (rank, index)
        })
        .collect();
    data.sort_unstable();
    let helpers = |helper: ColumnHelper| {
        columns
            .iter()
            .enumerate()
            .filter(move |(_, c)| c.helper == helper)
            .map(|(index, _)| index)
    };
    helpers(ColumnHelper::Handle)
        .chain(helpers(ColumnHelper::Select))
        .chain(data.into_iter().map(|(_, index)| index))
        .chain(helpers(ColumnHelper::Actions))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct Pinning {
    #[prop(default)]
    pub left: Vec<SharedString>,
    #[prop(default)]
    pub right: Vec<SharedString>,
}

pub fn default_pinning<'a>(columns: impl Iterator<Item = &'a Column> + Clone) -> Pinning {
    let mut left: Vec<SharedString> = columns
        .clone()
        .filter(|c| matches!(c.helper, ColumnHelper::Handle | ColumnHelper::Select))
        .map(|c| c.id.clone())
        .collect();
    left.extend(columns.clone().find(|c| !c.is_helper()).map(|c| c.id.clone()));
    Pinning {
        left,
        right: columns
            .filter(|c| c.helper == ColumnHelper::Actions)
            .map(|c| c.id.clone())
            .collect(),
    }
}

/// 移动后左固定的数据列数量不变:取新顺序里最前面的同样多个。
pub fn repin_after_move<'a>(
    pinning: &Pinning,
    columns: impl Iterator<Item = &'a Column> + Clone,
) -> Pinning {
    let helper = |id: &SharedString| columns.clone().any(|c| c.is_helper() && c.id == *id);
    let count = pinning.left.iter().filter(|id| !helper(id)).count();
    let mut left: Vec<SharedString> = pinning.left.iter().filter(|id| helper(id)).cloned().collect();
    left.extend(
        columns
            .clone()
            .filter(|c| !c.is_helper() && !pinning.right.contains(&c.id))
            .take(count)
            .map(|c| c.id.clone()),
    );
    Pinning {
        left,
        right: pinning.right.clone(),
    }
}

/// 把 `id` 移到 `before` 之前;`None` 表示移到最后。
pub fn move_id(ids: &[SharedString], id: &str, before: Option<&str>) -> Vec<SharedString> {
    if before == Some(id) {
        return ids.to_vec();
    }
    let Some(moved) = ids.iter().find(|each| &***each == id).cloned() else {
        return ids.to_vec();
    };
    let mut rest: Vec<SharedString> = ids.iter().filter(|each| &***each != id).cloned().collect();
    let at = before
        .and_then(|before| rest.iter().position(|each| &**each == before))
        .unwrap_or(rest.len());
    rest.insert(at, moved);
    rest
}

/* ── 列宽 ── */

#[derive(Debug, Clone, Copy, Default)]
pub struct ColumnMeasure {
    /// 表头内容宽加内边距。
    pub head: f32,
    /// max-content 宽(含表头)。
    pub content: f32,
    pub floor: f32,
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub resizable: bool,
    pub pinned: bool,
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
            match m.width {
                Some(width) => (width, floor, true),
                None if !m.resizable => (m.content.ceil(), floor, true),
                None => (m.content.min(CONTENT_CAP).max(floor).ceil(), floor, m.pinned),
            }
        })
        .collect();
    let total: f32 = columns.iter().map(|c| c.0).sum();
    let give: f32 = columns.iter().filter(|c| !c.2).map(|c| c.0 - c.1).sum();
    let deficit = total - available;
    let share = if deficit > 0.0 && give > 0.0 {
        (deficit / give).min(1.0)
    } else {
        0.0
    };
    columns
        .iter()
        .map(|&(width, floor, fixed)| {
            if fixed {
                width.round()
            } else {
                (width - (width - floor) * share).round()
            }
        })
        .collect()
}

/// 不设宽度、吃掉剩余空间的那一列。
pub fn slack_column<'a>(
    columns: impl Iterator<Item = &'a Column> + Clone,
    resize_columns: bool,
) -> Option<usize> {
    let data = columns.enumerate().filter(|(_, c)| !c.is_helper());
    if resize_columns {
        return data.filter(|(_, c)| c.resizable).last().map(|(i, _)| i);
    }
    data.clone()
        .find(|(_, c)| c.grow)
        .or_else(|| data.last())
        .map(|(i, _)| i)
}

/* ── 视图 ── */

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ViewState {
    #[prop(default)]
    pub column_filters: Vec<Filter>,
    #[prop(default)]
    pub search: SharedString,
    #[prop(default)]
    pub sorting: Vec<SortRule>,
    /// `{ [columnId]: false }` 是隐藏的列。
    #[prop(default)]
    pub column_visibility: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct View {
    pub id: SharedString,
    pub name: SharedString,
    pub state: ViewState,
}

/// 隐藏的列只比较集合。
pub fn same_view_state(a: &ViewState, b: &ViewState) -> bool {
    // 列可见性只比较隐藏了哪些列
    let hidden = |state: &ViewState| {
        let hidden = state.column_visibility.iter().filter(|(_, shown)| !**shown);
        hidden.map(|(id, _)| id.clone()).collect::<HashSet<_>>()
    };
    a.column_filters == b.column_filters
        && a.search == b.search
        && a.sorting == b.sorting
        && hidden(a) == hidden(b)
}

pub fn next_view_name(views: &[View]) -> SharedString {
    let mut index = views.len() + 1;
    loop {
        let name = format!("View {index}");
        if views.iter().all(|view| *view.name != *name) {
            return name.into();
        }
        index += 1;
    }
}

/* ── 撤销 ── */

pub type Rows = Rc<Vec<Rc<JsonValue>>>;

#[derive(Debug, Clone)]
pub struct UndoStep {
    pub before: Rows,
    pub after: Rows,
    pub merge_key: Option<String>,
    pub time: f64,
}

#[derive(Debug, Clone, Default)]
pub struct History {
    pub past: Vec<UndoStep>,
    pub future: Vec<UndoStep>,
}

pub const HISTORY_LIMIT: usize = 100;

impl History {
    /// 记一步。同一个 `merge_key` 在 1 秒内并进上一步;新改动清空重做。
    pub fn record(&mut self, before: Rows, after: Rows, merge_key: Option<String>, time: f64) {
        self.future.clear();
        if let Some(last) = self.past.last_mut()
            && merge_key.is_some()
            && last.merge_key == merge_key
            && time - last.time <= 1000.0
        {
            last.after = after;
            last.time = time;
            return;
        }
        self.past.push(UndoStep {
            before,
            after,
            merge_key,
            time,
        });
        if self.past.len() > HISTORY_LIMIT {
            self.past.remove(0);
        }
    }

    pub fn undo(&mut self) -> Option<Rows> {
        let step = self.past.pop()?;
        let rows = step.before.clone();
        self.future.push(step);
        Some(rows)
    }

    pub fn redo(&mut self) -> Option<Rows> {
        let step = self.future.pop()?;
        let rows = step.after.clone();
        self.past.push(step);
        Some(rows)
    }
}

#[cfg(test)]
mod tests;
