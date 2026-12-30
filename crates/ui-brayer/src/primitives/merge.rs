//! 相邻的选中项合并成一整块底色。
//!
//! 选中项带 `data-selected`。中间一项选中后两段合并:上下两半向它的中线靠拢、内角拉直,到位后换成
//! 一整块;取消中间一项则反过来从中线分开。只处理纵向列表。

use std::{
	cell::RefCell,
	collections::{HashMap, HashSet},
	rc::Rc,
};

use brayer::ui::{Document, NodeId, TimerId};

use super::{
	Tier,
	place::{self, Area},
	presence, resize,
};

/// 合并时内角比边缘晚一档 `fast` 拉直(样式里同样是 `--zx-enter-fast`)。
const CORNER_DELAY_MS: f64 = 80.0;

/// 哪一边的两个角是直的。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flat {
	None,
	Top,
	Bottom,
}

struct Block {
	node:         NodeId,
	target:       Option<(Area, Flat)>,
	/// 刚从中线分开、还停在半块上:下一次摆放要播动画。
	unfolding:    bool,
	moving_until: f64,
}

/// 进行中的合并:`ghost` 是被吸收那段的下半块,`gap` 是让两段接上的项。
struct Merging {
	ghost: NodeId,
	gap:   NodeId,
	timer: Option<TimerId>,
}

struct Run {
	id:    u32,
	start: usize,
	end:   usize,
	items: Vec<NodeId>,
}

#[derive(Default)]
struct State {
	items:     Vec<NodeId>,
	watched:   HashSet<NodeId>,
	runs:      Vec<Run>,
	ids:       HashMap<NodeId, u32>,
	next_id:   u32,
	blocks:    HashMap<u32, Block>,
	merges:    HashMap<u32, Merging>,
	classes:   Vec<String>,
	fast:      bool,
	snap:      bool,
	scheduled: bool,
}

struct Inner {
	container: NodeId,
	marker:    NodeId,
	state:     RefCell<State>,
}

/// 见模块文档。克隆得到同一组色块的另一个句柄。
#[derive(Clone)]
pub struct Merge(Rc<Inner>);

impl Merge {
	/// 给 `container` 装上合并背景。和 [`super::Highlight`] 同用时后装它,色块才在高亮下面。
	pub fn attach(doc: &mut Document, container: NodeId) -> Self {
		doc.add_class(container, "zx-highlight-list");
		let marker = place::decoration(doc, container, "zx-merge-marker");
		let inner = Rc::new(Inner { container, marker, state: RefCell::default() });
		let this = inner.clone();
		resize::watch(doc, container, move |doc| this.relayout(doc));
		Self(inner)
	}

	/// 拖选时用:色块走 `fast`,内角不延后,免得落后指针一项。
	#[must_use]
	pub fn fast(self) -> Self {
		self.0.state.borrow_mut().fast = true;
		self
	}

	/// 给色块(包括以后创建的)加类名,用来改颜色或圆角。
	pub fn add_class(&self, doc: &mut Document, class: &str) {
		let mut state = self.0.state.borrow_mut();
		state.classes.push(class.to_owned());
		for block in state.blocks.values() {
			doc.add_class(block.node, class);
		}
	}

	/// 按显示顺序给出全部选项。选中状态或选项列表变化后调用。
	pub fn update(&self, doc: &mut Document, items: &[NodeId]) {
		let fresh: Vec<NodeId> = {
			let mut state = self.0.state.borrow_mut();
			state.items.clear();
			state.items.extend_from_slice(items);
			state.watched.retain(|&n| doc.contains(n));
			state.ids.retain(|&n, _| doc.contains(n));
			items.iter().copied().filter(|&n| state.watched.insert(n)).collect()
		};
		for item in fresh {
			let this = self.0.clone();
			resize::watch(doc, item, move |doc| this.relayout(doc));
		}
		self.0.schedule(doc);
	}

	/// 选项换了位置而尺寸没变(重排)时调用:直接到位。尺寸变化会自动处理。
	pub fn refresh(&self, doc: &mut Document) {
		self.0.relayout(doc);
	}
}

impl Inner {
	fn relayout(self: &Rc<Self>, doc: &mut Document) {
		self.state.borrow_mut().snap = true;
		self.schedule(doc);
	}

	fn schedule(self: &Rc<Self>, doc: &mut Document) {
		let mut state = self.state.borrow_mut();
		if state.scheduled {
			return;
		}
		state.scheduled = true;
		let this = self.clone();
		doc.after_layout(self.container, move |doc| this.apply(doc));
	}

	fn create(&self, doc: &mut Document, state: &State) -> Block {
		let node = place::decoration(doc, self.container, "zx-merge-block");
		for class in &state.classes {
			doc.add_class(node, class);
		}
		if state.fast {
			doc.add_class(node, "zx-merge-fast");
		}
		doc.set_attr(node, "data-zx-tier", Tier::Moderate.as_str());
		doc.set_attr(node, "data-state", "on");
		Block { node, target: None, unfolding: false, moving_until: 0.0 }
	}

	fn apply(self: &Rc<Self>, doc: &mut Document) {
		let mut guard = self.state.borrow_mut();
		let state = &mut *guard;
		state.scheduled = false;
		let snap = std::mem::take(&mut state.snap);

		// 没有布局盒(被过滤掉)的项不参与分段。
		let mut items = Vec::with_capacity(state.items.len());
		let mut areas = Vec::with_capacity(state.items.len());
		for &item in &state.items {
			if let Some(area) = place::measure(doc, self.marker, item, self.container) {
				items.push(item);
				areas.push(area);
			}
		}
		// 整个列表还没量出来:等尺寸回调再来。
		if items.is_empty() && state.items.iter().any(|&n| doc.is_attached(n)) {
			return;
		}

		let index: HashMap<NodeId, usize> = items.iter().enumerate().map(|(i, &n)| (n, i)).collect();
		// 上一轮的段换算到当前下标,增删项后仍能认出合并与分开。
		let previous: Vec<Run> = std::mem::take(&mut state.runs)
			.into_iter()
			.filter_map(|old| {
				let mut present = old.items.iter().filter_map(|n| index.get(n).copied());
				let start = present.next()?;
				let end = present.next_back().unwrap_or(start);
				Some(Run { start, end, ..old })
			})
			.collect();
		let next = group(doc, &items, &mut state.ids, &mut state.next_id);

		// 失效的合并:中间项又被取消时,留下的下半块正好给分出来的下段接着用。
		let mut spare: HashMap<NodeId, NodeId> = HashMap::new();
		let stale: Vec<u32> = state
			.merges
			.iter()
			.filter(|(survivor, merge)| {
				!index.get(&merge.gap).is_some_and(|&gap| {
					next.iter()
						.any(|run| run.id == **survivor && gap > run.start && gap < run.end)
				})
			})
			.map(|(&survivor, _)| survivor)
			.collect();
		for survivor in stale {
			if let Some(merge) = state.merges.remove(&survivor) {
				if let Some(timer) = merge.timer {
					doc.cancel_timer_for(self.container, timer);
				}
				spare.insert(merge.gap, merge.ghost);
			}
		}

		// 合并:两段旧的落进一段新的。
		for run in &next {
			let Some((upper, lower, gap)) = bridge(run, &previous) else {
				continue;
			};
			let other = if run.id == upper.id {
				lower.id
			} else if run.id == lower.id {
				upper.id
			} else {
				continue;
			};
			if let Some(ghost) = state.blocks.remove(&other) {
				let merge = Merging { ghost: ghost.node, gap: items[gap], timer: None };
				state.merges.insert(run.id, merge);
			}
		}

		// 分开:一段旧的裂成两段新的,先在接缝处摆成两半,下一帧各自走向自己的位置。
		let mut split: HashSet<u32> = HashSet::new();
		for old in &previous {
			let Some((upper, lower, gap)) = bridge(old, &next) else {
				continue;
			};
			if !state.blocks.contains_key(&upper.id) || state.blocks.contains_key(&lower.id) {
				continue;
			}
			if let Some(node) = spare.remove(&items[gap]) {
				let block = Block { node, target: None, unfolding: true, moving_until: 0.0 };
				state.blocks.insert(lower.id, block);
				continue;
			}
			let whole = span(&areas, upper.start, lower.end);
			let middle = areas[gap].y + areas[gap].h / 2.0;
			let mut half = self.create(doc, state);
			place_block(doc, &mut half, lower_half(whole, middle), Flat::Top, true);
			half.unfolding = true;
			state.blocks.insert(lower.id, half);
			if let Some(block) = state.blocks.get_mut(&upper.id) {
				place_block(doc, block, upper_half(whole, middle), Flat::Bottom, true);
				block.unfolding = true;
			}
			split.extend([upper.id, lower.id]);
		}
		for node in spare.into_values() {
			doc.remove(node);
		}

		let now = doc.now;
		let duration = if state.fast { Tier::Fast } else { Tier::Moderate }.spring().duration;
		let until = now + duration.as_secs_f64() * 1000.0;
		for run in &next {
			if split.contains(&run.id) {
				continue;
			}
			let rect = span(&areas, run.start, run.end);
			if !state.blocks.contains_key(&run.id) {
				let mut block = self.create(doc, state);
				place_block(doc, &mut block, rect, Flat::None, true);
				state.blocks.insert(run.id, block);
				continue;
			}
			let Some(block) = state.blocks.get_mut(&run.id) else {
				continue;
			};
			if let Some(merge) = state.merges.get_mut(&run.id) {
				let gap = areas[index[&merge.gap]];
				let middle = gap.y + gap.h / 2.0;
				place_block(doc, block, upper_half(rect, middle), Flat::Bottom, snap);
				let mut ghost = Block {
					node:         merge.ghost,
					target:       None,
					unfolding:    false,
					moving_until: 0.0,
				};
				place_block(doc, &mut ghost, lower_half(rect, middle), Flat::Top, snap);
				if merge.timer.is_none() {
					let delay = if state.fast { 0.0 } else { CORNER_DELAY_MS };
					let wait = if doc.reduced_motion { 0.0 } else { until - now + delay };
					let this = self.clone();
					let id = run.id;
					merge.timer =
						Some(doc.after_for(self.container, wait, move |doc| this.join(doc, id, rect)));
				}
				continue;
			}
			if block.unfolding {
				block.unfolding = false;
				block.moving_until = until;
				place_block(doc, block, rect, Flat::None, snap);
				continue;
			}
			// 停着不动时的布局变化直接到位;选中范围变了或仍在动画中走过渡。
			if block.target == Some((rect, Flat::None)) {
				continue;
			}
			let reshaped = previous
				.iter()
				.find(|old| old.id == run.id)
				.is_none_or(|old| old.items != run.items);
			let glide = !snap && (reshaped || now < block.moving_until);
			if glide {
				block.moving_until = until;
			}
			place_block(doc, block, rect, Flat::None, !glide);
		}

		let live: HashSet<u32> = next.iter().map(|run| run.id).collect();
		state.blocks.retain(|id, block| {
			let keep = live.contains(id);
			if !keep {
				let node = block.node;
				presence::exit(doc, node, move |doc| doc.remove(node));
			}
			keep
		});
		state.runs = next;

		if !split.is_empty() && !state.scheduled {
			state.scheduled = true;
			let this = self.clone();
			// 等半块画出一帧再走,否则过渡没有起点。
			doc.after_for(self.container, 1.0, move |doc| {
				this.state.borrow_mut().scheduled = false;
				this.schedule(doc);
			});
		}
	}

	/// 两半已经拼出整块,换成一块时画面不动。
	fn join(&self, doc: &mut Document, id: u32, rect: Area) {
		let mut state = self.state.borrow_mut();
		let Some(merge) = state.merges.remove(&id) else {
			return;
		};
		doc.remove(merge.ghost);
		if let Some(block) = state.blocks.get_mut(&id) {
			place_block(doc, block, rect, Flat::None, true);
		}
	}
}

fn place_block(doc: &mut Document, block: &mut Block, area: Area, flat: Flat, snap: bool) {
	block.target = Some((area, flat));
	place::put(doc, block.node, area, snap);
	match flat {
		Flat::None => doc.remove_attr(block.node, "data-zx-flat"),
		Flat::Top => doc.set_attr(block.node, "data-zx-flat", "top"),
		Flat::Bottom => doc.set_attr(block.node, "data-zx-flat", "bottom"),
	}
}

fn group(
	doc: &Document,
	items: &[NodeId],
	ids: &mut HashMap<NodeId, u32>,
	next_id: &mut u32,
) -> Vec<Run> {
	let mut runs: Vec<Run> = Vec::new();
	let mut open = false;
	for (i, &item) in items.iter().enumerate() {
		if !doc.attr(item, "data-selected").is_some_and(|v| v.text().is_some()) {
			open = false;
			continue;
		}
		if !open {
			runs.push(Run { id: 0, start: i, end: i, items: Vec::new() });
			open = true;
		}
		if let Some(run) = runs.last_mut() {
			run.end = i;
			run.items.push(item);
		}
	}
	// 一段沿用它第一个旧项的 id;被靠前的段占用了就换新的(分开后上段保留)。
	let mut used = HashSet::new();
	for run in &mut runs {
		let kept = run
			.items
			.iter()
			.filter_map(|n| ids.get(n).copied())
			.find(|id| !used.contains(id));
		run.id = kept.unwrap_or_else(|| {
			*next_id += 1;
			*next_id
		});
		used.insert(run.id);
		for &item in &run.items {
			ids.insert(item, run.id);
		}
	}
	runs
}

/// `outer` 里恰好含两段且只隔一项时返回它们与中间那项的下标。
fn bridge<'a>(outer: &Run, inner: &'a [Run]) -> Option<(&'a Run, &'a Run, usize)> {
	let mut inside = inner
		.iter()
		.filter(|run| run.start >= outer.start && run.end <= outer.end);
	let (upper, lower) = (inside.next()?, inside.next()?);
	if inside.next().is_some() || lower.start != upper.end + 2 {
		return None;
	}
	Some((upper, lower, upper.end + 1))
}

fn span(areas: &[Area], start: usize, end: usize) -> Area {
	let (first, last) = (areas[start], areas[end]);
	Area {
		x: first.x.min(last.x),
		y: first.y,
		w: first.w.max(last.w),
		h: last.y + last.h - first.y,
	}
}

fn upper_half(whole: Area, middle: f32) -> Area {
	Area { h: middle - whole.y, ..whole }
}

fn lower_half(whole: Area, middle: f32) -> Area {
	Area { y: middle, h: whole.y + whole.h - middle, ..whole }
}
