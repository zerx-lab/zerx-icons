//! checkbox-group、radio-group 与 tabs 共用的两样东西:改字重不重排的两层文字,整组一个的键盘焦点环。

use std::{cell::Cell, rc::Rc};

use brayer::{
	sheet,
	ui::{Document, ElementState, EventKind, NodeId, Sheet, Tag, css::Property},
};

use crate::{primitives::resize, theme};

const SHEET: Sheet = sheet!("choice.css");

/// 两层文字叠在一格:看不见的 semibold 那层占宽,上层随选中改字重。
pub(crate) fn stacked_text(doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let stack = doc.create(Tag::Span);
	doc.add_class(stack, "zx-stack");
	doc.append(parent, stack);
	for sizer in [true, false] {
		let layer = doc.create(Tag::Span);
		if sizer {
			doc.set_attr(layer, "aria-hidden", "true");
		}
		doc.set_text(layer, text);
		doc.append(stack, layer);
	}
	stack
}

/// 节点所在文字方向是否从右向左。
pub(crate) fn is_rtl(doc: &Document, node: NodeId) -> bool {
	doc.inclusive_ancestors(node)
		.find_map(|n| doc.attr(n, "dir")?.text().map(|v| v == "rtl"))
		.unwrap_or(false)
}

/// 挂在可聚焦的项上:它属于哪个容器的焦点环。
struct Member(NodeId);

struct Ring {
	container: NodeId,
	node:      NodeId,
	target:    Cell<Option<NodeId>>,
	/// 环已经摆在某一项上:只有这时换项才滑动。
	placed:    Cell<bool>,
	snap:      Cell<bool>,
	scheduled: Cell<bool>,
}

/// 整组共用的焦点环,只在键盘焦点时出现;在项之间滑动,离开整组时淡出。
#[derive(Clone)]
pub(crate) struct FocusRing(Rc<Ring>);

impl FocusRing {
	pub(crate) fn attach(doc: &mut Document, container: NodeId) -> Self {
		theme::use_sheet(doc, &SHEET);
		let node = doc.create(Tag::Div);
		doc.add_class(node, "zx-ring");
		doc.set_attr(node, "aria-hidden", "true");
		doc.set_attr(node, "data-state", "off");
		doc.append(container, node);
		let ring = Rc::new(Ring {
			container,
			node,
			target: Cell::new(None),
			placed: Cell::new(false),
			snap: Cell::new(false),
			scheduled: Cell::new(false),
		});
		let this = ring.clone();
		doc.on(container, EventKind::FocusOut, move |doc, _| {
			let inside = doc
				.focused()
				.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == this.container));
			if !inside {
				this.point_to(doc, None);
			}
		});
		// 指针给的焦点在按下第一个键时才变成可见焦点,没有焦点事件。
		let this = ring.clone();
		doc.on(container, EventKind::KeyDown, move |doc, _| {
			if let Some(focused) = doc.focused()
				&& this.owns_visible(doc, focused)
			{
				this.point_to(doc, Some(focused));
			}
		});
		let this = ring.clone();
		resize::watch(doc, container, move |doc| this.relayout(doc));
		Self(ring)
	}

	/// 焦点移到不画环的项上时收起。
	pub(crate) fn hide(&self, doc: &mut Document) {
		self.0.point_to(doc, None);
	}

	/// 登记一个可聚焦的项。
	pub(crate) fn add(&self, doc: &mut Document, item: NodeId) {
		doc.set_state(item, Member(self.0.container));
		let this = self.0.clone();
		doc.on(item, EventKind::FocusIn, move |doc, ev| {
			if ev.target == item {
				let visible = this.owns_visible(doc, item);
				this.point_to(doc, visible.then_some(item));
			}
		});
		let this = self.0.clone();
		resize::watch(doc, item, move |doc| this.relayout(doc));
	}
}

impl Ring {
	fn owns_visible(&self, doc: &Document, item: NodeId) -> bool {
		doc.state::<Member>(item).is_some_and(|m| m.0 == self.container)
			&& doc.node(item).element_state.contains(ElementState::FOCUS_VISIBLE)
	}

	fn point_to(self: &Rc<Self>, doc: &mut Document, item: Option<NodeId>) {
		if self.target.replace(item) != item {
			self.schedule(doc);
		}
	}

	fn relayout(self: &Rc<Self>, doc: &mut Document) {
		self.snap.set(true);
		self.schedule(doc);
	}

	fn schedule(self: &Rc<Self>, doc: &mut Document) {
		if self.scheduled.replace(true) {
			return;
		}
		let this = self.clone();
		doc.after_layout(self.container, move |doc| this.apply(doc));
	}

	fn apply(&self, doc: &mut Document) {
		self.scheduled.set(false);
		let snap = self.snap.replace(false);
		let item = self.target.get().filter(|&item| doc.is_attached(item));
		let size = item.map(|item| doc.box_size(item));
		let (Some(item), Some(size)) = (item, size.filter(|size| size.w > 0.0 && size.h > 0.0)) else {
			self.placed.set(false);
			doc.set_attr(self.node, "data-state", "off");
			return;
		};
		let at = doc.offset_in(item, self.container);
		let origin = doc.offset_in(self.node, self.container);
		let glide = self.placed.replace(true) && !snap;
		doc.set_attr(self.node, "data-motion", if glide { "glide" } else { "snap" });
		// 比项四周各外扩 2px,与项同心。
		let translate = format!("{}px {}px", at.x - origin.x - 2.0, at.y - origin.y - 2.0);
		doc.style(self.node)
			.text(Property::Translate, &translate)
			.set(Property::Width, size.w + 4.0)
			.set(Property::Height, size.h + 4.0);
		doc.set_attr(self.node, "data-state", "on");
	}
}
