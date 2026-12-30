//! `Drag`:可拖动的滑块、面板、列表项。拖动时 1:1 跟手,松手后带着速度停到目标。
//! 行为见 `docs/component-design.md`。
//!
//! 偏移是相对节点布局位置的 `translate`(节点自己的 CSS px)。拖动中节点锚在指针上:
//! 布局位置变了(换位、滚动)就改偏移,画出来的位置不动。
//! 能拖动完成的操作,组件要另给键盘途径。

use std::{
	cell::{Cell, RefCell},
	rc::{Rc, Weak},
};

use brayer::{
	kit::motion::fling::{self, VelocityTracker},
	ui::{
		Document, Event, EventKind, Key, NodeId, PointerButton, PointerType,
		gfx::Vec2,
	},
};

use super::layout::{self, Curve, Pinned};
use crate::tokens::Spring;

/// 越过这个距离才算拖动,之前仍是一次点击。
pub const DRAG_START_MOUSE: f32 = 4.0;
/// 同上,触屏与笔。
pub const DRAG_START_TOUCH: f32 = 8.0;
/// 松手速度只看这么久以内的位置(由框架的 [`VelocityTracker`] 实现,下两项同)。
pub const SAMPLE_WINDOW_MS: f64 = 100.0;
/// 松手前停住超过这么久,速度为 0。
pub const PAUSE_MS: f64 = 40.0;
/// 松手速度上限,px/s。
pub const MAX_SPEED: f64 = fling::MAX_SPEED;
/// 滑行时速度每毫秒乘的系数。
pub const DECELERATION: f64 = fling::DECELERATION;
/// 越界阻力系数(由框架的 [`fling::rubber_band`] 实现,这里只用来反算)。
pub const RUBBER: f64 = 0.55;

const SHEET: &str = "@layer zerx {
	.zx-drag { user-select: none }
	.zx-drag[data-gesture-drag='both'] { touch-action: none }
	.zx-drag[data-gesture-drag='x'] { touch-action: pan-y }
	.zx-drag[data-gesture-drag='y'] { touch-action: pan-x }
	.zx-drag[data-dragging] { position: relative; z-index: 1 }
}";

/// 允许移动的方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
	X,
	Y,
	#[default]
	Both,
}

impl Axis {
	const fn allows(self, a: usize) -> bool {
		match self {
			Self::X => a == 0,
			Self::Y => a == 1,
			Self::Both => true,
		}
	}

	const fn as_str(self) -> &'static str {
		match self {
			Self::X => "x",
			Self::Y => "y",
			Self::Both => "both",
		}
	}
}

type OffsetCallback = Rc<dyn Fn(&mut Document, Vec2)>;
type CancelCallback = Rc<dyn Fn(&mut Document)>;

/// [`Drag`] 的选项与回调。
#[derive(Clone)]
pub struct DragOptions {
	axis:       Axis,
	bounds:     [Option<[f64; 2]>; 2],
	snap:       [Vec<f64>; 2],
	spring:     Spring,
	on_move:    Option<OffsetCallback>,
	on_release: Option<OffsetCallback>,
	on_cancel:  Option<CancelCallback>,
}

impl Default for DragOptions {
	fn default() -> Self {
		Self {
			axis:       Axis::Both,
			bounds:     [None; 2],
			snap:       [Vec::new(), Vec::new()],
			spring:     Spring::MODERATE,
			on_move:    None,
			on_release: None,
			on_cancel:  None,
		}
	}
}

impl DragOptions {
	#[must_use]
	pub fn axis(mut self, axis: Axis) -> Self {
		self.axis = axis;
		self
	}

	/// 横向偏移的范围。超出时带阻力,松手后回到边界。
	#[must_use]
	pub fn bounds_x(mut self, min: f32, max: f32) -> Self {
		self.bounds[0] = Some([f64::from(min), f64::from(max)]);
		self
	}

	/// 纵向偏移的范围。
	#[must_use]
	pub fn bounds_y(mut self, min: f32, max: f32) -> Self {
		self.bounds[1] = Some([f64::from(min), f64::from(max)]);
		self
	}

	/// 横向停靠点(偏移)。
	#[must_use]
	pub fn snap_x(mut self, points: impl IntoIterator<Item = f32>) -> Self {
		self.snap[0] = points.into_iter().map(f64::from).collect();
		self
	}

	/// 纵向停靠点。拖动排序用 `snap_y([0.0])`:松手滑进自己的空位。
	#[must_use]
	pub fn snap_y(mut self, points: impl IntoIterator<Item = f32>) -> Self {
		self.snap[1] = points.into_iter().map(f64::from).collect();
		self
	}

	/// 停靠用的弹簧:默认 `MODERATE`,对话框、抽屉等大面积表面用 `SLOW`。
	#[must_use]
	pub fn spring(mut self, spring: Spring) -> Self {
		self.spring = spring;
		self
	}

	/// 拖动中偏移改变时。可以在里面重排([`super::layout::Layout::set`])。
	#[must_use]
	pub fn on_move(mut self, f: impl Fn(&mut Document, Vec2) + 'static) -> Self {
		self.on_move = Some(Rc::new(f));
		self
	}

	/// 松手时,参数是将要停到的偏移。
	#[must_use]
	pub fn on_release(mut self, f: impl Fn(&mut Document, Vec2) + 'static) -> Self {
		self.on_release = Some(Rc::new(f));
		self
	}

	/// `Escape`、指针被收回或窗口失焦:回到拖动前的位置。
	#[must_use]
	pub fn on_cancel(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.on_cancel = Some(Rc::new(f));
		self
	}

	/// 偏移 `at` 处第 `a` 个方向实际显示的值:越界部分打折。
	fn band(&self, a: usize, at: f64, own: f64) -> f64 {
		let Some([min, max]) = self.bounds[a] else {
			return at;
		};
		let edge = at.clamp(min, max);
		edge + fling::rubber_band(at - edge, range(min, max, own))
	}

	/// [`Self::band`] 的反函数:接住越界中的物体时不跳。
	fn unband(&self, a: usize, shown: f64, own: f64) -> f64 {
		let Some([min, max]) = self.bounds[a] else {
			return shown;
		};
		let edge = shown.clamp(min, max);
		let d = range(min, max, own);
		let over = (shown - edge).abs().min(d * 0.999);
		if over == 0.0 {
			return shown;
		}
		edge + (over * d / (RUBBER * (d - over))).copysign(shown - edge)
	}

	/// 松手后第 `a` 个方向停到哪里、怎么过去。
	fn rest(&self, a: usize, at: f64, velocity: f64) -> (f64, Curve) {
		let landing = fling::project(at, velocity);
		let spring = Curve::Spring(layout::spring_params(self.spring));
		let clamp = |x: f64| self.bounds[a].map_or(x, |[min, max]| x.clamp(min, max));
		let nearest = self.snap[a]
			.iter()
			.copied()
			.min_by(|x, y| (x - landing).abs().total_cmp(&(y - landing).abs()));
		match nearest {
			Some(point) => (clamp(point), spring),
			None if clamp(landing) != landing => (clamp(landing), spring),
			None => (landing, Curve::Coast),
		}
	}
}

/// 阻力公式里的 `d`:允许范围的长度,范围为 0 时用物体自身的长度。
fn range(min: f64, max: f64, own: f64) -> f64 {
	let d = max - min;
	if d > 0.0 && d.is_finite() { d } else { own }
}

/// 一次按下。长度是节点的 CSS px,指针坐标是视口 px。
struct Press {
	pointer:  u32,
	/// 起拖距离。
	slop:     f64,
	start:    [f64; 2],
	last:     [f64; 2],
	/// 按下时节点画出来的位置。
	origin:   [f64; 2],
	/// 接住越界中的物体时,阻力的反算量。
	bias:     [f64; 2],
	/// 节点自身的长宽。
	size:     [f64; 2],
	offset:   [f64; 2],
	/// 取消时回到的偏移。
	home:     [f64; 2],
	tracker:  VelocityTracker,
	dragging: bool,
	/// 接住了运动中的物体。
	caught:   bool,
	/// 按下时窗口有焦点。
	focused:  bool,
}

struct Inner {
	node:     NodeId,
	options:  DragOptions,
	press:    RefCell<Option<Press>>,
	watching: Cell<bool>,
}

/// 见模块文档。克隆得到同一个拖动对象的另一个句柄。
#[derive(Clone)]
pub struct Drag(Rc<Inner>);

/// 根节点上记着最近按下的拖动对象,`Escape` 找它。
struct Active(Weak<Inner>);

fn install(doc: &mut Document) {
	struct Installed;
	let root = doc.root();
	if doc.state::<Installed>(root).is_some() {
		return;
	}
	let errors = doc.add_sheet("zerx-drag", SHEET);
	debug_assert!(errors.is_empty(), "{errors:?}");
	doc.set_state(root, Installed);
	// 在捕获阶段拦下,拖动中的 `Escape` 不会再去关掉所在的对话框。
	doc.on_capture(root, EventKind::KeyDown, move |doc, event| {
		if event.key != Some(Key::Escape) {
			return;
		}
		let active = doc.state::<Active>(root).and_then(|a| a.0.upgrade());
		if let Some(inner) = active.filter(|inner| inner.dragging()) {
			event.prevent();
			event.stop();
			inner.cancel(doc);
		}
	});
}

impl Drag {
	/// 让 `node` 可以拖动。
	pub fn attach(doc: &mut Document, node: NodeId, options: DragOptions) -> Self {
		install(doc);
		doc.add_class(node, "zx-drag");
		// 框架按这个属性裁决手势:越过触摸阈值时由这里接手,里面的控件取消按下。
		doc.set_attr(node, "data-gesture-drag", options.axis.as_str());
		let inner = Rc::new(Inner {
			node,
			options,
			press: RefCell::new(None),
			watching: Cell::new(false),
		});
		let this = inner.clone();
		doc.on(node, EventKind::PointerDown, move |doc, event| this.down(doc, event));
		let this = inner.clone();
		doc.on(node, EventKind::PointerMove, move |doc, event| this.moved(doc, event));
		let this = inner.clone();
		doc.on(node, EventKind::PointerUp, move |doc, event| this.up(doc, event));
		let this = inner.clone();
		doc.on(node, EventKind::PointerCancel, move |doc, event| {
			if this.owns(event) {
				this.cancel(doc);
			}
		});
		Self(inner)
	}

	/// 此刻画出来的偏移。
	pub fn offset(&self, doc: &Document) -> Vec2 {
		let pinned = self
			.0
			.press
			.borrow()
			.as_ref()
			.filter(|p| p.dragging || p.caught)
			.map(|p| p.offset);
		to_vec(pinned.unwrap_or_else(|| layout::motion(doc, self.0.node).offset))
	}

	/// 是否正在拖动(越过了起拖距离且还没结束)。
	pub fn active(&self) -> bool {
		self.0.dragging()
	}
}

fn to_vec(at: [f64; 2]) -> Vec2 {
	Vec2::new(at[0] as f32, at[1] as f32)
}

impl Inner {
	fn dragging(&self) -> bool {
		self.press.borrow().as_ref().is_some_and(|p| p.dragging)
	}

	fn owns(&self, event: &Event) -> bool {
		self
			.press
			.borrow()
			.as_ref()
			.is_some_and(|p| p.pointer == event.pointer.id)
	}

	/// 按下之后窗口丢了焦点。失焦没有事件,只能查。
	fn blurred(&self, doc: &Document) -> bool {
		self.press.borrow().as_ref().is_some_and(|p| p.focused) && !doc.window_focused()
	}

	/// 节点还能由拖动控制:在文档里,且没有正在离场。
	fn usable(&self, doc: &Document) -> bool {
		doc.contains(self.node) && doc.attr(self.node, "inert").is_none()
	}

	fn down(self: &Rc<Self>, doc: &mut Document, event: &mut Event) {
		// 里面的控件已经认领了这次按下(`prevent`),就不再拖。
		if event.is_prevented()
			|| event.button != PointerButton::Primary
			|| !event.pointer.primary
			|| !self.usable(doc)
		{
			return;
		}
		// 同一个指针又按下说明上一次的松手丢了;别的指针则忽略。
		if self.press.borrow().is_some() && !self.owns(event) {
			return;
		}
		let now = layout::motion(doc, self.node);
		let caught = now.curve.is_some();
		if caught {
			layout::hold(doc, self.node, now.offset);
		}
		let zoom = f64::from(doc.current_zoom(self.node));
		let rect = doc.rect(self.node).raw();
		let size = [f64::from(rect.w) / zoom, f64::from(rect.h) / zoom];
		let origin = [f64::from(rect.x) / zoom, f64::from(rect.y) / zoom];
		let mut bias = [0.0; 2];
		for a in 0..2 {
			bias[a] = self.options.unband(a, now.offset[a], size[a]) - now.offset[a];
		}
		let at = [f64::from(event.x), f64::from(event.y)];
		let mut tracker = VelocityTracker::default();
		tracker.add(event.time, origin[0], origin[1]);
		*self.press.borrow_mut() = Some(Press {
			pointer: event.pointer.id,
			slop: f64::from(if event.pointer.kind == PointerType::Mouse {
				DRAG_START_MOUSE
			} else {
				DRAG_START_TOUCH
			}),
			start: at,
			last: at,
			origin,
			bias,
			size,
			offset: now.offset,
			home: now.target,
			tracker,
			dragging: false,
			caught,
			focused: doc.window_focused(),
		});
		let root = doc.root();
		doc.set_state(root, Active(Rc::downgrade(self)));
		if caught {
			doc.deny_click();
			self.pin(doc);
		}
	}

	fn moved(self: &Rc<Self>, doc: &mut Document, event: &mut Event) {
		if !self.owns(event) || !self.usable(doc) {
			return;
		}
		if self.blurred(doc) {
			self.cancel(doc);
			return;
		}
		let zoom = f64::from(doc.current_zoom(self.node));
		let started = {
			let mut press = self.press.borrow_mut();
			let Some(p) = press.as_mut() else { return };
			p.last = [f64::from(event.x), f64::from(event.y)];
			if p.dragging {
				false
			} else {
				let mut travelled = [0.0; 2];
				for a in 0..2 {
					if self.options.axis.allows(a) {
						travelled[a] = (p.last[a] - p.start[a]) / zoom;
					}
				}
				if travelled[0].hypot(travelled[1]) < p.slop {
					let at = [p.origin[0] + travelled[0], p.origin[1] + travelled[1]];
					p.tracker.add(event.time, at[0], at[1]);
					return;
				}
				p.dragging = true;
				true
			}
		};
		if started {
			doc.set_pointer_capture(self.node);
			doc.deny_click();
			doc.set_attr(self.node, "data-dragging", "");
			self.pin(doc);
		}
		event.prevent();
		let Some((drawn, offset)) = self.follow(doc) else { return };
		if let Some(p) = self.press.borrow_mut().as_mut() {
			p.tracker.add(event.time, drawn[0], drawn[1]);
		}
		if let Some(on_move) = &self.options.on_move {
			on_move(doc, to_vec(offset));
			// 回调里可能换了位,重新对齐指针。
			self.follow(doc);
		}
	}

	/// 按指针和节点现在的布局位置摆放节点,返回画出的位置与偏移。
	fn follow(&self, doc: &mut Document) -> Option<([f64; 2], [f64; 2])> {
		if !self.usable(doc) {
			return None;
		}
		let zoom = f64::from(doc.current_zoom(self.node));
		let rect = doc.rect(self.node).raw();
		let rect = [f64::from(rect.x) / zoom, f64::from(rect.y) / zoom];
		let mut press = self.press.borrow_mut();
		let p = press.as_mut().filter(|p| p.dragging || p.caught)?;
		let mut drawn = rect;
		for a in 0..2 {
			if !self.options.axis.allows(a) {
				continue;
			}
			let place = rect[a] - p.offset[a];
			let delta = if p.dragging { (p.last[a] - p.start[a]) / zoom } else { 0.0 };
			let raw = p.origin[a] + delta - place + p.bias[a];
			p.offset[a] = self.options.band(a, raw, p.size[a]);
			drawn[a] = place + p.offset[a];
		}
		let offset = p.offset;
		drop(press);
		layout::hold(doc, self.node, offset);
		Some((drawn, offset))
	}

	fn up(self: &Rc<Self>, doc: &mut Document, event: &mut Event) {
		if !self.owns(event) || event.button != PointerButton::Primary {
			return;
		}
		// 窗口不出帧时(被遮住)逐帧检查还没跑过,松手前再看一次。
		if self.blurred(doc) {
			self.cancel(doc);
			return;
		}
		let at = [f64::from(event.x), f64::from(event.y)];
		if self
			.press
			.borrow()
			.as_ref()
			.is_some_and(|p| p.dragging && p.last != at)
		{
			self.moved(doc, event);
		}
		let Some(p) = self.press.borrow_mut().take() else { return };
		self.unpin(doc);
		if !self.usable(doc) {
			return;
		}
		if !p.dragging && !p.caught {
			return;
		}
		// 接住又原样放开也是一次松手,速度为 0。
		let velocity = if p.dragging {
			let velocity = p.tracker.velocity(event.time);
			[velocity.x, velocity.y]
		} else {
			[0.0; 2]
		};
		let mut to = p.home;
		let mut curve = [Curve::Spring(layout::spring_params(self.options.spring)); 2];
		let mut v0 = [0.0; 2];
		for a in 0..2 {
			if self.options.axis.allows(a) {
				(to[a], curve[a]) = self.options.rest(a, p.offset[a], velocity[a]);
				v0[a] = velocity[a];
			}
		}
		layout::travel(doc, self.node, p.offset, v0, to, curve);
		if let Some(on_release) = &self.options.on_release {
			on_release(doc, to_vec(to));
		}
	}

	fn settle_back(&self, doc: &mut Document, from: [f64; 2], v0: [f64; 2], home: [f64; 2]) {
		let spring = Curve::Spring(layout::spring_params(self.options.spring));
		layout::travel(doc, self.node, from, v0, home, [spring; 2]);
	}

	fn cancel(&self, doc: &mut Document) {
		let Some(p) = self.press.borrow_mut().take() else { return };
		self.unpin(doc);
		if (p.dragging || p.caught) && self.usable(doc) {
			let velocity = p.tracker.velocity(doc.now);
			self.settle_back(doc, p.offset, [velocity.x, velocity.y], p.home);
		}
		if p.dragging
			&& let Some(on_cancel) = &self.options.on_cancel
		{
			on_cancel(doc);
		}
	}

	/// 节点改由指针控制:`Layout` 不再移动它,并逐帧对齐(滚动、别处改布局)。
	fn pin(self: &Rc<Self>, doc: &mut Document) {
		let this = self.clone();
		doc.set_state(
			self.node,
			Pinned(Rc::new(move |doc| {
				this.follow(doc);
			})),
		);
		if self.watching.replace(true) {
			return;
		}
		let this = self.clone();
		doc.on_refresh(move |doc| {
			if !this.press.borrow().as_ref().is_some_and(|p| p.dragging || p.caught) {
				this.watching.set(false);
				return true;
			}
			// 窗口失焦和节点被删都没有事件,只能逐帧看。
			if !this.usable(doc) || this.blurred(doc) {
				this.cancel(doc);
				this.watching.set(false);
				return true;
			}
			this.follow(doc);
			false
		});
	}

	fn unpin(&self, doc: &mut Document) {
		if doc.contains(self.node) {
			doc.take_state::<Pinned>(self.node);
			doc.remove_attr(self.node, "data-dragging");
		}
	}
}

/// 拖动排序里,被拖的项该换到第几个。
///
/// `slots` 是按当前顺序排列的各项在排序方向上的 `(起点, 长度)`,取布局位置
/// ([`Layout::slot`](super::layout::Layout::slot));`index` 是被拖项现在的序号,
/// `dragged` 是它画出来的 `(起点, 长度)`,`moved` 是画出位置自上次判断以来的变化。
///
/// 只按移动方向判断:往后移看后缘是否越过后一项的中线,往前移看前缘。换位后那一项的中线
/// 随之让开,不会来回跳。一步跨过多项时一次换到位。
pub fn reorder_index(slots: &[(f32, f32)], index: usize, dragged: (f32, f32), moved: f32) -> usize {
	let middle = |(start, len): (f32, f32)| start + len / 2.0;
	let mut to = index;
	if moved > 0.0 {
		let edge = dragged.0 + dragged.1;
		while slots.get(to + 1).is_some_and(|&next| edge > middle(next)) {
			to += 1;
		}
	} else if moved < 0.0 {
		while to
			.checked_sub(1)
			.and_then(|before| slots.get(before))
			.is_some_and(|&before| dragged.0 < middle(before))
		{
			to -= 1;
		}
	}
	to
}

#[cfg(test)]
mod tests;
