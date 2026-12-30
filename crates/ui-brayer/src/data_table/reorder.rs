//! 表头、视图标签、Columns 菜单三处拖动排序共用的行为:4px 起拖,副本跟手,落点看指针,
//! 纵向时其余项让位,`Esc` 或指针取消放弃;可选 `Alt + 方向键`。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, EventKind, Key, NodeId, PointerButton, Tag, css::Property, css::Transform};

const THRESHOLD: f32 = 4.0;

type Items = Rc<dyn Fn(&mut Document) -> Vec<(NodeId, String)>>;
type Hook = Rc<dyn Fn(&mut Document, &str)>;
type End = Rc<dyn Fn(&mut Document)>;
type Fill = Rc<dyn Fn(&mut Document, &str, NodeId)>;
type Move = Rc<dyn Fn(&mut Document, &str, Option<String>)>;

/// 一处拖动排序的配置。
#[derive(Clone)]
pub(super) struct Reorder {
	/// 横向排列(表头、标签);否则纵向(菜单)。
	pub horizontal: bool,
	/// 只有按在带这个类的元素上才起拖。
	pub handle:     Option<&'static str>,
	/// 按在带这个 `data-part` 的元素上不起拖。
	pub ignore:     Option<&'static str>,
	/// 当前可移动的项与 id,按显示顺序。
	pub items:      Items,
	/// 落点线,绝对定位在 `container` 里。
	pub line:       Option<NodeId>,
	pub on_start:   Option<Hook>,
	pub on_end:     Option<End>,
	/// 往副本里装内容;缺省是该项的文字。
	pub ghost:      Option<Fill>,
	/// `before` 为 `None` 表示放到最后。
	pub on_move:    Move,
	/// `Alt + 方向键` 移动焦点所在项。
	pub keys:       bool,
}

struct Press {
	item:     NodeId,
	id:       String,
	pointer:  u32,
	origin:   (f32, f32),
	ghost:    Option<NodeId>,
	/// 起拖时各项的位置。
	rests:    Vec<(f32, f32, f32, f32)>,
	drop:     Option<Option<String>>,
}

fn part_is(doc: &Document, node: NodeId, part: &str) -> bool {
	doc.attr(node, "data-part").and_then(|v| v.text()).as_deref() == Some(part)
}

pub(super) fn attach(doc: &mut Document, container: NodeId, reorder: Reorder) {
	let press: Rc<RefCell<Option<Press>>> = Rc::default();
	let reorder = Rc::new(reorder);

	// 起拖前在别处松开:丢掉这次按下。
	let state = press.clone();
	let root = doc.root();
	doc.on_capture(root, EventKind::PointerUp, move |_, _| {
		let mut press = state.borrow_mut();
		if press.as_ref().is_some_and(|p| p.ghost.is_none()) {
			*press = None;
		}
	});

	let (state, options) = (press.clone(), reorder.clone());
	doc.on(container, EventKind::PointerDown, move |doc, ev| {
		if ev.button != PointerButton::Primary
			|| state.borrow().as_ref().is_some_and(|p| p.ghost.is_some())
		{
			return;
		}
		let path: Vec<NodeId> =
			doc.inclusive_ancestors(ev.target).take_while(|&n| n != container).collect();
		if let Some(ignore) = options.ignore
			&& path.iter().any(|&n| part_is(doc, n, ignore))
		{
			return;
		}
		if let Some(handle) = options.handle
			&& !path.iter().any(|&n| doc.has_class(n, handle))
		{
			return;
		}
		let items = (options.items)(doc);
		let Some((item, id)) = items.into_iter().find(|(node, _)| path.contains(node)) else {
			return;
		};
		*state.borrow_mut() = Some(Press {
			item,
			id,
			pointer: ev.pointer.id,
			origin: (ev.x, ev.y),
			ghost: None,
			rests: Vec::new(),
			drop: None,
		});
	});

	let (state, options) = (press.clone(), reorder.clone());
	doc.on(container, EventKind::PointerMove, move |doc, ev| {
		let begin = {
			let press = state.borrow();
			let Some(press) = press.as_ref() else { return };
			if press.pointer != ev.pointer.id {
				return;
			}
			if press.ghost.is_some() {
				false
			} else {
				let travel =
					if options.horizontal { ev.x - press.origin.0 } else { ev.y - press.origin.1 };
				if travel.abs() < THRESHOLD {
					return;
				}
				true
			}
		};
		if begin {
			start(doc, container, &state, &options);
		}
		ev.prevent();
		drag(doc, container, &state, &options, ev.x, ev.y);
	});

	for (kind, commit) in [(EventKind::PointerUp, true), (EventKind::PointerCancel, false)] {
		let (state, options) = (press.clone(), reorder.clone());
		doc.on(container, kind, move |doc, _| finish(doc, &state, &options, commit));
	}

	let (state, options) = (press.clone(), reorder.clone());
	doc.on_capture(container, EventKind::KeyDown, move |doc, ev| {
		if ev.key == Some(Key::Escape) && state.borrow().as_ref().is_some_and(|p| p.ghost.is_some()) {
			ev.prevent();
			ev.stop();
			finish(doc, &state, &options, false);
			return;
		}
		if !options.keys || !ev.mods.alt {
			return;
		}
		let (back, forward) =
			if options.horizontal { (Key::Left, Key::Right) } else { (Key::Up, Key::Down) };
		let key = ev.key;
		if key != Some(back) && key != Some(forward) {
			return;
		}
		ev.prevent();
		ev.stop();
		let items = (options.items)(doc);
		let Some(at) = items
			.iter()
			.position(|&(node, _)| doc.inclusive_ancestors(ev.target).any(|n| n == node))
		else {
			return;
		};
		let step: isize = if key == Some(back) { -1 } else { 1 };
		let Some(to) = at.checked_add_signed(step).filter(|&to| to < items.len()) else {
			return;
		};
		let before = if step < 0 {
			Some(items[to].1.clone())
		} else {
			items.get(at + 2).map(|(_, id)| id.clone())
		};
		(options.on_move)(doc, &items[at].1.clone(), before);
	});
}

fn start(
	doc: &mut Document,
	container: NodeId,
	state: &Rc<RefCell<Option<Press>>>,
	options: &Rc<Reorder>,
) {
	let Some((item, id)) = state.borrow().as_ref().map(|press| (press.item, press.id.clone())) else {
		return;
	};
	doc.set_pointer_capture(container);
	doc.deny_click();
	if let Some(on_start) = &options.on_start {
		on_start(doc, &id);
	}
	let rect = doc.rect(item).raw();
	let ghost = doc.create(Tag::Div);
	doc.add_class(ghost, "zx-data-table-ghost");
	doc.set_attr(ghost, "aria-hidden", "true");
	doc.set_attr(ghost, "inert", true);
	match &options.ghost {
		Some(fill) => fill(doc, &id, ghost),
		None => {
			let text = doc.text_content(item);
			doc.set_text(ghost, text.trim());
		},
	}
	doc
		.style(ghost)
		.set(Property::Left, rect.x)
		.set(Property::Top, rect.y)
		.set(Property::Width, rect.w)
		.set(Property::Height, rect.h);
	doc.append(container, ghost);
	doc.set_attr(item, "data-reorder-source", true);
	let items = (options.items)(doc);
	let rests = items
		.iter()
		.map(|&(node, _)| {
			let r = doc.rect(node).raw();
			(r.x, r.y, r.w, r.h)
		})
		.collect();
	if !options.horizontal {
		for &(node, _) in &items {
			doc.set_attr(node, "data-shifting", true);
		}
	}
	if let Some(press) = state.borrow_mut().as_mut() {
		press.ghost = Some(ghost);
		press.rests = rests;
	}
}

fn shift(doc: &mut Document, node: NodeId, y: f32) {
	if y == 0.0 {
		doc.style(node).clear(Property::Translate);
	} else {
		doc.style(node).set(Property::Translate, Transform::translate(0.0, f64::from(y)));
	}
}

fn drag(
	doc: &mut Document,
	container: NodeId,
	state: &Rc<RefCell<Option<Press>>>,
	options: &Rc<Reorder>,
	x: f32,
	y: f32,
) {
	let items = (options.items)(doc);
	let (ghost, origin, id, rests) = {
		let press = state.borrow();
		let Some(press) = press.as_ref() else { return };
		let Some(ghost) = press.ghost else { return };
		(ghost, press.origin, press.id.clone(), press.rests.clone())
	};
	let horizontal = options.horizontal;
	let bounds = doc.rect(container).raw();
	let item = rests.get(items.iter().position(|(_, each)| *each == id).unwrap_or(0)).copied();
	let Some(source) = item else { return };
	let raw = if horizontal { x - origin.0 } else { y - origin.1 };
	let (low, high) = if horizontal {
		(bounds.x - source.0, bounds.x + bounds.w - (source.0 + source.2))
	} else {
		(bounds.y - source.1, bounds.y + bounds.h - (source.1 + source.3))
	};
	let offset = raw.clamp(low.min(0.0), high.max(0.0));
	let (dx, dy) = if horizontal { (offset, 0.0) } else { (0.0, offset) };
	doc.style(ghost).set(Property::Translate, Transform::translate(f64::from(dx), f64::from(dy)));

	let position = if horizontal { x } else { y };
	let next = rests.iter().position(|r| {
		position < if horizontal { r.0 + r.2 / 2.0 } else { r.1 + r.3 / 2.0 }
	});
	let from = items.iter().position(|(_, each)| *each == id).unwrap_or(0);
	let before = next.and_then(|at| items.get(at)).map(|(_, id)| id.clone());
	let unchanged = before.as_ref() == Some(&id)
		|| before.as_ref() == items.get(from + 1).map(|(_, id)| id);
	let drop = (!unchanged).then(|| before.clone());

	if !horizontal {
		let pitch = if rests.len() > 1 { rests[1].1 - rests[0].1 } else { source.3 };
		let to = if unchanged { from } else { next.unwrap_or(items.len()) };
		for (index, &(node, _)) in items.iter().enumerate() {
			let step = if index > from && index < to {
				-pitch
			} else if index < from && index >= to {
				pitch
			} else {
				0.0
			};
			shift(doc, node, step);
		}
	}

	if let Some(line) = options.line {
		let anchor = next.or_else(|| items.len().checked_sub(1)).and_then(|at| rests.get(at));
		match (drop.is_some(), anchor) {
			(true, Some(&(ax, ay, aw, ah))) => {
				let base = doc.rect(container).raw();
				if horizontal {
					let edge = if next.is_some() { ax } else { ax + aw };
					let mut style = doc.style(line);
					style
						.set(Property::Left, edge.clamp(bounds.x, bounds.x + bounds.w) - base.x - 1.0)
						.set(Property::Top, ay - base.y)
						.set(Property::Height, ah.max(bounds.y + bounds.h - ay));
				} else {
					let edge = if next.is_some() { ay } else { ay + ah };
					doc
						.style(line)
						.set(Property::Top, edge - base.y - 1.0)
						.set(Property::Left, ax - base.x)
						.set(Property::Width, aw);
				}
				doc.set_attr(line, "data-shown", true);
			},
			_ => doc.remove_attr(line, "data-shown"),
		}
	}
	if let Some(press) = state.borrow_mut().as_mut() {
		press.drop = drop;
	}
}

fn finish(
	doc: &mut Document,
	state: &Rc<RefCell<Option<Press>>>,
	options: &Rc<Reorder>,
	commit: bool,
) {
	let Some(press) = state.borrow_mut().take() else { return };
	let Some(ghost) = press.ghost else { return };
	doc.remove(ghost);
	doc.remove_attr(press.item, "data-reorder-source");
	if let Some(line) = options.line {
		doc.remove_attr(line, "data-shown");
	}
	if !options.horizontal {
		for (node, _) in (options.items)(doc) {
			doc.remove_attr(node, "data-shifting");
			shift(doc, node, 0.0);
		}
	}
	if let Some(on_end) = &options.on_end {
		on_end(doc);
	}
	if commit && let Some(before) = press.drop {
		(options.on_move)(doc, &press.id, before);
	}
}
