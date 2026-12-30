//! `Table` 与 `DataTable` 共用的表格排版元素:量单元格、分配列宽、摆放行,固定列与吸顶表头,
//! 行线(随高亮与选中隐藏)、固定边线与边缘渐隐、换序时的 FLIP。
//!
//! gpui 没有表格布局和 `position: sticky`,所以单元格各自作为根节点量尺寸,再用 `prepaint_at`
//! 摆到位;行高亮和表头高亮仍是 [`Group`] 的,这里只为每行(表头格)登记一个占位项。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, Entity,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Style, Styled as _, Window, div, fill, linear_color_stop, linear_gradient, point, px, relative,
    size,
};

use crate::data_table::model::{ColumnMeasure, fit_column_widths};
use crate::primitives::{Group, SpringValue, Tier, Tween};
use crate::theme::{ActiveZx as _, color};
use crate::tokens::Timing;

/// 渐隐带宽度。
pub(crate) const FADE: f32 = 48.0;
/// 固定边线在内容滚进这段距离时渐变出现。
const EDGE_RAMP: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pin {
    Start,
    End,
}

/// 一格。`element` 是带内边距的整格内容,宽高都撑满(`w_full().h_full()`)。
pub(crate) struct Cell {
    pub element: AnyElement,
    /// 自动列宽的下限(最长单词加内边距);`None` 与单行宽度相同,不收缩。
    pub min: Option<Pixels>,
    /// 占几列(空状态整行)。
    pub span: usize,
    /// 画底边。
    pub rule: bool,
    /// 表头格参与的横向高亮序号。
    pub hover: Option<usize>,
    /// 整格占可见宽度(空状态的内容盒)。
    pub follow_viewport: bool,
    /// 整格不画(拖动中的原位由调用方降透明度,这里只管位移)。
    pub dim: f32,
    /// 量列宽时代替 `element` 的静止内容(编辑控件的固有宽度不该撑开列)。
    pub probe: Option<AnyElement>,
}

impl Cell {
    pub fn new(element: impl IntoElement) -> Self {
        Self {
            element: element.into_any_element(),
            min: None,
            span: 1,
            rule: true,
            hover: None,
            follow_viewport: false,
            dim: 1.0,
            probe: None,
        }
    }
}

pub(crate) struct Row {
    /// 跨帧稳定的键:行线过渡与换序动画按它对应。
    pub key: u64,
    pub cells: Vec<Cell>,
    /// 行高亮序号与选中;`None` 不参与高亮(表头、骨架、空状态)。
    pub item: Option<(usize, bool)>,
    pub header: bool,
    /// 选中造成的隐藏(自己或下一行选中)。
    pub rule_hidden: bool,
    /// 展开子行时的揭开进度(0..=1):自上而下裁剪并淡入。
    pub reveal: f32,
    /// 整行铺一层悬停底色(行菜单开着)。
    pub tinted: bool,
    /// 高亮序号登记用的占位元素(行焦点与按键挂在它上面);按(宽,高)建。
    pub frame: Option<Box<dyn FnOnce(f32, f32) -> AnyElement>>,
}

impl Row {
    pub fn new(key: u64, cells: Vec<Cell>) -> Self {
        Self {
            key,
            cells,
            item: None,
            header: false,
            rule_hidden: false,
            reveal: 1.0,
            tinted: false,
            frame: None,
        }
    }
}

/// 收起子行时留下的静态副本:画在原位置,自下而上裁掉。
pub(crate) struct GhostRow {
    /// 相对内容顶部的位置。
    pub top: f32,
    pub height: f32,
    pub cells: Vec<AnyElement>,
    pub progress: f32,
}

pub(crate) enum Columns {
    /// HTML 自动表格布局;给了宽度的列固定。
    Auto(Vec<Option<f32>>),
    /// DataTable 的分配:量一次单元格,按 [`fit_column_widths`] 压进可见宽度;`key` 变了才重量。
    Measured {
        specs: Vec<ColumnSpec>,
        key: u64,
        /// 可拖动调宽:第一次算出的宽度之后不再随容器变,`sizing` 优先。
        resize: bool,
        sizing: Vec<Option<f32>>,
        /// 不设宽度、吃掉剩余空间的那一列。
        slack: Option<usize>,
    },
}

/// 一列的宽度约束。
#[derive(Clone, Copy, Default)]
pub(crate) struct ColumnSpec {
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub resizable: bool,
    pub pinned: bool,
    /// 内容不能截断(日期控件):下限取内容宽。
    pub rigid: bool,
    /// 画面上没有的内容(收起的子行):整段宽与最长单词宽,含内边距。
    pub hidden: (f32, f32),
}

/// 上一帧画出来的几何(窗口坐标),给拖动、调宽和键盘滚动用。
#[derive(Default, Clone)]
pub(crate) struct Geometry {
    /// 表格内容的包围盒。
    pub bounds: Bounds<Pixels>,
    /// 可见区域(裁剪框)。
    pub viewport: Bounds<Pixels>,
    /// 每列在窗口里的起点与宽(固定列是吸附后的位置)。
    pub columns: Vec<(f32, f32)>,
    /// 每行(键、顶、高),按显示顺序。
    pub rows: Vec<(u64, f32, f32)>,
    pub header_height: f32,
    /// 两侧固定列各占的宽度(起始侧、结束侧)。
    pub pins: (f32, f32),
}

impl Geometry {
    pub fn row(&self, key: u64) -> Option<(f32, f32)> {
        self.rows
            .iter()
            .find(|row| row.0 == key)
            .map(|row| (row.1, row.2))
    }
}

#[derive(Default)]
pub(crate) struct GridState {
    /// 量过的列宽依据与它对应的键。
    measured: Option<(u64, Vec<ColumnMeasure>)>,
    /// 开了调宽时第一次算出的宽度,按列键。
    initial: HashMap<u64, f32>,
    width: Option<f32>,
    /// 量过的总高,和本帧声明的不同就再排一帧。
    height: f32,
    pub geometry: Rc<RefCell<Geometry>>,
    rules: HashMap<u64, (Tween, bool)>,
    fades: [Option<Tween>; 3],
    flip: Option<Flip>,
    /// 最后一次应用的换序代次。
    epoch: Option<u64>,
    /// 上一帧各行、各列在内容里的位置。
    row_tops: HashMap<u64, f32>,
    column_lefts: HashMap<u64, f32>,
}

struct Flip {
    rows: HashMap<u64, SpringValue>,
    columns: HashMap<u64, SpringValue>,
    fade: HashMap<u64, Tween>,
    height: Option<SpringValue>,
}

/// 固定列没固定住复选框时,跟着行高亮滑动的空框。
#[derive(Clone, Copy)]
pub(crate) struct Marker {
    pub column: usize,
    /// 框在格内的起点与边长。
    pub inset: f32,
    pub size: f32,
    /// 框顶相对行顶。
    pub top: f32,
}

/// 固定列两侧与上下的装饰开关。
#[derive(Clone, Copy, Default)]
pub(crate) struct Decor {
    /// 固定区内缘的 1px 边线。
    pub edges: bool,
    /// 有内容滚出时的 48px 渐隐。
    pub fades: bool,
    /// 表头吸顶(`fill`):纵向滚动后出现底线,下面还有行时底部渐隐。
    pub sticky_header: bool,
}

pub(crate) struct Grid {
    pub id: ElementId,
    pub state: Entity<GridState>,
    pub rows: Vec<Row>,
    pub ghosts: Vec<GhostRow>,
    pub columns: Columns,
    /// 每列的固定侧。
    pub pins: Vec<Option<Pin>>,
    /// 每列跨帧稳定的键。
    pub column_keys: Vec<u64>,
    /// 拖动表头时原列的透明度。
    pub column_dim: Vec<f32>,
    pub rows_group: Group,
    pub head_group: Option<Group>,
    /// 不透明底色(固定格、吸顶表头)。
    pub background: gpui_kit::Hsla,
    pub decor: Decor,
    /// 改变时这一帧的行列位移按 FLIP 过渡。
    pub epoch: u64,
    pub marker: Option<Marker>,
    /// 画在最上层的强调色线(拖动落点),窗口坐标。
    pub lines: Vec<Bounds<Pixels>>,
}

/// 量过的尺寸:自动布局的(单行宽,最长单词宽),或按内容分配的依据。
type Sizes<'a> = (Option<&'a (Vec<f32>, Vec<f32>)>, Option<&'a [ColumnMeasure]>);

pub(crate) struct Laid {
    widths: Vec<f32>,
    heights: Vec<f32>,
}

/// CSS 自动表格布局:`max`/`min` 是每列的单行宽与最长单词宽,`fixed` 是给定的列宽。
pub(crate) fn auto_widths(
    max: &[f32],
    min: &[f32],
    fixed: &[Option<f32>],
    available: f32,
) -> Vec<f32> {
    let count = max.len();
    let fixed_total: f32 = fixed.iter().flatten().sum();
    let flex: Vec<usize> = (0..count).filter(|&i| fixed[i].is_none()).collect();
    let max_total: f32 = flex.iter().map(|&i| max[i]).sum();
    let min_total: f32 = flex.iter().map(|&i| min[i]).sum();
    let room = available - fixed_total;
    let mut widths: Vec<f32> = (0..count).map(|i| fixed[i].unwrap_or(0.0)).collect();
    if flex.is_empty() {
        // 全部定宽:多出来的按给定宽度比例分。
        if fixed_total > 0.0 && available > fixed_total {
            for w in &mut widths {
                *w *= available / fixed_total;
            }
        }
        return widths;
    }
    for &i in &flex {
        widths[i] = if room >= max_total {
            if max_total > 0.0 {
                max[i] + (room - max_total) * max[i] / max_total
            } else {
                room / flex.len() as f32
            }
        } else if room > min_total {
            min[i] + (max[i] - min[i]) * (room - min_total) / (max_total - min_total)
        } else {
            min[i]
        };
    }
    widths
}

fn measure(element: &mut AnyElement, width: AvailableSpace, window: &mut Window, cx: &mut App) -> gpui_kit::Size<Pixels> {
    element.layout_as_root(size(width, AvailableSpace::MinContent), window, cx)
}

fn definite(value: f32) -> AvailableSpace {
    AvailableSpace::Definite(px(value))
}

impl Grid {
    fn widths(&mut self, available: Option<f32>, request: &Sizes, cx: &mut App) -> Vec<f32> {
        match &self.columns {
            Columns::Auto(fixed) => {
                let (max, min) = request.0.expect("auto 布局量过单元格");
                let total: f32 = max
                    .iter()
                    .zip(fixed)
                    .map(|(max, fixed)| fixed.unwrap_or(*max))
                    .sum();
                auto_widths(max, min, fixed, available.unwrap_or(total))
            }
            Columns::Measured {
                resize,
                sizing,
                slack,
                ..
            } => {
                let measures = request.1.expect("按内容分配时量过单元格");
                // 初始宽度只按画面上的实际宽度记;量尺寸时传的 `None`、`0` 不算。
                let known = available.is_some_and(|width| width > 0.0);
                let natural: f32 = fit_column_widths(measures, f32::MAX).iter().sum();
                let available = available.unwrap_or(natural);
                let mut widths = fit_column_widths(measures, available);
                if *resize {
                    let keys = &self.column_keys;
                    widths = self.state.update(cx, |state, _| {
                        widths
                            .iter()
                            .enumerate()
                            .map(|(at, &fitted)| {
                                let initial = match state.initial.get(&keys[at]) {
                                    Some(&width) => width,
                                    None if known => *state.initial.entry(keys[at]).or_insert(fitted),
                                    None => fitted,
                                };
                                sizing[at].unwrap_or(initial)
                            })
                            .collect()
                    });
                }
                // 余量列没拖过时吃掉剩下的宽度。
                if let Some(slack) = *slack
                    && !(*resize && sizing[slack].is_some())
                {
                    let others: f32 = widths.iter().sum::<f32>() - widths[slack];
                    widths[slack] = widths[slack].max(available - others);
                }
                widths
            }
        }
    }

    /// 量出每列的表头宽、内容宽与下限。
    fn measure_columns(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<ColumnMeasure> {
        let Columns::Measured { specs, key, .. } = &self.columns else {
            return Vec::new();
        };
        let (specs, key) = (specs.clone(), *key);
        if let Some((cached, measures)) = &self.state.read(cx).measured
            && *cached == key
            && measures.len() == specs.len()
        {
            return measures.clone();
        }
        let count = specs.len();
        let mut head = vec![0.0f32; count];
        let mut content = vec![0.0f32; count];
        for row in &mut self.rows {
            let mut column = 0;
            for cell in &mut row.cells {
                if cell.span == 1 && column < count && specs[column].width.is_none() {
                    let element = cell.probe.as_mut().unwrap_or(&mut cell.element);
                    let width = f32::from(
                        measure(element, AvailableSpace::MaxContent, window, cx).width,
                    );
                    if row.header {
                        head[column] = head[column].max(width);
                    }
                    content[column] = content[column].max(width);
                }
                column += cell.span;
            }
        }
        let measures: Vec<ColumnMeasure> = specs
            .iter()
            .enumerate()
            .map(|(at, spec)| {
                let content = content[at].max(spec.hidden.0);
                ColumnMeasure {
                    head: head[at],
                    content,
                    floor: if spec.rigid { content } else { spec.hidden.1 },
                    width: spec.width,
                    min_width: spec.min_width,
                    resizable: spec.resizable,
                    pinned: spec.pinned,
                }
            })
            .collect();
        self.state.update(cx, |state, _| {
            state.measured = Some((key, measures.clone()));
            // 重新量过:调宽用的初始宽度一起重算。
            state.initial.clear();
        });
        measures
    }

    /// 按列宽量出各行高度。
    fn lay(&mut self, widths: Vec<f32>, window: &mut Window, cx: &mut App) -> Laid {
        let mut heights = Vec::with_capacity(self.rows.len());
        for row in &mut self.rows {
            let mut column = 0;
            let mut height = 0.0f32;
            for cell in &mut row.cells {
                let width: f32 = widths[column..(column + cell.span).min(widths.len())].iter().sum();
                let measured = measure(&mut cell.element, definite(width), window, cx).height;
                height = height.max(f32::from(measured));
                column += cell.span;
            }
            // 底边 1px。
            heights.push(height + 1.0);
        }
        Laid { widths, heights }
    }
}

pub(crate) struct Request {
    auto: Option<(Vec<f32>, Vec<f32>)>,
    measures: Option<Vec<ColumnMeasure>>,
    laid: Laid,
}

struct Placed {
    element: AnyElement,
    bounds: Bounds<Pixels>,
    row: usize,
    column: usize,
    pinned: bool,
    /// 随内容横向滚动:命中范围要避开固定区。
    scrolls: bool,
    header: bool,
    rule: bool,
    dim: f32,
    /// 滚到固定列或吸顶表头下面的部分裁掉,画面与命中区一致。
    mask: Option<ContentMask<Pixels>>,
}

pub(crate) struct Prepaint {
    items: Vec<AnyElement>,
    cells: Vec<Placed>,
    ghosts: Vec<(AnyElement, Bounds<Pixels>, f32)>,
    /// (行底 y, 行高, 选中隐藏, 揭开, 行键)
    rows: Vec<(f32, f32, bool, f32, u64)>,
    tinted: Vec<Bounds<Pixels>>,
    marker: Option<(Bounds<Pixels>, f32)>,
    viewport: Bounds<Pixels>,
    bounds: Bounds<Pixels>,
    pin_start: f32,
    pin_end: f32,
    header_bottom: f32,
}

impl Element for Grid {
    type RequestLayoutState = Request;
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Request) {
        let auto = matches!(self.columns, Columns::Auto(_)).then(|| {
            let count = self.column_keys.len();
            let mut max = vec![0.0f32; count];
            let mut min = vec![0.0f32; count];
            for row in &mut self.rows {
                let mut column = 0;
                for cell in &mut row.cells {
                    if cell.span == 1 && column < count {
                        let width = f32::from(
                            measure(&mut cell.element, AvailableSpace::MaxContent, window, cx).width,
                        )
                        .ceil();
                        max[column] = max[column].max(width);
                        min[column] = min[column].max(cell.min.map_or(width, |m| f32::from(m).ceil().min(width)));
                    }
                    column += cell.span;
                }
            }
            (max, min)
        });
        let measures = matches!(self.columns, Columns::Measured { .. })
            .then(|| self.measure_columns(window, cx));
        let last = self.state.read(cx).width;
        let sizes = (auto.as_ref(), measures.as_deref());
        let widths = self.widths(last, &sizes, cx);
        // 放不下时表格的总宽:各列压到下限。
        let min_width = match &self.columns {
            Columns::Auto(fixed) => auto.as_ref().map_or(0.0, |(_, min)| {
                min.iter()
                    .zip(fixed)
                    .map(|(min, fixed)| fixed.unwrap_or(*min))
                    .sum()
            }),
            Columns::Measured { .. } => self.widths(Some(0.0), &sizes, cx).iter().sum(),
        };
        let laid = self.lay(widths, window, cx);
        let mut total: f32 = laid.heights.iter().sum();
        // 换序引起的高度变化:高度跟着过渡。
        self.state.update(cx, |state, cx| {
            state.height = total;
            if let Some(height) = state.flip.as_mut().and_then(|flip| flip.height.as_mut()) {
                height.set_target(total, cx);
                total = height.advance(cx);
                if !height.is_resting() {
                    window.request_animation_frame();
                }
            }
        });
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = px(total).into();
        style.min_size.width = px(min_width).into();
        style.flex_shrink = 0.0;
        let id = window.request_layout(style, [], cx);
        (
            id,
            Request {
                auto,
                measures,
                laid,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request: &mut Request,
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        // 按内容分配的宽度以可见宽度为准(同 `viewport.clientWidth`):包围盒会被
        // `min_size` 撑大,照它分配,撑大的列宽就再也缩不回去。
        let available = f32::from(match self.columns {
            Columns::Measured { .. } => bounds.size.width.min(window.content_mask().bounds.size.width),
            Columns::Auto(_) => bounds.size.width,
        });
        let sizes = (request.auto.as_ref(), request.measures.as_deref());
        let widths = self.widths(Some(available), &sizes, cx);
        if widths != request.laid.widths {
            request.laid = self.lay(widths, window, cx);
        }
        let laid = &request.laid;
        let total: f32 = laid.heights.iter().sum();
        let stale = self.state.update(cx, |state, _| {
            let stale = state.width != Some(available) || (state.height - total).abs() > 0.5;
            state.width = Some(available);
            stale
        });
        if stale {
            // 绘制途中的通知会被忽略,推到本帧之后。
            let state = self.state.clone();
            window.defer(cx, move |_, cx| state.update(cx, |_, cx| cx.notify()));
        }

        let viewport = window.content_mask().bounds;
        let origin = bounds.origin;
        let count = laid.widths.len();
        // 列的内容坐标与固定列的总宽。
        let mut lefts = Vec::with_capacity(count);
        let mut x = 0.0;
        for width in &laid.widths {
            lefts.push(x);
            x += width;
        }
        let table_width = x.max(available);
        let pins: Vec<Option<Pin>> = self.pins.clone();
        let pin_start: f32 = (0..count)
            .filter(|&i| pins[i] == Some(Pin::Start))
            .map(|i| laid.widths[i])
            .sum();
        let pin_end: f32 = (0..count)
            .filter(|&i| pins[i] == Some(Pin::End))
            .map(|i| laid.widths[i])
            .sum();

        // 换序动画:代次变了,按上一帧位置起步。
        let tops: Vec<f32> = laid
            .heights
            .iter()
            .scan(0.0, |y, h| {
                let top = *y;
                *y += h;
                Some(top)
            })
            .collect();
        let row_keys: Vec<u64> = self.rows.iter().map(|row| row.key).collect();
        let column_keys = self.column_keys.clone();
        let epoch = self.epoch;
        let (row_shift, column_shift, fade_in) = self.state.update(cx, |state, cx| {
            let changed = state.epoch.is_some_and(|old| old != epoch);
            state.epoch = Some(epoch);
            if changed && !cx.reduce_motion() {
                let mut flip = Flip {
                    rows: HashMap::new(),
                    columns: HashMap::new(),
                    fade: HashMap::new(),
                    height: None,
                };
                for (key, top) in row_keys.iter().zip(&tops) {
                    match state.row_tops.get(key) {
                        Some(&old) if (old - top).abs() > 0.5 => {
                            let mut spring = SpringValue::pixels(old - top, Tier::Moderate, cx);
                            spring.set_target(0.0, cx);
                            flip.rows.insert(*key, spring);
                        }
                        None if !state.row_tops.is_empty() => {
                            let mut tween = Tween::new(0.0, cx);
                            tween.set(1.0, Timing::COLOR, cx);
                            flip.fade.insert(*key, tween);
                        }
                        _ => {}
                    }
                }
                for (key, left) in column_keys.iter().zip(&lefts) {
                    match state.column_lefts.get(key) {
                        Some(&old) if (old - left).abs() > 0.5 => {
                            let mut spring = SpringValue::pixels(old - left, Tier::Moderate, cx);
                            spring.set_target(0.0, cx);
                            flip.columns.insert(*key, spring);
                        }
                        None if !state.column_lefts.is_empty() => {
                            let mut tween = Tween::new(0.0, cx);
                            tween.set(1.0, Timing::COLOR, cx);
                            flip.fade.insert(*key, tween);
                        }
                        _ => {}
                    }
                }
                let previous: f32 = state.geometry.borrow().rows.iter().map(|row| row.2).sum();
                if previous > 0.0 && (previous - total).abs() > 0.5 {
                    let mut spring = SpringValue::pixels(previous, Tier::Moderate, cx);
                    spring.set_target(total, cx);
                    flip.height = Some(spring);
                }
                state.flip = Some(flip);
                window.request_animation_frame();
            }
            state.row_tops = row_keys.iter().copied().zip(tops.iter().copied()).collect();
            state.column_lefts = column_keys.iter().copied().zip(lefts.iter().copied()).collect();
            let mut row_shift = HashMap::new();
            let mut column_shift = HashMap::new();
            let mut fade_in: HashMap<u64, f32> = HashMap::new();
            let mut moving = false;
            if let Some(flip) = state.flip.as_mut() {
                for (key, spring) in &mut flip.rows {
                    row_shift.insert(*key, spring.advance(cx));
                    moving |= !spring.is_resting();
                }
                for (key, spring) in &mut flip.columns {
                    column_shift.insert(*key, spring.advance(cx));
                    moving |= !spring.is_resting();
                }
                for (key, tween) in &mut flip.fade {
                    fade_in.insert(*key, tween.step(cx));
                    moving |= !tween.is_resting();
                }
                if let Some(height) = &flip.height {
                    moving |= !height.is_resting();
                }
                if !moving {
                    state.flip = None;
                }
            }
            if moving {
                window.request_animation_frame();
            }
            (row_shift, column_shift, fade_in)
        });

        let header_height = self
            .rows
            .iter()
            .zip(&laid.heights)
            .filter(|(row, _)| row.header)
            .map(|(_, h)| *h)
            .sum::<f32>();

        let mut items = Vec::new();
        let mut cells = Vec::new();
        let mut rows = Vec::with_capacity(self.rows.len());
        let mut geometry_rows = Vec::with_capacity(self.rows.len());
        let mut tinted = Vec::new();
        let mut geometry_columns = vec![(0.0, 0.0); count];
        let mut header_bottom = f32::from(origin.y) + header_height;
        let mut y = f32::from(origin.y);
        let sticky = self.decor.sticky_header;
        let view_left = f32::from(viewport.left());
        let view_right = f32::from(viewport.right());
        let rows_group = self.rows_group.clone();
        let head_group = self.head_group.clone();
        for (index, row) in std::mem::take(&mut self.rows).into_iter().enumerate() {
            let height = laid.heights[index];
            let mut top = y + row_shift.get(&row.key).copied().unwrap_or(0.0);
            if row.header && sticky {
                top = top.max(f32::from(viewport.top()));
                header_bottom = top + height;
            }
            let row_opacity = fade_in.get(&row.key).copied().unwrap_or(1.0) * row.reveal.clamp(0.0, 1.0);
            if let Some((item, selected)) = row.item {
                let frame = match row.frame {
                    Some(frame) => frame(table_width, height),
                    None => div().w(px(table_width)).h(px(height)).into_any_element(),
                };
                let mut element = rows_group
                    .item(item, frame)
                    .selected(selected)
                    .into_any_element();
                element.layout_as_root(size(definite(table_width), definite(height)), window, cx);
                element.prepaint_at(point(origin.x, px(top)), window, cx);
                items.push(element);
            }
            geometry_rows.push((row.key, top, height));
            if row.tinted {
                tinted.push(Bounds::new(
                    point(origin.x, px(top)),
                    size(px(table_width), px(height)),
                ));
            }
            rows.push((top + height, height, row.rule_hidden, row_opacity, row.key));

            let mut column = 0;
            let row_cells = row.cells.len();
            for (at, cell) in row.cells.into_iter().enumerate() {
                if column >= count {
                    break;
                }
                let span = cell.span.min(count - column);
                let mut width: f32 = laid.widths[column..column + span].iter().sum();
                if at + 1 == row_cells {
                    width += table_width - x.max(0.0);
                }
                let natural = f32::from(origin.x)
                    + lefts[column]
                    + column_shift.get(&column_keys[column]).copied().unwrap_or(0.0);
                let pin = pins[column].filter(|_| span == 1);
                let mut left = match pin {
                    Some(Pin::Start) => {
                        let before: f32 = (0..column)
                            .filter(|&i| pins[i] == Some(Pin::Start))
                            .map(|i| laid.widths[i])
                            .sum();
                        natural.max(view_left + before)
                    }
                    Some(Pin::End) => {
                        let after: f32 = (column + 1..count)
                            .filter(|&i| pins[i] == Some(Pin::End))
                            .map(|i| laid.widths[i])
                            .sum();
                        natural.min(view_right - after - width)
                    }
                    None => natural,
                };
                if cell.follow_viewport {
                    left = left.max(view_left);
                    width = width.min(view_right - left);
                }
                if geometry_columns[column].1 == 0.0 && span == 1 {
                    geometry_columns[column] = (left, width);
                }
                let mut element = cell.element;
                // 整格撑满行高(底边除外);垂直对齐由内容自己处理。
                let cell_height = height - 1.0;
                element.layout_as_root(size(definite(width), definite(cell_height)), window, cx);
                let cell_bounds = Bounds::new(point(px(left), px(top)), size(px(width), px(cell_height)));
                if let (Some(hover), Some(group)) = (cell.hover, &head_group) {
                    let mut item = group
                        .item(hover, div().w(px(width)).h(px(cell_height)))
                        .into_any_element();
                    item.layout_as_root(size(definite(width), definite(cell_height)), window, cx);
                    item.prepaint_at(cell_bounds.origin, window, cx);
                    items.push(item);
                }
                let dim = cell.dim
                    * self.column_dim.get(column).copied().unwrap_or(1.0)
                    * fade_in.get(&column_keys[column]).copied().unwrap_or(1.0);
                cells.push(Placed {
                    element,
                    bounds: cell_bounds,
                    row: index,
                    column,
                    pinned: pin.is_some(),
                    scrolls: pin.is_none() && span == 1,
                    header: row.header,
                    rule: cell.rule,
                    dim,
                    mask: None,
                });
                column += span;
            }
            y += height;
        }

        // 绘制按行优先的读序:gpui 的 Tab 顺序跟着绘制走。固定列和吸顶表头因此不能靠后画盖住
        // 别人,改为把滚到它们下面的部分裁掉;浮起的编辑框和弹层是 `deferred` 画的,不受影响。
        let pinning = pin_start > 0.0 || pin_end > 0.0;
        for cell in &mut cells {
            let beside = pinning && cell.scrolls;
            let under = sticky && !cell.header;
            cell.mask = (beside || under).then(|| {
                let mut bounds = viewport;
                if beside {
                    bounds = between_pins(bounds, pin_start, pin_end);
                }
                if under {
                    bounds = below(bounds, header_bottom);
                }
                ContentMask { bounds }
            });
            window.with_content_mask(cell.mask, |window| {
                cell.element.prepaint_at(cell.bounds.origin, window, cx)
            });
        }

        let ghosts = std::mem::take(&mut self.ghosts)
            .into_iter()
            .flat_map(|ghost| {
                let top = f32::from(origin.y) + ghost.top;
                let mut left = f32::from(origin.x);
                let mut out = Vec::new();
                for (column, mut element) in ghost.cells.into_iter().enumerate().take(count) {
                    let width = laid.widths[column];
                    element.layout_as_root(size(definite(width), definite(ghost.height)), window, cx);
                    element.prepaint_at(point(px(left), px(top)), window, cx);
                    out.push((
                        element,
                        Bounds::new(
                            point(px(left), px(top)),
                            size(px(width), px(ghost.height * ghost.progress)),
                        ),
                        ghost.progress,
                    ));
                    left += width;
                }
                out
            })
            .collect();

        {
            let state = self.state.read(cx);
            *state.geometry.borrow_mut() = Geometry {
                bounds,
                viewport,
                columns: geometry_columns.clone(),
                rows: geometry_rows,
                header_height,
                pins: (pin_start, pin_end),
            };
        }
        let marker = self.marker.and_then(|marker| {
            let (left, _) = geometry_columns.get(marker.column).copied()?;
            Some((
                Bounds::new(
                    point(px(left + marker.inset), px(marker.top)),
                    size(px(marker.size), px(marker.size)),
                ),
                marker.top,
            ))
        });
        Prepaint {
            items,
            cells,
            ghosts,
            rows,
            tinted,
            marker,
            viewport,
            bounds,
            pin_start,
            pin_end,
            header_bottom,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Request,
        prepaint: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        for item in &mut prepaint.items {
            item.paint(window, cx);
        }
        let colors = cx.zx().colors();
        let rule = color(colors.neutral).opacity(0.4);
        let hover = color(colors.hover);
        let active = color(colors.active);
        let edge = color(colors.foreground).opacity(0.08);
        let radius = px(cx.zx().radii().item);
        let border = color(colors.border);
        let highlight = self.rows_group.painted_highlight(cx);
        let merged = self.rows_group.painted_merge(cx);
        let background = self.background;

        // 行线:高亮盖到的当帧隐藏,离开后淡回。
        let alphas: Vec<f32> = self.state.update(cx, |state, cx| {
            let mut moving = false;
            let alphas = prepaint
                .rows
                .iter()
                .map(|&(bottom, _, selected_hidden, _, key)| {
                    let covered = highlight.is_some_and(|(rect, opacity)| {
                        opacity >= 0.5
                            && bottom >= f32::from(rect.top()) - 1.5
                            && bottom <= f32::from(rect.bottom()) + 1.5
                    });
                    let entry = state
                        .rules
                        .entry(key)
                        .or_insert_with(|| (Tween::new(1.0, cx), false));
                    if covered {
                        entry.0.snap(0.0);
                        entry.1 = true;
                    } else if entry.1 {
                        entry.0.set(1.0, Timing::COLOR, cx);
                        entry.1 = false;
                    }
                    let alpha = entry.0.step(cx);
                    moving |= !entry.0.is_resting() && !covered;
                    if selected_hidden { 0.0 } else { alpha }
                })
                .collect();
            if moving {
                window.request_animation_frame();
            }
            alphas
        });

        for area in &prepaint.tinted {
            window.paint_quad(fill(*area, hover).corner_radii(radius));
        }
        // 随行标记:高亮滑到哪,空框跟到哪。
        if let (Some((frame, top)), Some((area, opacity))) = (prepaint.marker, highlight) {
            let shifted = Bounds::new(
                point(frame.origin.x, area.top() + px(top)),
                frame.size,
            );
            window.paint_quad(gpui_kit::quad(
                shifted,
                px(5.),
                gpui_kit::transparent_black(),
                px(1.5),
                border.opacity(opacity),
                gpui_kit::BorderStyle::Solid,
            ));
        }

        let head_highlight = self
            .head_group
            .as_ref()
            .and_then(|group| group.painted_highlight(cx));
        let sticky = self.decor.sticky_header;
        let viewport = prepaint.viewport;
        let bounds = prepaint.bounds;
        let scrolled_start = f32::from(viewport.left() - bounds.left()).max(0.0);
        let scrolled_end = f32::from(bounds.right() - viewport.right()).max(0.0);
        let scrolled_top = f32::from(viewport.top() - bounds.top()).max(0.0);
        let more_below = sticky && bounds.bottom() > viewport.bottom() + px(0.5);
        // 选中、悬停与菜单行的底色:渐隐盖掉的那部分要补回来。
        let tints: Vec<(Bounds<Pixels>, gpui_kit::Hsla)> = merged
            .iter()
            .map(|&(area, opacity)| (area, active.opacity(opacity)))
            .chain(highlight.map(|(area, opacity)| (area, hover.opacity(opacity))))
            .chain(prepaint.tinted.iter().map(|&area| (area, hover)))
            .collect();

        let decor = self.decor;
        for cell in &mut prepaint.cells {
            let (row, column, header) = (cell.row, cell.column, cell.header);
            let (bottom, _, _, opacity, _) = prepaint.rows[row];
            let rect = cell.bounds;
            window.with_content_mask(cell.mask, |window| {
                if cell.pinned || (header && sticky) {
                    window.paint_quad(fill(
                        Bounds::new(rect.origin, size(rect.size.width, rect.size.height + px(1.))),
                        background,
                    ));
                    // 不透明的固定表头盖住了滑动高亮,每格自画。
                    if header && let Some((area, opacity)) = head_highlight {
                        let clipped = area.intersect(&rect);
                        if clipped.size.width > px(0.) && clipped.size.height > px(0.) {
                            window.paint_quad(fill(clipped, hover.opacity(opacity)).corner_radii(radius));
                        }
                    }
                    // 固定区上的选中与悬停底色,画在不透明底上。
                    if !header {
                        let outer_left = column == 0;
                        let outer_right = column + 1 == self.pins.len();
                        let row_rect = Bounds::new(rect.origin, size(rect.size.width, rect.size.height + px(1.)));
                        let mut tint = |area: Bounds<Pixels>, tone: gpui_kit::Hsla| {
                            let clipped = area.intersect(&row_rect);
                            if clipped.size.width <= px(0.) || clipped.size.height <= px(0.) {
                                return;
                            }
                            let zero = px(0.);
                            let corners = gpui_kit::Corners {
                                top_left: if outer_left && clipped.top() == area.top() { radius } else { zero },
                                bottom_left: if outer_left && clipped.bottom() == area.bottom() { radius } else { zero },
                                top_right: if outer_right && clipped.top() == area.top() { radius } else { zero },
                                bottom_right: if outer_right && clipped.bottom() == area.bottom() { radius } else { zero },
                            };
                            window.paint_quad(fill(clipped, tone).corner_radii(corners));
                        };
                        for &(area, opacity) in &merged {
                            tint(area, active.opacity(opacity));
                        }
                        if let Some((area, opacity)) = highlight {
                            tint(area, hover.opacity(opacity));
                        }
                        for &area in &prepaint.tinted {
                            tint(area, hover);
                        }
                    }
                }
                let dim = cell.dim * opacity;
                let clip = (opacity < 1.0 && !header).then(|| ContentMask {
                    bounds: Bounds::new(rect.origin, size(rect.size.width, rect.size.height * opacity)),
                });
                window.with_content_mask(clip, |window| cell.element.paint(window, cx));
                // gpui 不开放元素透明度:变淡用底色盖一层。
                if dim < 1.0 {
                    window.paint_quad(fill(rect, background.opacity(1.0 - dim)));
                }
                let alpha = alphas[row];
                if cell.rule && alpha > 0.001 {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(rect.left(), px(bottom - 1.0)),
                            size(rect.size.width, px(1.)),
                        ),
                        rule.opacity(alpha),
                    ));
                }
            });
        }
        // 渐隐只盖滚动内容:固定列之间、吸顶表头以下。
        let mut scrolling = viewport;
        if prepaint.pin_start > 0.0 || prepaint.pin_end > 0.0 {
            scrolling = between_pins(scrolling, prepaint.pin_start, prepaint.pin_end);
        }
        if sticky {
            scrolling = below(scrolling, prepaint.header_bottom);
        }
        let fades = [scrolled_start > 0.5, scrolled_end > 0.5, more_below];
        window.with_content_mask(Some(ContentMask { bounds: scrolling }), |window| {
            self.paint_fades(prepaint, fades, &tints, window, cx)
        });

        for (element, clip, opacity) in &mut prepaint.ghosts {
            window.with_content_mask(Some(ContentMask { bounds: *clip }), |window| {
                element.paint(window, cx);
                window.paint_quad(fill(*clip, background.opacity(1.0 - *opacity)));
            });
        }

        // 固定区内缘的边线。
        if decor.edges {
            let top = bounds.top().max(viewport.top());
            let height = (bounds.bottom().min(viewport.bottom()) - top).max(px(0.));
            let mut line = |x: Pixels, amount: f32| {
                let alpha = (amount / EDGE_RAMP).clamp(0.0, 1.0);
                if alpha > 0.0 {
                    window.paint_quad(fill(
                        Bounds::new(point(x, top), size(px(1.), height)),
                        edge.opacity(alpha),
                    ));
                }
            };
            if prepaint.pin_start > 0.0 {
                line(viewport.left() + px(prepaint.pin_start - 1.0), scrolled_start);
            }
            if prepaint.pin_end > 0.0 {
                line(viewport.right() - px(prepaint.pin_end), scrolled_end);
            }
        }
        if sticky && scrolled_top > 0.0 {
            window.paint_quad(fill(
                Bounds::new(
                    point(viewport.left(), px(prepaint.header_bottom - 1.0)),
                    size(viewport.size.width, px(1.)),
                ),
                edge,
            ));
        }
        let accent = color(cx.zx().colors().accent);
        for line in &self.lines {
            window.paint_quad(fill(*line, accent));
        }
    }
}

impl Grid {
    /// `tints` 是各行底色:在渐隐带里照同样的浓淡补一层,底色才不会跟着内容一起淡掉。
    fn paint_fades(
        &mut self,
        prepaint: &Prepaint,
        shown: [bool; 3],
        tints: &[(Bounds<Pixels>, gpui_kit::Hsla)],
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.decor.fades {
            return;
        }
        let values: [f32; 3] = self.state.update(cx, |state, cx| {
            let mut out = [0.0; 3];
            for i in 0..3 {
                let target = if shown[i] { 1.0 } else { 0.0 };
                let tween = state.fades[i].get_or_insert_with(|| Tween::new(target, cx));
                tween.set(target, Timing::COLOR, cx);
                out[i] = tween.step(cx);
                if !tween.is_resting() {
                    window.request_animation_frame();
                }
            }
            out
        });
        let viewport = prepaint.viewport;
        let bounds = prepaint.bounds;
        let top = bounds.top().max(viewport.top());
        let height = (bounds.bottom().min(viewport.bottom()) - top).max(px(0.));
        let background = self.background;
        let clear = background.opacity(0.0);
        let mut gradient = |area: Bounds<Pixels>, angle: f32, opacity: f32| {
            if opacity <= 0.0 {
                return;
            }
            window.paint_quad(fill(
                area,
                linear_gradient(
                    angle,
                    linear_color_stop(background.opacity(opacity), 0.0),
                    linear_color_stop(clear, 1.0),
                ),
            ));
            for &(tinted, tone) in tints {
                if !tinted.intersects(&area) {
                    continue;
                }
                window.with_content_mask(Some(ContentMask { bounds: tinted }), |window| {
                    window.paint_quad(fill(
                        area,
                        linear_gradient(
                            angle,
                            linear_color_stop(tone.opacity(opacity), 0.0),
                            linear_color_stop(tone.opacity(0.0), 1.0),
                        ),
                    ));
                });
            }
        };
        gradient(
            Bounds::new(
                point(viewport.left() + px(prepaint.pin_start), top),
                size(px(FADE), height),
            ),
            90.0,
            values[0],
        );
        gradient(
            Bounds::new(
                point(viewport.right() - px(prepaint.pin_end + FADE), top),
                size(px(FADE), height),
            ),
            270.0,
            values[1],
        );
        gradient(
            Bounds::new(
                point(viewport.left(), viewport.bottom() - px(FADE)),
                size(viewport.size.width, px(FADE)),
            ),
            0.0,
            values[2],
        );
        if values[2] > 0.0 {
            window.paint_quad(fill(
                Bounds::new(
                    point(viewport.left(), viewport.bottom() - px(1.)),
                    size(viewport.size.width, px(1.)),
                ),
                color(cx.zx().colors().foreground).opacity(0.08 * values[2]),
            ));
        }
    }
}

/// `area` 里两侧固定列之间的部分。
fn between_pins(mut area: Bounds<Pixels>, start: f32, end: f32) -> Bounds<Pixels> {
    area.origin.x += px(start);
    area.size.width = (area.size.width - px(start + end)).max(px(0.));
    area
}

/// `area` 里 `top` 以下的部分。
fn below(mut area: Bounds<Pixels>, top: f32) -> Bounds<Pixels> {
    area.size.height = (area.bottom() - px(top)).max(px(0.));
    area.origin.y = px(top);
    area
}

/// 一行的稳定键。
pub(crate) fn key_of(text: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::auto_widths;

    #[test]
    fn extra_room_is_shared_by_content_width() {
        let widths = auto_widths(&[100.0, 50.0], &[60.0, 50.0], &[None, None], 300.0);
        assert_eq!(widths, [200.0, 100.0]);
    }

    #[test]
    fn narrow_tables_shrink_toward_the_longest_word_then_overflow() {
        let widths = auto_widths(&[100.0, 100.0], &[50.0, 100.0], &[None, None], 175.0);
        assert_eq!(widths, [75.0, 100.0]);
        let widths = auto_widths(&[100.0, 100.0], &[50.0, 100.0], &[None, None], 100.0);
        assert_eq!(widths, [50.0, 100.0]);
    }

    #[test]
    fn fixed_columns_keep_their_width() {
        let widths = auto_widths(&[10.0, 100.0], &[10.0, 100.0], &[Some(80.0), None], 400.0);
        assert_eq!(widths, [80.0, 320.0]);
    }
}
