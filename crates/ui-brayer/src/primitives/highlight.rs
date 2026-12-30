//! 一组选项共用一个的悬停高亮。
//!
//! 指针与键盘共用它。高亮项带 `data-highlighted`,组件用它写样式,不用 `:hover`。
//!
//! 选项上的属性:`disabled`、`data-disabled` 或 `aria-disabled="true"` 不会亮;`data-selected` 默认不参与
//! 悬停,高亮也不会滑过它(见 [`Highlight::include_selected`])。

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, ElementState, Event, EventKind, NodeId, PointerType, Tag, gfx};

use super::{
	place::{self, Area},
	resize,
};

/// 项间缝隙不超过这么多时高亮保持,点击缝隙命中亮着的项。
const SEAM: f32 = 4.0;

/// 挂在选项上:它属于哪个容器的高亮。
struct Member {
	list: NodeId,
	/// 指针停在这个元素上时点亮的项;一般是元素自己。
	item: NodeId,
}

#[derive(Default)]
struct State {
	items:            Vec<NodeId>,
	/// 应该亮的项;在输入的当帧改变,动画随后跟上。
	active:           Option<NodeId>,
	/// 两块填充里当前使用的一块:重新进入时换另一块淡入,旧的原地淡出。
	front:            usize,
	shown:            bool,
	keyboard:         bool,
	snap:             bool,
	scheduled:        bool,
	include_selected: bool,
	/// 带 `aria-disabled` 的项也点亮(面包屑的当前页)。
	include_aria:     bool,
	pointer_only:     bool,
	held:             bool,
	sticky:           bool,
	/// 指针在容器内的最后位置,滚动时据此换项。
	pointer:          Option<gfx::Vec2>,
	frozen:           Option<Rc<dyn Fn(&Document) -> bool>>,
}

struct Inner {
	container: NodeId,
	fills:     [NodeId; 2],
	state:     RefCell<State>,
}

/// 见模块文档。克隆得到同一个高亮的另一个句柄。
#[derive(Clone)]
pub struct Highlight(Rc<Inner>);

impl Highlight {
	/// 给 `container` 装上高亮。之后用 [`Highlight::add`] 登记每个可点击的选项。
	///
	/// 容器会得到 `position: relative`(组件自己的定位规则优先)和独立的层叠上下文。
	pub fn attach(doc: &mut Document, container: NodeId) -> Self {
		doc.add_class(container, "zx-highlight-list");
		let fills = [
			place::decoration(doc, container, "zx-highlight"),
			place::decoration(doc, container, "zx-highlight"),
		];
		let inner = Rc::new(Inner { container, fills, state: RefCell::default() });

		let this = inner.clone();
		doc.on(container, EventKind::PointerMove, move |doc, ev| this.pointer(doc, ev));
		let this = inner.clone();
		doc.on(container, EventKind::PointerLeave, move |doc, ev| {
			if ev.target != this.container {
				return;
			}
			this.state.borrow_mut().pointer = None;
			// 键盘点亮的高亮不因滚动把容器移出指针而熄灭。
			let keep = {
				let state = this.state.borrow();
				state.keyboard || state.held || state.sticky
			};
			if !keep {
				this.point_to(doc, None, false);
			}
		});
		let this = inner.clone();
		doc.on(container, EventKind::FocusOut, move |doc, _| {
			let left = doc
				.focused()
				.is_none_or(|f| !doc.inclusive_ancestors(f).any(|n| n == this.container));
			let clear = {
				let state = this.state.borrow();
				state.keyboard && !state.held
			};
			if left && clear {
				this.point_to(doc, None, true);
			}
		});
		let this = inner.clone();
		// 指针不动时滚动,亮着的项跟着指针下的内容走;键盘移动引起的滚动不换项。
		doc.on(container, EventKind::Scroll, move |doc, _| {
			let at = {
				let state = this.state.borrow();
				state.pointer.filter(|_| !state.keyboard && !state.held)
			};
			if let Some(at) = at {
				let item = doc.hit_test(at.x, at.y).and_then(|n| this.member_at(doc, n));
				this.point_to(doc, item, false);
			}
		});
		let this = inner.clone();
		doc.on(container, EventKind::Click, move |doc, ev| this.gap_click(doc, ev));
		let this = inner.clone();
		resize::watch(doc, container, move |doc| this.relayout(doc));
		Self(inner)
	}

	/// 指针移出容器后高亮留在原处:命令面板的回车要一直有目标。
	#[must_use]
	pub fn sticky(self) -> Self {
		self.0.state.borrow_mut().sticky = true;
		self
	}

	/// 让带 `data-selected` 的项照常点亮,也不在越过它时重新淡入。菜单和勾选列表的行用这个;
	/// 标签页、分段控件保持默认。
	#[must_use]
	pub fn include_selected(self) -> Self {
		self.0.state.borrow_mut().include_selected = true;
		self
	}

	/// 只看 `disabled` 与 `data-disabled`,带 `aria-disabled` 的项照常点亮:面包屑的当前页
	/// 按语义是禁用的链接,视觉上仍在路径里。
	#[must_use]
	pub fn include_aria_disabled(self) -> Self {
		self.0.state.borrow_mut().include_aria = true;
		self
	}

	/// 只跟指针:键盘焦点不点亮(卡片组用,焦点环已经说明位置)。
	#[must_use]
	pub fn pointer_only(self) -> Self {
		self.0.state.borrow_mut().pointer_only = true;
		self
	}

	/// 登记一个选项。传可点击、可聚焦的那个元素;它用键盘获得焦点时自动点亮。
	pub fn add(&self, doc: &mut Document, item: NodeId) {
		{
			let mut state = self.0.state.borrow_mut();
			state.items.retain(|&n| doc.contains(n));
			if state.items.contains(&item) {
				return;
			}
			state.items.push(item);
		}
		doc.set_state(item, Member { list: self.0.container, item });
		let this = self.0.clone();
		doc.on(item, EventKind::FocusIn, move |doc, ev| {
			let visible = doc
				.node(ev.target)
				.element_state
				.contains(ElementState::FOCUS_VISIBLE);
			if visible && !this.state.borrow().pointer_only && this.member_at(doc, ev.target) == Some(item) {
				this.point_to(doc, Some(item), true);
			}
		});
		let this = self.0.clone();
		resize::watch(doc, item, move |doc| this.relayout(doc));
	}

	/// 键盘移动(上下键、输入框里的 `aria-activedescendant`、打开时预选第一项)。`None` 熄灭。
	///
	/// 之后的滚动不会让高亮离开这一项,直到指针再次移动。
	pub fn set_active(&self, doc: &mut Document, item: Option<NodeId>) {
		self.0.point_to(doc, item, true);
	}

	/// 按指针点亮 `item`:指针事件不在容器上时用(从 trigger 按住拖进列表、子菜单关闭后交还)。
	/// 之后指针离开容器即熄灭。`None` 熄灭。
	pub fn hover(&self, doc: &mut Document, item: Option<NodeId>) {
		self.0.point_to(doc, item, false);
	}

	/// 锁住当前的高亮:指针移动、移出、滚动与焦点离开都不再改它(子菜单开着时锁在触发行上)。
	/// [`Highlight::set_active`] 与 [`Highlight::hover`] 不受影响。
	pub fn set_held(&self, held: bool) {
		self.0.state.borrow_mut().held = held;
	}

	/// 当前亮着的项:回车应当激活的就是它。
	pub fn active(&self) -> Option<NodeId> {
		self.0.state.borrow().active
	}

	/// 熄灭,下次点亮时原地淡入。弹层关闭时调用。
	pub fn clear(&self, doc: &mut Document) {
		self.0.point_to(doc, None, false);
	}

	/// 选项换了位置而尺寸没变(重排)时调用:直接到位,不播动画。尺寸变化会自动处理。
	pub fn refresh(&self, doc: &mut Document) {
		self.0.relayout(doc);
	}

	/// 指针停在 `node`(项旁边浮着的按钮、徽标)上时算作停在 `item` 上。
	pub fn alias(&self, doc: &mut Document, node: NodeId, item: NodeId) {
		doc.set_state(node, Member { list: self.0.container, item });
	}

	/// `frozen` 返回真时指针不再改高亮:自己弹出的菜单开着时用。
	pub fn frozen_when(&self, frozen: impl Fn(&Document) -> bool + 'static) {
		self.0.state.borrow_mut().frozen = Some(Rc::new(frozen));
	}

	/// 给两块填充加类名,用来改颜色、圆角或不透明度。
	pub fn add_class(&self, doc: &mut Document, class: &str) {
		for fill in self.0.fills {
			doc.add_class(fill, class);
		}
	}
}

impl Inner {
	/// `target` 所在的最内层选项。
	fn member_at(&self, doc: &Document, target: NodeId) -> Option<NodeId> {
		doc.inclusive_ancestors(target)
			.take_while(|&n| n != self.container)
			.find_map(|n| doc.state::<Member>(n).filter(|m| m.list == self.container).map(|m| m.item))
	}

	fn lights(&self, doc: &Document, item: NodeId) -> bool {
		let has = |name| doc.attr(item, name).is_some_and(|v| v.text().is_some());
		let aria = doc.attr(item, "aria-disabled").and_then(|v| v.text());
		!has("disabled")
			&& !has("data-disabled")
			&& (self.state.borrow().include_aria || aria.is_none_or(|v| v != "true"))
			&& (self.state.borrow().include_selected || !has("data-selected"))
	}

	fn pointer(self: &Rc<Self>, doc: &mut Document, ev: &Event) {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		let point = gfx::Vec2::new(ev.x, ev.y);
		let held = {
			let mut state = self.state.borrow_mut();
			state.pointer = Some(point);
			state.held
		};
		if held {
			return;
		}
		// 按住时事件一直发给按下的那个元素,要按坐标找指针下的项。
		let target = if ev.pointer.pressure > 0.0 {
			doc.hit_test(ev.x, ev.y).unwrap_or(ev.target)
		} else {
			ev.target
		};
		let item = self.member_at(doc, target);
		if item.is_none() && self.holds_seam(doc, point) {
			self.state.borrow_mut().keyboard = false;
			return;
		}
		self.point_to(doc, item, false);
	}

	/// 指针停在亮着的项与另一项之间的缝里。
	fn holds_seam(&self, doc: &Document, point: gfx::Vec2) -> bool {
		let Some(active) = self.state.borrow().active else {
			return false;
		};
		let near = |node| {
			let d = distance(doc.rect_now(node).raw(), point);
			d > 0.0 && d <= SEAM
		};
		near(active)
			&& self
				.state
				.borrow()
				.items
				.iter()
				.any(|&n| n != active && doc.contains(n) && self.lights(doc, n) && near(n))
	}

	/// 从 `from` 到 `to` 是否越过了选中项。
	fn crosses_selected(&self, doc: &Document, from: NodeId, to: NodeId) -> bool {
		let state = self.state.borrow();
		if state.include_selected {
			return false;
		}
		let center = |node| {
			let r = doc.rect_now(node).raw();
			(r.x + r.w / 2.0, r.y + r.h / 2.0)
		};
		let ((ax, ay), (bx, by)) = (center(from), center(to));
		state.items.iter().any(|&n| {
			if n == from || n == to || !doc.attr(n, "data-selected").is_some_and(|v| v.text().is_some())
			{
				return false;
			}
			let r = doc.rect_now(n).raw();
			ax.min(bx) <= r.x + r.w
				&& ax.max(bx) >= r.x
				&& ay.min(by) <= r.y + r.h
				&& ay.max(by) >= r.y
		})
	}

	fn point_to(self: &Rc<Self>, doc: &mut Document, item: Option<NodeId>, keyboard: bool) {
		if !keyboard {
			let frozen = self.state.borrow().frozen.clone();
			if frozen.is_some_and(|frozen| frozen(doc)) {
				return;
			}
		}
		let next = item.filter(|&n| doc.contains(n) && self.lights(doc, n));
		let previous = {
			let mut state = self.state.borrow_mut();
			state.keyboard = keyboard;
			state.active
		};
		if previous == next {
			return;
		}
		let crossed = matches!((previous, next), (Some(a), Some(b)) if self.crosses_selected(doc, a, b));
		{
			let mut state = self.state.borrow_mut();
			state.active = next;
			if next.is_none() || crossed {
				state.shown = false;
			}
		}
		if let Some(old) = previous {
			doc.remove_attr(old, "data-highlighted");
		}
		if let Some(new) = next {
			doc.set_attr(new, "data-highlighted", true);
		}
		self.schedule(doc);
	}

	fn relayout(self: &Rc<Self>, doc: &mut Document) {
		self.state.borrow_mut().snap = true;
		self.schedule(doc);
	}

	/// 摆放推迟到布局之后、绘制之前:同一帧内的多次变化只摆一次,也保证量到的是最终位置。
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
		let marker = self.fills[state.front];
		let area: Option<Area> = state
			.active
			.and_then(|item| place::measure(doc, marker, item, self.container));
		match area {
			// 位置量好之前不显示。
			None => state.shown = false,
			Some(area) => {
				let fresh = !state.shown;
				if fresh {
					state.front ^= 1;
					state.shown = true;
				}
				place::put(doc, self.fills[state.front], area, snap || fresh);
			},
		}
		for (index, fill) in self.fills.into_iter().enumerate() {
			let on = state.shown && index == state.front;
			doc.set_attr(fill, "data-state", if on { "on" } else { "off" });
		}
	}

	/// 点在缝隙里时,命中亮着的项。
	fn gap_click(&self, doc: &mut Document, ev: &Event) {
		// 键盘与代码触发的点击(包括下面转发的这一次)没有位置。
		if ev.clicks == 0 {
			return;
		}
		let between = doc
			.inclusive_ancestors(ev.target)
			.take_while(|&n| n != self.container)
			.all(|n| !doc.state::<Member>(n).is_some_and(|m| m.list == self.container) && !is_control(doc, n));
		if !between || !self.holds_seam(doc, gfx::Vec2::new(ev.x, ev.y)) {
			return;
		}
		let active = self.state.borrow().active;
		if let Some(active) = active {
			doc.click(active);
		}
	}
}

fn is_control(doc: &Document, node: NodeId) -> bool {
	matches!(doc.node(node).tag(), Some(Tag::Button | Tag::Input | Tag::Textarea | Tag::A))
		|| doc
			.attr(node, "role")
			.and_then(|v| v.text())
			.is_some_and(|role| matches!(&*role, "button" | "textbox" | "searchbox"))
}

fn distance(r: gfx::Rect, point: gfx::Vec2) -> f32 {
	let dx = (r.x - point.x).max(point.x - (r.x + r.w)).max(0.0);
	let dy = (r.y - point.y).max(point.y - (r.y + r.h)).max(0.0);
	dx.hypot(dy)
}
