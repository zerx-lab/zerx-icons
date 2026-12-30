use std::{cell::RefCell, rc::Rc};

use brayer::{
	kit::motion::fling::{self, VelocityTracker},
	ui::{
		EventKind, InputEvent, Key, Modifiers, NodeId, Physical, Pointer, PointerButton,
		PointerType, css::Property,
	},
};

use super::*;
use crate::primitives::layout::{Layout, tests::Stage};

const TOUCH: Pointer = Pointer { kind: PointerType::Touch, id: 7, ..Pointer::MOUSE };

/// 回调与点击按发生顺序记下来。
#[derive(Clone, Default)]
struct Log(Rc<RefCell<Vec<(&'static str, f32)>>>);

impl Log {
	fn push(&self, what: &'static str, value: f32) {
		self.0.borrow_mut().push((what, value));
	}

	fn of(&self, what: &str) -> Vec<f32> {
		self
			.0
			.borrow()
			.iter()
			.filter(|(w, _)| *w == what)
			.map(|&(_, v)| v)
			.collect()
	}
}

fn send(stage: &mut Stage, event: InputEvent) {
	stage.doc.handle_input(event);
}

fn down_with(stage: &mut Stage, pointer: Pointer, x: f32, y: f32) {
	send(stage, InputEvent::PointerDown {
		x,
		y,
		button: PointerButton::Primary,
		clicks: 1,
		pointer,
		mods: Modifiers::default(),
	});
}

fn move_with(stage: &mut Stage, pointer: Pointer, x: f32, y: f32) {
	send(stage, InputEvent::PointerMove { x, y, pointer, mods: Modifiers::default() });
}

fn down(stage: &mut Stage, x: f32, y: f32) {
	down_with(stage, Pointer::MOUSE, x, y);
}

fn mv(stage: &mut Stage, x: f32, y: f32) {
	move_with(stage, Pointer::MOUSE, x, y);
}

fn up(stage: &mut Stage, x: f32, y: f32) {
	send(stage, InputEvent::PointerUp {
		x,
		y,
		button: PointerButton::Primary,
		pointer: Pointer::MOUSE,
		mods: Modifiers::default(),
	});
}

fn escape(stage: &mut Stage) {
	send(stage, InputEvent::KeyDown {
		key:      Key::Escape,
		mods:     Modifiers::default(),
		repeat:   false,
		physical: Physical::default(),
	});
}

/// 在 (100, 100) 的 100×100 方块。
fn square(options: DragOptions) -> (Stage, NodeId, Drag, Log) {
	let mut stage = Stage::new();
	let body = stage.doc.body();
	let node = stage.div(body, "box");
	let log = Log::default();
	let (release, cancel, click) = (log.clone(), log.clone(), log.clone());
	let drag = Drag::attach(
		&mut stage.doc,
		node,
		options
			.on_release(move |_, to| release.push("release", to.x))
			.on_cancel(move |_| cancel.push("cancel", 0.0)),
	);
	stage
		.doc
		.on(node, EventKind::Click, move |_, _| click.push("click", 0.0));
	stage.frame(16.0);
	(stage, node, drag, log)
}

/// 按住中心向右匀速拖 `distance`,每 8ms 走 8px(1000px/s),停在最后一步、不松手。
fn drag_right(stage: &mut Stage, distance: u16) {
	down(stage, 150.0, 150.0);
	for step in 1..=distance / 8 {
		stage.run(8.0);
		mv(stage, 150.0 + f32::from(step * 8), 150.0);
	}
}

#[test]
fn a_click_below_the_start_distance_still_clicks_and_above_does_not() {
	let (mut stage, node, drag, log) = square(DragOptions::default());
	down(&mut stage, 150.0, 150.0);
	mv(&mut stage, 153.0, 150.0);
	assert!(!drag.active());
	assert_eq!(stage.x(node), 100.0);
	up(&mut stage, 153.0, 150.0);
	assert_eq!(log.of("click").len(), 1);
	assert!(log.of("release").is_empty());

	down(&mut stage, 150.0, 150.0);
	mv(&mut stage, 155.0, 150.0);
	assert!(drag.active());
	// 补上已走的距离,抓取点在指针下。
	assert_eq!(stage.x(node), 105.0);
	up(&mut stage, 155.0, 150.0);
	assert_eq!(log.of("click").len(), 1);
	assert_eq!(log.of("release").len(), 1);
}

#[test]
fn touch_starts_at_eight_pixels() {
	let (mut stage, _, drag, _) = square(DragOptions::default());
	down_with(&mut stage, TOUCH, 150.0, 150.0);
	move_with(&mut stage, TOUCH, 157.0, 150.0);
	assert!(!drag.active());
	move_with(&mut stage, TOUCH, 158.0, 150.0);
	assert!(drag.active());
}

#[test]
fn one_axis_ignores_the_other() {
	let (mut stage, node, drag, _) = square(DragOptions::default().axis(Axis::X));
	down(&mut stage, 150.0, 150.0);
	mv(&mut stage, 150.0, 190.0);
	assert!(!drag.active());
	mv(&mut stage, 180.0, 190.0);
	assert_eq!((stage.x(node), stage.y(node)), (130.0, 100.0));
}

#[test]
fn a_throw_picks_the_snap_nearest_to_where_it_would_land() {
	let options = || DragOptions::default().snap_x([0.0, 100.0, 600.0]);
	let (mut stage, node, _, log) = square(options());
	drag_right(&mut stage, 64);
	up(&mut stage, 214.0, 150.0);
	// 松手处离 100 最近,滑行落点在 560 左右。
	assert_eq!(log.of("release"), [600.0]);
	stage.run(1000.0);
	assert_eq!(stage.x(node), 700.0);

	// 停住超过 40ms 再松手:速度为 0,取离当前位置最近的。
	let (mut stage, node, _, log) = square(options());
	drag_right(&mut stage, 64);
	stage.run(48.0);
	up(&mut stage, 214.0, 150.0);
	assert_eq!(log.of("release"), [100.0]);
	stage.run(1000.0);
	assert_eq!(stage.x(node), 200.0);
}

#[test]
fn the_first_frame_after_release_keeps_the_release_velocity() {
	// 弹簧停靠与自然滑行各一次。
	for options in [DragOptions::default().snap_x([0.0, 100.0]), DragOptions::default()] {
		let (mut stage, node, ..) = square(options);
		drag_right(&mut stage, 64);
		let at = stage.x(node);
		assert_eq!(at, 164.0);
		up(&mut stage, 214.0, 150.0);
		assert_eq!(stage.x(node), at);
		stage.frame(4.0);
		stage.frame(4.0);
		let moved = stage.x(node) - at;
		// 1000px/s 走 8ms。
		assert!((moved - 8.0).abs() < 1.5, "{moved}");
	}
}

#[test]
fn a_free_throw_coasts_to_the_projected_point() {
	let (mut stage, node, _, log) = square(DragOptions::default());
	drag_right(&mut stage, 64);
	up(&mut stage, 214.0, 150.0);
	let to = log.of("release")[0];
	let expected = fling::project(64.0, 1000.0) as f32;
	assert!((to - expected).abs() < 2.0, "{to} vs {expected}");
	stage.run(4000.0);
	assert!((stage.x(node) - 100.0 - to).abs() < 0.01);
}

#[test]
fn grabbing_again_mid_flight_does_not_jump() {
	let (mut stage, node, drag, log) = square(DragOptions::default().snap_x([0.0, 300.0]));
	drag_right(&mut stage, 64);
	up(&mut stage, 214.0, 150.0);
	stage.run(30.0);
	let at = stage.x(node);
	assert!(at > 170.0 && at < 390.0, "{at}");
	down(&mut stage, at + 20.0, 150.0);
	assert!((stage.x(node) - at).abs() < 0.5);
	let held = stage.x(node);
	stage.run(100.0);
	assert_eq!(stage.x(node), held, "stops where it was caught");
	mv(&mut stage, at + 30.0, 150.0);
	assert!(drag.active());
	assert!((stage.x(node) - held - 10.0).abs() < 0.5);
	assert!(log.of("click").is_empty());
}

#[test]
fn catching_and_letting_go_is_a_release_not_a_click() {
	let (mut stage, node, _, log) = square(DragOptions::default().snap_x([0.0, 300.0]));
	drag_right(&mut stage, 64);
	up(&mut stage, 214.0, 150.0);
	stage.run(8.0);
	let at = stage.x(node);
	assert!(at > 164.0 && at < 250.0, "{at}");
	down(&mut stage, at + 20.0, 150.0);
	up(&mut stage, at + 20.0, 150.0);
	assert_eq!(log.of("release"), [300.0, 0.0]);
	assert!(log.of("click").is_empty());
	stage.run(1000.0);
	assert_eq!(stage.x(node), 100.0);
}

#[test]
fn escape_returns_to_the_start_and_reports_cancel_only() {
	let (mut stage, node, drag, log) = square(DragOptions::default().snap_x([0.0, 300.0]));
	drag_right(&mut stage, 80);
	escape(&mut stage);
	assert!(!drag.active());
	mv(&mut stage, 300.0, 150.0);
	up(&mut stage, 300.0, 150.0);
	stage.run(1000.0);
	assert_eq!(stage.x(node), 100.0);
	assert_eq!(log.of("cancel").len(), 1);
	assert!(log.of("release").is_empty());
	assert!(log.of("click").is_empty());
}

#[test]
fn a_taken_pointer_and_a_blurred_window_cancel() {
	for blur in [false, true] {
		let (mut stage, node, _, log) = square(DragOptions::default());
		if blur {
			drag_right(&mut stage, 40);
			send(&mut stage, InputEvent::WindowFocus(false));
		} else {
			down_with(&mut stage, TOUCH, 150.0, 150.0);
			move_with(&mut stage, TOUCH, 190.0, 150.0);
			send(&mut stage, InputEvent::PointerCancel { id: TOUCH.id });
		}
		stage.run(1000.0);
		assert_eq!(stage.x(node), 100.0, "blur: {blur}");
		assert_eq!(log.of("cancel").len(), 1);
		assert!(log.of("release").is_empty());
	}
}

#[test]
fn reduced_motion_tracks_the_pointer_and_lands_at_once() {
	let (mut stage, node, ..) = square(DragOptions::default().snap_x([0.0, 300.0]));
	stage.doc.set_reduced_motion(true);
	drag_right(&mut stage, 64);
	assert_eq!(stage.x(node), 164.0);
	up(&mut stage, 214.0, 150.0);
	assert_eq!(stage.x(node), 400.0);
	assert_eq!(stage.progress(node, Property::Translate), None);
}

#[test]
fn past_the_bounds_it_resists_and_settles_back_on_the_boundary() {
	// 范围长 100;范围为 0 时用物体自身的长度,这里也是 100。
	for (max, edge) in [(100.0, 100.0), (0.0, 0.0)] {
		let (mut stage, node, _, log) = square(DragOptions::default().bounds_x(0.0, max));
		down(&mut stage, 150.0, 150.0);
		mv(&mut stage, 150.0 + max + 100.0, 150.0);
		let shown = 100.0 + edge + (1.0 - 1.0 / (100.0 * 0.55 / 100.0 + 1.0)) * 100.0;
		assert!((stage.x(node) - shown).abs() < 0.01, "{} vs {shown}", stage.x(node));
		stage.run(100.0);
		up(&mut stage, 150.0 + max + 100.0, 150.0);
		assert_eq!(log.of("release"), [edge]);
		stage.run(100.0);
		// 半路接住:越界的位置经过阻力公式反算,不会跳。
		let at = stage.x(node);
		down(&mut stage, at + 20.0, 150.0);
		mv(&mut stage, at + 20.0, 160.0);
		assert!((stage.x(node) - at).abs() < 0.5, "{} vs {at}", stage.x(node));
		up(&mut stage, at + 20.0, 160.0);
		stage.run(1000.0);
		assert!((stage.x(node) - 100.0 - edge).abs() < 0.01);
	}
}

/// 框架里实现的那几个数值要和规范一致。
#[test]
fn the_framework_matches_the_drag_numbers() {
	let expected = (1.0 - 1.0 / (RUBBER * 30.0 / 200.0 + 1.0)) * 200.0;
	assert_eq!(fling::rubber_band(30.0, 200.0), expected);
	let mut tracker = VelocityTracker::default();
	tracker.add(0.0, 0.0, 0.0);
	// 超出取样窗口的这一段很慢,不该算进去。
	tracker.add(SAMPLE_WINDOW_MS, 1.0, 0.0);
	tracker.add(SAMPLE_WINDOW_MS + 1.0, 2.0, 0.0);
	tracker.add(SAMPLE_WINDOW_MS * 2.0 + 1.0, 202.0, 0.0);
	assert!((tracker.velocity(SAMPLE_WINDOW_MS * 2.0 + 1.0).x - 2000.0).abs() < 1.0);
	let last = SAMPLE_WINDOW_MS * 2.0 + 1.0;
	assert_ne!(tracker.velocity(last + PAUSE_MS).x, 0.0);
	assert_eq!(tracker.velocity(last + PAUSE_MS + 1.0).x, 0.0);
	tracker.add(last + 1.0, 1000.0, 0.0);
	assert!((tracker.velocity(last + 1.0).x - MAX_SPEED).abs() < 1e-6);
}

/// 四项列表,第一项可拖着排序。返回当前顺序。
fn sortable() -> (Stage, NodeId, Layout, Vec<NodeId>, Rc<RefCell<Vec<usize>>>) {
	let mut stage = Stage::new();
	let (container, layout, items) = stage.list(4);
	let nodes: Vec<NodeId> = items.iter().map(|i| i.node).collect();
	let order = Rc::new(RefCell::new(vec![0_usize, 1, 2, 3]));
	let node = nodes[0];
	let (list, current, last) = (layout.clone(), order.clone(), RefCell::new(0.0_f32));
	Drag::attach(
		&mut stage.doc,
		node,
		DragOptions::default()
			.axis(Axis::Y)
			.snap_y([0.0])
			.on_move(move |doc, _| {
				let drawn = doc.rect(node).raw();
				let moved = drawn.y - last.replace(drawn.y);
				let mut order = current.borrow_mut();
				let slots: Vec<(f32, f32)> = order
					.iter()
					.map(|&key| {
						let slot = list.slot(doc, items[key].node);
						(slot.y, slot.h)
					})
					.collect();
				let index = order.iter().position(|&key| key == 0).expect("dragged");
				let to = reorder_index(&slots, index, (drawn.y, drawn.h), moved);
				if to != index {
					let key = order.remove(index);
					order.insert(to, key);
					let next: Vec<_> = order.iter().map(|&key| items[key]).collect();
					list.set(doc, &next);
				}
			}),
	);
	(stage, container, layout, nodes, order)
}

#[test]
fn reordering_while_dragging_keeps_the_item_under_the_pointer() {
	let (mut stage, container, _, nodes, order) = sortable();
	down(&mut stage, 10.0, 20.0);
	for step in 1..=20_u8 {
		stage.run(16.0);
		let y = 20.0 + f32::from(step) * 5.0;
		mv(&mut stage, 10.0, y);
		assert_eq!(stage.y(nodes[0]), y - 20.0, "step {step}");
		stage.frame(4.0);
		assert_eq!(stage.y(nodes[0]), y - 20.0, "step {step}, next frame");
	}
	assert_eq!(*order.borrow(), [1, 2, 0, 3]);
	assert_eq!(stage.doc.children(container), [nodes[1], nodes[2], nodes[0], nodes[3]]);
	up(&mut stage, 10.0, 120.0);
	assert_eq!(stage.y(nodes[0]), 100.0, "no jump on release");
	stage.run(1000.0);
	assert_eq!(nodes.iter().map(|&n| stage.y(n)).collect::<Vec<_>>(), [80.0, 0.0, 40.0, 120.0]);
}

#[test]
fn reordering_a_settling_item_carries_it_to_its_new_slot() {
	let (mut stage, _, layout, nodes, _) = sortable();
	down(&mut stage, 10.0, 20.0);
	mv(&mut stage, 10.0, 35.0);
	up(&mut stage, 10.0, 35.0);
	stage.run(8.0);
	let before = stage.y(nodes[0]);
	let items: Vec<_> = [1, 2, 3, 0]
		.into_iter()
		.map(|key| crate::primitives::layout::LayoutItem::new(key as u64, nodes[key]))
		.collect();
	layout.set(&mut stage.doc, &items);
	assert!((stage.y(nodes[0]) - before).abs() < 0.5);
	stage.run(1000.0);
	assert_eq!(stage.y(nodes[0]), 120.0);
}

#[test]
fn cancelling_a_reorder_returns_to_the_start() {
	let (mut stage, _, _, nodes, order) = sortable();
	down(&mut stage, 10.0, 20.0);
	for step in 1..=10_u8 {
		stage.run(16.0);
		mv(&mut stage, 10.0, 20.0 + f32::from(step) * 5.0);
	}
	assert_ne!(*order.borrow(), [0, 1, 2, 3]);
	escape(&mut stage);
	stage.run(1000.0);
	// 这个例子没在 `on_cancel` 里恢复顺序:停在现在的空位上。
	assert_eq!(stage.y(nodes[0]), 40.0);
}

#[test]
fn scrolling_during_a_drag_keeps_the_item_under_the_pointer() {
	let (mut stage, container, _, nodes, _) = sortable();
	stage.doc.set_style(container, "overflow: auto; height: 80px");
	stage.frame(16.0);
	down(&mut stage, 10.0, 20.0);
	mv(&mut stage, 10.0, 30.0);
	assert_eq!(stage.y(nodes[0]), 10.0);
	stage.doc.set_scroll(container, 0.0, 30.0);
	stage.frame(16.0);
	assert_eq!(stage.y(nodes[0]), 10.0);
}

#[test]
fn reorder_index_only_looks_the_way_it_moves() {
	let slots = [(0.0, 40.0), (40.0, 40.0), (80.0, 40.0), (120.0, 40.0)];
	// 后缘越过后一项中线才换,一步可以跨多项。
	assert_eq!(reorder_index(&slots, 0, (19.0, 40.0), 1.0), 0);
	assert_eq!(reorder_index(&slots, 0, (21.0, 40.0), 1.0), 1);
	assert_eq!(reorder_index(&slots, 0, (101.0, 40.0), 1.0), 3);
	// 往前看前缘。
	assert_eq!(reorder_index(&slots, 2, (61.0, 40.0), -1.0), 2);
	assert_eq!(reorder_index(&slots, 2, (59.0, 40.0), -1.0), 1);
	// 不动或反方向不换。
	assert_eq!(reorder_index(&slots, 0, (101.0, 40.0), 0.0), 0);
	assert_eq!(reorder_index(&slots, 0, (101.0, 40.0), -1.0), 0);
}
