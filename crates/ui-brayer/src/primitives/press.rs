//! 按下反馈。
//!
//! 按下当帧设 `data-pressed`,样式只认它(不用 `:active`):移出即撤、移回再设,移出后松开不触发点击;
//! Space / Enter 按住期间同样显示。
//!
//! 要做出"每边收缩 1px",把控件的底色和边框画在 [`surface`] 上,文字与图标不动。

use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, Event, EventKind, Key, NodeId, PointerButton, Tag};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Held {
	#[default]
	No,
	Pointer,
	Key,
}

/// 让 `node` 在按下时带 `data-pressed`。
pub fn attach(doc: &mut Document, node: NodeId) {
	doc.add_class(node, "zx-press");
	let held = Rc::new(Cell::new(Held::No));

	let state = held.clone();
	doc.on(node, EventKind::PointerDown, move |doc, ev| {
		if ev.button == PointerButton::Primary && !disabled(doc, node) {
			state.set(Held::Pointer);
			doc.set_attr(node, "data-pressed", true);
		}
	});

	let state = held.clone();
	doc.on(node, EventKind::PointerMove, move |doc, ev| {
		if state.get() == Held::Pointer {
			follow(doc, node, ev);
		}
	});

	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		let state = held.clone();
		doc.on(node, kind, move |doc, _| release(doc, node, &state));
	}

	let state = held.clone();
	doc.on(node, EventKind::KeyDown, move |doc, ev| {
		// 空格不会激活链接。
		let presses = match ev.key {
			Some(Key::Enter) => true,
			Some(Key::Space) => doc.node(node).tag() != Some(Tag::A),
			_ => false,
		};
		// 子元素(比如输入框)里的回车和空格不是按压。
		if presses && ev.target == node && !ev.repeat && !disabled(doc, node) {
			state.set(Held::Key);
			doc.set_attr(node, "data-pressed", true);
		}
	});

	let state = held.clone();
	doc.on(node, EventKind::KeyUp, move |doc, ev| {
		if matches!(ev.key, Some(Key::Enter | Key::Space)) {
			release(doc, node, &state);
		}
	});

	doc.on(node, EventKind::FocusOut, move |doc, _| {
		if held.get() == Held::Key {
			release(doc, node, &held);
		}
	});
}

/// 在 `node` 里垫一层底面,按下时它每边向内缩 1px,松开后按 `press-release` 回弹。
///
/// 底面是 `node` 的第一个子元素,类名 `zx-press-surface`,圆角跟随 `node`;底色、边框与阴影写在它上面。
pub fn surface(doc: &mut Document, node: NodeId) -> NodeId {
	let surface = doc.create(Tag::Span);
	doc.add_class(surface, "zx-press-surface");
	doc.set_attr(surface, "aria-hidden", "true");
	let first = doc.children(node).first().copied();
	doc.insert_before(node, surface, first);
	surface
}

fn disabled(doc: &Document, node: NodeId) -> bool {
	let has = |name| doc.attr(node, name).is_some_and(|v| v.text().is_some());
	has("disabled") || has("data-disabled")
}

fn follow(doc: &mut Document, node: NodeId, ev: &Event) {
	let rect = doc.rect_now(node).raw();
	let inside = ev.x >= rect.x && ev.x < rect.x + rect.w && ev.y >= rect.y && ev.y < rect.y + rect.h;
	// 按住期间可能变成禁用或忙碌。
	if inside && !disabled(doc, node) {
		doc.set_attr(node, "data-pressed", true);
	} else {
		doc.remove_attr(node, "data-pressed");
	}
}

fn release(doc: &mut Document, node: NodeId, held: &Cell<Held>) {
	if held.replace(Held::No) != Held::No {
		doc.remove_attr(node, "data-pressed");
	}
}
