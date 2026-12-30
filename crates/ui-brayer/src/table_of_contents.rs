//! Table of Contents,行为见 `components/table-of-contents/craft.md`。
//!
//! 章节起点用 [`TableOfContentsAnchor`](或任何带同名 `id` 的元素)标出,组件从外层滚动容器读它们的
//! 位置来追踪当前章节、点击后滚过去。
//!
//! ```ignore
//! TableOfContentsAnchor::new("intro").mount(doc, article);
//! TableOfContents::new([TocItem::new("intro", "Introduction")]).mount(doc, margin);
//! ```

use std::{cell::RefCell, rc::Rc};

use brayer::{
	base::{Link, LinkOpen},
	sheet,
	ui::{
		Document, ElementState, EventKind, Key, NodeId, PointerButton, PointerType, ScrollBehavior,
		Sheet, Tag, TimerId, css::Property,
	},
};

use crate::{
	measure,
	primitives::{Highlight, Tier, resize, scalar::Scalar},
	theme::{self, Size},
	tooltip::{self, Tooltip, TooltipSide},
};

const SHEET: Sheet = sheet!("table_of_contents.css");

/// 指针停在轨道上多久才展开(ms)。
const HOVER_OPEN: f64 = 100.0;
/// 指针离开多久才收起(ms)。
const HOVER_CLOSE: f64 = 150.0;
/// 可命中区四周的外扩。
const HIT: f32 = 8.0;
/// 展开的列表离可见区域边缘的最小距离。
const MARGIN: f32 = 8.0;
/// 标题顶边到达「容器顶 + 落点」即算进入。
const LANDING: f32 = 24.0;
/// 长轨道两端短线的淡出长度。
const RAIL_FADE: f32 = 32.0;
/// 没有当前项时标记停在轨道外。
const NO_MARK: f64 = -10.0;
/// 点击引起的滚动最多锁住追踪这么久(ms)。
const SCROLL_FALLBACK: f64 = 1000.0;
/// 列表内边距与行间距,与样式表一致。
const PAD: f32 = 4.0;
const GAP: f32 = 2.0;

/// 轨道在页面的哪一侧;列表向正文一侧展开。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TocSide {
	#[default]
	Left,
	Right,
}

impl TocSide {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Left => "left",
			Self::Right => "right",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"left" => Some(Self::Left),
			"right" => Some(Self::Right),
			_ => None,
		}
	}
}

/// 一个章节。`id` 与对应的 [`TableOfContentsAnchor`] 一致。
#[derive(Clone, Debug)]
pub struct TocItem {
	id:    String,
	label: String,
	level: u8,
}

impl TocItem {
	pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
		Self { id: id.into(), label: label.into(), level: 1 }
	}

	/// 层级 1–3,默认 1。
	pub fn level(mut self, level: u8) -> Self {
		self.level = level.clamp(1, 3);
		self
	}
}

/// 章节起点。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct TableOfContentsAnchor {
	id: String,
}

impl TableOfContentsAnchor {
	pub fn new(id: impl Into<String>) -> Self {
		Self { id: id.into() }
	}

	/// 装到 `parent` 下,返回元素;标题装在它里面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = doc.create(Tag::Div);
		doc.set_attr(node, "id", self.id);
		doc.append(parent, node);
		node
	}
}

type ActiveChange = Rc<dyn Fn(&mut Document, Option<&str>)>;

/// 页边距里的章节轨道。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct TableOfContents {
	items:     Vec<TocItem>,
	side:      TocSide,
	active:    Option<Option<String>>,
	on_change: Option<ActiveChange>,
	label:     String,
}

impl TableOfContents {
	pub fn new(items: impl IntoIterator<Item = TocItem>) -> Self {
		Self {
			items:     items.into_iter().collect(),
			side:      TocSide::Left,
			active:    None,
			on_change: None,
			label:     "Table of contents".to_owned(),
		}
	}

	pub fn side(mut self, side: TocSide) -> Self {
		self.side = side;
		self
	}

	/// 自行追踪当前章节;之后用 [`set_active_id`] 改。`None` 不标任何项。
	pub fn active_id(mut self, id: Option<&str>) -> Self {
		self.active = Some(id.map(str::to_owned));
		self
	}

	/// 滚动或点击使当前章节变化时调用。
	pub fn on_active_change(mut self, handler: impl Fn(&mut Document, Option<&str>) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 导航地标的可访问名称,默认 `Table of contents`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = label.into();
		self
	}

	/// 装到 `parent` 下,返回 `<nav>`;没有条目时什么都不渲染。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> Option<NodeId> {
		if self.items.is_empty() {
			return None;
		}
		theme::use_sheet(doc, &SHEET);
		hook(doc);

		let nav = doc.create(Tag::Nav);
		doc.add_class(nav, "zx-toc");
		doc.set_attr(nav, "aria-label", self.label);
		doc.set_attr(nav, "data-side", self.side.as_str());
		doc.set_attr(nav, "data-state", "closed");
		doc.append(parent, nav);

		let hit = part(doc, nav, Tag::Div, "zx-toc-hit");
		doc.set_attr(hit, "aria-hidden", "true");
		let rail = part(doc, nav, Tag::Div, "zx-toc-rail");
		doc.set_attr(rail, "aria-hidden", "true");
		let panel = part(doc, nav, Tag::Div, "zx-toc-panel");
		let surface = part(doc, panel, Tag::Div, "zx-toc-surface");
		doc.set_attr(surface, "aria-hidden", "true");
		theme::popup_surface(doc, surface, parent);
		let viewport = part(doc, panel, Tag::Div, "zx-toc-viewport");
		let list = part(doc, viewport, Tag::Div, "zx-toc-list");
		let ul = part(doc, list, Tag::Ul, "zx-toc-ul");
		let highlight = Highlight::attach(doc, list).include_selected();

		let mut links = Vec::with_capacity(self.items.len());
		let mut labels = Vec::with_capacity(self.items.len());
		let mut bars = Vec::with_capacity(self.items.len());
		for item in &self.items {
			let li = doc.create(Tag::Li);
			doc.append(ul, li);
			let link = doc.mount_component::<Link>(li, Link::default().href(format!("#{}", item.id)));
			doc.add_class(link, "zx-toc-link");
			doc.set_attr(link, "data-level", u32::from(item.level).to_string());
			let label = part(doc, link, Tag::Span, "zx-toc-label");
			// 按 semibold 占宽的不可见副本,换当前项时宽度不变。
			let ghost = doc.create(Tag::Span);
			doc.set_attr(ghost, "aria-hidden", "true");
			doc.set_text(ghost, &item.label);
			doc.append(label, ghost);
			let text = doc.create(Tag::Span);
			doc.set_text(text, &item.label);
			doc.append(label, text);
			highlight.add(doc, link);

			let bar = part(doc, rail, Tag::Span, "zx-toc-bar");
			doc.set_attr(bar, "data-level", u32::from(item.level).to_string());
			links.push(link);
			labels.push(text);
			bars.push(bar);
		}

		let internal = Some(self.items[0].id.clone());
		let toc = Toc(Rc::new(Inner {
			nav,
			panel,
			viewport,
			list,
			rail,
			links,
			labels,
			bars,
			items: self.items,
			side: self.side,
			highlight,
			on_change: self.on_change,
			state: RefCell::new(State {
				internal,
				controlled: self.active,
				reported: None,
				expanded: false,
				rail_height: 0.0,
				top: 0.0,
				delta: 0.0,
				origin: 0.0,
				anchor: 0,
				comp: 0.0,
				head: Scalar::new(NO_MARK, Tier::Fast),
				tail: NO_MARK,
				previous: NO_MARK,
				last_time: 0.0,
				ticking: false,
				open_timer: None,
				close_timer: None,
				settle_timer: None,
				lock_timer: None,
				locked: false,
				blocked: false,
				inside: false,
				pointer_y: 0.0,
				modified: false,
				reading: false,
			}),
		}));
		for (index, &link) in toc.0.links.iter().enumerate() {
			toc.listen_link(doc, index, link);
		}
		toc.listen(doc);
		doc.set_state(nav, toc.clone());
		doc.ext::<Registry>().navs.push(nav);

		let first = toc.clone();
		doc.after_layout(nav, move |doc| {
			first.layout(doc);
			first.mark(doc);
			first.rest(doc);
			first.read(doc);
			// 正文可能在目录之后才装好:之后它的尺寸变化都重新量。
			if let Some(scroller) = first.scroller(doc) {
				let this = first.clone();
				resize::watch(doc, scroller, move |doc| this.rescan(doc));
			}
		});
		Some(nav)
	}
}

/// 改受控的当前章节;`None` 不标任何项。
pub fn set_active_id(doc: &mut Document, toc: NodeId, id: Option<&str>) {
	let Some(toc) = doc.state::<Toc>(toc).cloned() else {
		return;
	};
	toc.0.state.borrow_mut().controlled = Some(id.map(str::to_owned));
	toc.mark(doc);
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

struct Metrics {
	row:     f32,
	pitch:   f32,
	row_pad: f32,
}

struct State {
	internal:     Option<String>,
	controlled:   Option<Option<String>>,
	reported:     Option<Option<String>>,
	expanded:     bool,
	rail_height:  f32,
	/// 面板几何:布局像素,相对 nav。
	top:          f32,
	delta:        f32,
	origin:       f32,
	anchor:       usize,
	/// 收起时用位移顶替的滚动量。
	comp:         f32,
	head:         Scalar,
	tail:         f64,
	previous:     f64,
	last_time:    f64,
	ticking:      bool,
	open_timer:   Option<TimerId>,
	close_timer:  Option<TimerId>,
	settle_timer: Option<TimerId>,
	lock_timer:   Option<TimerId>,
	locked:       bool,
	/// 点过链接:指针离开过轨道之前不再因悬停打开。
	blocked:      bool,
	inside:       bool,
	pointer_y:    f32,
	/// 这次点击带修饰键,交给应用。
	modified:     bool,
	reading:      bool,
}

struct Inner {
	nav:       NodeId,
	panel:     NodeId,
	viewport:  NodeId,
	list:      NodeId,
	rail:      NodeId,
	links:     Vec<NodeId>,
	/// 每行可见的文字元素。
	labels:    Vec<NodeId>,
	bars:      Vec<NodeId>,
	items:     Vec<TocItem>,
	side:      TocSide,
	highlight: Highlight,
	on_change: Option<ActiveChange>,
	state:     RefCell<State>,
}

#[derive(Clone)]
struct Toc(Rc<Inner>);

/// 文档里挂着的目录,全局监听遍历它。
#[derive(Default)]
struct Registry {
	navs:   Vec<NodeId>,
	hooked: bool,
}

fn each(doc: &mut Document, f: impl Fn(&mut Document, &Toc)) {
	let navs = {
		let mut navs = std::mem::take(&mut doc.ext::<Registry>().navs);
		navs.retain(|&n| doc.contains(n));
		doc.ext::<Registry>().navs.clone_from(&navs);
		navs
	};
	for nav in navs {
		if let Some(toc) = doc.state::<Toc>(nav).cloned() {
			f(doc, &toc);
		}
	}
}

fn hook(doc: &mut Document) {
	if std::mem::replace(&mut doc.ext::<Registry>().hooked, true) {
		return;
	}
	let root = doc.root();
	doc.on_capture(root, EventKind::Scroll, |doc, ev| {
		let target = ev.target;
		each(doc, |doc, toc| toc.scrolled(doc, target));
	});
	doc.on_capture(root, EventKind::PointerDown, |doc, ev| {
		let target = ev.target;
		each(doc, |doc, toc| {
			if !doc.inclusive_ancestors(target).any(|n| n == toc.0.nav) {
				toc.close(doc);
			}
		});
	});
	doc.on_capture(root, EventKind::PointerMove, |doc, ev| {
		let (x, y) = (ev.x, ev.y);
		each(doc, |doc, toc| {
			if toc.0.state.borrow().blocked {
				let r = doc.rect_now(toc.0.nav).raw();
				if x < r.x - HIT || x > r.x + r.w + HIT || y < r.y - HIT || y > r.y + r.h + HIT {
					toc.0.state.borrow_mut().blocked = false;
				}
			}
		});
	});
}

fn take_timer(doc: &mut Document, nav: NodeId, slot: Option<TimerId>) {
	if let Some(timer) = slot {
		doc.cancel_timer_for(nav, timer);
	}
}

impl Toc {
	fn metrics(&self, doc: &Document) -> Metrics {
		match theme::size_of(doc, self.0.nav) {
			Size::Default => Metrics { row: 28.0, pitch: 10.0, row_pad: 8.0 },
			Size::Compact => Metrics { row: 24.0, pitch: 8.0, row_pad: 6.0 },
		}
	}

	fn row_center(metrics: &Metrics, index: usize) -> f32 {
		PAD + index as f32 * (metrics.row + GAP) + metrics.row / 2.0
	}

	fn shown_id(&self) -> Option<String> {
		let state = self.0.state.borrow();
		state.controlled.clone().unwrap_or_else(|| state.internal.clone())
	}

	fn shown_index(&self) -> Option<usize> {
		let id = self.shown_id()?;
		self.0.items.iter().position(|item| item.id == id)
	}

	/// 移动标题的滚动容器;页面级滚动时是文档根。
	fn scroller(&self, doc: &Document) -> Option<NodeId> {
		let anchor = doc.get_element_by_id(&self.0.items.first()?.id)?;
		doc.ancestors(anchor).find(|&n| doc.user_scrollable(n)[1])
	}

	/// 长轨道是一扇窗:滚动量让标记头部居中。
	fn rail_scroll(&self, doc: &Document) -> f32 {
		let metrics = self.metrics(doc);
		let state = self.0.state.borrow();
		let total = self.0.items.len() as f32 * metrics.pitch;
		if total <= state.rail_height {
			return 0.0;
		}
		let at = state.head.value(doc.now).max(0.0) as f32;
		(at * metrics.pitch + metrics.pitch / 2.0 - state.rail_height / 2.0)
			.clamp(0.0, total - state.rail_height)
			.round()
	}

	fn layout(&self, doc: &mut Document) {
		let metrics = self.metrics(doc);
		let visible = self.scroller(doc).map_or(doc.viewport.h, |s| doc.client_size(s).h);
		let height =
			(self.0.items.len() as f32 * metrics.pitch).min((visible - 48.0).max(4.0 * metrics.pitch));
		self.0.state.borrow_mut().rail_height = height;
		doc.style(self.0.nav).set(Property::Height, height);
	}

	fn rescan(&self, doc: &mut Document) {
		if !doc.contains(self.0.nav) {
			return;
		}
		self.layout(doc);
		if !self.0.state.borrow().expanded {
			self.rest(doc);
		}
		self.read(doc);
	}

	/// 以 `anchor` 行为锚点摆好面板:它留在自己短线的行线上,再把列表拉回可见区域。
	fn place(&self, doc: &mut Document, anchor: usize) {
		let metrics = self.metrics(doc);
		let zoom = doc.current_zoom(self.0.nav).max(f32::EPSILON);
		let nav = doc.rect(self.0.nav).raw();
		let scroller = self.scroller(doc).map(|s| doc.rect_now(s).raw());
		let window = doc.viewport.h;
		let visible_top = (scroller.map_or(0.0, |r| r.y).max(0.0) - nav.y) / zoom;
		let visible_bottom = (scroller.map_or(window, |r| r.y + r.h).min(window) - nav.y) / zoom;
		doc.style(self.0.viewport).clear(Property::MaxHeight).clear(Property::Overflow);
		doc.rect(self.0.list);
		let height = doc.box_size(self.0.list).h;
		let available = (visible_bottom - visible_top - 2.0 * MARGIN).max(metrics.row + 2.0 * PAD);
		let tall = height > available;
		let shown = if tall { available } else { height };
		let rail_y = anchor as f32 * metrics.pitch + metrics.pitch / 2.0 - self.rail_scroll(doc);
		let center = Self::row_center(&metrics, anchor);
		let scroll = if tall {
			(center - (rail_y - (visible_top + MARGIN))).clamp(0.0, height - shown)
		} else {
			0.0
		};
		let top = rail_y - (center - scroll);
		let delta =
			top.clamp(visible_top + MARGIN, (visible_bottom - MARGIN - shown).max(visible_top + MARGIN))
				- top;
		let origin = center - scroll;
		{
			let mut state = self.0.state.borrow_mut();
			state.anchor = anchor;
			state.top = top;
			state.delta = delta;
			state.origin = origin;
		}
		if tall {
			doc.set_attr(self.0.viewport, "data-zx-scroll-fade", "y");
			doc.style(self.0.viewport)
				.set(Property::MaxHeight, shown)
				.text(Property::Overflow, "auto");
		} else {
			doc.remove_attr(self.0.viewport, "data-zx-scroll-fade");
		}
		doc.rect(self.0.viewport);
		doc.set_scroll(self.0.viewport, 0.0, scroll);
		self.anchor_panel(doc, &metrics);
	}

	fn anchor_panel(&self, doc: &mut Document, metrics: &Metrics) {
		let (top, origin) = {
			let state = self.0.state.borrow();
			(state.top, state.origin)
		};
		let edge = PAD + metrics.row_pad;
		let x = match self.0.side {
			TocSide::Left => format!("{edge}px"),
			TocSide::Right => format!("calc(100% - {edge}px)"),
		};
		let transform_origin = format!("{x} {origin}px");
		doc.style(self.0.panel)
			.set(Property::Top, top)
			.text(Property::TransformOrigin, &transform_origin);
	}

	/// 按展开状态写面板的缩放与位移;过渡由样式表负责。
	fn pose(&self, doc: &mut Document) {
		let metrics = self.metrics(doc);
		let (expanded, delta) = {
			let state = self.0.state.borrow();
			(state.expanded, state.delta)
		};
		let still = doc.reduced_motion;
		let scale = if expanded || still { 1.0 } else { metrics.pitch / (metrics.row + GAP) };
		let shift = if expanded || still { delta } else { 0.0 };
		let translate = format!("0px {shift}px");
		let scale = scale.to_string();
		doc.style(self.0.panel)
			.text(Property::Translate, &translate)
			.text(Property::Scale, &scale);
	}

	/// 收起状态的几何:以标记所在行为锚点,键盘聚焦和下一次展开都从这里开始。
	fn rest(&self, doc: &mut Document) {
		let metrics = self.metrics(doc);
		let anchor = self.shown_index().unwrap_or(0);
		let scroll = self.rail_scroll(doc);
		{
			let mut state = self.0.state.borrow_mut();
			state.anchor = anchor;
			state.delta = 0.0;
			state.origin = Self::row_center(&metrics, anchor);
			state.top =
				anchor as f32 * metrics.pitch + metrics.pitch / 2.0 - scroll - state.origin;
		}
		self.anchor_panel(doc, &metrics);
		self.pose(doc);
		self.render(doc);
	}

	/// 短线的位置与深浅:标记头尾之间画深,外侧一格内插值。
	fn render(&self, doc: &mut Document) {
		let metrics = self.metrics(doc);
		let scroll = self.rail_scroll(doc);
		let (height, at, tail) = {
			let state = self.0.state.borrow();
			(state.rail_height, state.head.value(doc.now), state.tail)
		};
		let total = self.0.items.len() as f32 * metrics.pitch;
		let (low, high) = (at.min(tail), at.max(tail));
		for (index, &bar) in self.0.bars.iter().enumerate() {
			let y = index as f32 * metrics.pitch + metrics.pitch / 2.0 - scroll;
			let mut line: f32 = if y < 0.0 || y > height { 0.0 } else { 1.0 };
			if scroll > 0.0 {
				line *= (y / RAIL_FADE).min(1.0);
			}
			if scroll < total - height {
				line *= ((height - y) / RAIL_FADE).min(1.0);
			}
			let index = index as f64;
			let distance = if index < low {
				low - index
			} else if index > high {
				index - high
			} else {
				0.0
			};
			let tone = 0.75f32.mul_add((1.0 - distance as f32).max(0.0), 0.25);
			doc.style(bar)
				.set(Property::Top, y - 1.0)
				.set(Property::Opacity, tone * line.max(0.0));
		}
	}

	fn kick(&self, doc: &mut Document) {
		{
			let mut state = self.0.state.borrow_mut();
			if state.ticking {
				return;
			}
			state.ticking = true;
			state.last_time = doc.now;
		}
		self.schedule_tick(doc);
	}

	fn schedule_tick(&self, doc: &mut Document) {
		let this = self.clone();
		doc.after_for(self.0.nav, 0.0, move |doc| this.tick(doc));
	}

	/// 标记的一帧:尾部向上一帧的头部位置指数靠拢。
	fn tick(&self, doc: &mut Document) {
		let now = doc.now;
		let moving = {
			let mut state = self.0.state.borrow_mut();
			let step = (now - state.last_time).clamp(0.0, 32.0);
			state.last_time = now;
			let at = state.head.value(now);
			let tau = Tier::Moderate.spring().duration.as_secs_f64() * 1000.0 / 4.0;
			if doc.reduced_motion || at == NO_MARK {
				state.tail = at;
			} else {
				state.tail += (state.previous - state.tail) * (1.0 - (-step / tau).exp());
			}
			state.previous = at;
			let moving = !state.head.settled(now) || (at - state.tail).abs() >= 0.01;
			if !moving {
				state.tail = at;
				state.ticking = false;
			}
			moving
		};
		self.render(doc);
		if moving {
			self.schedule_tick(doc);
		} else if !self.0.state.borrow().expanded {
			self.rest(doc);
		}
	}

	fn set_head(&self, doc: &mut Document, index: Option<usize>) {
		let next = index.map_or(NO_MARK, |i| i as f64);
		{
			let mut state = self.0.state.borrow_mut();
			let from = state.head.target();
			if next == from {
				return;
			}
			if next == NO_MARK || from == NO_MARK || doc.reduced_motion {
				state.head.snap(next);
				state.tail = next;
				state.previous = next;
			} else {
				let now = doc.now;
				state.head.retarget(now, next);
			}
		}
		self.kick(doc);
	}

	/// 把当前项写到链接上,标记跟过去。
	fn mark(&self, doc: &mut Document) {
		let index = self.shown_index();
		for (i, &link) in self.0.links.iter().enumerate() {
			if Some(i) == index {
				doc.set_attr(link, "aria-current", "location");
			} else {
				doc.remove_attr(link, "aria-current");
			}
		}
		self.set_head(doc, index);
	}

	fn select(&self, doc: &mut Document, id: Option<String>) {
		let before = self.0.state.borrow().reported.clone().unwrap_or_else(|| self.shown_id());
		if self.0.state.borrow().controlled.is_none() {
			self.0.state.borrow_mut().internal.clone_from(&id);
			self.mark(doc);
		}
		self.0.state.borrow_mut().reported = Some(id.clone());
		if id != before
			&& let Some(handler) = &self.0.on_change
		{
			handler(doc, id.as_deref());
		}
	}

	fn scrolled(&self, doc: &mut Document, target: NodeId) {
		let Some(first) = self.0.items.first().and_then(|item| doc.get_element_by_id(&item.id)) else {
			return;
		};
		if !doc.inclusive_ancestors(first).any(|n| n == target) {
			return;
		}
		if self.0.state.borrow().locked {
			// 点击引起的滚动结束后,下一次滚动才重新读取。
			if doc.scroll_target(target).is_none() {
				self.unlock(doc);
			}
			return;
		}
		if std::mem::replace(&mut self.0.state.borrow_mut().reading, true) {
			return;
		}
		let this = self.clone();
		doc.after_layout(self.0.nav, move |doc| {
			this.0.state.borrow_mut().reading = false;
			this.read(doc);
		});
	}

	/// 按标题位置取当前章节。
	fn read(&self, doc: &mut Document) {
		{
			let state = self.0.state.borrow();
			if state.locked || (state.controlled.is_some() && self.0.on_change.is_none()) {
				return;
			}
		}
		let Some(scroller) = self.scroller(doc) else {
			return;
		};
		let zoom = doc.current_zoom(scroller).max(f32::EPSILON);
		let top = doc.rect(scroller).raw().y;
		let mut index = 0;
		for (i, item) in self.0.items.iter().enumerate() {
			let Some(anchor) = doc.get_element_by_id(&item.id) else {
				continue;
			};
			if (doc.rect_now(anchor).raw().y - top) / zoom <= LANDING + 0.5 {
				index = i;
			}
		}
		let max = doc.max_scroll(scroller).y;
		if max > 0.0 && max - doc.node(scroller).scroll.y <= 1.0 {
			index = self.0.items.len() - 1;
		}
		self.select(doc, Some(self.0.items[index].id.clone()));
	}

	fn unlock(&self, doc: &mut Document) {
		let timer = {
			let mut state = self.0.state.borrow_mut();
			state.locked = false;
			state.lock_timer.take()
		};
		take_timer(doc, self.0.nav, timer);
	}

	/// 点击引起的滚动结束前不追踪,否则标记把沿途每节走一遍。
	fn lock(&self, doc: &mut Document) {
		self.unlock(doc);
		let this = self.clone();
		let timer = doc.after_for(self.0.nav, SCROLL_FALLBACK, move |doc| this.unlock(doc));
		let mut state = self.0.state.borrow_mut();
		state.locked = true;
		state.lock_timer = Some(timer);
	}

	fn open(&self, doc: &mut Document, anchor: usize, lit: bool) {
		let (timers, was_expanded, closing, comp) = {
			let mut state = self.0.state.borrow_mut();
			let timers = [state.open_timer.take(), state.close_timer.take()];
			let was = state.expanded;
			state.expanded = true;
			let settle = state.settle_timer.take();
			(timers, was, settle, std::mem::take(&mut state.comp))
		};
		for timer in timers.into_iter().chain([closing]) {
			take_timer(doc, self.0.nav, timer);
		}
		if !was_expanded {
			// 完全收起时才重新摆放;收回途中重新打开从当前帧继续。
			if closing.is_none() {
				self.layout(doc);
				self.place(doc, anchor);
				// 让收起时的姿态先生效,展开才有过渡起点。
				self.0.state.borrow_mut().expanded = false;
				self.pose(doc);
				doc.rect(self.0.panel);
				self.0.state.borrow_mut().expanded = true;
			} else if comp > 0.0 {
				doc.style(self.0.list).clear(Property::Translate);
				doc.set_scroll(self.0.viewport, 0.0, comp);
			}
			doc.set_attr(self.0.nav, "data-state", "open");
			doc.set_attr(self.0.nav, "data-expanded", true);
			for &bar in &self.0.bars {
				doc.remove_attr(bar, "data-focus");
			}
			self.pose(doc);
		}
		if lit {
			self.0.highlight.hover(doc, self.0.links.get(anchor).copied());
		}
	}

	fn close(&self, doc: &mut Document) {
		let (timers, expanded) = {
			let mut state = self.0.state.borrow_mut();
			let timers = [state.open_timer.take(), state.close_timer.take()];
			(timers, std::mem::replace(&mut state.expanded, false))
		};
		for timer in timers {
			take_timer(doc, self.0.nav, timer);
		}
		if !expanded {
			return;
		}
		doc.remove_attr(self.0.nav, "data-expanded");
		self.0.highlight.clear(doc);
		for &link in &self.0.links {
			tooltip::set_open(doc, link, Some(false));
		}
		let scrolled = doc.node(self.0.viewport).scroll.y;
		if scrolled > 0.0 {
			// 滚动归零,用位移补偿:收回过程中不闪出滚出去的行。
			doc.set_scroll(self.0.viewport, 0.0, 0.0);
			doc.style(self.0.viewport).text(Property::Overflow, "hidden");
			let translate = format!("0px {}px", -scrolled);
			doc.style(self.0.list).text(Property::Translate, &translate);
			let metrics = self.metrics(doc);
			let mut state = self.0.state.borrow_mut();
			state.comp = scrolled;
			state.origin = Self::row_center(&metrics, state.anchor) - scrolled;
		}
		self.pose(doc);
		if let Some(focused) = doc.focused()
			&& let Some(index) = self.0.links.iter().position(|&l| l == focused)
			&& doc.node(focused).element_state.contains(ElementState::FOCUS_VISIBLE)
		{
			doc.set_attr(self.0.bars[index], "data-focus", true);
		}
		let this = self.clone();
		let exit = Tier::Moderate.exit().as_secs_f64() * 1000.0;
		let timer = doc.after_for(self.0.nav, exit, move |doc| this.settle(doc));
		self.0.state.borrow_mut().settle_timer = Some(timer);
	}

	/// 收起动画走完后归位。
	fn settle(&self, doc: &mut Document) {
		{
			let mut state = self.0.state.borrow_mut();
			state.settle_timer = None;
			if state.expanded {
				return;
			}
			state.comp = 0.0;
		}
		doc.set_attr(self.0.nav, "data-state", "closed");
		doc.style(self.0.list).clear(Property::Translate);
		doc.style(self.0.viewport).clear(Property::MaxHeight).clear(Property::Overflow);
		doc.remove_attr(self.0.viewport, "data-zx-scroll-fade");
		doc.set_scroll(self.0.viewport, 0.0, 0.0);
		self.rest(doc);
	}

	fn pointed_index(&self, doc: &mut Document, y: f32) -> usize {
		let metrics = self.metrics(doc);
		let zoom = doc.current_zoom(self.0.nav).max(f32::EPSILON);
		let offset = (y - doc.rect_now(self.0.nav).raw().y) / zoom + self.rail_scroll(doc);
		((offset / metrics.pitch).floor().max(0.0) as usize).min(self.0.items.len() - 1)
	}

	fn report_cut(&self, doc: &mut Document, index: usize) {
		let cut = self.0.state.borrow().expanded && measure::is_cut(doc, self.0.labels[index]);
		tooltip::set_open(doc, self.0.links[index], (!cut).then_some(false));
	}

	fn listen_link(&self, doc: &mut Document, index: usize, link: NodeId) {
		for kind in [EventKind::PointerEnter, EventKind::FocusIn] {
			let this = self.clone();
			doc.on(link, kind, move |doc, _| {
				if kind == EventKind::FocusIn
					&& doc.node(link).element_state.contains(ElementState::FOCUS_VISIBLE)
				{
					this.open(doc, index, false);
				}
				this.report_cut(doc, index);
			});
		}
		let this = self.clone();
		doc.on(link, EventKind::Click, move |_, ev| {
			this.0.state.borrow_mut().modified =
				ev.mods.primary || ev.mods.secondary || ev.mods.shift || ev.mods.alt;
		});
		let this = self.clone();
		doc.on_action::<LinkOpen>(link, move |doc, _| this.follow(doc, index));
		let side = match self.0.side {
			TocSide::Left => TooltipSide::Right,
			TocSide::Right => TooltipSide::Left,
		};
		Tooltip::new(self.0.items[index].label.clone())
			.side(side)
			.hoverable(false)
			.open(false)
			.attach(doc, link);
	}

	/// 跟随链接:选中、滚到标题、收起。返回 `false` 时交给应用处理。
	fn follow(&self, doc: &mut Document, index: usize) -> bool {
		if std::mem::take(&mut self.0.state.borrow_mut().modified) {
			return false;
		}
		let link = self.0.links[index];
		let keyboard = doc.node(link).element_state.contains(ElementState::FOCUS_VISIBLE);
		let id = self.0.items[index].id.clone();
		self.select(doc, Some(id.clone()));
		if let Some(anchor) = doc.get_element_by_id(&id) {
			if let Some(scroller) = self.scroller(doc) {
				let zoom = doc.current_zoom(scroller).max(f32::EPSILON);
				let top = doc.rect(scroller).raw().y;
				let at = doc.node(scroller).scroll;
				let to = at.y + (doc.rect_now(anchor).raw().y - top) / zoom - LANDING;
				self.lock(doc);
				let behavior =
					if doc.reduced_motion { ScrollBehavior::Instant } else { ScrollBehavior::Smooth };
				doc.scroll_to(scroller, at.x, to, behavior);
			}
			if keyboard {
				focus_heading(doc, anchor);
			}
		}
		self.0.state.borrow_mut().blocked = true;
		self.close(doc);
		true
	}

	fn listen(&self, doc: &mut Document) {
		let nav = self.0.nav;
		let this = self.clone();
		doc.on(nav, EventKind::PointerEnter, move |doc, ev| {
			if ev.pointer.kind == PointerType::Touch {
				return;
			}
			let (timer, wait) = {
				let mut state = this.0.state.borrow_mut();
				state.inside = true;
				state.pointer_y = ev.y;
				(state.close_timer.take(), !state.blocked && !state.expanded)
			};
			take_timer(doc, nav, timer);
			if wait {
				let later = this.clone();
				let timer = doc.after_for(nav, HOVER_OPEN, move |doc| {
					later.0.state.borrow_mut().open_timer = None;
					let y = later.0.state.borrow().pointer_y;
					let index = later.pointed_index(doc, y);
					later.open(doc, index, true);
				});
				let old = this.0.state.borrow_mut().open_timer.replace(timer);
				take_timer(doc, nav, old);
			}
		});
		let this = self.clone();
		doc.on(nav, EventKind::PointerMove, move |_, ev| {
			this.0.state.borrow_mut().pointer_y = ev.y;
		});
		let this = self.clone();
		doc.on(nav, EventKind::PointerLeave, move |doc, ev| {
			if ev.pointer.kind == PointerType::Touch {
				return;
			}
			let (timer, expanded) = {
				let mut state = this.0.state.borrow_mut();
				state.inside = false;
				(state.open_timer.take(), state.expanded)
			};
			take_timer(doc, nav, timer);
			if !expanded {
				return;
			}
			let later = this.clone();
			let timer = doc.after_for(nav, HOVER_CLOSE, move |doc| {
				later.0.state.borrow_mut().close_timer = None;
				let held = doc.focused().is_some_and(|f| {
					doc.node(f).element_state.contains(ElementState::FOCUS_VISIBLE)
						&& doc.inclusive_ancestors(f).any(|n| n == nav)
				});
				if !held {
					later.close(doc);
				}
			});
			let old = this.0.state.borrow_mut().close_timer.replace(timer);
			take_timer(doc, nav, old);
		});
		let this = self.clone();
		doc.on(nav, EventKind::PointerDown, move |doc, ev| {
			if this.0.state.borrow().expanded || ev.button != PointerButton::Primary {
				return;
			}
			this.0.state.borrow_mut().blocked = false;
			let index = this.pointed_index(doc, ev.y);
			this.open(doc, index, ev.pointer.kind != PointerType::Touch);
			// 打开时按下的位置不一定落在链接上,不让焦点跑到页面上。
			ev.prevent();
		});
		let this = self.clone();
		doc.on(nav, EventKind::FocusOut, move |doc, _| {
			let later = this.clone();
			// 焦点换到组件内别处时等它落定。
			doc.after_for(nav, 0.0, move |doc| {
				let left = doc
					.focused()
					.is_none_or(|f| !doc.inclusive_ancestors(f).any(|n| n == nav));
				if left && !later.0.state.borrow().inside {
					later.close(doc);
				}
			});
		});
		let this = self.clone();
		doc.on(nav, EventKind::KeyDown, move |doc, ev| {
			if ev.key == Some(Key::Escape) {
				if this.0.state.borrow().expanded {
					ev.prevent();
					ev.stop();
					this.close(doc);
				}
				return;
			}
			if ev.mods.primary || ev.mods.secondary || ev.mods.alt {
				return;
			}
			let Some(at) = this.0.links.iter().position(|&l| l == ev.target) else {
				return;
			};
			let last = this.0.links.len() - 1;
			let next = match ev.key {
				Some(Key::Down) => (at + 1).min(last),
				Some(Key::Up) => at.saturating_sub(1),
				Some(Key::Home) => 0,
				Some(Key::End) => last,
				_ => return,
			};
			ev.prevent();
			let target = this.0.links[next];
			doc.focus(target);
			if !this.0.state.borrow().expanded {
				this.open(doc, next, false);
			}
			this.0.highlight.set_active(doc, Some(target));
			// 只滚列表自己,不带动页面。
			if doc.max_scroll(this.0.viewport).y > 0.0 {
				let metrics = this.metrics(doc);
				let top = Self::row_center(&metrics, next) - metrics.row / 2.0;
				let view = doc.client_size(this.0.viewport).h;
				let current = doc.node(this.0.viewport).scroll.y;
				let to = current.clamp((top + metrics.row - view).min(top), top);
				doc.set_scroll(this.0.viewport, 0.0, to);
			}
		});
		let rail = self.0.rail;
		let this = self.clone();
		resize::watch(doc, rail, move |doc| this.render(doc));
	}
}

/// 键盘跟随链接时焦点交给目标标题:无 `tabindex` 的临时加上,失焦移除,不画焦点框。
fn focus_heading(doc: &mut Document, heading: NodeId) {
	struct Borrowed;
	if doc.attr(heading, "tabindex").is_none() {
		doc.set_attr(heading, "tabindex", "-1");
		doc.style(heading).text(Property::Outline, "none");
		if doc.state::<Borrowed>(heading).is_none() {
			doc.set_state(heading, Borrowed);
			doc.on(heading, EventKind::Blur, move |doc, _| doc.remove_attr(heading, "tabindex"));
		}
	}
	doc.focus(heading);
}
