//! `QueuedStack`:叠放的排队卡片,队首在前,InputMessage 一组。手感记录见
//! `components/input-message/craft.md` 的 Q9–Q18。
//!
//! ```ignore
//! let stack = QueuedStack::new()
//!     .queue([QueuedMessage::new("q1", "Then update the docs")])
//!     .on_queue_change(|doc, queue| { /* 存下新顺序,再 set_queue */ })
//!     .mount(doc, area);
//! ```
//!
//! 它绝对定位在父元素底边(`bottom` 抬高),父元素要有 `position: relative`。队列归使用者:
//! 回调里改完自己的数据后用 [`set_queue`] 写回来。

use std::rc::Rc;

use brayer::{
	kit::motion::{self, Keyframe},
	sheet,
	ui::{
		Document, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
		anim::Fill,
		css::Property,
	},
};

use crate::{
	chat_message::{self, spring_easing},
	combobox::set_flag,
	file_thumbnail::{Attachment, FileThumbnail},
	glyphs::Glyph,
	primitives::{presence, press},
	theme::{self, Size},
	tokens::{Curve, Spring, Timing},
	tooltip::{Tooltip, TooltipGroup, TooltipSide},
};

const SHEET: Sheet = sheet!("queued_stack.css");

/// 收起时露出的边、展开时的间距,与卡高(样式里的 `--zx-queued-card`)一起决定排布。
const PEEK: f32 = 12.0;
const GAP: f32 = 8.0;
const DRAG_SLOP: f32 = 4.0;
/// 超过两张露边后新消息看不见:整叠先下沉这么多再弹回。
const RECOIL_FROM: f32 = -7.0;

/// 一条排队消息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedMessage {
	pub id:    String,
	pub text:  String,
	pub files: Vec<Attachment>,
}

impl QueuedMessage {
	pub fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
		Self { id: id.into(), text: text.into(), files: Vec::new() }
	}

	pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
		self.files = files.into_iter().collect();
		self
	}
}

/// 队列行、卡片与无障碍名称里用的文字:没有正文时数附件。
pub fn queued_message_text(item: &QueuedMessage) -> String {
	match item.files.len() {
		_ if !item.text.is_empty() => item.text.clone(),
		1 => "1 attachment".into(),
		count => format!("{count} attachments"),
	}
}

type QueueChange = Rc<dyn Fn(&mut Document, Vec<QueuedMessage>)>;
type ItemCallback = Rc<dyn Fn(&mut Document, &QueuedMessage)>;

/// 收起时整叠的高度(px),给对话区预留下内边距用。
pub fn queued_stack_height(count: usize, size: Size) -> f32 {
	if count == 0 {
		return 0.0;
	}
	let card = if size == Size::Compact { 38.0 } else { 44.0 };
	card + (count - 1).min(2) as f32 * PEEK
}

/// `1 queued message` / `{n} queued messages`。
pub fn queued_stack_label(count: usize) -> String {
	if count == 1 { "1 queued message".into() } else { format!("{count} queued messages") }
}

#[derive(Clone, Copy)]
struct Drag {
	/// 被拖卡片的节点。
	card:    NodeId,
	start_y: f32,
	/// 超过起拖距离后才有值。
	y:       Option<f32>,
}

#[derive(Clone)]
struct Card {
	node: NodeId,
	id:   String,
}

struct Stack {
	stack:     NodeId,
	total:     NodeId,
	queue:     Rc<Vec<QueuedMessage>>,
	cards:     Vec<Card>,
	hovering:  bool,
	pressing:  bool,
	focused:   bool,
	pinned:    bool,
	touch:     bool,
	/// 卡高,第一次布局后量到。
	height:    f32,
	count:     usize,
	head:      Option<QueuedMessage>,
	/// 使用者自己编辑或移除的,不做变气泡。
	taken:     Vec<String>,
	drag:      Option<Drag>,
	morph:     bool,
	on_change: Option<QueueChange>,
	on_edit:   Option<ItemCallback>,
	on_remove: Option<ItemCallback>,
}

/// 排队卡片堆。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct QueuedStack {
	queue:     Vec<QueuedMessage>,
	bottom:    f32,
	morph:     bool,
	size:      Option<Size>,
	on_change: Option<QueueChange>,
	on_edit:   Option<ItemCallback>,
	on_remove: Option<ItemCallback>,
}

impl QueuedStack {
	pub fn new() -> Self {
		Self::default()
	}

	/// 等待中的消息,下一条在前。
	pub fn queue(mut self, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
		self.queue = queue.into_iter().collect();
		self
	}

	/// 重排时调用,参数是新顺序;设了它才能拖动和用 Alt+方向键重排。
	pub fn on_queue_change(
		mut self,
		handler: impl Fn(&mut Document, Vec<QueuedMessage>) + 'static,
	) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 把卡片放回输入框编辑。
	pub fn on_edit(mut self, handler: impl Fn(&mut Document, &QueuedMessage) + 'static) -> Self {
		self.on_edit = Some(Rc::new(handler));
		self
	}

	/// 丢弃卡片。
	pub fn on_remove(mut self, handler: impl Fn(&mut Document, &QueuedMessage) + 'static) -> Self {
		self.on_remove = Some(Rc::new(handler));
		self
	}

	/// 距定位父元素底边的距离(px)。
	pub fn bottom(mut self, bottom: f32) -> Self {
		self.bottom = bottom;
		self
	}

	/// 队首发出时,卡片连续变成对话区里的用户气泡。
	pub fn morph_to_message(mut self, morph: bool) -> Self {
		self.morph = morph;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: impl Into<Option<Size>>) -> Self {
		self.size = size.into();
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-queued-stack");
		theme::scope_size(doc, root, self.size);
		doc.style(root).set(Property::Bottom, self.bottom);
		if cfg!(any(target_os = "ios", target_os = "android")) {
			doc.set_attr(root, "data-touch", "");
		}
		doc.append(parent, root);
		let group = TooltipGroup::new().mount(doc, root);
		let stack = part(doc, group, Tag::Div, "stack");
		let slot = part(doc, stack, Tag::Div, "slot");
		let total = part(doc, slot, Tag::Span, "total");
		doc.set_attr(total, "aria-hidden", "true");
		let indicator = part(doc, slot, Tag::Span, "indicator");
		Glyph::CornerDownLeft.mount(doc, indicator);
		// 气泡打开时现读条数。
		Tooltip::rich(move |doc, node| {
			let count = doc.state::<Stack>(root).map_or(0, |state| state.count);
			doc.set_text(node, &queued_stack_label(count));
		})
		.side(TooltipSide::Left)
		.attach(doc, indicator);
		let collapse = part(doc, slot, Tag::Button, "collapse-stack");
		doc.set_attr(collapse, "type", "button");
		doc.set_attr(collapse, "aria-label", "Collapse queued messages");
		Glyph::ChevronDown.mount(doc, collapse);
		press::attach(doc, collapse);
		Tooltip::new("Collapse").side(TooltipSide::Left).attach(doc, collapse);

		doc.set_state(root, Stack {
			stack,
			total,
			queue: Rc::default(),
			cards: Vec::new(),
			hovering: false,
			pressing: false,
			focused: false,
			pinned: false,
			touch: false,
			height: 0.0,
			count: 0,
			head: None,
			taken: Vec::new(),
			drag: None,
			morph: self.morph,
			on_change: self.on_change,
			on_edit: self.on_edit,
			on_remove: self.on_remove,
		});
		listen(doc, root);
		// 卡高随尺寸档,量左侧槽(与卡同高)。
		doc.observe_size(slot, move |doc, slot, size| {
			let height = size.h / doc.current_zoom(slot);
			if let Some(state) = doc.state_mut::<Stack>(root)
				&& height > 0.0
				&& (state.height - height).abs() > 0.1
			{
				state.height = height;
				sync(doc, root);
			}
		});
		set_queue(doc, root, self.queue);
		root
	}
}

/// 换队列内容或顺序。
pub fn set_queue(doc: &mut Document, root: NodeId, queue: Vec<QueuedMessage>) {
	let Some(state) = doc.state::<Stack>(root) else {
		return;
	};
	let (stack, old, previous) = (state.stack, state.cards.clone(), state.queue.clone());
	let queue = Rc::new(queue);
	for card in &old {
		if !queue.iter().any(|item| item.id == card.id) && !presence::is_leaving(doc, card.node) {
			leave(doc, root, card);
		}
	}
	let mounted = state_count(doc, root) > 0;
	let mut cards = Vec::with_capacity(queue.len());
	for item in queue.iter() {
		let existing = old
			.iter()
			.find(|card| card.id == item.id && doc.contains(card.node))
			.cloned();
		let card = match existing {
			Some(card) => {
				presence::cancel(doc, card.node);
				if previous.iter().any(|old| old.id == item.id && !same(old, item)) {
					fill(doc, card.node, item);
				}
				card
			},
			None => {
				let node = doc.create(Tag::Div);
				doc.set_attr(node, "data-part", "card");
				doc.set_attr(node, "data-id", item.id.clone());
				doc.set_attr(node, "data-zx-tier", "moderate");
				doc.set_attr(node, "tabindex", "0");
				doc.set_attr(node, "role", "group");
				doc.append(stack, node);
				fill(doc, node, item);
				if mounted || doc.state::<Stack>(root).is_some_and(|s| s.height > 0.0) {
					doc.set_attr(node, "data-new", "");
				}
				Card { node, id: item.id.clone() }
			},
		};
		cards.push(card);
	}
	// 卡片按队列顺序排在文档里(Tab 顺序);拖着的那张不挪,免得丢掉指针。
	let pinned = doc.state::<Stack>(root).and_then(|s| s.drag).map(|drag| drag.card);
	let at = pinned.and_then(|node| cards.iter().position(|card| card.node == node));
	match at {
		Some(at) => {
			let pivot = cards[at].node;
			for card in &cards[..at] {
				doc.insert_before(stack, card.node, Some(pivot));
			}
			for card in &cards[at + 1..] {
				doc.append(stack, card.node);
			}
		},
		None => {
			let order: Vec<NodeId> = doc
				.children(stack)
				.iter()
				.copied()
				.filter(|&n| cards.iter().any(|card| card.node == n))
				.collect();
			if !order.iter().copied().eq(cards.iter().map(|card| card.node)) {
				let focused = doc.focused().filter(|f| order.contains(f));
				for card in &cards {
					doc.append(stack, card.node);
				}
				if let Some(focused) = focused {
					doc.focus(focused);
				}
			}
		},
	}
	if let Some(state) = doc.state_mut::<Stack>(root) {
		state.queue = queue;
		state.cards = cards;
	}
	sync(doc, root);
}

fn state_count(doc: &Document, root: NodeId) -> usize {
	doc.state::<Stack>(root).map_or(0, |state| state.count)
}

/// 卡片内容是否没变(附件身份与文字)。
fn same(a: &QueuedMessage, b: &QueuedMessage) -> bool {
	a.text == b.text && a.files == b.files
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

/// 装卡片内容:缩略图、文字、编辑与移除。
fn fill(doc: &mut Document, card: NodeId, item: &QueuedMessage) {
	while let Some(&child) = doc.children(card).first() {
		doc.remove(child);
	}
	if !item.files.is_empty() {
		let files = part(doc, card, Tag::Span, "card-files");
		for file in item.files.iter().take(3) {
			FileThumbnail::new(file.clone()).mount(doc, files);
		}
		if item.files.len() > 3 {
			let more = part(doc, files, Tag::Span, "more");
			doc.set_text(more, &format!("+{}", item.files.len() - 3));
		}
	}
	let text = queued_message_text(item);
	let label = part(doc, card, Tag::Span, "card-text");
	doc.set_attr(label, "dir", "auto");
	doc.set_text(label, &text);
	let actions = part(doc, card, Tag::Span, "card-actions");
	for (name, glyph, verb, tip) in [
		("card-edit", Glyph::Pencil, "Edit", "Edit"),
		("card-remove", Glyph::Close, "Remove", "Remove"),
	] {
		let button = part(doc, actions, Tag::Button, name);
		doc.set_attr(button, "type", "button");
		doc.set_attr(button, "aria-label", format!("{verb} queued message: {text}"));
		glyph.mount(doc, button);
		press::attach(doc, button);
		Tooltip::new(tip).side(TooltipSide::Top).attach(doc, button);
	}
}

/// 一张卡离队:纯文字队首发出时交出矩形,否则淡出。
fn leave(doc: &mut Document, root: NodeId, card: &Card) {
	let Some(state) = doc.state_mut::<Stack>(root) else {
		return;
	};
	let taken = state.taken.iter().position(|id| *id == card.id);
	if let Some(at) = taken {
		state.taken.swap_remove(at);
	}
	let morph = (state.morph
		&& taken.is_none()
		&& !state.pressing
		&& state.drag.is_none())
	.then(|| {
		state
			.head
			.as_ref()
			.filter(|head| head.id == card.id && head.files.is_empty())
			.map(|head| head.text.clone())
	})
	.flatten();
	doc.set_attr(card.node, "data-exiting", "");
	match morph {
		Some(text) => {
			let rect = doc.rect(card.node).raw();
			chat_message::offer_morph(doc, &text, [rect.x, rect.y, rect.w, rect.h]);
			doc.remove(card.node);
		},
		None => presence::remove(doc, card.node),
	}
}

/// 按当前状态摆放卡片、槽位和整叠高度。
fn sync(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<Stack>(root) else {
		return;
	};
	let total = state.queue.len();
	if total == 0 {
		state.pinned = false;
		state.focused = false;
		state.hovering = false;
	}
	let open = total > 0
		&& (state.hovering
			|| state.pressing
			|| state.focused
			|| state.pinned
			|| state.drag.is_some_and(|drag| drag.y.is_some()));
	let (stack, counter) = (state.stack, state.total);
	let (height, count, pinned, drag) = (state.height, state.count, state.pinned, state.drag);
	let cards = state.cards.clone();
	let queue = state.queue.clone();
	state.count = total;
	state.head = queue.first().cloned();

	set_flag(doc, root, "data-expanded", open);
	set_flag(doc, root, "data-pinned", pinned);
	set_flag(doc, root, "data-empty", total == 0);
	for (index, card) in cards.iter().enumerate() {
		if !doc.contains(card.node) {
			continue;
		}
		let (y, scale, opacity) = if open {
			(-(index as f32) * (height + GAP), 1.0, 1.0)
		} else {
			let depth = index.min(2) as f32;
			(-depth * PEEK, 1.0 - depth * 0.05, if index > 2 { 0.0 } else { 1.0 })
		};
		let dragged = drag
			.filter(|drag| drag.card == card.node)
			.and_then(|drag| drag.y);
		let (y, scale, opacity) = dragged.map_or((y, scale, opacity), |y| (y, 1.03, 1.0));
		set_flag(doc, card.node, "data-dragging", dragged.is_some());
		let z = if dragged.is_some() { 200 } else { 100 - index as i32 };
		let mut style = doc.style(card.node);
		style.set(Property::ZIndex, z);
		style.text(Property::Translate, &format!("0px {y}px"));
		style.text(Property::Scale, &format!("{scale}"));
		style.set(Property::Opacity, opacity);
		// 透明的卡不可聚焦;展开后都能走到。
		set_flag(doc, card.node, "inert", !open && index > 2);
		if let Some(item) = queue.get(index) {
			doc.set_attr(
				card.node,
				"aria-label",
				format!(
					"Queued message {} of {total}: {}",
					index + 1,
					queued_message_text(item)
				),
			);
		}
		if doc.attr(card.node, "data-new").is_some() {
			doc.remove_attr(card.node, "data-new");
			let mut from = Keyframe::new().set(Property::Opacity, 0.0);
			if count > 0 && !doc.reduced_motion {
				from = from
					.text(Property::Translate, &format!("0px {}px", y + 14.0))
					.text(Property::Scale, "0.96");
			}
			chat_message::animate_from(doc, card.node, from, Spring::MODERATE);
		}
	}

	let tall = if open {
		total as f32 * height + (total - 1) as f32 * GAP
	} else if total > 0 {
		height + (total - 1).min(2) as f32 * PEEK
	} else {
		0.0
	};
	if height > 0.0 {
		doc.style(root).set(Property::Height, tall);
	}
	if !open && count > 0 && total > count {
		recoil(doc, stack);
	}
	set_flag(doc, counter, "data-over", total > 3);
	doc.set_text(counter, &total.to_string());
}

fn recoil(doc: &mut Document, stack: NodeId) {
	if doc.reduced_motion {
		return;
	}
	let Curve::Spring { stiffness, damping, .. } = Timing::RECOIL.curve else {
		return;
	};
	let timing = motion::timing(
		Timing::RECOIL.duration.as_secs_f64() * 1000.0,
		spring_easing(stiffness, damping),
		Fill::Backwards,
	);
	let from = Keyframe::new().text(Property::Translate, &format!("0px {RECOIL_FROM}px"));
	doc.animate(stack, vec![from, Keyframe::new()], timing);
}

/// `node` 所在的卡片与队列里对应的项。
fn entry(doc: &Document, root: NodeId, node: NodeId) -> Option<(NodeId, usize, QueuedMessage)> {
	let state = doc.state::<Stack>(root)?;
	let card = doc
		.inclusive_ancestors(node)
		.find(|&n| state.cards.iter().any(|card| card.node == n))?;
	let index = state.cards.iter().position(|c| c.node == card)?;
	Some((card, index, state.queue.get(index)?.clone()))
}

/// `node` 往上到 `root` 为止第一个带 `data-part` 按钮。
fn action(doc: &Document, root: NodeId, node: NodeId) -> Option<String> {
	doc.inclusive_ancestors(node)
		.take_while(|&n| n != root)
		.find(|&n| doc.node(n).tag() == Some(Tag::Button))
		.and_then(|n| doc.attr(n, "data-part").and_then(|v| v.text()).map(|v| v.to_string()))
}

fn edit(doc: &mut Document, root: NodeId, item: &QueuedMessage) {
	let Some(state) = doc.state_mut::<Stack>(root) else {
		return;
	};
	state.taken.push(item.id.clone());
	state.focused = false;
	state.pinned = false;
	if let Some(callback) = state.on_edit.clone() {
		callback(doc, item);
	}
}

fn remove(doc: &mut Document, root: NodeId, card: NodeId, index: usize, item: &QueuedMessage) {
	let Some(state) = doc.state_mut::<Stack>(root) else {
		return;
	};
	state.taken.push(item.id.clone());
	let callback = state.on_remove.clone();
	let neighbour = state
		.cards
		.get(index + 1)
		.or_else(|| index.checked_sub(1).and_then(|i| state.cards.get(i)))
		.map(|card| card.node);
	if let Some(neighbour) = neighbour
		&& doc
			.focused()
			.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == card))
	{
		doc.focus(neighbour);
	}
	if let Some(callback) = callback {
		callback(doc, item);
	}
}

/// 把第 `from` 项挪到 `to`,交给使用者。
fn reorder(doc: &mut Document, root: NodeId, from: usize, to: usize) {
	let Some(state) = doc.state::<Stack>(root) else {
		return;
	};
	if from == to || to >= state.queue.len() || from >= state.queue.len() {
		return;
	}
	let Some(callback) = state.on_change.clone() else {
		return;
	};
	let mut next = (*state.queue).clone();
	let item = next.remove(from);
	next.insert(to, item);
	callback(doc, next);
}

fn drag_move(doc: &mut Document, root: NodeId, ev: &Event) {
	let Some(state) = doc.state::<Stack>(root) else {
		return;
	};
	let Some(mut drag) = state.drag else {
		return;
	};
	if drag.y.is_none() && (ev.y - drag.start_y).abs() <= DRAG_SLOP {
		return;
	}
	let (height, last) = (state.height, state.queue.len().saturating_sub(1));
	let from = state.cards.iter().position(|card| card.node == drag.card);
	// 整叠贴在底边,展开高度在变,底边不动。
	let bottom = doc.rect(root).raw().bottom();
	let zoom = doc.current_zoom(root);
	let pitch = height + GAP;
	let up = (bottom - ev.y) / zoom;
	drag.y = Some((height / 2.0 - up).clamp(-(last as f32) * pitch, 0.0));
	if let Some(state) = doc.state_mut::<Stack>(root) {
		state.drag = Some(drag);
	}
	if let Some(from) = from {
		reorder(doc, root, from, ((up / pitch).floor().max(0.0) as usize).min(last));
	}
	sync(doc, root);
}

fn release(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<Stack>(root) else {
		return;
	};
	if !state.pressing {
		return;
	}
	state.pressing = false;
	let dragged = state.drag.take().is_some_and(|drag| drag.y.is_some());
	let queue = (*state.queue).clone();
	if dragged {
		// 拖动中没挪的那张卡,放手后归位到文档里应在的地方。
		set_queue(doc, root, queue);
	} else {
		sync(doc, root);
	}
}

fn listen(doc: &mut Document, root: NodeId) {
	for (kind, inside) in [(EventKind::PointerEnter, true), (EventKind::PointerLeave, false)] {
		doc.on(root, kind, move |doc, ev| {
			// 触屏点按会合成进入事件,不算悬停。
			if ev.pointer.kind == PointerType::Touch {
				return;
			}
			if let Some(state) = doc.state_mut::<Stack>(root) {
				state.hovering = inside;
				sync(doc, root);
			}
		});
	}
	doc.on(root, EventKind::PointerDown, move |doc, ev| {
		let touch = ev.pointer.kind == PointerType::Touch;
		if touch {
			doc.set_attr(root, "data-touch", "");
		}
		let card = entry(doc, root, ev.target).map(|(card, ..)| card);
		let button = action(doc, root, ev.target).is_some();
		let Some(state) = doc.state_mut::<Stack>(root) else {
			return;
		};
		state.touch = touch;
		if ev.button != PointerButton::Primary || button {
			return;
		}
		let Some(card) = card else {
			return;
		};
		// 拖动只在展开时。
		let open = state.hovering || state.focused || state.pinned;
		if open && state.on_change.is_some() {
			state.drag = Some(Drag { card, start_y: ev.y, y: None });
		}
		state.pressing = true;
		sync(doc, root);
	});
	doc.on(root, EventKind::PointerMove, move |doc, ev| drag_move(doc, root, ev));
	for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
		doc.on(root, kind, move |doc, _| release(doc, root));
	}
	doc.on(root, EventKind::Click, move |doc, ev| {
		let target = ev.target;
		let found = entry(doc, root, target);
		match action(doc, root, target).as_deref() {
			Some("collapse-stack") => {
				if let Some(state) = doc.state_mut::<Stack>(root) {
					state.pinned = false;
					state.hovering = false;
					state.focused = false;
				}
			},
			Some("card-edit") => {
				if let Some((_, _, item)) = &found {
					edit(doc, root, item);
				}
			},
			Some("card-remove") => {
				if let Some((card, index, item)) = &found {
					remove(doc, root, *card, *index, item);
				}
			},
			_ => {
				if found.is_some()
					&& let Some(state) = doc.state_mut::<Stack>(root)
					&& state.touch
				{
					state.pinned = true;
				}
			},
		}
		sync(doc, root);
	});
	doc.on(root, EventKind::DblClick, move |doc, ev| {
		if action(doc, root, ev.target).is_some() {
			return;
		}
		if let Some((_, _, item)) = entry(doc, root, ev.target) {
			edit(doc, root, &item);
		}
	});
	doc.on(root, EventKind::KeyDown, move |doc, ev| {
		let Some((card, index, item)) = entry(doc, root, ev.target) else {
			return;
		};
		if card != ev.target {
			return;
		}
		match ev.key {
			Some(Key::Enter | Key::F(2)) => edit(doc, root, &item),
			Some(Key::Delete | Key::Backspace) => remove(doc, root, card, index, &item),
			// 队首在下:向上就是往队尾挪。
			Some(Key::Up) if ev.mods.alt => reorder(doc, root, index, index + 1),
			Some(Key::Down) if ev.mods.alt => {
				if let Some(to) = index.checked_sub(1) {
					reorder(doc, root, index, to);
				}
			},
			_ => return,
		}
		ev.prevent();
	});
	doc.on(root, EventKind::FocusIn, move |doc, ev| {
		if doc.matches(ev.target, ":focus-visible")
			&& let Some(state) = doc.state_mut::<Stack>(root)
		{
			state.focused = true;
			sync(doc, root);
		}
	});
	doc.on(root, EventKind::FocusOut, move |doc, _| {
		let inside = doc
			.focused()
			.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == root));
		if !inside && let Some(state) = doc.state_mut::<Stack>(root) {
			state.focused = false;
			sync(doc, root);
		}
	});
}
