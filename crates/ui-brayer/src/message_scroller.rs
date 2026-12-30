//! `MessageScroller`:对话区的滚动位置,InputMessage 一组。只管滚动,不存消息。手感记录见
//! `components/input-message/craft.md` 的 M1–M7。
//!
//! ```ignore
//! let scroller = MessageScroller::new().mount(doc, parent);
//! let content = MessageScrollerContent::new().mount(doc, scroller);
//! MessageScrollerButton::new().mount(doc, scroller);
//! let item = MessageScrollerItem::new().anchor(true).mount(doc, content);
//! ChatMessage::new(ChatFrom::User).text("Hi").mount(doc, item);
//! ```
//!
//! 末尾跟随是默认行为;带 `anchor` 的行在内容就绪后挂上时,会滑到视口顶部。

use std::rc::Rc;

use brayer::{
	kit::motion::fling,
	sheet,
	ui::{Document, EventKind, Key, NodeId, ScrollBehavior, Sheet, Tag, css::Property},
};

use crate::{
	glyphs::Glyph,
	primitives::{presence, press},
	theme::{self, Size},
	tokens::Spring,
};

const SHEET: Sheet = sheet!("message_scroller.css");

/// 距末尾不超过这么多(px)视为在末尾。
const AT_END: f32 = 24.0;
/// 锚点行上方默认露出的上一条消息(px)。
const PEEK: f32 = 16.0;
/// 滑动时每一步的间隔:一帧。
const FRAME_MS: f64 = 1000.0 / 60.0;

type AtEndChange = Rc<dyn Fn(&mut Document, bool)>;

struct Scroller {
	viewport:    NodeId,
	spacer:      NodeId,
	content:     Option<NodeId>,
	/// 回到底部按钮的文案;`None` 表示没装按钮。
	button_name: Option<Rc<str>>,
	button:      Option<NodeId>,
	auto_scroll: bool,
	peek:        f32,
	following:   bool,
	at_end:      bool,
	anchor:      Option<NodeId>,
	/// 自己最后一次写的滚动位置;对得上的滚动事件不改跟随状态。
	written:     f32,
	glide:       Option<Glide>,
	on_change:   Option<AtEndChange>,
}

/// 滑向末尾的弹簧:slow 档、不回弹,目标每帧重读。
#[derive(Clone, Copy)]
struct Glide {
	at:       f64,
	velocity: f64,
}

/// 消息滚动容器。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct MessageScroller {
	manual:    bool,
	peek:      Option<f32>,
	label:     Option<String>,
	size:      Option<Size>,
	on_change: Option<AtEndChange>,
}

impl MessageScroller {
	pub fn new() -> Self {
		Self::default()
	}

	/// 内容变长时是否跟到末尾,默认开。
	pub fn auto_scroll(mut self, auto_scroll: bool) -> Self {
		self.manual = !auto_scroll;
		self
	}

	/// 锚点行上方露出的上一条消息(px),默认 16。
	pub fn peek(mut self, peek: f32) -> Self {
		self.peek = Some(peek);
		self
	}

	/// 滚动区的无障碍名称,默认 `Conversation`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 是否在末尾发生变化时调用。
	pub fn on_at_end_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-message-scroller");
		theme::scope_size(doc, root, self.size);
		let viewport = doc.create(Tag::Div);
		doc.set_attr(viewport, "data-part", "viewport");
		doc.set_attr(viewport, "role", "region");
		doc.set_attr(viewport, "aria-label", self.label.unwrap_or_else(|| "Conversation".into()));
		doc.set_attr(viewport, "tabindex", "0");
		doc.append(root, viewport);
		let spacer = doc.create(Tag::Div);
		doc.set_attr(spacer, "data-part", "spacer");
		doc.set_attr(spacer, "aria-hidden", "true");
		doc.append(viewport, spacer);
		doc.append(parent, root);
		doc.set_state(root, Scroller {
			viewport,
			spacer,
			content: None,
			button_name: None,
			button: None,
			auto_scroll: !self.manual,
			peek: self.peek.unwrap_or(PEEK),
			following: true,
			at_end: true,
			anchor: None,
			written: -1.0,
			glide: None,
			on_change: self.on_change,
		});

		doc.on(viewport, EventKind::Scroll, move |doc, ev| {
			if ev.target != viewport {
				return;
			}
			let near = near(doc, viewport);
			let at = doc.node(viewport).scroll.y;
			if let Some(state) = doc.state_mut::<Scroller>(root)
				&& state.glide.is_none()
				&& (at - state.written).abs() >= 1.0
			{
				state.following = near;
			}
			report(doc, root);
		});
		for kind in [EventKind::Wheel, EventKind::PointerDown] {
			doc.on(viewport, kind, move |doc, _| interrupt(doc, root));
		}
		doc.on(viewport, EventKind::KeyDown, move |doc, ev| {
			if matches!(
				ev.key,
				Some(
					Key::Up
						| Key::Down
						| Key::PageUp
						| Key::PageDown
						| Key::Home
						| Key::End
						| Key::Space
				)
			) {
				interrupt(doc, root);
			}
		});
		doc.observe_size(viewport, move |doc, _, _| settle(doc, root));
		root
	}
}

/// 滑到末尾并恢复跟随。
pub fn scroll_to_end(doc: &mut Document, scroller: NodeId) {
	let Some(state) = doc.state_mut::<Scroller>(scroller) else {
		return;
	};
	state.following = true;
	if state.glide.is_none() {
		let viewport = state.viewport;
		let at = f64::from(doc.node(viewport).scroll.y);
		doc.state_mut::<Scroller>(scroller).expect("checked above").glide =
			Some(Glide { at, velocity: 0.0 });
		doc.after_for(viewport, FRAME_MS, move |doc| step(doc, scroller));
	}
	report(doc, scroller);
}

fn end(doc: &Document, viewport: NodeId) -> f32 {
	doc.max_scroll(viewport).y
}

fn near(doc: &Document, viewport: NodeId) -> bool {
	end(doc, viewport) - doc.node(viewport).scroll.y <= AT_END
}

/// 立即写滚动位置,并记住自己写了什么。
fn write(doc: &mut Document, scroller: NodeId, viewport: NodeId, top: f32) {
	doc.scroll_to(viewport, 0.0, top, ScrollBehavior::Instant);
	let written = doc.node(viewport).scroll.y;
	if let Some(state) = doc.state_mut::<Scroller>(scroller) {
		state.written = written;
	}
}

fn step(doc: &mut Document, scroller: NodeId) {
	let Some((viewport, Some(glide))) =
		doc.state::<Scroller>(scroller).map(|state| (state.viewport, state.glide))
	else {
		return;
	};
	let target = f64::from(end(doc, viewport));
	let stiffness = f64::from(Spring::SLOW.stiffness);
	let spring = fling::SpringParams { k: stiffness, c: 2.0 * stiffness.sqrt() };
	let (rest, velocity) = spring.eval(glide.at - target, glide.velocity, FRAME_MS / 1000.0);
	let done = doc.reduced_motion || (rest.abs() < 0.5 && velocity.abs() < 10.0);
	let at = if done { target } else { target + rest };
	write(doc, scroller, viewport, at as f32);
	if let Some(state) = doc.state_mut::<Scroller>(scroller) {
		state.glide = (!done).then_some(Glide { at, velocity });
	}
	if !done {
		doc.after_for(viewport, FRAME_MS, move |doc| step(doc, scroller));
	}
	report(doc, scroller);
}

/// 用户动了滚轮、指针或滚动键:停在原地,把滚动位置交还。
fn interrupt(doc: &mut Document, scroller: NodeId) {
	let Some(state) = doc.state::<Scroller>(scroller) else {
		return;
	};
	if state.glide.is_none() {
		return;
	}
	let near = near(doc, state.viewport);
	if let Some(state) = doc.state_mut::<Scroller>(scroller) {
		state.glide = None;
		state.following = near;
	}
	report(doc, scroller);
}

/// 锚点行下方垫高,让它能滑到顶部;回复长高时垫高缩小,归零后回到普通跟随。
fn fit(doc: &mut Document, scroller: NodeId) {
	let Some(state) = doc.state::<Scroller>(scroller) else {
		return;
	};
	let (Some(anchor), Some(content)) = (state.anchor, state.content) else {
		return;
	};
	let (viewport, spacer, peek) = (state.viewport, state.spacer, state.peek);
	let mut height = 0.0;
	if doc.contains(anchor) {
		let zoom = doc.current_zoom(content);
		let row = doc.offset_in(anchor, content).y;
		height = ((row - doc.box_size(content).h + doc.client_size(viewport).h) / zoom - peek).max(0.0);
	}
	if height > 0.0 {
		doc.style(spacer).set(Property::Height, height);
	} else {
		doc.style(spacer).clear(Property::Height);
		if let Some(state) = doc.state_mut::<Scroller>(scroller) {
			state.anchor = None;
		}
	}
}

/// 尺寸变化后:重算垫高,跟随状态下贴住末尾。
fn settle(doc: &mut Document, scroller: NodeId) {
	fit(doc, scroller);
	let Some(state) = doc.state::<Scroller>(scroller) else {
		return;
	};
	if state.glide.is_none() && state.following && state.auto_scroll {
		let viewport = state.viewport;
		write(doc, scroller, viewport, f32::MAX);
	}
	report(doc, scroller);
}

fn report(doc: &mut Document, scroller: NodeId) {
	let Some(state) = doc.state::<Scroller>(scroller) else {
		return;
	};
	let next = (state.glide.is_some() && state.following) || near(doc, state.viewport);
	if next == state.at_end {
		return;
	}
	let callback = state.on_change.clone();
	if let Some(state) = doc.state_mut::<Scroller>(scroller) {
		state.at_end = next;
	}
	sync_button(doc, scroller);
	if let Some(callback) = callback {
		callback(doc, next);
	}
}

/// 按钮只在不在末尾时存在。
fn sync_button(doc: &mut Document, scroller: NodeId) {
	let Some(state) = doc.state::<Scroller>(scroller) else {
		return;
	};
	let Some(name) = state.button_name.clone() else {
		return;
	};
	// 退场移除掉的按钮当作没有。
	let current = state.button.filter(|&button| doc.contains(button));
	let (at_end, viewport) = (state.at_end, state.viewport);
	match current {
		Some(button) if at_end => presence::remove(doc, button),
		Some(button) => presence::cancel(doc, button),
		None if at_end => {},
		None => {
			let button = doc.create(Tag::Button);
			doc.set_attr(button, "type", "button");
			doc.set_attr(button, "data-part", "to-end");
			doc.set_attr(button, "data-zx-tier", "moderate");
			doc.set_attr(button, "aria-label", name.to_string());
			Glyph::ArrowDown.mount(doc, button);
			doc.append(scroller, button);
			press::attach(doc, button);
			doc.on(button, EventKind::Click, move |doc, _| {
				// 按钮到末尾后会消失,键盘焦点留在滚动区。
				if doc.matches(button, ":focus-visible") {
					doc.focus(viewport);
				}
				scroll_to_end(doc, scroller);
			});
			if let Some(state) = doc.state_mut::<Scroller>(scroller) {
				state.button = Some(button);
			}
		},
	}
}

fn scroller_of(doc: &Document, node: NodeId) -> NodeId {
	doc.inclusive_ancestors(node)
		.find(|&n| doc.state::<Scroller>(n).is_some())
		.expect("MessageScroller parts need a MessageScroller around them")
}

/// 消息列,对读屏是 `log`。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct MessageScrollerContent {
	busy: bool,
}

impl MessageScrollerContent {
	pub fn new() -> Self {
		Self::default()
	}

	/// 回复流式输出时置位,读屏等整条完成再读。
	pub fn busy(mut self, busy: bool) -> Self {
		self.busy = busy;
		self
	}

	/// `scroller` 是 [`MessageScroller`] 的根。
	pub fn mount(self, doc: &mut Document, scroller: NodeId) -> NodeId {
		let scroller = scroller_of(doc, scroller);
		let state = doc.state::<Scroller>(scroller).expect("found above");
		let (viewport, spacer) = (state.viewport, state.spacer);
		let content = doc.create(Tag::Div);
		doc.set_attr(content, "data-part", "content");
		doc.set_attr(content, "data-zx-scroller-content", "");
		doc.set_attr(content, "role", "log");
		doc.insert_before(viewport, content, Some(spacer));
		set_busy(doc, content, self.busy);
		if let Some(state) = doc.state_mut::<Scroller>(scroller) {
			state.content = Some(content);
		}
		doc.observe_size(content, move |doc, _, _| settle(doc, scroller));
		// 布局过一次之后挂上的行才算新行;在此之前的都是历史。
		doc.after_layout(content, move |doc| doc.set_attr(content, "data-ready", ""));
		content
	}
}

/// 改 `aria-busy`。
pub fn set_busy(doc: &mut Document, content: NodeId, busy: bool) {
	if busy {
		doc.set_attr(content, "aria-busy", "true");
	} else {
		doc.remove_attr(content, "aria-busy");
	}
}

/// 消息列里的一行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct MessageScrollerItem {
	anchor: bool,
}

impl MessageScrollerItem {
	pub fn new() -> Self {
		Self::default()
	}

	/// 这一行挂上时滑到视口顶部(刚发出的用户消息)。
	pub fn anchor(mut self, anchor: bool) -> Self {
		self.anchor = anchor;
		self
	}

	/// `content` 是 [`MessageScrollerContent`] 返回的节点。
	pub fn mount(self, doc: &mut Document, content: NodeId) -> NodeId {
		let item = doc.create(Tag::Div);
		doc.set_attr(item, "data-part", "item");
		if self.anchor {
			doc.set_attr(item, "data-anchor", "");
		}
		doc.append(content, item);
		if self.anchor && doc.attr(content, "data-ready").is_some() {
			let scroller = scroller_of(doc, content);
			if let Some(state) = doc.state_mut::<Scroller>(scroller) {
				state.anchor = Some(item);
			}
			scroll_to_end(doc, scroller);
		}
		item
	}
}

/// 回到底部按钮;在末尾时不在文档里。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug, Default)]
pub struct MessageScrollerButton {
	label: Option<String>,
}

impl MessageScrollerButton {
	pub fn new() -> Self {
		Self::default()
	}

	/// 无障碍名称,默认 `Scroll to latest`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// `scroller` 是 [`MessageScroller`] 的根。
	pub fn mount(self, doc: &mut Document, scroller: NodeId) {
		let scroller = scroller_of(doc, scroller);
		if let Some(state) = doc.state_mut::<Scroller>(scroller) {
			state.button_name = Some(self.label.as_deref().unwrap_or("Scroll to latest").into());
		}
		sync_button(doc, scroller);
	}
}
