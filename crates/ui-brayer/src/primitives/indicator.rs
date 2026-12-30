//! 当前选中项的背景或下划线:整组共用一个,在选项之间用 `moderate` 滑动。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, NodeId};

use super::{place, resize};

#[derive(Default)]
struct State {
	selected:  Option<NodeId>,
	watched:   Vec<NodeId>,
	/// 已经摆在某一项上:只有这时换项才滑动。
	placed:    bool,
	/// 上一次摆放的位置:目标没变时不打断正在进行的滑动。
	area:      Option<place::Area>,
	snap:      bool,
	scheduled: bool,
}

/// 目标矩形 `(x, y, 宽, 高)`,相对容器,用布局像素。
type Target = Rc<dyn Fn(&Document, NodeId) -> Option<(f32, f32, f32, f32)>>;

struct Inner {
	container: NodeId,
	node:      NodeId,
	state:     RefCell<State>,
	target:    RefCell<Option<Target>>,
}

/// 见模块文档。克隆得到同一个指示器的另一个句柄。
#[derive(Clone)]
pub struct Indicator(Rc<Inner>);

impl Indicator {
	/// 给 `container` 装上指示器。
	pub fn attach(doc: &mut Document, container: NodeId) -> Self {
		doc.add_class(container, "zx-highlight-list");
		let node = place::decoration(doc, container, "zx-indicator");
		let inner = Rc::new(Inner {
			container,
			node,
			state: RefCell::default(),
			target: RefCell::default(),
		});
		let this = inner.clone();
		resize::watch(doc, container, move |doc| this.relayout(doc));
		Self(inner)
	}

	/// 用 `target` 代替选项当前的盒子:选项自身还在收展时,指示器直接滑向收展完成后的位置。
	#[must_use]
	pub fn measure_with(
		self,
		target: impl Fn(&Document, NodeId) -> Option<(f32, f32, f32, f32)> + 'static,
	) -> Self {
		*self.0.target.borrow_mut() = Some(Rc::new(target));
		self
	}

	/// 改为下划线样式。
	#[must_use]
	pub fn underline(self, doc: &mut Document) -> Self {
		doc.add_class(self.0.node, "zx-indicator-underline");
		self
	}

	/// 指示器元素,用来加类名改外观。
	pub fn element(&self) -> NodeId {
		self.0.node
	}

	/// 选中 `item`:给它 `data-selected`,指示器滑过去;第一次出现时原地显示。`None` 淡出。
	pub fn select(&self, doc: &mut Document, item: Option<NodeId>) {
		let (previous, new_watch) = {
			let mut state = self.0.state.borrow_mut();
			let previous = std::mem::replace(&mut state.selected, item);
			let new_watch = item.filter(|n| !state.watched.contains(n));
			state.watched.extend(new_watch);
			(previous, new_watch)
		};
		if let Some(old) = previous.filter(|&old| Some(old) != item) {
			doc.remove_attr(old, "data-selected");
		}
		if let Some(new) = item {
			doc.set_attr(new, "data-selected", true);
		}
		if let Some(node) = new_watch {
			let this = self.0.clone();
			resize::watch(doc, node, move |doc| this.relayout(doc));
		}
		self.0.schedule(doc);
	}

	pub fn selected(&self) -> Option<NodeId> {
		self.0.state.borrow().selected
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

	fn apply(&self, doc: &mut Document) {
		let mut state = self.state.borrow_mut();
		state.scheduled = false;
		let snap = std::mem::take(&mut state.snap);
		let target = self.target.borrow().clone();
		let area = state.selected.and_then(|item| match &target {
			Some(target) => target(doc, item).map(|(x, y, w, h)| {
				let origin = doc.offset_in(self.node, self.container);
				place::Area { x: x - origin.x, y: y - origin.y, w, h }
			}),
			None => place::measure(doc, self.node, item, self.container),
		});
		match area {
			Some(area) if state.placed && state.area == Some(area) => {},
			Some(area) => place::put(doc, self.node, area, snap || !state.placed),
			None => {},
		}
		state.area = area;
		state.placed = area.is_some();
		doc.set_attr(self.node, "data-state", if state.placed { "on" } else { "off" });
	}
}
