//! `Layout`:列表、标签、卡片组增删与重排时,其余项滑到新位置。行为见 `docs/component-design.md`。
//!
//! 只有 [`Layout::set`] 改变了条目的集合或顺序时才播放。新旧位置都在这一次调用里量,
//! 所以两次调用之间的缩放、滚动和内容变高天然直接到位。
//!
//! 位移写在 `translate` 上,不影响应用自己的 `transform`。条目的 `translate` 归本模块和
//! [`Drag`](super::drag::Drag) 管,应用不要再设。

use std::{
	cell::RefCell,
	collections::{HashMap, HashSet},
	rc::Rc,
};

use brayer::{
	kit::motion::{self, Keyframe, SAMPLE_HZ, fling},
	ui::{
		Document, NodeId,
		anim::{AnimId, Fill},
		css::{Property, TimingFunction, Transform},
		gfx::Rect,
	},
};

use crate::tokens::{EASE_EXIT, Spring};

// 关掉滚动锚定:重排会让框架追着被挪走的项滚动,每换一次位整个列表跳一下。
const SHEET: &str = "@layer zerx {
	:where(.zx-layout) { position: relative; overflow-anchor: none }
	.zx-layout-leaving {
		position: absolute !important;
		left: var(--zx-x) !important;
		top: var(--zx-y) !important;
		right: auto !important;
		bottom: auto !important;
		width: var(--zx-w) !important;
		height: var(--zx-h) !important;
		min-width: 0 !important;
		min-height: 0 !important;
		max-width: none !important;
		max-height: none !important;
		margin: 0 !important;
		box-sizing: border-box !important;
	}
}";

pub(super) fn spring_params(spring: Spring) -> fling::SpringParams {
	fling::SpringParams { k: f64::from(spring.stiffness), c: f64::from(spring.damping) }
}

/// 一个方向上朝终点运动的方式。
#[derive(Clone, Copy)]
pub(super) enum Curve {
	Spring(fling::SpringParams),
	/// 自然滑行:离终点的距离每毫秒乘一次减速系数。
	Coast,
}

impl Curve {
	/// 离终点 `x0`、速度 `v0` 出发,`t` 秒后离终点的距离与速度。
	fn eval(self, x0: f64, v0: f64, t: f64) -> (f64, f64) {
		match self {
			Self::Spring(spring) => spring.eval(x0, v0, t),
			Self::Coast => {
				let rate = fling::DECELERATION.ln() * 1000.0;
				let x = x0 * (rate * t).exp();
				(x, x * rate)
			},
		}
	}

	/// 多少秒后停稳。
	fn settle(self, x0: f64, v0: f64) -> f64 {
		match self {
			Self::Spring(_) if x0.abs() < 0.5 && v0.abs() < 10.0 => 0.0,
			Self::Spring(spring) => spring.settle_time(x0, v0, SAMPLE_HZ),
			Self::Coast if x0.abs() <= 0.5 => 0.0,
			Self::Coast => (0.5 / x0.abs()).ln() / (fling::DECELERATION.ln() * 1000.0),
		}
	}
}

#[derive(Clone, Copy)]
struct Run {
	anim:  AnimId,
	from:  [f64; 2],
	v0:    [f64; 2],
	curve: [Curve; 2],
}

/// 节点上归本模块管的 `translate`:静止时就是 `to`,`run` 是正在去 `to` 的动画。
#[derive(Clone, Copy, Default)]
struct Shift {
	to:  [f64; 2],
	run: Option<Run>,
}

/// 节点此刻的位移。
pub(super) struct Motion {
	pub offset:   [f64; 2],
	/// px/s。
	pub velocity: [f64; 2],
	pub target:   [f64; 2],
	/// 正在运动时的曲线。
	pub curve:    Option<[Curve; 2]>,
}

/// 按动画时钟解析地算,改目标时位置和速度都连续。
///
/// 位置取画出来的值:相邻两个关键帧采样之间是直线,弹簧起步快时和解析曲线能差好几 px。
pub(super) fn motion(doc: &Document, node: NodeId) -> Motion {
	let shift = doc.state::<Shift>(node).copied().unwrap_or_default();
	let mut now =
		Motion { offset: shift.to, velocity: [0.0; 2], target: shift.to, curve: None };
	if let Some(run) = shift.run
		&& let Some(t) = doc.anim_current_time(run.anim)
		&& let Some(end) = doc.anim_duration(run.anim)
		&& t < end
	{
		let frame = t * SAMPLE_HZ / 1000.0;
		let last = (end * SAMPLE_HZ / 1000.0).round();
		let (before, between) = (frame.floor(), frame.fract());
		for a in 0..2 {
			let (x0, v0) = (run.from[a] - shift.to[a], run.v0[a]);
			let sample = |i: f64| {
				if i < last {
					run.curve[a].eval(x0, v0, i / SAMPLE_HZ).0
				} else {
					0.0
				}
			};
			let (x, y) = (sample(before), sample(before + 1.0));
			now.offset[a] = shift.to[a] + x + (y - x) * between;
			now.velocity[a] = run.curve[a].eval(x0, v0, t / 1000.0).1;
		}
		now.curve = Some(run.curve);
	}
	now
}

fn write(doc: &mut Document, node: NodeId, at: [f64; 2]) {
	if at == [0.0; 2] {
		doc.style(node).clear(Property::Translate);
	} else {
		doc.style(node)
			.set(Property::Translate, Transform::translate(at[0], at[1]));
	}
}

/// 停掉动画,把节点直接放在偏移 `at` 处。
pub(super) fn hold(doc: &mut Document, node: NodeId, at: [f64; 2]) {
	if !doc.contains(node) {
		return;
	}
	if let Some(run) = doc.state::<Shift>(node).and_then(|shift| shift.run) {
		doc.anim_cancel(run.anim);
	}
	write(doc, node, at);
	doc.set_state(node, Shift { to: at, run: None });
}

/// 从偏移 `from`、速度 `v0` 运动到 `to`。开启减少动态效果时直接到位。
pub(super) fn travel(
	doc: &mut Document,
	node: NodeId,
	from: [f64; 2],
	v0: [f64; 2],
	to: [f64; 2],
	curve: [Curve; 2],
) {
	if !doc.contains(node) {
		return;
	}
	// 底层值先写成终点,动画结束后自然停在那里。
	hold(doc, node, to);
	let seconds = (0..2).fold(0.0_f64, |longest, a| {
		longest.max(curve[a].settle(from[a] - to[a], v0[a]))
	});
	if doc.reduced_motion || seconds <= 0.0 {
		return;
	}
	let frames = (seconds * SAMPLE_HZ).ceil().max(1.0) as usize;
	let keys = (0..=frames)
		.map(|i| {
			let mut at = to;
			if i < frames {
				let t = i as f64 / SAMPLE_HZ;
				for a in 0..2 {
					at[a] += curve[a].eval(from[a] - to[a], v0[a], t).0;
				}
			}
			Keyframe::new().set(Property::Translate, Transform::translate(at[0], at[1]))
		})
		.collect();
	let duration = frames as f64 * 1000.0 / SAMPLE_HZ;
	let anim =
		doc.animate(node, keys, motion::timing(duration, TimingFunction::Linear, Fill::Backwards));
	doc.set_state(node, Shift { to, run: Some(Run { anim, from, v0, curve }) });
}

/// 位置由别处控制的节点(拖动中):[`Layout`] 不移动它,改完布局后调用它重新对齐。
pub(super) struct Pinned(pub Rc<dyn Fn(&mut Document)>);

/// [`Layout`] 的一项。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutItem {
	/// 稳定的标识,来自数据,不是序号。
	pub key:     u64,
	pub node:    NodeId,
	/// 正在移除:立即让出位置,原地淡出后从文档里删掉。
	pub leaving: bool,
}

impl LayoutItem {
	pub const fn new(key: u64, node: NodeId) -> Self {
		Self { key, node, leaving: false }
	}

	#[must_use]
	pub const fn leaving(mut self) -> Self {
		self.leaving = true;
		self
	}
}

#[derive(Clone, Copy)]
struct Fade {
	anim:   AnimId,
	from:   f32,
	to:     f32,
	easing: TimingFunction,
}

impl Fade {
	/// 淡入淡出到一半时的不透明度;淡入已经结束时为 `None`(即节点自己的值)。
	fn value(self, doc: &Document) -> Option<f32> {
		match (doc.anim_current_time(self.anim), doc.anim_duration(self.anim)) {
			(Some(t), Some(end)) if t < end => {
				let progress = self
					.easing
					.evaluate_in((t / end) as f32, (end / 1000.0) as f32);
				Some(self.from + (self.to - self.from) * progress)
			},
			_ => (self.to == 0.0).then_some(0.0),
		}
	}
}

#[derive(Clone, Copy)]
struct Entry {
	key:       u64,
	node:      NodeId,
	leaving:   bool,
	/// 离场前应用自己就设了 `inert`,复活时不去掉。
	was_inert: bool,
	fade:      Option<Fade>,
}

impl Entry {
	const fn new(key: u64, node: NodeId) -> Self {
		Self { key, node, leaving: false, was_inert: false, fade: None }
	}
}

/// 相对容器边框盒的位置与尺寸,节点自己的 CSS px。
#[derive(Clone, Copy)]
struct Place {
	at:   [f64; 2],
	size: [f64; 2],
}

fn measure(doc: &mut Document, container: NodeId, node: NodeId) -> Option<Place> {
	if !doc.contains(node) || doc.parent(node) != Some(container) {
		return None;
	}
	let zoom = f64::from(doc.current_zoom(node));
	let rect = doc.rect(node).raw();
	// 没有盒子(隐藏)时位置没有意义,不能拿来算位移。
	if rect.w <= 0.0 && rect.h <= 0.0 {
		return None;
	}
	let origin = doc.rect(container).raw();
	let size = doc.box_size(node);
	Some(Place {
		at:   [f64::from(rect.x - origin.x) / zoom, f64::from(rect.y - origin.y) / zoom],
		size: [f64::from(size.w) / zoom, f64::from(size.h) / zoom],
	})
}

/// 按 `order` 排好容器里的条目,只挪动不在位的,条目之外的子节点(页眉、页脚)不动。
fn arrange(doc: &mut Document, container: NodeId, order: &[NodeId]) {
	let wanted: HashSet<NodeId> = order.iter().copied().collect();
	let children = doc.children(container);
	let mut anchor = children
		.iter()
		.rposition(|child| wanted.contains(child))
		.and_then(|last| children.get(last + 1).copied());
	for &node in order.iter().rev() {
		let children = doc.children(container);
		let end = anchor
			.and_then(|anchor| children.iter().position(|&child| child == anchor))
			.unwrap_or(children.len());
		if end == 0 || children[end - 1] != node {
			// `lift` 是 DOM 的 `moveBefore`:焦点和进行中的动画都留着。
			doc.lift(node);
			doc.insert_before(container, node, anchor);
		}
		anchor = Some(node);
	}
}

fn install(doc: &mut Document) {
	struct Installed;
	let root = doc.root();
	if doc.state::<Installed>(root).is_none() {
		let errors = doc.add_sheet("zerx-layout", SHEET);
		debug_assert!(errors.is_empty(), "{errors:?}");
		doc.set_state(root, Installed);
	}
}

struct Inner {
	container: NodeId,
	entries:   RefCell<Vec<Entry>>,
}

/// 见模块文档。克隆得到同一个列表的另一个句柄。
#[derive(Clone)]
pub struct Layout(Rc<Inner>);

impl Layout {
	/// 接管 `container` 里的条目。`items` 是首次显示的内容,直接到位。
	pub fn attach(doc: &mut Document, container: NodeId, items: &[LayoutItem]) -> Self {
		install(doc);
		doc.add_class(container, "zx-layout");
		let mut entries = Vec::with_capacity(items.len());
		for item in items {
			if item.leaving {
				doc.remove(item.node);
			} else if doc.contains(item.node) {
				entries.push(Entry::new(item.key, item.node));
			}
		}
		let order: Vec<NodeId> = entries.iter().map(|e| e.node).collect();
		arrange(doc, container, &order);
		Self(Rc::new(Inner { container, entries: RefCell::new(entries) }))
	}

	/// 改成 `items` 的顺序:新节点在自己的位置淡入;不在其中或标了 `leaving` 的项原地淡出后删除;
	/// 其余项滑到新位置。集合与顺序都没变时什么也不做。
	pub fn set(&self, doc: &mut Document, items: &[LayoutItem]) {
		self.apply(doc, items, true);
	}

	/// 同 [`Self::set`],但直接到位。给虚拟列表滚动换入换出可见项用。
	pub fn place(&self, doc: &mut Document, items: &[LayoutItem]) {
		self.apply(doc, items, false);
	}

	/// `node` 布局上的位置(视口 px,不含进行中的位移)。拖动排序用它判断换位。
	pub fn slot(&self, doc: &mut Document, node: NodeId) -> Rect {
		let zoom = f64::from(doc.current_zoom(node));
		let offset = motion(doc, node).offset;
		let rect = doc.rect(node).raw();
		Rect::new(
			rect.x - (offset[0] * zoom) as f32,
			rect.y - (offset[1] * zoom) as f32,
			rect.w,
			rect.h,
		)
	}

	fn apply(&self, doc: &mut Document, items: &[LayoutItem], animate: bool) {
		let container = self.0.container;
		if !doc.contains(container) {
			return;
		}
		let live: Vec<LayoutItem> = items
			.iter()
			.filter(|item| !item.leaving && doc.contains(item.node))
			.copied()
			.collect();
		let mut entries = self.0.entries.borrow_mut();
		if entries
			.iter()
			.filter(|e| !e.leaving)
			.map(|e| (e.key, e.node))
			.eq(live.iter().map(|item| (item.key, item.node)))
		{
			return;
		}

		// 改 DOM 之前先量好旧位置。
		let mut old: Vec<Option<(Entry, Option<Place>)>> = entries
			.drain(..)
			.map(|e| Some((e, measure(doc, container, e.node))))
			.collect();
		let mut by_key = HashMap::with_capacity(old.len());
		for (i, (e, _)) in old.iter().enumerate().filter_map(|(i, o)| Some((i, o.as_ref()?))) {
			// 同一个 key 既有离场的又有在场的,认在场的。
			if !e.leaving || !by_key.contains_key(&e.key) {
				by_key.insert(e.key, i);
			}
		}

		let mut next = Vec::with_capacity(live.len());
		let mut kept = Vec::with_capacity(live.len());
		let mut entering = Vec::new();
		for item in &live {
			let found = by_key.get(&item.key).copied().filter(|&i| {
				old[i]
					.as_ref()
					.is_some_and(|(e, _)| e.node == item.node || !e.leaving)
			});
			match found.and_then(|i| old[i].take()) {
				Some((mut e, was)) if e.node == item.node => {
					if e.leaving {
						entering.push((next.len(), revive(doc, &mut e)));
					}
					kept.push((e.node, was));
					next.push(e);
				},
				// 同一个 key 换了节点(重建):新节点接过旧节点的位置。
				Some((replaced, was)) => {
					doc.remove(replaced.node);
					kept.push((item.node, was));
					next.push(Entry::new(item.key, item.node));
				},
				None => {
					entering.push((next.len(), 0.0));
					next.push(Entry::new(item.key, item.node));
				},
			}
		}

		let in_order: HashSet<NodeId> = next.iter().map(|e| e.node).collect();
		let mut departing = Vec::new();
		let mut still_leaving = Vec::new();
		for (mut e, was) in old.into_iter().flatten() {
			if !doc.contains(e.node) || in_order.contains(&e.node) {
				continue;
			}
			if e.leaving {
				still_leaving.push(e);
			} else if let Some(was) = was.filter(|_| animate) {
				doc.take_state::<Pinned>(e.node);
				hold(doc, e.node, [0.0; 2]);
				e.leaving = true;
				e.was_inert = doc.attr(e.node, "inert").is_some();
				doc.set_attr(e.node, "inert", "");
				doc.add_class(e.node, "zx-layout-leaving");
				set_box(doc, e.node, [0.0; 2], was.size);
				departing.push((e, was));
			} else {
				doc.remove(e.node);
			}
		}

		let order: Vec<NodeId> = next.iter().map(|e| e.node).collect();
		arrange(doc, container, &order);

		// 离场节点绝对定位在 (0, 0),量出它实际落在哪里,再补到原处,不必关心包含块是谁。
		for (mut e, was) in departing {
			if let Some(landed) = measure(doc, container, e.node) {
				let at = [was.at[0] - landed.at[0], was.at[1] - landed.at[1]];
				set_box(doc, e.node, at, was.size);
			}
			e.fade = Some(self.fade_out(doc, e));
			still_leaving.push(e);
		}

		let mut pinned = Vec::new();
		for (node, was) in kept {
			if let Some(hook) = doc.state::<Pinned>(node) {
				pinned.push(hook.0.clone());
			} else if animate
				&& let Some(was) = was
				&& let Some(is) = measure(doc, container, node)
			{
				slide(doc, node, [was.at[0] - is.at[0], was.at[1] - is.at[1]]);
			}
		}

		if animate {
			for (i, from) in entering {
				let e: &mut Entry = &mut next[i];
				if measure(doc, container, e.node).is_some() {
					e.fade = Some(fade_in(doc, e.node, from));
				}
			}
		}

		next.append(&mut still_leaving);
		*entries = next;
		drop(entries);
		for hook in pinned {
			hook(doc);
		}
	}

	fn fade_out(&self, doc: &mut Document, entry: Entry) -> Fade {
		let node = entry.node;
		let from = entry.fade.and_then(|fade| fade.value(doc));
		let [x1, y1, x2, y2] = EASE_EXIT;
		let easing = TimingFunction::CubicBezier(x1, y1, x2, y2);
		// 没在淡入时起点留空,从节点自己的不透明度出发。
		let start = from.map_or_else(Keyframe::new, |v| Keyframe::new().set(Property::Opacity, v));
		let ms = Spring::FAST.exit.as_secs_f64() * 1000.0;
		let anim = doc.animate(
			node,
			vec![start, Keyframe::new().set(Property::Opacity, 0.0_f32)],
			motion::timing(ms, easing, Fill::Forwards),
		);
		let inner = Rc::downgrade(&self.0);
		doc.on_finish(anim, move |doc| {
			doc.remove(node);
			if let Some(inner) = inner.upgrade() {
				inner.entries.borrow_mut().retain(|e| e.node != node);
			}
		});
		Fade { anim, from: from.unwrap_or(1.0), to: 0.0, easing }
	}
}

fn set_box(doc: &mut Document, node: NodeId, at: [f64; 2], size: [f64; 2]) {
	let mut style = doc.style(node);
	for (name, px) in [("--zx-x", at[0]), ("--zx-y", at[1]), ("--zx-w", size[0]), ("--zx-h", size[1])]
	{
		style.var(name, format!("{px}px").as_str());
	}
}

/// 把离场中的节点放回布局里,返回它此刻的不透明度。
fn revive(doc: &mut Document, entry: &mut Entry) -> f32 {
	let mut opacity = 0.0;
	if let Some(fade) = entry.fade.take() {
		opacity = fade.value(doc).unwrap_or(1.0);
		// 取消动画的同时也丢掉了删节点的 `on_finish`。
		doc.anim_cancel(fade.anim);
	}
	doc.remove_class(entry.node, "zx-layout-leaving");
	if !entry.was_inert {
		doc.remove_attr(entry.node, "inert");
	}
	let mut style = doc.style(entry.node);
	for name in ["--zx-x", "--zx-y", "--zx-w", "--zx-h"] {
		style.clear_var(name);
	}
	entry.leaving = false;
	opacity
}

/// 节点的布局位置移动了 `-by`:从画出来的地方带着速度去原来的目标。
fn slide(doc: &mut Document, node: NodeId, by: [f64; 2]) {
	if by[0].abs() < 0.01 && by[1].abs() < 0.01 {
		return;
	}
	let now = motion(doc, node);
	let spring = Curve::Spring(spring_params(Spring::MODERATE));
	// 滑行的曲线绑定着原来的起止距离,改了布局就换成弹簧。
	let curve = now.curve.map_or([spring; 2], |curve| {
		curve.map(|c| if matches!(c, Curve::Coast) { spring } else { c })
	});
	let from = [now.offset[0] + by[0], now.offset[1] + by[1]];
	travel(doc, node, from, now.velocity, now.target, curve);
}

fn fade_in(doc: &mut Document, node: NodeId, from: f32) -> Fade {
	let spring = Spring::FAST;
	// CSS 的弹簧缓动按周期与回弹描述,由 token 的刚度、阻尼换算,曲线完全一致。
	let w = f64::from(spring.stiffness).sqrt();
	let easing = TimingFunction::Spring {
		duration: (std::f64::consts::TAU / w) as f32,
		bounce:   (1.0 - f64::from(spring.damping) / (2.0 * w)).max(0.0) as f32,
	};
	let anim = doc.animate(
		node,
		vec![Keyframe::new().set(Property::Opacity, from), Keyframe::new()],
		motion::timing(spring.duration.as_secs_f64() * 1000.0, easing, Fill::Backwards),
	);
	Fade { anim, from, to: 1.0, easing }
}

#[cfg(test)]
pub(super) mod tests;
