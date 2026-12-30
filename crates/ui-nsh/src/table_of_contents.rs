//! TableOfContents。手感记录见 `components/table-of-contents/craft.md`。
//!
//! 没有 DOM:用 [`TableOfContentsScroll`] 当正文的滚动容器,用 [`TableOfContentsAnchor`]
//! 包住每个标题位置。锚点按 `id` 登记到全应用的表里,目录据此找到章节和它们的滚动容器,
//! 两者放在树上任何位置都可以。
//!
//! 整块面板挂在一个零尺寸的节点上,节点落在指针所指那一行的短线行线上:缩放与位移都
//! 绑在这个节点上,缩放中心就是那一点。短线画在轨道上,不跟着缩放。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nsh_core::TransformKind;
use nsh_core::element::{
    AnimatedNode, Owner, Spawned, layout_rtl, next_frame, request_animation_frame, set_timeout,
};
use nsh_core::keymap::Keystroke;
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;
use nsh_core::{
    AccessibilityCurrent, FadingEdge, KeyCapture, PointerEvents, ScrollbarSetting, TransformOrigin,
    WebElement,
};

use crate::primitives::{Group, Highlight, Tier, color_transition, fade, group, highlight, leave, travel};
use crate::theme::{
    POPUP_OFFSET, POPUP_SHADOW, Size, box_shadows, color, current_size, palette, radii,
    raise_surface, reduced_motion,
};
use crate::tokens::{self, FontWeight as Weight};
use crate::tooltip::{TooltipSide, tooltip};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 指针停在轨道上多久才展开。
const HOVER_OPEN: Duration = Duration::from_millis(100);
/// 指针离开多久才收起。
const HOVER_CLOSE: Duration = Duration::from_millis(150);
/// 点击跳转后多久没有滚动事件就认为滚动结束。
const SCROLL_IDLE: Duration = Duration::from_millis(150);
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
/// 面板内边距与行距。
const PAD: f32 = 4.0;
const GAP: f32 = 2.0;
/// 装面板的定宽盒:宽于面板上限,面板在里面按内容定宽。
const HOLDER: f32 = 400.0;
const PANEL_MIN: f32 = 128.0;
const PANEL_MAX: f32 = 280.0;

#[derive(Clone, Copy)]
struct Metrics {
    row: f32,
    pitch: f32,
    row_pad: f32,
    indent: f32,
}

impl Metrics {
    fn of(size: Size) -> Self {
        match size {
            Size::Default => Metrics {
                row: 28.0,
                pitch: 10.0,
                row_pad: 8.0,
                indent: 12.0,
            },
            Size::Compact => Metrics {
                row: 24.0,
                pitch: 8.0,
                row_pad: 6.0,
                indent: 10.0,
            },
        }
    }

    /// 闭合时列表的缩放比:行距收到短线间距。
    fn ratio(self) -> f32 {
        self.pitch / (self.row + GAP)
    }

    fn row_top(self, index: usize) -> f32 {
        PAD + index as f32 * (self.row + GAP)
    }

    fn row_center(self, index: usize) -> f32 {
        self.row_top(index) + self.row / 2.0
    }

    fn height(self, count: usize) -> f32 {
        self.row_top(count) - GAP + PAD
    }

    fn line(self, index: usize) -> f32 {
        index as f32 * self.pitch + self.pitch / 2.0
    }
}

/// 轨道在页面的哪一侧;列表向正文一侧展开。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TocSide {
    #[default]
    Left,
    Right,
}

/// 一个章节。`id` 与对应的 [`TableOfContentsAnchor`] 一致。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TocItem {
    pub id: String,
    pub label: String,
    /// 1、2 或 3;不传是 1。
    pub level: Option<u32>,
}

impl TocItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        TocItem {
            id: id.into(),
            label: label.into(),
            level: None,
        }
    }

    pub fn level(mut self, level: u32) -> Self {
        self.level = Some(level);
        self
    }

    fn depth(&self) -> usize {
        self.level.unwrap_or(1).clamp(1, 3) as usize - 1
    }
}

/// 受控的当前章节。TSX:不传跟随滚动,`null` 不标任何项。
#[derive(Debug, Clone, PartialEq, Default)]
pub enum TocActive {
    #[default]
    Follow,
    Set(Option<SharedString>),
}

impl From<Option<&str>> for TocActive {
    fn from(id: Option<&str>) -> Self {
        TocActive::Set(id.map(|id| id.to_string().into()))
    }
}

impl nsh_core::element::JsValue for TocActive {
    fn ts_type(_types: &mut nsh_core::element::TsTypes) -> String {
        "string | null".into()
    }

    fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        use nsh_core::element::JsKind;
        match value.kind() {
            JsKind::Undefined => Ok(TocActive::Follow),
            JsKind::Null => Ok(TocActive::Set(None)),
            _ => SharedString::from_js(value).map(|id| TocActive::Set(Some(id))),
        }
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        match self {
            TocActive::Set(id) => id.to_js(host),
            TocActive::Follow => Option::<SharedString>::None.to_js(host),
        }
    }
}

/// 正文的滚动容器。
#[derive(Clone, Copy, PartialEq)]
struct Scroller {
    node: ElementRef,
    offset: Signal<f32>,
    content: Signal<f32>,
    height: Signal<f32>,
    /// 每个滚动事件加一。
    moved: Signal<u32>,
}

#[derive(Clone, Copy, PartialEq)]
struct Anchored {
    serial: u64,
    node: ElementRef,
    scroller: Option<Scroller>,
    /// 键盘跳转时临时让标题可聚焦。
    focusing: Signal<bool>,
}

/// 全应用的锚点表,按登记顺序。
#[derive(Clone, Default)]
struct Anchors {
    next: u64,
    list: Vec<(SharedString, Anchored)>,
}

impl Anchors {
    fn find(&self, id: &str) -> Option<Anchored> {
        self.list
            .iter()
            .find(|(anchor, _)| &**anchor == id)
            .map(|(_, anchored)| *anchored)
    }
}

/// The props of [`TableOfContentsScroll`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsScrollProps {
    /// The article, with a TableOfContentsAnchor around each heading.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Whether the scroll view itself is a Tab stop.
    #[prop(default = true)]
    pub focusable: Prop<bool>,
}

/// The vertical scroll view a table of contents follows and jumps in.
#[component]
pub fn TableOfContentsScroll(props: TableOfContentsScrollProps) -> impl IntoElement {
    let scroller = Scroller {
        node: element_ref(),
        offset: signal(0.0),
        content: signal(0.0),
        height: signal(0.0),
        moved: signal(0),
    };
    provide_context(scroller);
    scroll()
        .element_ref(&scroller.node)
        .flex_1()
        .min_h(px(0.0))
        .focusable(props.focusable)
        .on_layout(move |frame: &Bounds<Points>| scroller.height.set(frame.size.height.0))
        .on_scroll(move |event: &ScrollEvent| {
            scroller.offset.set(event.offset.y.0);
            scroller.content.set(event.content_size.height.0);
            scroller.height.set(event.size.height.0);
            scroller.moved.update(|n| *n = n.wrapping_add(1));
        })
        .child(props.children)
}

/// The props of [`TableOfContentsAnchor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsAnchorProps {
    /// Matches an item id. Marks where a section starts.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// The heading.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Wraps a heading so the table of contents can follow and jump to it.
#[component]
pub fn TableOfContentsAnchor(props: TableOfContentsAnchorProps) -> impl IntoElement {
    let anchors = global::<Anchors>();
    let node = element_ref();
    let focusing = signal(false);
    let scroller = use_context::<Scroller>();
    let serial = untracked(|| anchors.get().next);
    anchors.update(|all| all.next += 1);
    let anchored = Anchored {
        serial,
        node,
        scroller,
        focusing,
    };
    effect(move || {
        let id = props.id.get();
        anchors.update(|all| {
            match all.list.iter_mut().find(|(_, a)| a.serial == serial) {
                Some(entry) => entry.0 = id,
                None => all.list.push((id, anchored)),
            }
        });
    });
    cleanup(move || {
        if anchors.try_get().is_some() {
            anchors.update(|all| all.list.retain(|(_, a)| a.serial != serial));
        }
    });
    view()
        .element_ref(&node)
        .flex_col()
        .focusable(focusing)
        .focus_visible(|style| style.outline(px(0.0)))
        .on_blur(move |_: &()| focusing.set(false))
        // 版面变了就让目录重新读一遍
        .on_layout(move |_: &Bounds<Points>| anchors.update(|_| {}))
        .child(props.children)
}

/// 展开面板在轨道坐标里的位置。
#[derive(Clone, Copy, PartialEq, Default)]
struct Place {
    /// 缩放节点的纵坐标:被指行的短线行线,加上把列表拉回可见区域的位移。
    top: f32,
    /// 被指行中心在面板里的纵坐标。
    origin: f32,
    /// 面板露出的高度。
    shown: f32,
    /// 拉回可见区域的位移。
    delta: f32,
    tall: bool,
}

/// 把面板摆好:`rail` 是被指行短线的纵坐标,`visible` 是可见区域在轨道坐标里的上下缘。
fn place(metrics: Metrics, count: usize, anchor: usize, rail: f32, visible: (f32, f32)) -> (Place, f32) {
    let (top_edge, bottom_edge) = (visible.0 + MARGIN, visible.1 - MARGIN);
    let height = metrics.height(count);
    let available = (bottom_edge - top_edge).max(metrics.row + 2.0 * PAD);
    let tall = height > available;
    let shown = height.min(available);
    let center = metrics.row_center(anchor);
    let scroll = if tall {
        (center - (rail - top_edge)).clamp(0.0, height - shown)
    } else {
        0.0
    };
    let top = rail - (center - scroll);
    let delta = top.min(bottom_edge - shown).max(top_edge) - top;
    let place = Place {
        top: rail + delta,
        origin: center - scroll,
        shown,
        delta,
        tall,
    };
    (place, scroll)
}

/// M3:头部靠弹簧,尾部指数追赶上一帧的头部。
#[derive(Clone, Copy)]
struct Mark {
    target: f32,
    tail: f32,
    previous: f32,
    running: bool,
}

struct Toc {
    owner: Owner,
    items: Prop<Vec<TocItem>>,
    anchors: Signal<Anchors>,
    scroller: Memo<Option<Scroller>>,
    internal: Signal<Option<SharedString>>,
    shown: Memo<Option<SharedString>>,
    current: Memo<Option<usize>>,
    controlled: Memo<bool>,

    nav: ElementRef,
    viewport: ElementRef,
    links: Stored<Vec<ElementRef>>,
    group: Group,
    hover: Highlight,
    focused: Signal<Option<usize>>,

    open: Signal<bool>,
    place: Signal<Place>,
    spread: AnimatedValue,
    scale: AnimatedValue,
    shift: AnimatedValue,
    epoch: Cell<u32>,
    /// 指针在轨道坐标里的纵坐标;`None`:指针不在上面。
    pointer: Cell<Option<f32>>,
    /// 点击收起后指针还停在轨道上:离开过一次才能再悬停打开。
    blocked: Cell<bool>,
    open_timer: RefCell<Option<Spawned<()>>>,
    close_timer: RefCell<Option<Spawned<()>>>,
    list_scroll: Cell<f32>,
    /// 轨道在根视图里的矩形(左、上、高),展开时量的。
    nav_page: Cell<(f32, f32, f32)>,

    head: AnimatedValue,
    mark: Cell<Mark>,
    /// 头、尾所在的行(可为小数)。
    tones: Signal<(f32, f32)>,

    /// 点击引起的滚动结束前不追踪。
    locked: Cell<bool>,
    lock_timer: RefCell<Option<Spawned<()>>>,
    reading: Cell<bool>,
    stale: Cell<bool>,
    emit: Box<dyn Fn(Option<SharedString>)>,
}

fn cancel(timer: &RefCell<Option<Spawned<()>>>) {
    if let Some(task) = timer.borrow_mut().take() {
        task.cancel();
    }
}

impl Toc {
    fn metrics(&self) -> Metrics {
        Metrics::of(current_size())
    }

    fn count(&self) -> usize {
        self.items.with_untracked(Vec::len)
    }

    fn after(self: &Rc<Self>, delay: Duration, f: impl FnOnce(Rc<Self>) + 'static) -> Spawned<()> {
        let toc = Rc::downgrade(self);
        self.owner.run(|| {
            set_timeout(delay, move || {
                if let Some(toc) = toc.upgrade() {
                    f(toc);
                }
            })
        })
    }

    fn rail_height(&self, metrics: Metrics) -> f32 {
        let total = self.items.with(Vec::len) as f32 * metrics.pitch;
        let visible = self
            .scroller
            .get()
            .map(|scroller| scroller.height.get())
            .filter(|&height| height > 0.0)
            .unwrap_or_else(|| window().height.0);
        total.min((visible - 48.0).max(4.0 * metrics.pitch))
    }

    /// R2:长轨道是一扇窗,滚动量让标记头部居中。
    fn rail_scroll(&self, metrics: Metrics, head: f32) -> f32 {
        let total = self.items.with(Vec::len) as f32 * metrics.pitch;
        let height = self.rail_height(metrics);
        if total <= height {
            return 0.0;
        }
        (metrics.line(0) + head.max(0.0) * metrics.pitch - height / 2.0)
            .clamp(0.0, total - height)
            .round()
    }

    fn pointed(&self, pointer: f32) -> usize {
        let metrics = untracked(|| self.metrics());
        let scroll = untracked(|| self.rail_scroll(metrics, self.tones.get().0));
        let row = ((pointer + scroll) / metrics.pitch).floor().max(0.0) as usize;
        row.min(self.count().saturating_sub(1))
    }

    /// 量出轨道与滚动容器,以 `anchor` 行摆好面板,动画值回到闭合几何。
    async fn lay_out(self: &Rc<Self>, anchor: usize) {
        let Some(nav) = self.nav.measure().await else {
            return;
        };
        let scroller = match untracked(|| self.scroller.get()) {
            Some(scroller) => scroller.node.measure().await,
            None => None,
        };
        let metrics = untracked(|| self.metrics());
        let count = self.count();
        if count == 0 {
            return;
        }
        let anchor = anchor.min(count - 1);
        let (nav_y, height) = (nav.page.y.0, untracked(|| window().height.0));
        let (mut top, mut bottom) = (0.0_f32, height);
        if let Some(scroller) = scroller {
            top = top.max(scroller.page.y.0);
            bottom = bottom.min(scroller.page.y.0 + scroller.frame.size.height.0);
        }
        let rail = metrics.line(anchor)
            - untracked(|| self.rail_scroll(metrics, self.tones.get().0));
        let (next, scroll) = place(metrics, count, anchor, rail, (top - nav_y, bottom - nav_y));
        self.nav_page.set((nav.page.x.0, nav_y, nav.frame.size.height.0));
        self.place.set(next);
        self.list_scroll.set(scroll);
        self.viewport.scroll_to(point(px(0.0), px(scroll)), false);
        let reduced = untracked(reduced_motion);
        self.scale.set(if reduced { 1.0 } else { metrics.ratio() });
        self.shift.set(if reduced { 0.0 } else { -next.delta });
    }

    fn open(self: &Rc<Self>, anchor: usize, lit: bool) {
        cancel(&self.open_timer);
        cancel(&self.close_timer);
        if lit {
            self.hover.set(Some(anchor));
        }
        if self.open.get_untracked() {
            return;
        }
        self.open.set(true);
        let epoch = self.epoch.get().wrapping_add(1);
        self.epoch.set(epoch);
        let toc = self.clone();
        self.owner.run(|| {
            spawn(async move {
                // 完全收起时才重新摆放;收回途中重新打开从当前帧继续。
                if toc.spread.value().await <= 0.001 {
                    toc.lay_out(anchor).await;
                }
                if toc.epoch.get() != epoch {
                    return;
                }
                drop(fade(&toc.spread, 1.0, Tier::Moderate));
                untracked(|| {
                    travel(&toc.scale, 1.0, Tier::Moderate);
                    travel(&toc.shift, 0.0, Tier::Moderate);
                });
            });
        });
    }

    fn close(&self) {
        cancel(&self.open_timer);
        cancel(&self.close_timer);
        if !self.open.get_untracked() {
            return;
        }
        self.open.set(false);
        self.epoch.set(self.epoch.get().wrapping_add(1));
        self.hover.set(None);
        drop(fade(&self.spread, 0.0, Tier::Moderate));
        // 减少动态效果时原地淡出,不缩放。
        if !untracked(reduced_motion) {
            let ratio = untracked(|| self.metrics()).ratio();
            drop(leave(&self.scale, ratio, Tier::Moderate));
            drop(leave(&self.shift, -self.place.get_untracked().delta, Tier::Moderate));
        }
    }

    fn keyboard_focus(&self) -> bool {
        self.focused.get_untracked().is_some()
            && untracked(input_modality) == Some(InputModality::Keyboard)
    }

    fn pointer_entered(self: &Rc<Self>, y: f32) {
        let entered = self.pointer.replace(Some(y)).is_none();
        cancel(&self.close_timer);
        if !entered || self.blocked.get() || self.open.get_untracked() {
            return;
        }
        cancel(&self.open_timer);
        let task = self.after(HOVER_OPEN, |toc| {
            if let Some(y) = toc.pointer.get() {
                toc.open(toc.pointed(y), true);
            }
        });
        *self.open_timer.borrow_mut() = Some(task);
    }

    fn pointer_left(self: &Rc<Self>) {
        self.pointer.set(None);
        self.blocked.set(false);
        cancel(&self.open_timer);
        cancel(&self.close_timer);
        if !self.open.get_untracked() {
            return;
        }
        let task = self.after(HOVER_CLOSE, |toc| {
            if !toc.keyboard_focus() {
                toc.close();
            }
        });
        *self.close_timer.borrow_mut() = Some(task);
    }

    fn select(&self, id: SharedString) {
        let changed = self.shown.get_untracked().as_ref() != Some(&id);
        if !self.controlled.get_untracked() {
            self.internal.set(Some(id.clone()));
        }
        if changed {
            (self.emit)(Some(id));
        }
    }

    /// M1:顶边进入落点的最后一个标题;滚到底时一定是最后一项。
    async fn read(self: &Rc<Self>) {
        let Some(scroller) = untracked(|| self.scroller.get()) else {
            return;
        };
        let Some(origin) = scroller.node.measure().await else {
            return;
        };
        let ids: Vec<(usize, ElementRef)> = self.items.with_untracked(|items| {
            let anchors = self.anchors.get_untracked();
            items
                .iter()
                .enumerate()
                .filter_map(|(i, item)| anchors.find(&item.id).map(|a| (i, a.node)))
                .collect()
        });
        let mut index = 0;
        let mut measured = false;
        for (i, node) in ids {
            if let Some(at) = node.measure().await {
                measured = true;
                if at.page.y.0 - origin.page.y.0 <= LANDING + 0.5 {
                    index = i;
                }
            }
        }
        if !measured || self.locked.get() {
            return;
        }
        let (content, height) = (scroller.content.get_untracked(), scroller.height.get_untracked());
        let count = self.count();
        if count > 0 && content > height && content - height - scroller.offset.get_untracked() <= 1.0 {
            index = count - 1;
        }
        let id = self
            .items
            .with_untracked(|items| items.get(index).map(|item| item.id.clone()));
        if let Some(id) = id {
            self.select(id.into());
        }
    }

    /// 排一次读取;正在读时记下要再读一遍。
    fn request_read(self: &Rc<Self>) {
        if self.reading.replace(true) {
            self.stale.set(true);
            return;
        }
        let toc = self.clone();
        self.owner.run(|| {
            spawn(async move {
                loop {
                    toc.stale.set(false);
                    toc.read().await;
                    if !toc.stale.get() {
                        break;
                    }
                }
                toc.reading.set(false);
            });
        });
    }

    fn arm_unlock(self: &Rc<Self>) {
        cancel(&self.lock_timer);
        let task = self.after(SCROLL_IDLE, |toc| toc.locked.set(false));
        *self.lock_timer.borrow_mut() = Some(task);
    }

    /// J:立即选中,把标题滚到落点;键盘触发时焦点交给标题。
    fn jump(self: &Rc<Self>, id: SharedString, event: &PressEvent) {
        if event.modifiers != Default::default() {
            return;
        }
        let keyboard = event.clicks == 0;
        if !keyboard {
            let (x, y, height) = self.nav_page.get();
            let at = event.page_position;
            let near = at.x.0 >= x - HIT
                && at.x.0 <= x + RAIL_WIDTH + HIT
                && at.y.0 >= y - HIT
                && at.y.0 <= y + height + HIT;
            self.blocked.set(near);
        }
        self.select(id.clone());
        let anchored = self.anchors.get_untracked().find(&id);
        self.close();
        let Some(anchored) = anchored else {
            return;
        };
        if keyboard {
            anchored.focusing.set(true);
            request_animation_frame(move |_| anchored.node.focus());
        }
        let Some(scroller) = anchored.scroller else {
            return;
        };
        self.locked.set(true);
        self.arm_unlock();
        self.owner.run(|| {
            spawn(async move {
                let (Some(origin), Some(at)) = (
                    scroller.node.measure().await,
                    anchored.node.measure().await,
                ) else {
                    return;
                };
                let mut to =
                    scroller.offset.get_untracked() + at.page.y.0 - origin.page.y.0 - LANDING;
                let (content, height) =
                    (scroller.content.get_untracked(), origin.frame.size.height.0);
                if content > 0.0 {
                    to = to.min(content - height);
                }
                scroller
                    .node
                    .scroll_to(point(px(0.0), px(to.max(0.0))), !untracked(reduced_motion));
            });
        });
    }

    /// 标记换目标:从无到有、从有到无直接到位。
    fn aim(self: &Rc<Self>, target: f32) {
        let mut mark = self.mark.get();
        if mark.target == target {
            return;
        }
        let snap = mark.target == NO_MARK || target == NO_MARK;
        mark.target = target;
        if snap {
            self.head.set(target);
            mark.tail = target;
            mark.previous = target;
            self.mark.set(mark);
            self.tones.set((target, target));
            return;
        }
        untracked(|| travel(&self.head, target, Tier::Fast));
        let start = !mark.running;
        mark.running = true;
        self.mark.set(mark);
        if start {
            self.chase();
        }
    }

    /// 逐帧读头部位置、让尾部追上,直到两者都停在目标上。
    fn chase(self: &Rc<Self>) {
        let toc = self.clone();
        self.owner.run(|| {
            spawn(async move {
                let tau = tokens::Spring::MODERATE.duration.as_secs_f32() / 4.0;
                let mut last = None;
                loop {
                    // 读值要和下一帧一起等:web 上弹簧停下后只剩读值的回答时
                    // 没有东西再唤醒引擎,尾部会停在半路。
                    let read = toc.head.value();
                    let now = next_frame().await;
                    let head = read.await;
                    let step = last
                        .map_or(0.0, |at| now.saturating_duration_since(at).as_secs_f32())
                        .min(0.032);
                    last = Some(now);
                    let mut mark = toc.mark.get();
                    if mark.target == NO_MARK || untracked(reduced_motion) {
                        mark.tail = head;
                    } else {
                        mark.tail += (mark.previous - mark.tail) * (1.0 - (-step / tau).exp());
                    }
                    mark.previous = head;
                    let done = (head - mark.target).abs() < 1e-3 && (head - mark.tail).abs() < 0.01;
                    if done {
                        mark.tail = head;
                        mark.running = false;
                    }
                    toc.mark.set(mark);
                    toc.tones.set((head, mark.tail));
                    if done {
                        break;
                    }
                }
            });
        });
    }

    /// K2:方向键在链接间移动,到端点停住。
    fn key(self: &Rc<Self>, index: usize, event: &KeyEvent) {
        if event.modifiers != Default::default() {
            return;
        }
        let count = self.count();
        let next = match &*event.key {
            "Escape" => return self.close(),
            "ArrowDown" => (index + 1).min(count.saturating_sub(1)),
            "ArrowUp" => index.saturating_sub(1),
            "Home" => 0,
            "End" => count.saturating_sub(1),
            _ => return,
        };
        let Some(node) = self.links.with(|links| links.get(next).copied()) else {
            return;
        };
        node.focus();
        if !self.open.get_untracked() {
            self.open(next, false);
        }
    }

    /// 长列表只滚自己,让焦点行可见。
    fn reveal_row(&self, index: usize) {
        let place = self.place.get_untracked();
        if !place.tall {
            return;
        }
        let metrics = untracked(|| self.metrics());
        let top = metrics.row_top(index);
        let scroll = self
            .list_scroll
            .get()
            .min(top)
            .max(top + metrics.row - place.shown);
        self.viewport.scroll_to(point(px(0.0), px(scroll)), false);
    }

    fn link(self: &Rc<Self>, index: usize, item: &TocItem, side: TocSide) -> AnyElement {
        let id: SharedString = item.id.clone().into();
        let label: SharedString = item.label.clone().into();
        let depth = item.depth();
        let node = self.group.item(index, || false, || false);
        let target = node.node();
        self.links.with(|links| links.push(target));

        let current = {
            let current = self.current;
            computed(move || current.get() == Some(index))
        };
        let toc = self.clone();
        let lit = computed(move || {
            current.get()
                || toc.hover.active() == Some(index)
                || (toc.focused.get() == Some(index)
                    && input_modality() == Some(InputModality::Keyboard))
        });

        // K3:探针量全名宽度,画出的标签量可用宽度。
        let boxed = signal(0.0_f32);
        let natural = signal(0.0_f32);
        let cut = computed(move || natural.get() > boxed.get() + 0.5);

        let weighted = |text: Text| {
            typed(text, TextRole::Body, Weight::NORMAL).style_when(
                move || current.get(),
                |s| {
                    s.font_weight(FontWeight(Weight::SEMIBOLD.wght as u16))
                        .font_variation_settings(SharedString::from(format!(
                            "\"opsz\" {}",
                            Weight::SEMIBOLD.opsz
                        )))
                },
            )
        };
        // 缩进在文字方向的起始侧:`at(false)` 是左边,`at(true)` 是右边。
        let toc = self.clone();
        let indent = move |right: bool| {
            let toc = toc.clone();
            move || -> Length {
                let indent = depth as f32 * toc.metrics().indent;
                px(if layout_rtl() == right { indent } else { 0.0 }).into()
            }
        };
        let name = label.clone();
        let content = view()
            .relative()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .pl(indent(false))
            .pr(indent(true))
            // 看不见的 semibold 副本预留宽度
            .child(
                typed(text(name.clone()), TextRole::Body, Weight::SEMIBOLD)
                    .truncate()
                    .invisible()
                    .accessibility_elements_hidden(true),
            )
            .child(
                weighted(text(name.clone()))
                    .absolute()
                    .top(px(0.0))
                    .left(indent(false))
                    .right(indent(true))
                    .truncate()
                    .on_layout(move |frame: &Bounds<Points>| boxed.set(frame.size.width.0)),
            )
            .child(
                weighted(text(name))
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .whitespace_nowrap()
                    .invisible()
                    .accessibility_elements_hidden(true)
                    .on_layout(move |frame: &Bounds<Points>| natural.set(frame.size.width.0)),
            );

        let (metrics, row_pad) = (self.clone(), self.clone());
        let (press, keys, focus, blur) = (self.clone(), self.clone(), self.clone(), self.clone());
        let capture = self.open;
        let jump = id.clone();
        let link = color_transition(view())
            .flex_row()
            .items_center()
            .h(move || -> Length { px(metrics.metrics().row).into() })
            .px(move || -> Length { px(row_pad.metrics().row_pad).into() })
            .rounded(move || -> Length { px(radii().item.min(8.0)).into() })
            .text_color(move || -> AdaptiveColor {
                if lit.get() {
                    color(|p| p.foreground)()
                } else {
                    color(|p| p.muted_foreground)()
                }
            })
            .role(AccessibilityRole::Link)
            .optional_label(Some(label.clone()))
            .accessibility_state(move || AccessibilityState {
                current: current.get().then_some(AccessibilityCurrent::Location),
                ..AccessibilityState::default()
            })
            .focusable(true)
            .cursor_pointer()
            // 焦点由高亮指示,不画环
            .focus_visible(|style| style.outline(px(0.0)))
            .capture_keys(move || {
                let mut keys = vec!["up", "down", "home", "end"];
                if capture.get() {
                    keys.push("escape");
                }
                KeyCapture::keys(
                    keys.into_iter()
                        .filter_map(|key| Keystroke::parse_with(key, false).ok()),
                )
            })
            .on_press(move |event: &PressEvent| press.jump(jump.clone(), event))
            .on_key_down(move |event: &KeyEvent| keys.key(index, event))
            .on_focus(move |_: &()| {
                focus.focused.set(Some(index));
                if untracked(input_modality) == Some(InputModality::Keyboard) {
                    focus.open(index, false);
                    focus.hover.set(Some(index));
                    focus.reveal_row(index);
                }
            })
            .on_blur(move |_: &()| {
                let toc = blur.clone();
                // 同组里换焦点时先失焦后聚焦,晚一帧再判断
                blur.owner.run(|| {
                    request_animation_frame(move |_| {
                        if toc.focused.get_untracked() == Some(index) {
                            toc.focused.set(None);
                            if toc.pointer.get().is_none() {
                                toc.close();
                            }
                        }
                    });
                });
            })
            .test_id(&format!("zx-toc-link-{id}"))
            .child(content);

        let open = self.open;
        tooltip()
            .content(label)
            .side(match side {
                TocSide::Left => TooltipSide::Right,
                TocSide::Right => TooltipSide::Left,
            })
            .hoverable(false)
            .open(move || (!(open.get() && cut.get())).then_some(false))
            .child(node.attach(link))
            .flex_col()
            .into_element()
    }

    fn bar(self: &Rc<Self>, index: usize, item: &TocItem, side: TocSide) -> AnyElement {
        let depth = item.depth();
        let toc = self.clone();
        let y = computed(move || {
            let metrics = toc.metrics();
            metrics.line(index) - toc.rail_scroll(metrics, toc.tones.get().0)
        });
        // K1:闭合时聚焦项的短线变 focus-ring 色。
        let toc = self.clone();
        let ringed = computed(move || {
            !toc.open.get()
                && toc.focused.get() == Some(index)
                && input_modality() == Some(InputModality::Keyboard)
        });
        let toc = self.clone();
        let alpha = move || {
            if ringed.get() {
                return 1.0;
            }
            let metrics = toc.metrics();
            let (head, tail) = toc.tones.get();
            let at = index as f32;
            let distance = (head.min(tail) - at).max(at - head.max(tail)).max(0.0);
            let tone = 0.25 + 0.75 * (1.0 - distance).max(0.0);
            let total = toc.items.with(Vec::len) as f32 * metrics.pitch;
            let height = toc.rail_height(metrics);
            let y = y.get();
            if y < 0.0 || y > height {
                return 0.0;
            }
            let scroll = toc.rail_scroll(metrics, head);
            let mut line = 1.0_f32;
            if scroll > 0.0 {
                line *= (y / RAIL_FADE).min(1.0);
            }
            if scroll < total - height {
                line *= ((height - y) / RAIL_FADE).min(1.0);
            }
            tone * line.max(0.0)
        };
        let bar = view()
            .absolute()
            .top(move || -> Length { px(y.get() - 1.0).into() })
            .h(px(2.0))
            .w(px([RAIL_WIDTH, 12.0, 6.0][depth]))
            .rounded(px(1.0))
            .bg(move || -> AdaptiveColor {
                if ringed.get() {
                    color(|p| p.focus_ring)()
                } else {
                    color(|p| p.foreground)()
                }
            })
            .opacity(alpha)
            .test_id(&format!("zx-toc-bar-{}", item.id));
        match side {
            TocSide::Left => bar.left(px(0.0)),
            TocSide::Right => bar.right(px(0.0)),
        }
        .into_element()
    }

    /// 整个 `<nav>`;条目或方位变了才重建。
    fn nav(
        self: &Rc<Self>,
        items: &[TocItem],
        side: TocSide,
        label: Prop<SharedString>,
        level: Memo<u8>,
        content: &AnimatedNode,
        lines: &AnimatedNode,
    ) -> View {
        self.links.with(Vec::clear);
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, item)| self.link(i, item, side))
            .collect();
        let bars: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, item)| self.bar(i, item, side))
            .collect();

        // 高亮给容器挂了按下监听;容器本身不是 Tab 停靠点
        let list = self
            .hover
            .attach(view().relative().flex_col().p(px(PAD)).focusable(false), |_| {})
            .child(
                self.hover
                    .follower_view()
                    .bg(color(|p| p.hover))
                    .rounded(move || -> Length { px(radii().item.min(8.0)).into() }),
            )
            .child(
                view()
                    .web_element(WebElement::Ul)
                    .flex_col()
                    .gap(px(GAP))
                    .children(rows),
            );

        let (place, open) = (self.place, self.open);
        let hover = self.hover.clone();
        let scrolled = self.clone();
        let viewport = scroll()
            .element_ref(&self.viewport)
            .flex_shrink_1()
            .min_h(px(0.0))
            .max_h(move || -> Length {
                let place = place.get();
                if place.tall {
                    px(place.shown).into()
                } else {
                    Length::Auto
                }
            })
            .scrollbar(ScrollbarSetting::Hidden)
            .fading_edge_length(move || {
                let fade = if place.get().tall { LIST_FADE } else { 0.0 };
                FadingEdge::both(px(fade))
            })
            .on_scroll(move |event: &ScrollEvent| {
                scrolled.list_scroll.set(event.offset.y.0);
                hover.scrolled(event);
            })
            .focusable(false)
            .child(list);

        // S5:圆角封顶 rounded。
        let rounded = move || -> Length { px(radii().container.min(12.0)).into() };
        let panel = view()
            .relative()
            .flex_col()
            .flex_shrink(1.0)
            .min_w(px(PANEL_MIN))
            .max_w(move || -> Length { px((window().width.0 - 32.0).min(PANEL_MAX)).into() })
            .bind_opacity(content)
            .test_id("zx-toc-panel")
            .child(
                view()
                    .absolute()
                    .inset(px(0.0))
                    .rounded(rounded)
                    .bg(move || -> AdaptiveColor { rgba(palette().surface(level.get())).into() })
                    // `shadow` 不能绑定闭包,换主题时重建阴影层
                    .child(dynamic(move || {
                        view()
                            .absolute()
                            .inset(px(0.0))
                            .pointer_events(PointerEvents::None)
                            .rounded(rounded)
                            .shadow(box_shadows(palette().shadow(POPUP_SHADOW)))
                    })),
            )
            .child(viewport);

        let toc = self.clone();
        let edge = move || PAD + toc.metrics().row_pad;
        let holder = view()
            .absolute()
            .top(move || -> Length { px(-place.get().origin).into() })
            .w(px(HOLDER))
            .flex_row()
            .items_start()
            .pointer_events(PointerEvents::BoxNone)
            .child(panel);
        let holder = match side {
            TocSide::Left => holder.left(move || -> Length { px(-edge()).into() }),
            TocSide::Right => holder
                .justify_end()
                .right(move || -> Length { px(-edge()).into() }),
        };
        let pivot = view()
            .absolute()
            .left(px(match side {
                TocSide::Left => 0.0,
                TocSide::Right => RAIL_WIDTH,
            }))
            .top(move || -> Length { px(place.get().top).into() })
            .w(px(0.0))
            .h(px(0.0))
            .transform_origin(TransformOrigin {
                x: px(0.0).into(),
                y: px(0.0).into(),
                z: Points::ZERO,
            })
            .pointer_events(move || {
                if open.get() {
                    PointerEvents::BoxNone
                } else {
                    PointerEvents::None
                }
            })
            .bind_transform(TransformKind::TranslateY, &self.shift)
            .bind_transform(TransformKind::Scale, &self.scale)
            .test_id("zx-toc-pivot")
            .child(holder);

        let (toc, press) = (self.clone(), self.clone());
        let height = computed(move || toc.rail_height(toc.metrics()));
        let rail = view()
            .absolute()
            .top(px(-HIT))
            .left(px(-HIT))
            .w(px(RAIL_WIDTH + 2.0 * HIT))
            .h(move || -> Length { px(height.get() + 2.0 * HIT).into() })
            .cursor_pointer()
            .focusable(false)
            .on_press_down(move |event: &PressEvent| {
                if press.open.get_untracked() {
                    return;
                }
                press.blocked.set(false);
                // 触屏没有悬停:不按指针行点亮
                let lit = press.pointer.get().is_some();
                press.open(press.pointed(event.position.y.0 - HIT), lit);
            })
            .test_id("zx-toc-rail");

        let (entered, moved, left) = (self.clone(), self.clone(), self.clone());
        let outside = self.clone();
        view()
            .element_ref(&self.nav)
            .web_element(WebElement::Nav)
            .optional_label(move || Some(label.get()))
            .relative()
            .flex_col()
            .flex_shrink_0()
            .w(px(RAIL_WIDTH))
            .h(move || -> Length { px(height.get()).into() })
            .z_index(move || if open.get() { 2 } else { 1 })
            .on_mouse_enter(move |event: &MouseEvent| entered.pointer_entered(event.position.y.0))
            .on_mouse_move(move |event: &MouseEvent| moved.pointer_entered(event.position.y.0))
            .on_mouse_leave(move |_: &MouseEvent| left.pointer_left())
            .test_id("zx-toc")
            .child(rail)
            .child(
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .bind_opacity(lines)
                    .children(bars),
            )
            .child(pivot)
            // 在别处按下立即收起
            .child(when(
                move || open.get(),
                move || {
                    let toc = outside.clone();
                    overlay()
                        .anchor(&toc.nav.clone())
                        .on_press_outside(move |_: &Point<Points>| toc.close())
                        .child(view().test_id("zx-toc-open").w(px(1.0)).h(px(1.0)).pointer_events(PointerEvents::None))
                },
            ))
    }
}

/// The props of [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsProps {
    /// Sections in page order: the anchor id, its text, and its depth (1 to 3).
    #[prop(default)]
    pub items: Prop<Vec<TocItem>>,
    /// Which margin the rail sits in. The list opens toward the text.
    #[prop(default)]
    pub side: Prop<TocSide>,
    /// Current section when you track it yourself. Omit to follow the scroll; null marks none.
    #[prop(default)]
    pub active_id: Prop<TocActive>,
    /// Accessible name of the navigation landmark.
    #[prop(default = SharedString::from("Table of contents"))]
    pub label: Prop<SharedString>,
}

/// The events of a [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableOfContentsEvent {
    /// The current section changed through scrolling or a click.
    #[args(value)]
    ActiveChange(Option<SharedString>),
}

/// A rail of short bars, one per section, that opens into a list of links and marks the section
/// being read.
#[component]
pub fn TableOfContents(
    props: TableOfContentsProps,
    cx: Scope<TableOfContentsEvent>,
) -> impl IntoElement {
    let level = raise_surface(|| POPUP_OFFSET);
    let anchors = global::<Anchors>();
    let items = props.items;
    let scroller = computed(move || {
        items.with(|items| {
            anchors.with(|anchors| {
                items
                    .iter()
                    .find_map(|item| anchors.find(&item.id))
                    .and_then(|anchored| anchored.scroller)
            })
        })
    });
    let internal = signal(None::<SharedString>);
    let controlled = computed(move || props.active_id.get() != TocActive::Follow);
    let shown = computed(move || match props.active_id.get() {
        TocActive::Set(id) => id,
        TocActive::Follow => internal.get().or_else(|| {
            items.with(|items| items.first().map(|item| item.id.clone().into()))
        }),
    });
    let current = computed(move || {
        let shown = shown.get()?;
        items.with(|items| items.iter().position(|item| item.id == *shown))
    });

    let group = group();
    let metrics = untracked(|| Metrics::of(current_size()));
    let toc = Rc::new(Toc {
        owner: Owner::current(),
        items,
        anchors,
        scroller,
        internal,
        shown,
        current,
        controlled,
        nav: element_ref(),
        viewport: element_ref(),
        links: stored(Vec::new()),
        hover: highlight(group.clone()),
        group,
        focused: signal(None),
        open: signal(false),
        place: signal(Place {
            top: metrics.line(0),
            origin: metrics.row_center(0),
            ..Place::default()
        }),
        spread: animated_value(0.0),
        scale: animated_value(metrics.ratio()),
        shift: animated_value(0.0),
        epoch: Cell::new(0),
        pointer: Cell::new(None),
        blocked: Cell::new(false),
        open_timer: RefCell::new(None),
        close_timer: RefCell::new(None),
        list_scroll: Cell::new(0.0),
        nav_page: Cell::new((0.0, 0.0, 0.0)),
        head: animated_value(NO_MARK),
        mark: Cell::new(Mark {
            target: NO_MARK,
            tail: NO_MARK,
            previous: NO_MARK,
            running: false,
        }),
        tones: signal((NO_MARK, NO_MARK)),
        locked: Cell::new(false),
        lock_timer: RefCell::new(None),
        reading: Cell::new(false),
        stale: Cell::new(false),
        emit: Box::new(move |id| cx.emit(TableOfContentsEvent::ActiveChange(id))),
    });

    let marked = toc.clone();
    effect(move || {
        let target = current.get().map_or(NO_MARK, |index| index as f32);
        untracked(|| marked.aim(target));
    });
    // 版面、条目或容器变了重新读;滚动事件在点击跳转期间只用来推迟解锁。
    let tracked = toc.clone();
    effect(move || {
        anchors.with(|_| {});
        items.with(|_| {});
        if let Some(scroller) = scroller.get() {
            scroller.height.get();
        }
        untracked(|| tracked.request_read());
    });
    let tracked = toc.clone();
    effect(move || {
        let Some(scroller) = scroller.get() else {
            return;
        };
        if scroller.moved.get() == 0 {
            return;
        }
        untracked(|| {
            if tracked.locked.get() {
                tracked.arm_unlock();
            } else {
                tracked.request_read();
            }
        });
    });

    // O5:列表在展开量 0.3 时已完全可见;短线在 0.12 前淡完。减少动态效果时原地淡入淡出。
    let (list_at, lines_at) = if untracked(reduced_motion) {
        (1.0, 1.0)
    } else {
        (0.3, 0.12)
    };
    let content = toc.spread.interpolate(&[0.0, list_at], &[0.0, 1.0]);
    let lines = toc.spread.interpolate(&[0.0, lines_at], &[1.0, 0.0]);
    let side = props.side;
    let label = props.label;
    dynamic(move || {
        let (items, side) = (items.get(), side.get());
        if items.is_empty() {
            return view().into_element();
        }
        untracked(|| toc.nav(&items, side, label, level, &content, &lines)).into_element()
    })
}
