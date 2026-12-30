//! 拖动:调列宽、拖动移动列、拖动移动行,以及拖动中的副本和落点线。

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::element::{Spawned, layout_rtl, watch_measure};
use nsh_core::keymap::Keystroke;
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;
use nsh_core::{
    AccessibilityValue, JsonValue, PanActivation, PointerEvents, PointerType, TouchEvent,
    TouchPhase,
};

use super::cells;
use super::grid::{DataTableEvent, DataTableRowMove, Grid};
use super::layout::padding;
use super::model::*;
use crate::button::{ButtonVariant, button};
use crate::checkbox::checkbox;
use crate::dialog::{
    DialogSize, dialog, dialog_content, dialog_description, dialog_footer, dialog_header,
    dialog_title,
};
use crate::glyphs::{Glyph, glyph_with};
use crate::table::cell_padding;
use crate::theme::{color, palette, radii};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 超过这个位移才算拖动。
const SLOP: f32 = 4.0;
/// 指针离可视框边缘多近时自动滚动。
const EDGE: f32 = 48.0;
/// 贴到边缘时的滚动速度,点/秒。
const SCROLL_SPEED: f32 = 720.0;
/// 调宽的下限。
const MIN_WIDTH: f32 = 64.0;
/// 键盘调宽一步。
const WIDTH_STEP: f32 = 16.0;
/// 两次点按算双击的间隔。
const DOUBLE_PRESS: Duration = Duration::from_millis(400);
/// 副本整体不透明度;原位的不透明度。
const GHOST_OPACITY: f32 = 0.8;
pub(super) const SOURCE_OPACITY: f32 = 0.4;

/// 页面坐标里的矩形。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

pub(super) type Rects = Stored<HashMap<SharedString, Rect>>;

/// 跟着 `node` 记它在页面上的位置;`then` 收到相对父级的起点。
pub(super) fn watch_rect(
    node: ElementRef,
    rects: Rects,
    id: SharedString,
    then: impl Fn(Point<Points>) + 'static,
) {
    watch_measure(
        move || node.node(),
        move |measured, _| {
            rects.try_with(|rects| {
                rects.insert(
                    id.clone(),
                    Rect {
                        x: measured.page.x.0,
                        y: measured.page.y.0,
                        w: measured.frame.size.width.0,
                        h: measured.frame.size.height.0,
                    },
                )
            });
            then(measured.frame.origin);
        },
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

/// 按住拖动的原始指针。`slop` 为 `None` 时按下即独占指针,否则横向移动超过它才独占
/// (之前仍算点击)。坐标是页面坐标。
pub(super) fn track<V: Interactive>(
    view: V,
    slop: Option<f32>,
    handler: impl Fn(Phase, Point<Points>) + 'static,
) -> V {
    let held = Rc::new(Cell::new(None::<(u32, f32)>));
    let claim = {
        let held = held.clone();
        match slop {
            None => TouchClaim::on_start(),
            Some(_) => TouchClaim::on_move(),
        }
        .ask(move |request: &ClaimRequest| {
            if slop.is_none_or(|slop| {
                held.get()
                    .is_some_and(|(_, start)| (request.event.page.x.0 - start).abs() >= slop)
            }) {
                request.claim();
            }
        })
    };
    let view = match slop {
        Some(slop) => view.pan_activation(PanActivation::horizontal(px(slop), px(slop * 4.0))),
        None => view,
    };
    view.claim_touches(claim)
        .keep_touches(true)
        .on_touch(move |event: &TouchEvent| {
            let Some(point) = event.points.iter().find(|point| point.changed) else {
                return;
            };
            let phase = match event.phase {
                TouchPhase::Start => {
                    // 只认主键、触摸和笔
                    if point.pointer_type == PointerType::Mouse && point.pressure == 0.0 {
                        return;
                    }
                    held.set(Some((point.id, point.page.x.0)));
                    Phase::Down
                }
                TouchPhase::Move => Phase::Move,
                TouchPhase::End => Phase::Up,
                TouchPhase::Cancel => Phase::Cancel,
            };
            if held.get().is_none_or(|(id, _)| id != point.id) {
                return;
            }
            if matches!(phase, Phase::Up | Phase::Cancel) {
                held.set(None);
            }
            handler(phase, point.page);
        })
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ColumnDrag {
    pub id: SharedString,
    from: Rect,
    dx: f32,
    /// 放到谁前面(内层 `None` 是末尾);外层 `None` 是原位。
    drop: Option<Option<SharedString>>,
    line: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RowDrag {
    /// 一起拖的行,连同子行,按页面顺序。
    pub ids: Vec<SharedString>,
    moving: Vec<SharedString>,
    grabbed: SharedString,
    dy: f32,
    drop: Option<(SharedString, bool)>,
    line: Option<f32>,
}

/// 排序中等待确认的一次移动;`None` 是键盘触发的,只清排序。
type PendingMove = Option<(Vec<SharedString>, SharedString, bool)>;

#[derive(Clone)]
pub(super) struct Drag {
    /// 表格可视框。
    pub box_: Signal<Rect>,
    /// 根视图高度。
    window: Stored<f32>,
    pub heads: Rects,
    pub body: Rects,
    pub scroller: ElementRef,
    pub scroll_x: Signal<f32>,
    pub column: Signal<Option<ColumnDrag>>,
    pub row: Signal<Option<RowDrag>>,
    /// 悬停或拖动中的调宽手柄。
    pub grip: Signal<Option<SharedString>>,
    /// 各列带语义的手柄:原生端按下指针不会给焦点,要自己聚焦。
    grips: Stored<HashMap<SharedString, ElementRef>>,
    resizing: Signal<Option<SharedString>>,
    press: Stored<Option<Point<Points>>>,
    pointer: Stored<Point<Points>>,
    /// 按下时的横向滚动量,或调宽起始宽度。
    start: Stored<f32>,
    auto: Stored<Option<Spawned<()>>>,
    pressed_at: Stored<Option<nsh_core::time::Instant>>,
    pending: Signal<Option<PendingMove>>,
    /// 上次用键盘移行的时刻,一帧内只移一次。
    stepped: Stored<Option<nsh_core::time::Instant>>,
}

impl Drag {
    pub fn new(table: ElementRef) -> Self {
        let box_ = signal(Rect::default());
        let window = stored(0.0);
        watch_measure(
            move || table.node(),
            move |measured, root| {
                window.try_with(|window| *window = root.height.0);
                box_.set(Rect {
                    x: measured.page.x.0,
                    y: measured.page.y.0,
                    w: measured.frame.size.width.0,
                    h: measured.frame.size.height.0,
                });
            },
        );
        Drag {
            box_,
            window,
            heads: stored(HashMap::new()),
            body: stored(HashMap::new()),
            scroller: element_ref(),
            scroll_x: signal(0.0),
            column: signal(None),
            row: signal(None),
            grip: signal(None),
            grips: stored(HashMap::new()),
            resizing: signal(None),
            press: stored(None),
            pointer: stored(Point::default()),
            start: stored(0.0),
            auto: stored(None),
            pressed_at: stored(None),
            pending: signal(None),
            stepped: stored(None),
        }
    }

    fn head(&self, id: &SharedString) -> Option<Rect> {
        self.heads.with(|heads| heads.get(id).copied())
    }

    fn row_rect(&self, id: &SharedString) -> Option<Rect> {
        self.body.with(|body| body.get(id).copied())
    }

    fn stop_scrolling(&self) {
        if let Some(auto) = self.auto.with(Option::take) {
            auto.cancel();
        }
    }
}

/* ── 移动列 ── */

/// 能拖动的数据列,按显示顺序。
fn movable(grid: &Grid) -> Vec<SharedString> {
    let pinning = grid.state.pinning.get_untracked();
    grid.state
        .visible
        .get_untracked()
        .iter()
        .filter(|c| !c.is_helper() && !pinning.right.contains(&c.id))
        .map(|c| c.id.clone())
        .collect()
}

pub(super) fn column_pointer(grid: &Grid, id: &SharedString, phase: Phase, page: Point<Points>) {
    let drag = &grid.drag;
    match phase {
        Phase::Down => {
            drag.press.with(|press| *press = Some(page));
        }
        Phase::Move => {
            let Some(press) = drag.press.get() else {
                return;
            };
            drag.pointer.replace(page);
            if drag.column.get_untracked().is_none() {
                if (page.x.0 - press.x.0).abs() < SLOP {
                    return;
                }
                let Some(from) = drag.head(id) else { return };
                drag.start.replace(drag.scroll_x.get_untracked());
                drag.column.set(Some(ColumnDrag {
                    id: id.clone(),
                    from,
                    dx: 0.0,
                    drop: None,
                    line: None,
                }));
                let grid = grid.clone();
                let auto = set_interval(Duration::from_millis(16), move || {
                    let drag = &grid.drag;
                    let bounds = drag.box_.get_untracked();
                    let delta = edge_delta(drag.pointer.get().x.0, bounds.x, bounds.right(), 0.016);
                    if delta != 0.0 {
                        drag.scroller.scroll_by(point(px(delta), px(0.0)));
                    }
                    aim_column(&grid);
                });
                drag.auto.with(|slot| *slot = Some(auto));
            }
            aim_column(grid);
        }
        Phase::Up => {
            drag.press.with(|press| *press = None);
            drag.stop_scrolling();
            let Some(current) = drag.column.get_untracked() else {
                return;
            };
            drag.column.set(None);
            if let Some(before) = current.drop {
                let scrolled = drag.scroll_x.get_untracked() - drag.start.get();
                grid.flip.lift_column(&current.id, current.dx + scrolled);
                grid.flip.arm();
                grid.state.move_column(&current.id, before.as_deref());
            }
        }
        Phase::Cancel => {
            drag.press.with(|press| *press = None);
            drag.stop_scrolling();
            drag.column.set(None);
        }
    }
}

/// 按指针位置更新副本和落点。
fn aim_column(grid: &Grid) {
    let drag = &grid.drag;
    let (Some(current), Some(press)) = (drag.column.get_untracked(), drag.press.get()) else {
        return;
    };
    let pointer = drag.pointer.get().x.0;
    let bounds = drag.box_.get_untracked();
    let low = (bounds.x - current.from.x).min(0.0);
    let high = (bounds.right() - current.from.right()).max(0.0);
    let dx = (pointer - press.x.0).clamp(low, high);
    let rtl = layout_rtl();
    let targets: Vec<(SharedString, Rect)> = movable(grid)
        .into_iter()
        .filter_map(|id| drag.head(&id).map(|rect| (id, rect)))
        .collect();
    let next = targets.iter().position(|(_, rect)| {
        let center = rect.x + rect.w / 2.0;
        if rtl {
            pointer > center
        } else {
            pointer < center
        }
    });
    let before = next.map(|at| targets[at].0.clone());
    let own = targets.iter().position(|(id, _)| *id == current.id);
    let unchanged = before.as_ref() == Some(&current.id)
        || own.is_some_and(|own| before.as_ref() == targets.get(own + 1).map(|t| &t.0));
    let line = (!unchanged)
        .then(|| {
            let (rect, start) = match next {
                Some(at) => (targets[at].1, true),
                None => (targets.last()?.1, false),
            };
            let edge = if start != rtl { rect.x } else { rect.right() };
            Some(edge.clamp(bounds.x, bounds.right()) - 1.0)
        })
        .flatten();
    let updated = ColumnDrag {
        dx,
        drop: (!unchanged).then_some(before),
        line,
        ..current.clone()
    };
    if updated != current {
        drag.column.set(Some(updated));
    }
}

fn edge_delta(position: f32, start: f32, end: f32, seconds: f32) -> f32 {
    let step = |distance: f32| SCROLL_SPEED * seconds * ((EDGE - distance) / EDGE).min(1.0);
    if position < start + EDGE {
        -step(position - start)
    } else if position > end - EDGE {
        step(end - position)
    } else {
        0.0
    }
}

/* ── 移动行 ── */

/// 当前页的顶层行。
fn top_rows(grid: &Grid) -> Vec<SharedString> {
    grid.state
        .rows
        .get_untracked()
        .iter()
        .filter(|n| n.depth == 0)
        .map(|n| n.id.clone())
        .collect()
}

/// `id` 所在的顶层行。
fn top_of(grid: &Grid, id: &SharedString) -> SharedString {
    let rows = grid.state.rows.get_untracked();
    let Some(at) = rows.iter().position(|n| n.id == *id) else {
        return id.clone();
    };
    rows[..=at]
        .iter()
        .rev()
        .find(|n| n.depth == 0)
        .map_or_else(|| id.clone(), |n| n.id.clone())
}

/// 拖 / 移 `id` 时一起走的行:它被选中就带上本页所有选中的顶层行。
fn moving_with(grid: &Grid, id: &SharedString) -> Vec<SharedString> {
    let selection = grid.state.selection.get_untracked();
    if selection.contains(id) {
        top_rows(grid)
            .into_iter()
            .filter(|row| selection.contains(row))
            .collect()
    } else {
        vec![id.clone()]
    }
}

/// 连同子行。
fn with_descendants(grid: &Grid, moving: &[SharedString]) -> Vec<SharedString> {
    let mut inside = false;
    grid.state
        .rows
        .get_untracked()
        .iter()
        .filter(|node| {
            if node.depth == 0 {
                inside = moving.contains(&node.id);
            }
            inside
        })
        .map(|node| node.id.clone())
        .collect()
}

/// 每个顶层组的(首行 id, 顶, 底)。
fn groups(grid: &Grid) -> Vec<(SharedString, f32, f32)> {
    let mut groups: Vec<(SharedString, f32, f32)> = Vec::new();
    for node in grid.state.rows.get_untracked().iter() {
        let Some(rect) = grid.drag.row_rect(&node.id) else {
            continue;
        };
        match groups.last_mut() {
            Some(last) if node.depth > 0 => last.2 = rect.bottom(),
            _ => groups.push((node.id.clone(), rect.y, rect.bottom())),
        }
    }
    groups
}

pub(super) fn row_pointer(grid: &Grid, id: &SharedString, phase: Phase, page: Point<Points>) {
    let drag = &grid.drag;
    match phase {
        Phase::Down => {
            drag.press.with(|press| *press = Some(page));
        }
        Phase::Move => {
            let Some(press) = drag.press.get() else {
                return;
            };
            drag.pointer.replace(page);
            if drag.row.get_untracked().is_none() {
                if (page.x.0 - press.x.0).hypot(page.y.0 - press.y.0) < SLOP {
                    return;
                }
                let moving = moving_with(grid, id);
                drag.row.set(Some(RowDrag {
                    ids: with_descendants(grid, &moving),
                    moving,
                    grabbed: id.clone(),
                    dy: 0.0,
                    drop: None,
                    line: None,
                }));
                let grid = grid.clone();
                let auto = set_interval(Duration::from_millis(16), move || {
                    let drag = &grid.drag;
                    let bounds = drag.box_.get_untracked();
                    let bottom = bounds.bottom().min(drag.window.get());
                    let delta = edge_delta(drag.pointer.get().y.0, bounds.y.max(0.0), bottom, 0.016);
                    if delta != 0.0 {
                        drag.scroller.scroll_by(point(px(0.0), px(delta)));
                        aim_row(&grid);
                    }
                });
                drag.auto.with(|slot| *slot = Some(auto));
            }
            aim_row(grid);
        }
        Phase::Up => {
            drag.press.with(|press| *press = None);
            drag.stop_scrolling();
            let Some(current) = drag.row.get_untracked() else {
                return;
            };
            drag.row.set(None);
            if let Some((target, after)) = current.drop {
                if grid.state.sorting.peek().is_empty() {
                    move_rows_to(grid, &current.moving, &target, after);
                } else {
                    drag.pending
                        .set(Some(Some((current.moving, target, after))));
                }
            }
        }
        Phase::Cancel => cancel_row(grid),
    }
}

/// 放弃拖行。
pub(super) fn cancel_row(grid: &Grid) {
    grid.drag.press.with(|press| *press = None);
    grid.drag.stop_scrolling();
    grid.drag.row.set(None);
}

fn aim_row(grid: &Grid) {
    let drag = &grid.drag;
    let (Some(current), Some(press)) = (drag.row.get_untracked(), drag.press.get()) else {
        return;
    };
    let groups = groups(grid);
    let (Some(first), Some(last), Some(grabbed)) = (
        groups.first(),
        groups.last(),
        drag.row_rect(&current.grabbed),
    ) else {
        return;
    };
    let raw = drag.pointer.get().y.0 - press.y.0;
    let dy = raw.clamp(
        (first.1 - grabbed.y).min(0.0),
        (last.2 - grabbed.bottom()).max(0.0),
    );
    // 落点看没夹过的位置
    let y = grabbed.y + raw + grabbed.h / 2.0;
    let gap = groups.iter().find(|(_, top, bottom)| (top + bottom) / 2.0 > y);
    let (target, after, line) = match gap {
        Some((id, top, _)) => (id.clone(), false, top - 1.0),
        None => (last.0.clone(), true, last.2 - 1.0),
    };
    let drop = (!current.moving.contains(&target) && {
        let ids = top_rows(grid);
        moved_ids(&ids, &current.moving, &target, after) != ids
    } || current.moving.contains(&target) && {
        // 目标在被移动的行里:落到它后面第一条不动的行前
        let ids = top_rows(grid);
        let at = ids.iter().position(|id| *id == target).unwrap_or(0);
        ids[at..]
            .iter()
            .find(|id| !current.moving.contains(id))
            .is_some_and(|next| moved_ids(&ids, &current.moving, next, false) != ids)
    })
    .then(|| resolve_target(grid, &current.moving, target, after))
    .flatten();
    let line = drop.is_some().then_some(line);
    let updated = RowDrag {
        dy,
        drop,
        line,
        ..current.clone()
    };
    if updated != current {
        drag.row.set(Some(updated));
    }
}

/// 目标落在被移动的行里时,换成最近的不动行。
fn resolve_target(
    grid: &Grid,
    moving: &[SharedString],
    target: SharedString,
    after: bool,
) -> Option<(SharedString, bool)> {
    if !moving.contains(&target) {
        return Some((target, after));
    }
    let ids = top_rows(grid);
    let at = ids.iter().position(|id| *id == target)?;
    ids[at..]
        .iter()
        .find(|id| !moving.contains(id))
        .map(|id| (id.clone(), false))
}

fn moved_ids(
    ids: &[SharedString],
    moving: &[SharedString],
    target: &SharedString,
    after: bool,
) -> Vec<SharedString> {
    let moving: HashSet<&SharedString> = moving.iter().collect();
    let mut rest: Vec<SharedString> = ids.iter().filter(|id| !moving.contains(id)).cloned().collect();
    let Some(at) = rest.iter().position(|id| id == target) else {
        return ids.to_vec();
    };
    let at = at + usize::from(after);
    let moved = ids.iter().filter(|id| moving.contains(id)).cloned();
    rest.splice(at..at, moved);
    rest
}

/// 应用一次移动并上报。
pub(super) fn move_rows_to(grid: &Grid, moving: &[SharedString], target: &SharedString, after: bool) {
    let rows: Vec<JsonValue> = moving
        .iter()
        .filter_map(|id| grid.state.node(id))
        .map(|node| (*node.row).clone())
        .collect();
    let Some(target_row) = grid.state.node(target) else {
        return;
    };
    grid.flip.arm();
    grid.state.move_rows(moving, target, after);
    (grid.emit)(DataTableEvent::RowReorder(DataTableRowMove {
        row_ids: moving.to_vec(),
        rows,
        target_id: target.clone(),
        target: (*target_row.row).clone(),
        place: if after { "after".into() } else { "before".into() },
    }));
}

/// `Alt + ↑/↓`:移动选中行,没有选中就移动 `id`。移动了返回 `true`。
pub(super) fn keyboard_row_move(grid: &Grid, id: &SharedString, down: bool) -> bool {
    let movable = grid
        .state
        .visible
        .get_untracked()
        .iter()
        .any(|c| c.helper == ColumnHelper::Handle);
    if !movable {
        return false;
    }
    let drag = &grid.drag;
    let now = nsh_core::time::now();
    if drag
        .stepped
        .replace(Some(now))
        .is_some_and(|last| now.duration_since(last) < Duration::from_millis(16))
    {
        return true;
    }
    if !grid.state.sorting.peek().is_empty() {
        drag.pending.set(Some(None));
        return true;
    }
    let selection = grid.state.selection.get_untracked();
    let ids = top_rows(grid);
    let moving: Vec<SharedString> = if selection.is_empty() {
        vec![top_of(grid, id)]
    } else {
        ids.iter()
            .filter(|row| selection.contains(*row))
            .cloned()
            .collect()
    };
    if let Some((target, after)) = keyboard_move(&ids, &moving, down) {
        move_rows_to(grid, &moving, &target, after);
    }
    true
}

/// 排序中移动行时的确认框。
pub(super) fn sort_dialog(grid: &Grid) -> impl IntoElement + use<> {
    let pending = grid.drag.pending;
    let grid = grid.clone();
    dialog()
        .open(move || Some(pending.with(Option::is_some)))
        .on_open_change(move |open: &bool| {
            if !open {
                pending.set(None);
            }
        })
        .child(
            dialog_content()
                .size(DialogSize::Sm)
                .show_close_button(false)
                .child(
                    dialog_header()
                        .child(dialog_title().child("Remove sorting?"))
                        .child(
                            dialog_description()
                                .child("Rows can only be moved while the table isn’t sorted."),
                        ),
                )
                .child(
                    dialog_footer()
                        .child(
                            button()
                                .variant(ButtonVariant::Ghost)
                                .child("Cancel")
                                .on_click(move || pending.set(None)),
                        )
                        .child(button().child("Remove sorting").on_click(move || {
                            let Some(waiting) = pending.get_untracked() else {
                                return;
                            };
                            pending.set(None);
                            grid.flip.arm();
                            grid.state.set_sorting(Vec::new());
                            if let Some((moving, target, after)) = waiting {
                                move_rows_to(&grid, &moving, &target, after);
                            }
                        })),
                ),
        )
}

/* ── 副本与落点线 ── */

fn drop_line(shown: impl Fn() -> Option<Rect> + 'static) -> impl IntoElement {
    let at = computed(shown);
    when(
        move || at.get().is_some(),
        move || {
            let edge = move |pick: fn(Rect) -> f32| -> Length {
                px(at.get().map_or(0.0, pick)).into()
            };
            view()
                .test_id("zx-dt-drop-line")
                .absolute()
                .left(move || edge(|r| r.x))
                .top(move || edge(|r| r.y))
                .w(move || edge(|r| r.w))
                .h(move || edge(|r| r.h))
                .bg(color(|p| p.accent))
        },
    )
}

/// 拖动中盖在表上的层:落点线、副本和手形光标。
pub(super) fn drag_layer(grid: &Grid) -> impl IntoElement + use<> {
    let column_grid = grid.clone();
    let row_grid = grid.clone();
    let (column, row, box_) = (grid.drag.column, grid.drag.row, grid.drag.box_);
    let dragging = computed(move || column.with(Option::is_some) || row.with(Option::is_some));
    when(
        move || dragging.get(),
        move || {
            view()
                .absolute()
                .inset(px(0.0))
                .z_index(30)
                .cursor(Cursor::Grabbing)
                .child(drop_line(move || {
                    let bounds = box_.get();
                    column.with(|drag| {
                        let drag = drag.as_ref()?;
                        Some(Rect {
                            x: drag.line? - bounds.x,
                            y: drag.from.y - bounds.y,
                            w: 1.0,
                            h: drag.from.h.max(bounds.bottom() - drag.from.y),
                        })
                    })
                }))
                .child(drop_line(move || {
                    let bounds = box_.get();
                    row.with(|drag| {
                        Some(Rect {
                            x: 0.0,
                            y: drag.as_ref()?.line? - bounds.y,
                            w: bounds.w,
                            h: 1.0,
                        })
                    })
                }))
                .child(column.with_untracked(Option::is_some).then(|| column_ghost(&column_grid)))
                .child(row.with_untracked(Option::is_some).then(|| row_ghost(&row_grid)))
        },
    )
}

/// 副本的底:页面背景上叠选中色。
fn ghost_base(radius: impl Fn() -> f32 + 'static) -> nsh_core::prelude::View {
    let radius = Rc::new(radius);
    let tint = radius.clone();
    view()
        .absolute()
        .overflow_hidden()
        .opacity(GHOST_OPACITY)
        .pointer_events(PointerEvents::None)
        .rounded(move || -> Length { px(radius()).into() })
        .bg(color(|p| p.background))
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .rounded(move || -> Length { px(tint()).into() })
                .bg(color(|p| p.active)),
        )
}

fn column_ghost(grid: &Grid) -> AnyElement {
    let drag = grid.drag.column;
    let Some(current) = drag.get_untracked() else {
        return view().into_element();
    };
    let bounds = grid.drag.box_;
    let column = grid.state.column(&current.id).unwrap_or_default();
    let title = column.model().display_label();
    let desc = grid
        .state
        .sorting
        .peek()
        .iter()
        .find(|rule| rule.id == current.id)
        .map(|rule| rule.desc);
    let at = grid
        .state
        .visible
        .get_untracked()
        .iter()
        .position(|c| c.id == current.id)
        .unwrap_or(0);
    let (start, end) = padding(&grid.state.visible.get_untracked(), at, grid.size.get_untracked());
    let from = current.from;
    ghost_base(|| radii().item)
        .test_id("zx-dt-ghost")
        .left(move || -> Length {
            let dx = drag.with(|d| d.as_ref().map_or(0.0, |d| d.dx));
            px(from.x - bounds.get().x + dx).into()
        })
        .top(move || -> Length { px(from.y - bounds.get().y).into() })
        .w(px(from.w))
        .h(px(from.h))
        .child(
            typed(view(), TextRole::Body, Weight::SEMIBOLD)
                .h_full()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .pl(px(start))
                .pr(px(end))
                .text_color(color(|p| p.foreground))
                .child(column.icon.map(|icon| glyph_with(icon, Some(14.0), None)))
                .child(text(title).truncate().min_w(px(0.0)))
                .child(desc.map(|desc| {
                    glyph_with(
                        if desc { Glyph::ArrowDown } else { Glyph::ArrowUp },
                        Some(14.0),
                        None,
                    )
                })),
        )
        .into_element()
}

fn row_ghost(grid: &Grid) -> AnyElement {
    let drag = grid.drag.row;
    let Some(current) = drag.get_untracked() else {
        return view().into_element();
    };
    let bounds = grid.drag.box_.get_untracked();
    let columns = grid.state.visible.get_untracked();
    let pinning = grid.state.pinning.get_untracked();
    let size = grid.size.get_untracked();
    let rects: Vec<(SharedString, Rect)> = current
        .ids
        .iter()
        .filter_map(|id| grid.drag.row_rect(id).map(|rect| (id.clone(), rect)))
        .collect();
    let Some(grabbed) = grid.drag.row_rect(&current.grabbed) else {
        return view().into_element();
    };
    let Some(top) = rects.first().map(|(_, r)| r.y) else {
        return view().into_element();
    };
    let span = rects.last().map_or(0.0, |(_, r)| r.bottom()) - top;
    let limit = grabbed.h.max(grid.drag.window.get() * 0.6);
    let total: f32 = rects.iter().map(|(_, r)| r.h).sum();
    // 太高时紧挨着排,被按住的行在最上
    let tight = total > limit && rects.len() > 1;
    let mut ordered = rects.clone();
    if tight {
        ordered.sort_by_key(|(id, _)| *id != current.grabbed);
    }
    let height = if tight { limit } else { span };
    let origin = if tight { grabbed.y } else { top };
    let mut offset = 0.0;
    let mut children: Vec<AnyElement> = Vec::new();
    for (id, rect) in &ordered {
        let y = if tight { offset } else { rect.y - top };
        offset += rect.h;
        if y >= height {
            break;
        }
        let Some(node) = grid.state.node(id) else {
            continue;
        };
        let selected = grid.state.selection.get_untracked().contains(id);
        let mut cells_: Vec<(bool, AnyElement)> = Vec::new();
        for (at, column) in columns.iter().enumerate() {
            let Some(head) = grid.drag.head(&column.id) else {
                continue;
            };
            let pinned = pinning.left.contains(&column.id) || pinning.right.contains(&column.id);
            let (start, end) = padding(&columns, at, size);
            let spec = grid.state.column(&column.id).unwrap_or_default();
            let content: AnyElement = match column.helper {
                ColumnHelper::Handle => glyph_with(Glyph::Grip, Some(16.0), None).into_element(),
                ColumnHelper::Select => checkbox()
                    .checked(move || Some(selected))
                    .aria_label("Select row")
                    .into_element(),
                ColumnHelper::Actions => view().into_element(),
                ColumnHelper::None => {
                    let lines = grid.lines.get_untracked().get(at).copied().unwrap_or_default();
                    cells::display(&spec, value_of(&node.row, &column.id), lines)
                }
            };
            let mut cell = view()
                .absolute()
                .left(px(head.x - bounds.x))
                .top(px(0.0))
                .w(px(head.w))
                .h(px(rect.h))
                .overflow_hidden()
                .justify_center()
                .pl(px(start))
                .pr(px(end))
                .py(px(cell_padding(size).0))
                .child(content);
            cell = match spec.align {
                ColumnAlign::Start => cell.items_start(),
                ColumnAlign::Center => cell.items_center(),
                ColumnAlign::End => cell.items_end(),
            };
            if pinned {
                cell = cell.bg(color(|p| p.background));
            }
            cells_.push((pinned, cell.into_element()));
        }
        // 固定列画在上面
        cells_.sort_by_key(|(pinned, _)| *pinned);
        children.push(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(px(y))
                .h(px(rect.h))
                .child(cells_.into_iter().map(|(_, cell)| cell).collect::<Vec<_>>())
                .into_element(),
        );
    }
    let count = current.ids.len();
    ghost_base(|| 0.0)
        .test_id("zx-dt-ghost")
        .left(px(0.0))
        .right(px(0.0))
        .h(px(height))
        .top(move || -> Length {
            let dy = drag.with(|d| d.as_ref().map_or(0.0, |d| d.dy));
            px(origin - bounds.y + dy).into()
        })
        .child(
            typed(view(), TextRole::Body, Weight::NORMAL)
                .absolute()
                .inset(px(0.0))
                .text_color(color(|p| p.foreground))
                .child(children),
        )
        .child(tight.then(|| {
            typed(view(), TextRole::Caption, Weight::NORMAL)
                .absolute()
                .right(px(8.0))
                .bottom(px(8.0))
                .px(px(8.0))
                .rounded(px(9999.0))
                .bg(color(|p| p.foreground))
                .child(
                    text(format!("{count} rows")).text_color(color(|p| p.background)),
                )
        }))
        .into_element()
}

/* ── 调宽 ── */

/// 列宽手柄。`own` 为 `true` 时是本列末缘(带语义和键盘);`false` 是画在下一列起始缘上
/// 的另一半。`edge` 是最后一列,整个贴在内侧。
pub(super) fn resizer(
    grid: &Grid,
    id: SharedString,
    label: SharedString,
    own: bool,
    edge: bool,
) -> impl IntoElement + use<> {
    let grip = grid.drag.grip;
    let resizing = grid.drag.resizing;
    let focused = signal(false);
    let width = {
        let (grid, id) = (grid.clone(), id.clone());
        computed(move || {
            let columns = grid.state.visible.get();
            columns
                .iter()
                .position(|c| c.id == id)
                .and_then(|at| grid.widths.get().get(at).copied())
                .unwrap_or(0.0)
        })
    };
    let mut handle = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .w(px(if own && edge { 8.0 } else { 4.0 }))
        .cursor(Cursor::ColResize);
    handle = if own {
        handle.right(px(0.0))
    } else {
        handle.left(px(0.0))
    };
    if own {
        let line = {
            let id = id.clone();
            move || -> AdaptiveColor {
                let p = palette();
                rgba(if focused.get() {
                    p.focus_ring
                } else if grip.with(|g| g.as_ref() == Some(&id))
                    || resizing.with(|r| r.as_ref() == Some(&id))
                {
                    p.accent
                } else {
                    0
                })
                .into()
            }
        };
        let step = {
            let (grid, id) = (grid.clone(), id.clone());
            move |by: f32| {
                let now = width.get_untracked();
                grid.state
                    .set_sizing(&id, Some((now + by).max(now.min(MIN_WIDTH))));
            }
        };
        let node = element_ref();
        grid.drag
            .grips
            .with(|grips| grips.insert(id.clone(), node.clone()));
        handle = handle
            .element_ref(&node)
            .focusable(true)
            .role(AccessibilityRole::Adjustable)
            .label(format!("Resize {label}"))
            .accessibility_value(move || {
                Some(AccessibilityValue {
                    now: Some(width.get()),
                    min: Some(MIN_WIDTH),
                    ..AccessibilityValue::default()
                })
            })
            .on_focus(move || focused.set(input_modality() != Some(InputModality::Pointer)))
            .on_blur(move || focused.set(false))
            .on_key_down({
                let (grid, id) = (grid.clone(), id.clone());
                move |event: &KeyEvent| {
                    let modifiers = event.modifiers;
                    let right = match &*event.key {
                        "ArrowRight" => true,
                        "ArrowLeft" => false,
                        _ => return,
                    } != layout_rtl();
                    if modifiers.alt {
                        move_column_by(&grid, &id, right);
                    } else if !modifiers.cmd && !modifiers.ctrl && !modifiers.shift {
                        step(if right { WIDTH_STEP } else { -WIDTH_STEP });
                    }
                }
            })
            .capture_keys(KeyCapture::keys(
                ["left", "right"]
                    .into_iter()
                    .filter_map(|key| Keystroke::parse(key, nsh_core::element::os()).ok()),
            ))
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .right(px(0.0))
                    .w(px(1.0))
                    .bg(line),
            );
    }
    let (hover_id, grid_) = (id.clone(), grid.clone());
    let leave_id = id.clone();
    track(handle, None, move |phase, page| {
        resize_pointer(&grid_, &id, phase, page)
    })
    .on_mouse_enter(move |_: &MouseEvent| grip.set(Some(hover_id.clone())))
    .on_mouse_leave(move |_: &MouseEvent| {
        if grip.with_untracked(|g| g.as_ref() == Some(&leave_id)) {
            grip.set(None);
        }
    })
}

fn resize_pointer(grid: &Grid, id: &SharedString, phase: Phase, page: Point<Points>) {
    let drag = &grid.drag;
    let columns = grid.state.visible.get_untracked();
    let Some(at) = columns.iter().position(|c| c.id == *id) else {
        return;
    };
    match phase {
        Phase::Down => {
            if let Some(node) = drag.grips.with(|grips| grips.get(id).cloned()) {
                node.focus();
            }
            let width = grid
                .widths
                .get_untracked()
                .get(at)
                .copied()
                .unwrap_or_default();
            drag.start.replace(width);
            drag.press.with(|press| *press = Some(page));
            drag.resizing.set(Some(id.clone()));
            // 余量列先把渲染宽度写成自己的,免得跳一下
            if slack_column(columns.iter(), true) == Some(at) {
                grid.state.set_sizing(id, Some(width));
            }
        }
        Phase::Move => {
            let Some(press) = drag.press.get() else {
                return;
            };
            let direction = if layout_rtl() { -1.0 } else { 1.0 };
            let start = drag.start.get();
            let width = (start + (page.x.0 - press.x.0) * direction)
                .max(start.min(MIN_WIDTH))
                .round();
            grid.state.set_sizing(id, Some(width));
            // 列的末缘超出可视区时跟着滚
            if let Some(head) = drag.head(id) {
                let over = head.x + width - drag.box_.get_untracked().right();
                if over > 0.0 && !layout_rtl() {
                    drag.scroller.scroll_by(point(px(over), px(0.0)));
                }
            }
        }
        Phase::Up => {
            let moved = drag
                .press
                .get()
                .is_some_and(|press| (page.x.0 - press.x.0).abs() >= 2.0);
            drag.press.with(|press| *press = None);
            drag.resizing.set(None);
            if moved {
                drag.pressed_at.replace(None);
                return;
            }
            let now = nsh_core::time::now();
            let double = drag
                .pressed_at
                .replace(Some(now))
                .is_some_and(|last| now.duration_since(last) < DOUBLE_PRESS);
            if double {
                drag.pressed_at.replace(None);
                grid.state.set_sizing(id, None);
            }
        }
        Phase::Cancel => {
            drag.press.with(|press| *press = None);
            drag.resizing.set(None);
        }
    }
}

/// `Alt + ←/→`:和相邻的可移动列互换。
pub(super) fn move_column_by(grid: &Grid, id: &SharedString, right: bool) {
    let data = movable(grid);
    let Some(at) = data.iter().position(|each| each == id) else {
        return;
    };
    let before = if right && at + 1 < data.len() {
        data.get(at + 2).map(|id| &**id)
    } else if !right && at > 0 {
        Some(&*data[at - 1])
    } else {
        return;
    };
    grid.flip.arm();
    grid.state.move_column(id, before);
}
