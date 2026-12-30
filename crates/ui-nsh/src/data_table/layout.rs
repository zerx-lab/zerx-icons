//! 列宽与布局过渡。
//!
//! 每个单元格上报内容的自然宽度,按 [`fit_column_widths`] 分给各列。单元格内容是一条
//! 不换行的 flex 项,量出来的就是 max-content 宽;只有截断的文字会被压窄,所以键变了
//! (数据条数、每页行数、尺寸、列)时放开全部宽度重量一轮,量完的结果一直沿用到下一轮,
//! 翻页、排序和换位不改列宽。

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use nsh_core::element::request_animation_frame;
use nsh_core::prelude::*;

use super::model::*;
use crate::primitives::{Tier, fade, travel};
use crate::table::cell_padding;
use crate::theme::{Size, reduced_motion};

/// 功能列的固定宽度。
pub(super) fn helper_width(helper: ColumnHelper) -> f32 {
    match helper {
        ColumnHelper::Select => 28.0,
        ColumnHelper::Handle => 20.0,
        ColumnHelper::Actions => 36.0,
        ColumnHelper::None => 0.0,
    }
}

/// 单元格左右内边距。
pub(super) fn padding(columns: &[Column], at: usize, size: Size) -> (f32, f32) {
    let cell = cell_padding(size).1;
    match columns.get(at).map_or(ColumnHelper::None, |c| c.helper) {
        ColumnHelper::Select => (8.0, 4.0),
        ColumnHelper::Handle => (4.0, 0.0),
        ColumnHelper::Actions => (4.0, 4.0),
        ColumnHelper::None if at > 0 && columns[at - 1].helper == ColumnHelper::Select => {
            (8.0, cell)
        }
        ColumnHelper::None => (cell, cell),
    }
}

#[derive(Debug, Clone, Copy)]
struct Report {
    width: f32,
    head: bool,
}

/// 量到的内容宽度。
#[derive(Clone, Copy)]
pub(super) struct Layout {
    /// 键是(列 id, 单元格序号)。
    reports: Stored<HashMap<(SharedString, u64), Report>>,
    /// 量完那一刻每列的(表头最宽, 内容最宽)。
    measured: Stored<HashMap<SharedString, (f32, f32)>>,
    revision: Signal<u64>,
    /// 列最窄压到多宽(有子行时首列放得下最长的词)。
    floors: Stored<HashMap<SharedString, f32>>,
    /// 正在重量:单元格不设宽度。
    pub measuring: Signal<bool>,
    pub available: Signal<f32>,
    next: Stored<u64>,
    round: Stored<u64>,
    /// 开了调宽时第一次算出的宽度,之后不再随容器变。
    initial: Stored<HashMap<SharedString, f32>>,
}

impl Layout {
    pub fn new() -> Self {
        Self {
            reports: stored(HashMap::new()),
            measured: stored(HashMap::new()),
            revision: signal(0),
            floors: stored(HashMap::new()),
            measuring: signal(true),
            available: signal(0.0),
            next: stored(0),
            round: stored(0),
            initial: stored(HashMap::new()),
        }
    }

    pub fn claim(&self) -> u64 {
        self.next.with(|next| {
            *next += 1;
            *next
        })
    }

    /// 单元格内容排版后上报(含内边距)。不在重量时只记第一次:之后的值可能被截断过。
    pub fn report(&self, column: &SharedString, cell: u64, width: f32, head: bool) {
        let measuring = untracked(|| self.measuring.try_get()) == Some(true);
        self.reports.try_with(|reports| {
            let report = reports
                .entry((column.clone(), cell))
                .or_insert(Report { width, head });
            if measuring {
                report.width = width;
            }
        });
        // 量完之后才出现的列
        let added = !measuring
            && self.measured.try_with(|measured| {
                let missing = !measured.is_empty() && !measured.contains_key(column);
                if missing {
                    measured.insert(column.clone(), (if head { width } else { 0.0 }, width));
                }
                missing
            }) == Some(true);
        if added {
            self.revision.update(|revision| *revision += 1);
        }
    }

    pub fn report_floor(&self, column: &SharedString, width: f32) {
        self.floors.try_with(|floors| {
            let floor = floors.entry(column.clone()).or_default();
            *floor = floor.max(width);
        });
    }

    pub fn remove(&self, column: &SharedString, cell: u64) {
        self.reports
            .try_with(|reports| reports.remove(&(column.clone(), cell)));
    }

    /// 重量一轮:放开宽度,排版两帧后收回。
    pub fn remeasure(&self) {
        self.measuring.set(true);
        self.initial.with(HashMap::clear);
        self.floors.with(HashMap::clear);
        let this = *self;
        let round = self.round.with(|round| {
            *round += 1;
            *round
        });
        request_animation_frame(move |_| {
            request_animation_frame(move |_| {
                if this.round.try_with(|current| *current) != Some(round) {
                    return;
                }
                let widest = this.reports.with(|reports| {
                    let mut widest: HashMap<SharedString, (f32, f32)> = HashMap::new();
                    for ((column, _), report) in reports.iter() {
                        let (head, content) = widest.entry(column.clone()).or_default();
                        if report.head {
                            *head = head.max(report.width);
                        }
                        *content = content.max(report.width);
                    }
                    widest
                });
                this.measured.with(|measured| *measured = widest);
                this.measuring.set(false);
            });
        });
    }

    /// 各列宽度;量好之前是空的。
    #[allow(clippy::too_many_arguments)]
    pub fn widths(
        &self,
        columns: &[Column],
        lines: &[ColumnLines],
        resize: bool,
        sizing: &BTreeMap<String, f64>,
        pinning: &Pinning,
        // 最窄也要放得下内容(日期编辑器)
        rigid: impl Fn(&Column) -> bool,
    ) -> Vec<f32> {
        let available = self.available.get();
        self.revision.get();
        if self.measuring.get() || available <= 0.0 {
            return Vec::new();
        }
        let measures: Vec<ColumnMeasure> = self.measured.with(|widest| {
            columns
                .iter()
                .enumerate()
                .map(|(at, column)| {
                    let pinned = pinning.left.contains(&column.id)
                        || pinning.right.contains(&column.id);
                    if column.is_helper() {
                        let width = helper_width(column.helper);
                        return ColumnMeasure {
                            width: Some(width),
                            pinned,
                            ..ColumnMeasure::default()
                        };
                    }
                    let (head, mut content) =
                        widest.get(&column.id).copied().unwrap_or_default();
                    let mut floor = self
                        .floors
                        .with(|floors| floors.get(&column.id).copied())
                        .unwrap_or(0.0)
                        .min(CONTENT_CAP);
                    if rigid(column) {
                        floor = floor.max(content.min(CONTENT_CAP));
                    }
                    // 设了行数的列只占分到的宽度,不按内容撑开
                    if lines.get(at).is_some_and(|lines| *lines != ColumnLines::Auto) {
                        content = head;
                    }
                    ColumnMeasure {
                        head,
                        content,
                        floor,
                        width: column.width,
                        min_width: column.min_width,
                        resizable: column.resizable,
                        pinned,
                    }
                })
                .collect()
        });
        let mut widths = fit_column_widths(&measures, available);
        if resize {
            self.initial.with(|initial| {
                for (column, width) in columns.iter().zip(widths.iter_mut()) {
                    if column.is_helper() {
                        continue;
                    }
                    let first = *initial.entry(column.id.clone()).or_insert(*width);
                    *width = sizing.get(&*column.id).map_or(first, |w| *w as f32);
                }
            });
        }
        let total: f32 = widths.iter().sum();
        if total < available
            && let Some(slack) = slack_column(columns.iter(), resize)
            && !(resize && sizing.contains_key(&*columns[slack].id))
        {
            widths[slack] += available - total;
        }
        widths
    }
}

/* ── 布局过渡(FLIP) ── */

type Values = Stored<HashMap<SharedString, AnimatedValue>>;

/// 换位的单元格和行从原处滑到新位置,新出现的淡入。位移与透明度按列 id、行 id 存,
/// 单元格重建后接着用同一个值。
#[derive(Clone)]
pub(super) struct Flip {
    owner: Rc<Owner>,
    column_x: Values,
    column_shown: Values,
    row_y: Values,
    row_shown: Values,
    /// 上一次量到的列起点和行顶(相对父级,不含位移)。
    column_at: Stored<HashMap<SharedString, f32>>,
    row_at: Stored<HashMap<SharedString, f32>>,
    /// 打开时,量到的位置变化要做过渡。
    armed: Stored<bool>,
    round: Stored<u64>,
}

impl Flip {
    pub fn new() -> Self {
        Self {
            owner: Rc::new(Owner::current()),
            column_x: stored(HashMap::new()),
            column_shown: stored(HashMap::new()),
            row_y: stored(HashMap::new()),
            row_shown: stored(HashMap::new()),
            column_at: stored(HashMap::new()),
            row_at: stored(HashMap::new()),
            armed: stored(false),
            round: stored(0),
        }
    }

    fn value(&self, values: Values, id: &SharedString, initial: f32) -> AnimatedValue {
        if let Some(value) = values.with(|values| values.get(id).copied()) {
            return value;
        }
        let value = self.owner.run(|| animated_value(initial));
        values.with(|values| values.insert(id.clone(), value));
        value
    }

    pub fn column_x(&self, id: &SharedString) -> AnimatedValue {
        self.value(self.column_x, id, 0.0)
    }

    pub fn column_shown(&self, id: &SharedString) -> AnimatedValue {
        self.value(self.column_shown, id, 1.0)
    }

    pub fn row_y(&self, id: &SharedString) -> AnimatedValue {
        self.value(self.row_y, id, 0.0)
    }

    pub fn row_shown(&self, id: &SharedString) -> AnimatedValue {
        self.value(self.row_shown, id, 1.0)
    }

    /// 接下来两帧里的位置变化(移动、展开、编辑结束)从旧位置滑过去。
    pub fn arm(&self) {
        if reduced_motion() {
            return;
        }
        self.armed.replace(true);
        let (armed, round) = (self.armed, self.round);
        let this = round.with(|round| {
            *round += 1;
            *round
        });
        request_animation_frame(move |_| {
            request_animation_frame(move |_| {
                if round.try_with(|round| *round) == Some(this) {
                    armed.replace(false);
                }
            });
        });
    }

    fn moved(&self, at: Stored<HashMap<SharedString, f32>>, values: Values, id: &SharedString, to: f32) {
        let from = at.with(|at| at.insert(id.clone(), to));
        if let Some(from) = from
            && (from - to).abs() > 0.5
            && self.armed.get()
        {
            let value = self.value(values, id, 0.0);
            value.set(from - to);
            travel(&value, 0.0, Tier::Moderate);
        }
    }

    /// 表头量到列起点。
    pub fn column_moved(&self, id: &SharedString, x: f32) {
        self.moved(self.column_at, self.column_x, id, x);
    }

    /// 表身量到行顶。
    pub fn row_moved(&self, id: &SharedString, y: f32) {
        self.moved(self.row_at, self.row_y, id, y);
    }

    /// 拖动松手的列从副本的位置滑向落点。
    pub fn lift_column(&self, id: &SharedString, by: f32) {
        self.column_at.with(|at| {
            if let Some(at) = at.get_mut(id) {
                *at += by;
            }
        });
    }

    pub fn reveal_column(&self, id: &SharedString) {
        if reduced_motion() {
            return;
        }
        let value = self.column_shown(id);
        value.set(0.0);
        fade(&value, 1.0, Tier::Moderate);
    }

    pub fn reveal_row(&self, id: &SharedString) {
        if reduced_motion() {
            return;
        }
        let value = self.row_shown(id);
        value.set(0.0);
        fade(&value, 1.0, Tier::Moderate);
    }
}
