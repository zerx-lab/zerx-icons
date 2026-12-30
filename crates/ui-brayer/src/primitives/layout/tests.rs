use brayer::ui::{Document, NodeId, Tag, css::Property};

use super::{Layout, LayoutItem};

const CSS: &str = "
	body { margin: 0 }
	.wrap { padding-top: 0 }
	.list { display: flex; flex-direction: column; width: 200px; height: 300px }
	.item { height: 40px; flex: none }
	.box { position: absolute; left: 100px; top: 100px; width: 100px; height: 100px }
";

/// 裸 `Document` 加它自己的时钟。
pub(in crate::primitives) struct Stage {
	pub doc: Document,
	pub now: f64,
}

impl Stage {
	pub fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(600.0, 600.0, 1.0);
		assert!(doc.add_sheet("test", CSS).is_empty());
		let mut stage = Self { doc, now: 0.0 };
		stage.frame(0.0);
		stage
	}

	/// 走一帧,顺序同窗口的 `update`。
	pub fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	/// 按 120Hz 走过 `ms`。
	pub fn run(&mut self, ms: f64) {
		let end = self.now + ms;
		while self.now < end - 1e-6 {
			self.frame((end - self.now).min(1000.0 / 120.0));
		}
	}

	pub fn div(&mut self, parent: NodeId, class: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.add_class(node, class);
		self.doc.append(parent, node);
		node
	}

	pub fn x(&mut self, node: NodeId) -> f32 {
		self.doc.rect(node).raw().x
	}

	pub fn y(&mut self, node: NodeId) -> f32 {
		self.doc.rect(node).raw().y
	}

	/// 节点上正在跑的、动 `property` 的动画进度。
	pub fn progress(&self, node: NodeId, property: Property) -> Option<f64> {
		self
			.doc
			.animations()
			.into_iter()
			.find(|a| a.node == node && a.properties.contains(&property))
			.and_then(|a| a.progress)
	}

	/// `n` 项的列表,key 就是创建顺序。
	pub fn list(&mut self, n: u64) -> (NodeId, Layout, Vec<LayoutItem>) {
		let body = self.doc.body();
		let wrap = self.div(body, "wrap");
		let container = self.div(wrap, "list");
		let items: Vec<_> = (0..n).map(|key| self.item(key)).collect();
		let layout = Layout::attach(&mut self.doc, container, &items);
		self.frame(16.0);
		(container, layout, items)
	}

	pub fn item(&mut self, key: u64) -> LayoutItem {
		let node = self.doc.create(Tag::Div);
		self.doc.add_class(node, "item");
		LayoutItem::new(key, node)
	}
}

fn still(stage: &mut Stage) -> bool {
	stage.doc.animations().is_empty()
}

#[test]
fn first_show_does_not_animate() {
	let mut stage = Stage::new();
	let (_, _, items) = stage.list(3);
	assert!(still(&mut stage));
	for (i, item) in items.iter().enumerate() {
		assert_eq!(stage.y(item.node), 40.0 * i as f32);
	}
}

#[test]
fn reorder_slides_from_the_drawn_place() {
	let mut stage = Stage::new();
	let (_, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	layout.set(&mut stage.doc, &[c, a, b]);
	// 同一帧里画出的位置还是旧的,布局位置已经是新的。
	assert_eq!(stage.y(c.node), 80.0);
	assert_eq!(layout.slot(&mut stage.doc, c.node).y, 0.0);
	stage.run(40.0);
	let mid = stage.y(c.node);
	assert!(mid > 0.0 && mid < 80.0, "{mid}");
	stage.run(600.0);
	assert_eq!([stage.y(c.node), stage.y(a.node), stage.y(b.node)], [0.0, 40.0, 80.0]);
}

#[test]
fn retarget_midway_keeps_position_and_velocity() {
	let mut stage = Stage::new();
	let (_, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	layout.set(&mut stage.doc, &[c, a, b]);
	stage.run(1000.0 / 120.0);
	let first = stage.y(c.node);
	stage.run(1000.0 / 120.0);
	let before = stage.y(c.node);
	assert!(before < first);
	layout.set(&mut stage.doc, &[a, b, c]);
	let turned = stage.y(c.node);
	assert!((turned - before).abs() < 0.5, "jumped from {before} to {turned}");
	stage.run(1000.0 / 120.0);
	// 带着向上的速度掉头:下一帧还在往上走。速度丢了的话这一帧就直接往下了。
	let after = stage.y(c.node);
	assert!(after < turned - 1.0, "lost its speed: {turned} -> {after}");
	let mut last = after;
	for _ in 0..80 {
		stage.run(1000.0 / 120.0);
		let y = stage.y(c.node);
		assert!((y - last).abs() < 20.0, "jumped from {last} to {y}");
		last = y;
	}
	assert_eq!(last, 80.0);
}

#[test]
fn repeated_reorders_end_in_the_last_order() {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(4);
	let [a, b, c, d] = [items[0], items[1], items[2], items[3]];
	for order in [[d, c, b, a], [b, a, d, c], [a, c, b, d], [c, d, a, b], [b, d, a, c]] {
		layout.set(&mut stage.doc, &order);
		stage.run(19.0);
	}
	stage.run(600.0);
	let last = [b.node, d.node, a.node, c.node];
	assert_eq!(stage.doc.children(container), last);
	assert_eq!(last.map(|n| stage.y(n)), [0.0, 40.0, 80.0, 120.0]);
}

#[test]
fn resize_scroll_and_content_growth_do_not_animate() {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(4);
	let [a, b] = [items[0], items[1]];
	// 内容变高、容器移动、窗口缩放。
	stage.doc.set_style(a.node, "height: 70px");
	stage.frame(16.0);
	layout.set(&mut stage.doc, &items);
	assert!(still(&mut stage));
	assert_eq!(stage.y(b.node), 70.0);
	let wrap = stage.doc.parent(container).expect("wrap");
	stage.doc.set_style(wrap, "padding-top: 30px");
	stage.doc.set_viewport(300.0, 500.0, 1.0);
	stage.frame(16.0);
	assert!(still(&mut stage));
	assert_eq!(stage.y(b.node), 100.0);
	// 滚动。
	stage.doc.set_style(container, "overflow: auto; height: 80px");
	stage.frame(16.0);
	stage.doc.set_scroll(container, 0.0, 50.0);
	stage.frame(16.0);
	assert!(still(&mut stage));
	assert_eq!(stage.y(b.node), 50.0);
}

#[test]
fn a_reorder_after_scrolling_animates_only_the_reorder() {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(4);
	let [a, b, c, d] = [items[0], items[1], items[2], items[3]];
	stage.doc.set_style(container, "overflow: auto; height: 80px");
	stage.frame(16.0);
	stage.doc.set_scroll(container, 0.0, 40.0);
	stage.frame(16.0);
	layout.set(&mut stage.doc, &[a, c, b, d]);
	assert_eq!([stage.y(a.node), stage.y(b.node), stage.y(c.node)], [-40.0, 0.0, 40.0]);
	assert_eq!(stage.progress(a.node, Property::Translate), None);
	assert_eq!(stage.progress(d.node, Property::Translate), None);
}

#[test]
fn added_fades_in_place_and_removed_frees_its_place_at_once() {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	stage.doc.set_style(container, "padding: 10px; border: 2px solid red");
	stage.frame(16.0);
	let drawn = (stage.x(a.node), stage.y(a.node));
	let d = stage.item(3);
	layout.set(&mut stage.doc, &[b, c, d]);
	// 同一帧:让出的位置已经空出来,别的项开始移动,离场项原地不动且不接收输入。
	assert_eq!(layout.slot(&mut stage.doc, b.node).y, drawn.1);
	assert!(stage.progress(b.node, Property::Translate).is_some());
	assert_eq!((stage.x(a.node), stage.y(a.node)), drawn);
	assert!(stage.doc.attr(a.node, "inert").is_some());
	// 新项直接在自己的位置,只淡入。
	assert_eq!(stage.y(d.node), drawn.1 + 80.0);
	assert_eq!(stage.progress(d.node, Property::Translate), None);
	assert!(stage.progress(d.node, Property::Opacity).is_some_and(|p| p < 0.05));
	stage.run(24.0);
	assert!(stage.progress(a.node, Property::Opacity).is_some_and(|p| p > 0.2 && p < 1.0));
	assert_eq!((stage.x(a.node), stage.y(a.node)), drawn);
	stage.run(200.0);
	assert!(!stage.doc.contains(a.node));
	assert_eq!(stage.y(d.node), drawn.1 + 80.0);
}

#[test]
fn a_leaving_item_listed_again_comes_back() {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	layout.set(&mut stage.doc, &[a.leaving(), b, c]);
	stage.run(24.0);
	layout.set(&mut stage.doc, &[a, b, c]);
	assert!(stage.doc.attr(a.node, "inert").is_none());
	// 从淡到一半处接着淡入。
	assert!(stage.progress(a.node, Property::Opacity).is_some());
	stage.run(600.0);
	assert!(stage.doc.contains(a.node));
	assert_eq!(stage.doc.children(container), [a.node, b.node, c.node]);
	assert_eq!([stage.y(a.node), stage.y(b.node), stage.y(c.node)], [0.0, 40.0, 80.0]);
}

#[test]
fn reduced_motion_moves_at_once_and_still_fades() {
	let mut stage = Stage::new();
	stage.doc.set_reduced_motion(true);
	let (_, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	let d = stage.item(3);
	layout.set(&mut stage.doc, &[c, b, d]);
	assert_eq!([stage.y(c.node), stage.y(b.node), stage.y(d.node)], [0.0, 40.0, 80.0]);
	for node in [b.node, c.node, d.node] {
		assert_eq!(stage.progress(node, Property::Translate), None);
	}
	assert!(stage.progress(d.node, Property::Opacity).is_some());
	assert!(stage.doc.contains(a.node));
	stage.run(24.0);
	assert!(stage.progress(a.node, Property::Opacity).is_some_and(|p| p < 1.0));
	stage.run(200.0);
	assert!(!stage.doc.contains(a.node));
}

#[test]
fn place_never_animates() {
	let mut stage = Stage::new();
	let (_, layout, items) = stage.list(3);
	let d = stage.item(3);
	layout.place(&mut stage.doc, &[items[1], items[2], d]);
	assert!(still(&mut stage));
	assert!(!stage.doc.contains(items[0].node));
	assert_eq!(stage.y(d.node), 80.0);
}

#[test]
fn a_moving_item_is_hit_where_it_is_drawn() {
	let mut stage = Stage::new();
	let (_, layout, items) = stage.list(3);
	let [a, b, c] = [items[0], items[1], items[2]];
	layout.set(&mut stage.doc, &[c, a, b]);
	// c 的布局位置在第一行,画出来还在第三行。
	assert_eq!(stage.doc.hit_test(10.0, 100.0), Some(c.node));
}
