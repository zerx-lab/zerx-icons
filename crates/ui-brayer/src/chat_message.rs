//! `ChatMessage`:对话里的一条消息。用户消息是气泡,助手回复是纯文本。手感记录见
//! `components/chat-message/craft.md`。
//!
//! ```ignore
//! ChatMessage::new(ChatFrom::User).text("Hello").time("Monday 9:12 AM").mount(doc, parent);
//! ```
//!
//! 进场只播一次;在 `MessageScrollerContent` 里首次挂载时就有的消息不播。流式回复用 [`set_text`]
//! 追加。`QueuedStack` 出队的纯文字卡片连续变成同文的用户气泡。

use std::rc::Rc;

use brayer::{
	kit::motion::{self, Keyframe},
	sheet,
	ui::{
		Document, EventKind, NodeId, PointerType, Sheet, Tag,
		anim::{AnimId, Fill},
		css::{Property, TimingFunction},
	},
};

use crate::{
	file_thumbnail::{Attachment, FileThumbnail},
	primitives::{Layout, LayoutItem},
	theme::{self, Size},
	tokens::Spring,
};

const SHEET: Sheet = sheet!("chat_message.css");

/// 排队卡片交出矩形后,多久内出现的同文消息接手。
const MORPH_WINDOW_MS: f64 = 450.0;

/// 发送方。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatFrom {
	#[default]
	User,
	Assistant,
}

impl ChatFrom {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::User => "user",
			Self::Assistant => "assistant",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"user" => Some(Self::User),
			"assistant" => Some(Self::Assistant),
			_ => None,
		}
	}
}

type Build = Rc<dyn Fn(&mut Document, NodeId)>;

/// 一条消息。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ChatMessage {
	from:           ChatFrom,
	text:           String,
	content:        Option<Build>,
	files:          Vec<Attachment>,
	thumbnail_size: Option<f32>,
	time:           String,
	actions:        Option<Build>,
	still:          bool,
	size:           Option<Size>,
}

impl ChatMessage {
	pub fn new(from: ChatFrom) -> Self {
		Self { from, ..Self::default() }
	}

	/// 纯文本正文;空串时不渲染正文。
	pub fn text(mut self, text: impl Into<String>) -> Self {
		self.text = text.into();
		self
	}

	/// 富内容正文:挂载时调用 `build` 往正文里装节点。
	pub fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	/// 正文上方的附件。
	pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
		self.files = files.into_iter().collect();
		self
	}

	/// 缩略图边长(px),默认 64。
	pub fn thumbnail_size(mut self, size: f32) -> Self {
		self.thumbnail_size = Some(size);
		self
	}

	/// 用户消息的时间(已格式化);助手回复忽略。
	pub fn time(mut self, time: impl Into<String>) -> Self {
		self.time = time.into();
		self
	}

	/// 元信息行里的操作:挂载时调用 `build` 装按钮,每个按钮要有无障碍名称。
	pub fn actions(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.actions = Some(Rc::new(build));
		self
	}

	/// 是否播放进场,默认播放。
	pub fn animate_entrance(mut self, animate: bool) -> Self {
		self.still = !animate;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回消息的根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let history = doc.inclusive_ancestors(parent).any(|n| {
			doc.attr(n, "data-zx-scroller-content").is_some() && doc.attr(n, "data-ready").is_none()
		});
		let entrance = !self.still && !history;

		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-chat-message");
		doc.set_attr(root, "data-from", self.from.as_str());
		theme::scope_size(doc, root, self.size);

		if !self.files.is_empty() {
			let row = part(doc, root, Tag::Div, "attachments");
			let size = self.thumbnail_size.unwrap_or(64.0);
			for file in self.files {
				FileThumbnail::new(file).size(size).mount(doc, row);
			}
		}
		if !self.text.is_empty() || self.content.is_some() {
			let body = body(doc, root);
			if let Some(build) = &self.content {
				build(doc, body);
			} else {
				doc.set_text(body, &self.text);
			}
		}
		let time = (self.from == ChatFrom::User && !self.time.is_empty()).then_some(self.time);
		if time.is_some() || self.actions.is_some() {
			let meta = part(doc, root, Tag::Div, "meta");
			if let Some(time) = time {
				let node = part(doc, meta, Tag::Span, "time");
				doc.set_text(node, &time);
			}
			if let Some(build) = &self.actions {
				let actions = part(doc, meta, Tag::Div, "actions");
				build(doc, actions);
			}
		}
		// 触屏没有悬停:碰过一次就常显。
		if cfg!(any(target_os = "ios", target_os = "android")) {
			doc.set_attr(root, "data-touch", "");
		} else {
			doc.on(root, EventKind::PointerDown, move |doc, ev| {
				if ev.pointer.kind == PointerType::Touch {
					doc.set_attr(root, "data-touch", "");
				}
			});
		}
		if entrance {
			doc.set_attr(root, "data-enter", "");
			doc.on(root, EventKind::TransitionEnd, move |doc, ev| {
				if ev.target == root && ev.property == Some(Property::Transform) {
					doc.remove_attr(root, "data-enter");
				}
			});
		}

		join(doc, parent, root, entrance);

		if entrance && self.from == ChatFrom::User {
			// 排队卡片在同一次出队里交出矩形,布局后再接手。
			doc.after_layout(root, move |doc| morph(doc, root));
		}
		root
	}
}

/// 换正文(流式回复追加文字时用)。空串去掉正文。
pub fn set_text(doc: &mut Document, message: NodeId, text: &str) {
	let existing = find(doc, message, "body");
	match existing {
		Some(body) if text.is_empty() => doc.remove(body),
		Some(body) => doc.set_text(body, text),
		None if !text.is_empty() => {
			let body = body(doc, message);
			doc.set_text(body, text);
		},
		None => {},
	}
}

/// 建正文节点,放在元信息行之前。
fn body(doc: &mut Document, root: NodeId) -> NodeId {
	let body = doc.create(Tag::Div);
	doc.set_attr(body, "data-part", "body");
	doc.set_attr(body, "dir", "auto");
	let meta = find(doc, root, "meta");
	doc.insert_before(root, body, meta);
	body
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

fn find(doc: &Document, root: NodeId, name: &str) -> Option<NodeId> {
	doc.children(root)
		.iter()
		.copied()
		.find(|&n| doc.attr(n, "data-part").and_then(|v| v.text()).is_some_and(|v| v == name))
}

/* ── 同一容器里的消息:新消息追加时旧消息滑到新位置 ── */

#[derive(Clone)]
struct List {
	layout: Layout,
}

struct Key(u64);

#[derive(Default)]
struct Serial(u64);

/// 文档内递增的序号,给列表项和生成的 id 做稳定的键。
pub(crate) fn serial(doc: &mut Document) -> u64 {
	let serial = doc.ext::<Serial>();
	serial.0 += 1;
	serial.0
}

fn item_of(doc: &mut Document, node: NodeId) -> LayoutItem {
	let key = match doc.state::<Key>(node) {
		Some(key) => key.0,
		None => {
			let key = serial(doc);
			doc.set_state(node, Key(key));
			key
		},
	};
	LayoutItem::new(key, node)
}

fn join(doc: &mut Document, parent: NodeId, root: NodeId, entrance: bool) {
	let existing: Vec<NodeId> = doc
		.children(parent)
		.iter()
		.copied()
		.filter(|&n| doc.has_class(n, "zx-chat-message"))
		.collect();
	if existing.is_empty() {
		doc.append(parent, root);
		return;
	}
	let mut items: Vec<LayoutItem> = existing.iter().map(|&n| item_of(doc, n)).collect();
	let layout = match doc.state::<List>(parent) {
		Some(list) => list.layout.clone(),
		None => {
			let layout = Layout::attach(doc, parent, &items);
			doc.set_state(parent, List { layout: layout.clone() });
			layout
		},
	};
	// 先让列表认下现有的消息(删过的会在这里直接丢掉),再加新的。
	layout.place(doc, &items);
	items.push(item_of(doc, root));
	if entrance {
		layout.set(doc, &items);
	} else {
		layout.place(doc, &items);
	}
}

/* ── 排队卡片变气泡 ── */

#[derive(Default)]
struct Offered(Option<(String, [f32; 4], f64)>);

/// 排队卡片出队时交出自己的矩形,随后挂载的同文用户消息接手。
pub(crate) fn offer_morph(doc: &mut Document, text: &str, rect: [f32; 4]) {
	let now = doc.now;
	doc.ext::<Offered>().0 = Some((text.to_owned(), rect, now));
}

fn morph(doc: &mut Document, root: NodeId) {
	let Some(body) = find(doc, root, "body") else {
		return;
	};
	let Some((text, from, at)) = doc.ext::<Offered>().0.take() else {
		return;
	};
	if doc.now - at >= MORPH_WINDOW_MS || text != doc.text_content(body) {
		doc.ext::<Offered>().0 = Some((text, from, at));
		return;
	}
	doc.remove_attr(root, "data-enter");
	// 进场过渡已经起步;只有把过渡属性清掉它才会取消。
	doc.set_attr(root, "data-morph", "");
	if doc.reduced_motion {
		return;
	}
	let zoom = doc.current_zoom(body);
	let (width, height) = (from[2] / zoom, from[3] / zoom);
	// 气泡靠一侧对齐,换了尺寸落点也会变:按起始尺寸量一次,位移才能对准卡片。
	doc.set_style(body, format!("width: {width}px; height: {height}px"));
	let at = doc.rect(body).raw();
	doc.set_style(body, "");
	let translate = format!("{}px {}px", (from[0] - at.x) / zoom, (from[1] - at.y) / zoom);
	let start = Keyframe::new()
		.text(Property::Translate, &translate)
		.set(Property::Width, width)
		.set(Property::Height, height);
	animate_from(doc, body, start, Spring::MODERATE);
}

/// 从 `from` 弹到节点自己的样式,曲线取自速度档。
pub(crate) fn animate_from(doc: &mut Document, node: NodeId, from: Keyframe, spring: Spring) -> AnimId {
	let timing = motion::timing(
		spring.duration.as_secs_f64() * 1000.0,
		spring_easing(spring.stiffness, spring.damping),
		Fill::Backwards,
	);
	doc.animate(node, vec![from, Keyframe::new()], timing)
}

/// token 的刚度与阻尼换成框架按周期、回弹描述的弹簧缓动。
pub(crate) fn spring_easing(stiffness: f32, damping: f32) -> TimingFunction {
	let w = f64::from(stiffness).sqrt();
	TimingFunction::Spring {
		duration: (std::f64::consts::TAU / w) as f32,
		bounce:   (1.0 - f64::from(damping) / (2.0 * w)).max(0.0) as f32,
	}
}

