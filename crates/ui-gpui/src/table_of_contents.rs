//! `TableOfContents`:闭合时是页边距里的一列短线,展开后整块按比例放大成章节列表。
//! 手感记录见 `components/table-of-contents/craft.md`。
//!
//! 章节位置由 [`TableOfContentsAnchor`] 登记到 [`TableOfContentsScroll`],组件据此追踪当前章节、
//! 点击后滚过去:
//!
//! ```ignore
//! let scroll = window.use_keyed_state("doc", cx, |_, _| TableOfContentsScroll::default());
//! let scroll = scroll.read(cx).clone();
//! div()
//!     .id("article")
//!     .overflow_y_scroll()
//!     .track_scroll(scroll.handle())
//!     .child(TableOfContentsAnchor::new("intro", &scroll).child("Introduction"));
//! TableOfContents::new("toc", &scroll).items([TocItem::new("intro", "Introduction")])
//! ```
//!
//! gpui 的元素没有缩放变换,展开过程按同一个比例逐帧算出每一行的矩形与字号。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Button as BaseButton;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Empty, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Refineable as _, RenderOnce,
    Role, ScrollEvent, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Task, Window, canvas, deferred, div, point, px,
};
use web_time::Instant;

use crate::breadcrumb::line_width;
use crate::primitives::{
    Group, Highlight, Reveal, SANS, Side, SpringValue, TextExt as _, TextRole, Tier, Weight,
    claim_wheel, ease,
};
use crate::selection::{child_id, measure};
use crate::theme::{
    ActiveZx as _, POPUP_SHADOW, SurfaceExt as _, ZxSize, color, popup_level, resolve_size,
    surface_level,
};
use crate::tokens::Spring;
use crate::tooltip::Tooltip;

/// 指针停在轨道上多久才展开。
const HOVER_OPEN: Duration = Duration::from_millis(100);
/// 指针离开多久才收起。
const HOVER_CLOSE: Duration = Duration::from_millis(150);
/// 可命中区四周的外扩。
const HIT: f32 = 8.0;
/// 展开的列表离可见区域边缘的最小距离。
const MARGIN: f32 = 8.0;
/// 标题顶边到达「容器顶 + 落点」即算进入。
const LANDING: f32 = 24.0;
/// 长轨道两端短线的淡出长度。
const RAIL_FADE: f32 = 32.0;
/// 长列表上下渐隐的长度。
const LIST_FADE: f32 = 48.0;
/// 没有当前项时标记停在轨道外。
const NO_MARK: f32 = -10.0;
/// 轨道宽度,也是最长短线的长度。
const RAIL_WIDTH: f32 = 16.0;

type ChangeHandler = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

/// 轨道在页面的哪一侧;列表向正文一侧展开。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TocSide {
    #[default]
    Left,
    Right,
}

/// 一个章节。`id` 与对应的 [`TableOfContentsAnchor`] 一致。
#[derive(Clone, Debug)]
pub struct TocItem {
    id: SharedString,
    label: SharedString,
    level: u8,
}

impl TocItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            level: 1,
        }
    }

    /// 1–3 级。
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 3);
        self
    }
}

#[derive(Default)]
struct Anchors {
    /// 内容坐标里的顶边。
    tops: HashMap<SharedString, f32>,
    focus: HashMap<SharedString, FocusHandle>,
    revision: u64,
}

/// 正文的滚动容器与其中的章节位置。存在视图状态里,克隆出来的是同一份。
#[derive(Clone, Default)]
pub struct TableOfContentsScroll {
    handle: ScrollHandle,
    anchors: Rc<RefCell<Anchors>>,
}

impl TableOfContentsScroll {
    /// 交给滚动容器的 `track_scroll`。
    pub fn handle(&self) -> &ScrollHandle {
        &self.handle
    }

    /// 章节标题的焦点句柄:键盘触发的跳转会把焦点交给它。
    pub fn anchor_focus(&self, id: &str) -> Option<FocusHandle> {
        self.anchors.borrow().focus.get(id).cloned()
    }
}

/// 包住一个标题位置。
#[derive(IntoElement)]
pub struct TableOfContentsAnchor {
    id: SharedString,
    scroll: TableOfContentsScroll,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TableOfContentsAnchor {
    pub fn new(id: impl Into<SharedString>, scroll: &TableOfContentsScroll) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for TableOfContentsAnchor {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TableOfContentsAnchor {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TableOfContentsAnchor {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            scroll,
            style,
            children,
        } = self;
        let focus = scroll
            .anchors
            .borrow_mut()
            .focus
            .entry(id.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone();
        let selector = id.clone();
        let mut anchor = div()
            .debug_selector(move || format!("zx-toc-anchor-{selector}"))
            .track_focus(&focus.tab_stop(false))
            .relative();
        anchor.style().refine(&style);
        anchor
            .child(
                canvas(
                    move |bounds, window, _| {
                        let handle = &scroll.handle;
                        let top =
                            f32::from(bounds.top() - handle.bounds().top() - handle.offset().y);
                        let mut anchors = scroll.anchors.borrow_mut();
                        if anchors
                            .tops
                            .get(&id)
                            .is_none_or(|old| (old - top).abs() > 0.5)
                        {
                            anchors.tops.insert(id.clone(), top);
                            anchors.revision += 1;
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .children(children)
    }
}

/// 页边距里的章节目录。
#[derive(IntoElement)]
pub struct TableOfContents {
    id: ElementId,
    scroll: TableOfContentsScroll,
    items: Vec<TocItem>,
    side: TocSide,
    active_id: Option<Option<SharedString>>,
    on_active_change: Option<ChangeHandler>,
    label: SharedString,
    size: Option<ZxSize>,
    style: StyleRefinement,
}

impl TableOfContents {
    pub fn new(id: impl Into<ElementId>, scroll: &TableOfContentsScroll) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            items: Vec::new(),
            side: TocSide::Left,
            active_id: None,
            on_active_change: None,
            label: "Table of contents".into(),
            size: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TocItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn side(mut self, side: TocSide) -> Self {
        self.side = side;
        self
    }

    /// 受控的当前章节;`None` 不标任何项。同时给了 [`Self::on_active_change`] 才继续追踪滚动。
    pub fn active_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active_id = Some(id.map(Into::into));
        self
    }

    /// 点击或滚动改变当前章节时调用。
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for TableOfContents {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    row: f32,
    pitch: f32,
    row_pad: f32,
    indent: f32,
}

const GAP: f32 = 2.0;
const PAD: f32 = 4.0;

impl Metrics {
    fn of(size: ZxSize) -> Self {
        let (row, pitch, row_pad, indent) = match size {
            ZxSize::Default => (28.0, 10.0, 8.0, 12.0),
            ZxSize::Compact => (24.0, 8.0, 6.0, 10.0),
        };
        Self {
            row,
            pitch,
            row_pad,
            indent,
        }
    }

    fn row_top(&self, index: usize) -> f32 {
        PAD + index as f32 * (self.row + GAP)
    }

    fn row_center(&self, index: usize) -> f32 {
        self.row_top(index) + self.row / 2.0
    }

    fn height(&self, count: usize) -> f32 {
        self.row_top(count) - GAP + PAD
    }
}

/// 展开面板在 nav 坐标里的未缩放几何。
#[derive(Clone, Copy, Default)]
struct Place {
    top: f32,
    /// 把列表拉回可见区域的位移,随展开量生效。
    delta: f32,
    origin_y: f32,
    /// 画出来的高度;小于列表高时内部滚动。
    shown: f32,
}

struct State {
    focus: HashMap<SharedString, FocusHandle>,
    nav: Rc<Cell<Bounds<Pixels>>>,
    open: bool,
    spread: Reveal,
    /// 下一帧以这一行为锚点摆放面板,第二项是要不要点亮它。
    pending: Option<(usize, bool)>,
    place: Place,
    /// 长列表的内部滚动量。
    list_scroll: f32,

    head: SpringValue,
    tail: f32,
    previous_head: f32,
    ticked: Option<Instant>,

    internal: Option<SharedString>,
    reported: Option<Option<SharedString>>,
    /// 上次追踪时的(滚动量,章节版本);没变就不重读,点击给的标记因此保留。
    read_key: Option<(f32, u64)>,
    /// 点击引起的平滑滚动与它上一帧写下的滚动量。
    jump: Option<(SpringValue, f32)>,

    pointer_y: f32,
    rail_hovered: bool,
    panel_hovered: bool,
    /// 点过链接:指针离开过轨道之前不再因悬停打开。
    blocked: bool,
    focused: Option<usize>,
    open_timer: Option<Task<()>>,
    close_timer: Option<Task<()>>,
}

impl State {
    fn new(cx: &mut App) -> Self {
        Self {
            focus: HashMap::new(),
            nav: Rc::default(),
            open: false,
            spread: Reveal::new(false, Tier::Moderate, cx),
            pending: None,
            place: Place::default(),
            list_scroll: 0.0,
            head: SpringValue::new(NO_MARK, Tier::Fast, cx),
            tail: NO_MARK,
            previous_head: NO_MARK,
            ticked: None,
            internal: None,
            reported: None,
            read_key: None,
            jump: None,
            pointer_y: 0.0,
            rail_hovered: false,
            panel_hovered: false,
            blocked: false,
            focused: None,
            open_timer: None,
            close_timer: None,
        }
    }

    fn open(&mut self, anchor: usize, light: bool) {
        self.open_timer = None;
        self.close_timer = None;
        if !self.open {
            self.open = true;
            self.pending = Some((anchor, light));
        }
    }

    fn close(&mut self) {
        self.open_timer = None;
        self.close_timer = None;
        self.open = false;
        self.pending = None;
        self.panel_hovered = false;
    }

    fn keyboard_focus(&self, window: &Window) -> bool {
        window.last_input_was_keyboard() && self.focus.values().any(|f| f.is_focused(window))
    }
}

/// 指针高度所在的行。
fn pointed_index(
    nav_top: f32,
    pointer_y: f32,
    rail_scroll: f32,
    pitch: f32,
    count: usize,
) -> usize {
    let offset = pointer_y - nav_top + rail_scroll;
    ((offset / pitch).floor().max(0.0) as usize).min(count - 1)
}

/// 指针进出轨道或面板后:排定展开或收起。
fn hover_changed(
    state: &Entity<State>,
    rail: Option<bool>,
    panel: Option<bool>,
    geometry: (f32, f32, usize),
    window: &mut Window,
    cx: &mut App,
) {
    let was_inside = {
        let state = state.read(cx);
        state.rail_hovered || state.panel_hovered
    };
    let inside = state.update(cx, |state, _| {
        if let Some(rail) = rail {
            state.rail_hovered = rail;
            if !rail {
                state.blocked = false;
            }
        }
        if let Some(panel) = panel {
            state.panel_hovered = panel;
        }
        state.rail_hovered || state.panel_hovered
    });
    if inside == was_inside || window.last_input_was_touch() {
        return;
    }
    if inside {
        let (rail_scroll, pitch, count) = geometry;
        let task = (!state.read(cx).blocked && !state.read(cx).open).then(|| {
            let state = state.downgrade();
            window.spawn(cx, async move |cx| {
                cx.background_executor().timer(HOVER_OPEN).await;
                state
                    .update(cx, |state, cx| {
                        let anchor = pointed_index(
                            f32::from(state.nav.get().top()),
                            state.pointer_y,
                            rail_scroll,
                            pitch,
                            count,
                        );
                        state.open(anchor, true);
                        cx.notify();
                    })
                    .ok();
            })
        });
        state.update(cx, |state, _| {
            state.close_timer = None;
            state.open_timer = task;
        });
    } else {
        let open = state.read(cx).open;
        let task = open.then(|| {
            let state = state.downgrade();
            window.spawn(cx, async move |cx| {
                cx.background_executor().timer(HOVER_CLOSE).await;
                cx.update(|window, cx| {
                    state
                        .update(cx, |state, cx| {
                            if !state.keyboard_focus(window) {
                                state.close();
                                cx.notify();
                            }
                        })
                        .ok();
                })
                .ok();
            })
        });
        state.update(cx, |state, _| {
            state.open_timer = None;
            state.close_timer = task;
        });
    }
}

impl RenderOnce for TableOfContents {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            scroll,
            items,
            side,
            active_id,
            on_active_change,
            label,
            size,
            style,
        } = self;
        if items.is_empty() {
            return Empty.into_any_element();
        }
        let size = resolve_size(size, cx);
        let metrics = Metrics::of(size);
        let count = items.len();
        let state = window.use_keyed_state(child_id(&id, "zx-toc"), cx, |_, cx| State::new(cx));
        let group = Group::new(child_id(&id, "zx-group"), window, cx);
        let focus: Vec<FocusHandle> = state.update(cx, |state, cx| {
            items
                .iter()
                .map(|item| {
                    state
                        .focus
                        .entry(item.id.clone())
                        .or_insert_with(|| cx.focus_handle().tab_stop(true))
                        .clone()
                })
                .collect()
        });

        let handle = scroll.handle.clone();
        let offset = f32::from(handle.offset().y);
        let max_offset = f32::from(handle.max_offset().y);
        let controlled = active_id.is_some();
        let tracking = !controlled || on_active_change.is_some();

        // 平滑滚动:用户自己滚了就放弃。
        state.update(cx, |state, cx| {
            let Some((spring, written)) = state.jump.as_mut() else {
                return;
            };
            if (*written - offset).abs() > 0.5 {
                state.jump = None;
                return;
            }
            let next = spring.advance(cx);
            *written = next;
            handle.set_offset(point(handle.offset().x, px(next)));
            let revision = scroll.anchors.borrow().revision;
            state.read_key = Some((next, revision));
            if spring.is_resting() {
                state.jump = None;
            } else {
                window.request_animation_frame();
            }
        });

        // M1:顶边进入落点的最后一个标题。
        let revision = scroll.anchors.borrow().revision;
        let read = {
            let state = state.read(cx);
            tracking && state.jump.is_none() && state.read_key != Some((offset, revision))
        };
        if read {
            let anchors = scroll.anchors.borrow();
            let mut index = 0;
            for (i, item) in items.iter().enumerate() {
                if anchors
                    .tops
                    .get(&item.id)
                    .is_some_and(|top| top + offset <= LANDING + 0.5)
                {
                    index = i;
                }
            }
            if max_offset > 0.0 && max_offset + offset <= 1.0 {
                index = count - 1;
            }
            drop(anchors);
            let next = Some(items[index].id.clone());
            let changed = state.update(cx, |state, _| {
                state.read_key = Some((offset, revision));
                let before = state.reported.clone().unwrap_or_else(|| {
                    active_id.clone().unwrap_or_else(|| {
                        state
                            .internal
                            .clone()
                            .or_else(|| Some(items[0].id.clone()))
                    })
                });
                if !controlled {
                    state.internal = next.clone();
                }
                state.reported = Some(next.clone());
                before != next
            });
            if changed && let Some(handler) = on_active_change.clone() {
                window.defer(cx, move |window, cx| handler(next.as_ref(), window, cx));
            }
        }

        let shown_id = active_id.clone().unwrap_or_else(|| {
            state
                .read(cx)
                .internal
                .clone()
                .or_else(|| Some(items[0].id.clone()))
        });
        let current = shown_id
            .as_ref()
            .and_then(|id| items.iter().position(|item| &item.id == id));

        // M3:头部奔向当前项,尾部指数追赶。
        let (head, tail) = state.update(cx, |state, cx| {
            let target = current.map_or(NO_MARK, |i| i as f32);
            if target != state.head.target() {
                if target == NO_MARK || state.head.target() == NO_MARK {
                    state.head.snap(target);
                    state.tail = target;
                    state.previous_head = target;
                } else {
                    state.head.set_target(target, cx);
                }
            }
            let head = state.head.advance(cx);
            let now = cx.background_executor().now();
            let step = state
                .ticked
                .map_or(0.0, |at| now.saturating_duration_since(at).as_secs_f32())
                .min(0.032);
            if cx.reduce_motion() || head == NO_MARK {
                state.tail = head;
            } else {
                let tau = Spring::MODERATE.duration.as_secs_f32() / 4.0;
                state.tail += (state.previous_head - state.tail) * (1.0 - (-step / tau).exp());
            }
            state.previous_head = head;
            if !state.head.is_resting() || (head - state.tail).abs() >= 0.01 {
                state.ticked = Some(now);
                window.request_animation_frame();
            } else {
                state.ticked = None;
                state.tail = head;
            }
            (head, state.tail)
        });

        // 键盘焦点落到链接上时围绕它展开;移出且指针不在上面时收起。
        let focused = focus.iter().position(|f| f.is_focused(window));
        let keyboard = window.last_input_was_keyboard();
        state.update(cx, |state, _| {
            if state.focused == focused {
                return;
            }
            state.focused = focused;
            match focused {
                Some(index) if keyboard => {
                    state.open(index, false);
                    // 长列表只滚自己,让焦点行可见。
                    let top = metrics.row_center(index) - metrics.row / 2.0;
                    let shown = state.place.shown;
                    if shown > 0.0 && shown < metrics.height(count) {
                        state.list_scroll = state
                            .list_scroll
                            .min(top)
                            .max(top + metrics.row - shown);
                    }
                }
                Some(_) => {}
                None => {
                    if !state.rail_hovered && !state.panel_hovered {
                        state.close();
                    }
                }
            }
        });

        let viewport = window.viewport_size();
        let container = handle.bounds();
        let visible_height = if container.size.height > px(0.) {
            f32::from(container.size.height)
        } else {
            f32::from(viewport.height)
        };
        let total = count as f32 * metrics.pitch;
        let rail_height = total.min((visible_height - 48.0).max(4.0 * metrics.pitch));
        let rail_scroll = if total > rail_height {
            (head.max(0.0) * metrics.pitch + metrics.pitch / 2.0 - rail_height / 2.0)
                .clamp(0.0, total - rail_height)
                .round()
        } else {
            0.0
        };
        let height = metrics.height(count);
        let nav_bounds = state.read(cx).nav.get();
        let nav_top = f32::from(nav_bounds.top());

        // O6:指针所指那一行留在它短线的行线上,再把列表拉回可见区域。
        let (spread, place, list_scroll, open, lit) = state.update(cx, |state, cx| {
            let open = state.open;
            let spread = state.spread.tick(open, window, cx).clamp(0.0, 1.0);
            let mut lit = None;
            if let Some((anchor, light)) = state.pending.take() {
                // 收回途中重新打开从当前帧继续,不重新摆放。
                if spread <= 0.001 || cx.reduce_motion() {
                    let (mut top_edge, mut bottom_edge) = (0.0, f32::from(viewport.height));
                    if container.size.height > px(0.) {
                        top_edge = f32::from(container.top()).max(0.0);
                        bottom_edge = f32::from(container.bottom()).min(bottom_edge);
                    }
                    let (top_edge, bottom_edge) = (top_edge - nav_top, bottom_edge - nav_top);
                    let available =
                        (bottom_edge - top_edge - 2.0 * MARGIN).max(metrics.row + 2.0 * PAD);
                    let shown = height.min(available);
                    let rail_y = anchor as f32 * metrics.pitch + metrics.pitch / 2.0 - rail_scroll;
                    let center = metrics.row_center(anchor);
                    let list_scroll = if height > available {
                        (center - (rail_y - (top_edge + MARGIN))).clamp(0.0, height - shown)
                    } else {
                        0.0
                    };
                    let top = rail_y - (center - list_scroll);
                    let delta = top.clamp(
                        top_edge + MARGIN,
                        (bottom_edge - MARGIN - shown).max(top_edge + MARGIN),
                    ) - top;
                    state.place = Place {
                        top,
                        delta,
                        origin_y: center - list_scroll,
                        shown,
                    };
                    state.list_scroll = list_scroll;
                }
                if light {
                    lit = Some(anchor);
                }
            }
            if !open && state.spread.is_hidden() {
                // 收起时以当前项为锚点,键盘聚焦和下一次展开都从这里开始。
                let anchor = current.unwrap_or(0);
                let origin_y = metrics.row_center(anchor);
                state.place = Place {
                    top: anchor as f32 * metrics.pitch + metrics.pitch / 2.0
                        - rail_scroll
                        - origin_y,
                    delta: 0.0,
                    origin_y,
                    shown: height,
                };
                state.list_scroll = 0.0;
            }
            (spread, state.place, state.list_scroll, open, lit)
        });
        if let Some(anchor) = lit {
            group.set_active(Some(anchor), cx);
        } else if !open {
            group.set_active(None, cx);
        } else if keyboard && let Some(index) = focused {
            group.set_active(Some(index), cx);
        }

        let theme = cx.zx();
        let palette = theme.colors();
        let radii = theme.radii();
        // S5:圆角封顶 rounded。
        let surface_radius = radii.container.min(12.0);
        let row_radius = radii.item.min(8.0);
        let (muted, foreground) = (color(palette.muted_foreground), color(palette.foreground));
        let ring = color(palette.focus_ring);
        let level = popup_level(surface_level());

        let weights: Vec<f32> = items
            .iter()
            .map(|item| {
                line_width(
                    &item.label,
                    size.sizes().body.size,
                    Weight::Semibold,
                    window,
                )
                .ceil()
            })
            .collect();
        let edge = PAD + metrics.row_pad;
        let content_width = items
            .iter()
            .zip(&weights)
            .map(|(item, width)| metrics.indent * f32::from(item.level - 1) + width)
            .fold(0.0_f32, f32::max);
        let width = (content_width + 2.0 * edge)
            .max(128.0)
            .min((f32::from(viewport.width) - 32.0).min(280.0));
        let (origin_x, panel_left) = match side {
            TocSide::Left => (0.0, -edge),
            TocSide::Right => (RAIL_WIDTH, RAIL_WIDTH + edge - width),
        };

        let ratio = metrics.pitch / (metrics.row + GAP);
        let k = if cx.reduce_motion() {
            1.0
        } else {
            ratio + (1.0 - ratio) * spread
        };
        let left = origin_x + (panel_left - origin_x) * k;
        let top = place.top + place.delta * spread + place.origin_y * (1.0 - k);
        // O5:列表在展开量 0.3 时已完全可见;短线在 0.12 前淡完。
        let content = (spread / 0.3).min(1.0);
        let lines = 1.0 - (spread / 0.12).min(1.0);
        let tall = place.shown < height;
        let geometry = (rail_scroll, metrics.pitch, count);

        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let row_width = (width - 2.0 * PAD) * k;
                let row_top = metrics.row_top(index) - list_scroll;
                // O8:长列表上下渐隐。
                let mut opacity = content;
                if tall {
                    let center = row_top + metrics.row / 2.0;
                    if list_scroll > 0.5 {
                        opacity *= (center / LIST_FADE).clamp(0.0, 1.0);
                    }
                    if list_scroll < height - place.shown - 0.5 {
                        opacity *= ((place.shown - center) / LIST_FADE).clamp(0.0, 1.0);
                    }
                }
                let selected = current == Some(index);
                let highlighted = group.active(cx) == Some(index);
                let link_id = child_id(&id, format!("link-{}", item.id));
                let ink = ease(
                    child_id(&link_id, "zx-ink"),
                    if selected || highlighted || (keyboard && focused == Some(index)) {
                        foreground
                    } else {
                        muted
                    },
                    Tier::Fast,
                    window,
                    cx,
                );
                let indent = metrics.indent * f32::from(item.level - 1);
                let cut = open && weights[index] + indent > width - 2.0 * edge + 0.5;
                let body = size.sizes().body;
                let target = item.id.clone();
                let click = {
                    let state = state.clone();
                    let scroll = scroll.clone();
                    let handler = on_active_change.clone();
                    move |event: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                        // J1:带修饰键的点击不处理。
                        if event.modifiers().modified() {
                            return;
                        }
                        let handle = &scroll.handle;
                        let goal = scroll.anchors.borrow().tops.get(&target).map(|top| {
                            (LANDING - top).clamp(-f32::from(handle.max_offset().y), 0.0)
                        });
                        let near = {
                            let nav = state.read(cx).nav.get().dilate(px(HIT));
                            nav.contains(&window.mouse_position())
                        };
                        let changed = state.update(cx, |state, cx| {
                            let next = Some(target.clone());
                            let before = state.reported.clone().unwrap_or_else(|| {
                                state.internal.clone()
                            });
                            if !controlled {
                                state.internal = next.clone();
                            }
                            state.reported = Some(next.clone());
                            if let Some(goal) = goal {
                                let from = f32::from(handle.offset().y);
                                let mut spring = SpringValue::pixels(from, Tier::Moderate, cx);
                                spring.set_target(goal, cx);
                                state.jump = Some((spring, from));
                            }
                            state.blocked = near && !event.is_keyboard();
                            state.close();
                            cx.notify();
                            before != next
                        });
                        if event.is_keyboard()
                            && let Some(focus) = scroll.anchor_focus(&target)
                        {
                            window.focus(&focus, cx);
                        }
                        if changed && let Some(handler) = &handler {
                            handler(Some(&target), window, cx);
                        }
                    }
                };
                let link = BaseButton::new(link_id.clone())
                    .role(Role::Link)
                    .track_focus(&focus[index])
                    .accessibility_label(item.label.clone())
                    .selected(selected)
                    .on_click(click)
                    .flex()
                    .items_center()
                    .size_full()
                    .px(px(metrics.row_pad * k))
                    .rounded(px(row_radius * k))
                    .cursor_pointer()
                    .text_color(ink)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pl(px(indent * k))
                            .opacity(opacity)
                            .child(
                                div()
                                    .font_family(SANS)
                                    .text_size(px(body.size * k))
                                    .line_height(px(body.line_height * k))
                                    .font_weight(if selected {
                                        Weight::Semibold.font_weight()
                                    } else {
                                        Weight::Normal.font_weight()
                                    })
                                    .truncate()
                                    .child(item.label.clone()),
                            ),
                    );
                // K3:被截断的标题在正文一侧给出全名。
                let tooltip = Tooltip::new(child_id(&link_id, "zx-tooltip"))
                    .content(item.label.clone())
                    .side(match side {
                        TocSide::Left => Side::Right,
                        TocSide::Right => Side::Left,
                    })
                    .hoverable(false)
                    .when(!cut, |tooltip| tooltip.open(false))
                    .child(link);
                let selector = item.id.clone();
                group
                    .item(
                        index,
                        div()
                            .debug_selector(move || format!("zx-toc-link-{selector}"))
                            .absolute()
                            .top(px(row_top * k))
                            .left(px(PAD * k))
                            .w(px(row_width))
                            .h(px(metrics.row * k))
                            .flex()
                            .flex_col()
                            .child(tooltip),
                    )
                    .into_any_element()
            })
            .collect();

        let mut highlight = Highlight::new().radius(px(row_radius * k));
        if !open {
            highlight = highlight.color(gpui_kit::transparent_black());
        }
        let shown = !state.read(cx).spread.is_hidden();
        let panel = div()
            .id(child_id(&id, "zx-panel"))
            .debug_selector(|| "zx-toc-panel".into())
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width * k))
            .h(px(place.shown * k))
            .when(shown, |panel| {
                panel.child(
                    div()
                        .debug_selector(|| "zx-toc-surface".into())
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(px(surface_radius))
                        .zx_surface(level, POPUP_SHADOW, cx)
                        .opacity(content),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(surface_radius))
                    // 短线淡完之前不裁切。
                    .when(spread > 0.12, |clip| clip.overflow_hidden())
                    .child(
                        group
                            .container()
                            .highlight(highlight)
                            .relative()
                            .size_full()
                            .children(rows),
                    ),
            )
            .when(open, |panel| {
                let state = state.clone();
                panel.occlude().on_hover(move |hovered, window, cx| {
                    hover_changed(&state, None, Some(*hovered), geometry, window, cx)
                })
            })
            .when(open && tall, |panel| {
                let state = state.clone();
                let limit = height - place.shown;
                panel
                    .child(
                        canvas(
                            |_, _, _| {},
                            |bounds, _, _, cx| claim_wheel(bounds, cx),
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .on_scroll(move |event: &ScrollEvent, window, cx| {
                        let delta = f32::from(event.delta.pixel_delta(window.line_height()).y);
                        state.update(cx, |state, cx| {
                            state.list_scroll = (state.list_scroll - delta).clamp(0.0, limit);
                            cx.notify();
                        });
                        cx.stop_propagation();
                    })
            });
        // S8:展开时画在页面内容之上。
        let panel = if shown {
            deferred(panel).with_priority(1).into_any_element()
        } else {
            panel.into_any_element()
        };

        let rail = {
            let state = state.clone();
            div()
                .id(child_id(&id, "zx-rail"))
                .debug_selector(|| "zx-toc-rail".into())
                .absolute()
                .top(px(-HIT))
                .left(px(-HIT))
                .w(px(RAIL_WIDTH + 2.0 * HIT))
                .h(px(rail_height + 2.0 * HIT))
                .cursor_pointer()
                .block_mouse_except_scroll()
                .on_hover({
                    let state = state.clone();
                    move |hovered, window, cx| {
                        hover_changed(&state, Some(*hovered), None, geometry, window, cx)
                    }
                })
                .on_mouse_move({
                    let state = state.clone();
                    move |event, _, cx| {
                        state.update(cx, |state, _| {
                            state.pointer_y = f32::from(event.position.y);
                        })
                    }
                })
                .on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    move |event, window, cx| {
                        let touch = window.last_input_was_touch();
                        let (rail_scroll, pitch, count) = geometry;
                        state.update(cx, |state, cx| {
                            if state.open {
                                return;
                            }
                            state.blocked = false;
                            let nav_top = f32::from(state.nav.get().top());
                            let anchor = pointed_index(
                                nav_top,
                                f32::from(event.position.y),
                                rail_scroll,
                                pitch,
                                count,
                            );
                            state.open(anchor, !touch);
                            cx.notify();
                        });
                        // 不让按下把焦点从正文里拿走。
                        window.prevent_default();
                    }
                })
                // 在别处按下立即收起。
                .on_mouse_down_out(move |event, _, cx| {
                    state.update(cx, |state, cx| {
                        let nav = state.nav.get();
                        let panel = Bounds::new(
                            nav.origin + point(px(left), px(top)),
                            gpui_kit::size(px(width * k), px(place.shown * k)),
                        );
                        if state.open && !panel.contains(&event.position) {
                            state.close();
                            cx.notify();
                        }
                    })
                })
        };

        let low = head.min(tail);
        let high = head.max(tail);
        let bars: Vec<AnyElement> = items
            .into_iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let y = index as f32 * metrics.pitch + metrics.pitch / 2.0 - rail_scroll;
                let at = index as f32;
                let distance = if at < low {
                    low - at
                } else if at > high {
                    at - high
                } else {
                    0.0
                };
                let mut line = if y < 0.0 || y > rail_height {
                    0.0
                } else {
                    lines
                };
                if rail_scroll > 0.0 {
                    line *= (y / RAIL_FADE).min(1.0);
                }
                if rail_scroll < total - rail_height {
                    line *= ((rail_height - y) / RAIL_FADE).min(1.0);
                }
                let mut tone = 0.25 + 0.75 * (1.0 - distance).max(0.0);
                let mut ink = foreground;
                // 闭合时聚焦项的短线变 focus-ring 色。
                if !open && keyboard && focused == Some(index) {
                    ink = ring;
                    tone = 1.0;
                    line = 1.0;
                }
                let alpha = tone * line.max(0.0);
                if alpha <= 0.0 {
                    return None;
                }
                let length = [RAIL_WIDTH, 12.0, 6.0][usize::from(item.level - 1)];
                let selector = item.id;
                Some(
                    div()
                        .debug_selector(move || format!("zx-toc-bar-{selector}"))
                        .absolute()
                        .top(px(y - 1.0))
                        .h(px(2.))
                        .w(px(length))
                        .map(|bar| match side {
                            TocSide::Left => bar.left_0(),
                            TocSide::Right => bar.right_0(),
                        })
                        .rounded_full()
                        .bg(ink.opacity(alpha))
                        .into_any_element(),
                )
            })
            .collect();

        let escape = state.clone();
        let arrows = focus.clone();
        let mut nav = div()
            .id(id)
            .debug_selector(|| "zx-toc".into())
            .role(Role::Navigation)
            .aria_label(label)
            .relative()
            .flex_none()
            .w(px(RAIL_WIDTH))
            .h(px(rail_height))
            .zx_text(TextRole::Body, size)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                if event.keystroke.key == "escape" {
                    if escape.read(cx).open {
                        escape.update(cx, |state, cx| {
                            state.close();
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                    return;
                }
                let Some(at) = arrows.iter().position(|f| f.is_focused(window)) else {
                    return;
                };
                let next = match event.keystroke.key.as_str() {
                    "down" => (at + 1).min(arrows.len() - 1),
                    "up" => at.saturating_sub(1),
                    "home" => 0,
                    "end" => arrows.len() - 1,
                    _ => return,
                };
                window.focus(&arrows[next], cx);
                escape.update(cx, |state, cx| {
                    state.open(next, false);
                    cx.notify();
                });
                window.prevent_default();
                cx.stop_propagation();
            });
        nav.style().refine(&style);
        let nav_measure = state.read(cx).nav.clone();
        nav.child(measure(nav_measure))
            .child(panel)
            .child(rail)
            .children(bars)
            .into_any_element()
    }
}
