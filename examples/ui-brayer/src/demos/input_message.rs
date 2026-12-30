use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::ui::{Document, NodeId, Tag, TimerId};
use serde_json::Value;
use zerx_ui_brayer::{
	Attachment, Button, ButtonSize, ButtonVariant, ChatFrom, ChatMessage, InputMessage,
	InputMessageAttach, InputMessageStatus, MessageScroller, MessageScrollerButton,
	MessageScrollerContent, MessageScrollerItem, QueuedMessage, QueuedStack, ThinkingIndicator,
	button, chat_message, input_message, message_scroller, queued_stack,
	theme::Size,
};

use super::{
	Component,
	sample_files::{brief, photo},
};

pub const COMPONENT: Component = Component {
	name:  "input-message",
	demos: &[
		("basic", basic),
		("suggestions", suggestions),
		("attachments", attachments),
		("queued-messages", queued_messages),
		("transcript", transcript),
		("left-slot", left_slot),
		("right-slot", right_slot),
		("send-handler", send_handler),
		("disabled", disabled),
		("playground", playground),
	],
};

const SUGGESTIONS: [&str; 4] = [
	"Summarize the last release notes",
	"Draft a reply to the design review",
	"Explain how the spring tiers differ",
	"Plan the next sprint in five bullets",
];
const HISTORY: &str = "Make this composer feel lighter";
const SUGGESTION: &str = "What changed since yesterday?";

/// 回调里要用到组件自己的节点,挂载后才知道。
type Handle = Rc<Cell<Option<NodeId>>>;

fn node(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

/// 宽 520 的纵向排列。
fn column(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	node(
		doc,
		parent,
		Tag::Div,
		&format!("display: flex; flex-direction: column; width: 520px; max-width: 100%; {style}"),
	)
}

fn attach(doc: &mut Document, slot: NodeId) {
	InputMessageAttach::new().mount(doc, slot);
}

fn ghost_button(doc: &mut Document, parent: NodeId, text: &str, on_click: impl Fn(&mut Document) + 'static) -> NodeId {
	Button::new(text)
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.on_click(on_click)
		.mount(doc, parent)
}

fn clear(doc: &mut Document, composer: &Handle) {
	if let Some(composer) = composer.get() {
		input_message::set_value(doc, composer, "");
	}
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "gap: 12px");
	let sent = node(
		doc,
		area,
		Tag::P,
		"margin: 0; font-size: 13px; color: var(--zx-muted-foreground)",
	);
	doc.set_text(sent, "Nothing sent yet.");
	let me = Handle::default();
	let handle = me.clone();
	me.set(Some(
		InputMessage::new()
			.on_send(move |doc, text, _, _| {
				doc.set_text(sent, &format!("You sent: {text}"));
				clear(doc, &handle);
			})
			.mount(doc, area),
	));
}

/// 发送后记进历史并清空。
fn with_history(composer: InputMessage, doc: &mut Document, parent: NodeId) {
	let me = Handle::default();
	let handle = me.clone();
	let sent = RefCell::new(vec![HISTORY.to_owned()]);
	me.set(Some(
		composer
			.on_send(move |doc, text, _, _| {
				let Some(composer) = handle.get() else {
					return;
				};
				if !text.is_empty() {
					sent.borrow_mut().push(text.to_owned());
					input_message::set_history(doc, composer, sent.borrow().iter().cloned());
				}
				input_message::set_value(doc, composer, "");
				input_message::set_files(doc, composer, Vec::new());
			})
			.mount(doc, parent),
	));
}

fn suggestions(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "justify-content: flex-start; height: 320px");
	with_history(
		InputMessage::new()
			.placeholder_suggestion(SUGGESTION)
			.suggestions(SUGGESTIONS)
			.history([HISTORY]),
		doc,
		area,
	);
}

/// 消息区:撑满剩余高度,返回内容列。
fn thread(doc: &mut Document, parent: NodeId, padding: &str) -> (NodeId, NodeId) {
	let scroller = MessageScroller::new().mount(doc, parent);
	doc.set_style(scroller, "flex: 1");
	let content = MessageScrollerContent::new().mount(doc, scroller);
	doc.set_style(content, &format!("gap: 12px; {padding}"));
	MessageScrollerButton::new().mount(doc, scroller);
	(scroller, content)
}

fn say(doc: &mut Document, content: NodeId, from: ChatFrom, text: &str, files: &[Attachment]) -> NodeId {
	let item = MessageScrollerItem::new()
		.anchor(from == ChatFrom::User)
		.mount(doc, content);
	ChatMessage::new(from)
		.text(text)
		.files(files.iter().cloned())
		.mount(doc, item)
}

fn attachments(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "gap: 8px; height: 400px");
	let header = node(doc, area, Tag::Div, "display: flex; justify-content: flex-end");
	let me = Handle::default();
	let messages = Handle::default();
	let (composer, list) = (me.clone(), messages.clone());
	ghost_button(doc, header, "Reset", move |doc| {
		let (Some(composer), Some(list)) = (composer.get(), list.get()) else {
			return;
		};
		input_message::set_value(doc, composer, "");
		input_message::set_files(doc, composer, vec![photo(), brief()]);
		for item in doc.children(list).to_vec() {
			doc.remove(item);
		}
	});
	let (_, content) = thread(doc, area, "padding: 4px 0");
	messages.set(Some(content));
	let handle = me.clone();
	me.set(Some(
		InputMessage::new()
			.default_files([photo(), brief()])
			.left_slot(attach)
			.on_send(move |doc, text, files, _| {
				say(doc, content, ChatFrom::User, text, files);
				if let Some(composer) = handle.get() {
					input_message::set_value(doc, composer, "");
					input_message::set_files(doc, composer, Vec::new());
				}
			})
			.mount(doc, area),
	));
}

/* ── 对话:假回复逐词出现 ── */

type Turn = (ChatFrom, &'static str);

struct Script {
	reply:     &'static str,
	/// 开始出字前的等待。
	think_ms:  f64,
	/// 每个词的间隔。
	word_ms:   f64,
}

struct Chat {
	script:    Script,
	content:   NodeId,
	composer:  Handle,
	stack:     Handle,
	status:    Cell<InputMessageStatus>,
	playing:   Cell<bool>,
	words:     Cell<usize>,
	/// 正在出字的回复。
	reply:     Cell<Option<NodeId>>,
	thinking:  Cell<Option<NodeId>>,
	timer:     Cell<Option<TimerId>>,
	queue:     RefCell<Vec<QueuedMessage>>,
}

impl Chat {
	fn new(script: Script, content: NodeId, status: InputMessageStatus, playing: bool) -> Rc<Self> {
		Rc::new(Self {
			script,
			content,
			composer: Handle::default(),
			stack: Handle::default(),
			status: Cell::new(status),
			playing: Cell::new(playing),
			words: Cell::new(0),
			reply: Cell::new(None),
			thinking: Cell::new(None),
			timer: Cell::new(None),
			queue: RefCell::default(),
		})
	}

	/// 列表末尾的思考指示只在 `submitted` 时有。
	fn indicate(&self, doc: &mut Document) {
		let wanted = self.status.get() == InputMessageStatus::Submitted;
		match self.thinking.get() {
			Some(node) if !wanted => {
				doc.remove(node);
				self.thinking.set(None);
			},
			None if wanted => {
				self.thinking.set(Some(ThinkingIndicator::new().mount(doc, self.content)));
			},
			_ => {},
		}
	}

	fn set_status(self: &Rc<Self>, doc: &mut Document, status: InputMessageStatus) {
		self.status.set(status);
		self.indicate(doc);
		message_scroller::set_busy(doc, self.content, status == InputMessageStatus::Streaming);
		self.schedule(doc);
		// 放在最后:结束时输入框会发出队首,在 `on_send` 里又改状态。
		if let Some(composer) = self.composer.get() {
			input_message::set_status(doc, composer, status);
		}
	}

	fn schedule(self: &Rc<Self>, doc: &mut Document) {
		if let Some(timer) = self.timer.take() {
			doc.cancel_timer_for(self.content, timer);
		}
		if !self.playing.get() {
			return;
		}
		let delay = match self.status.get() {
			InputMessageStatus::Submitted => self.script.think_ms,
			InputMessageStatus::Streaming => self.script.word_ms,
			_ => return,
		};
		let chat = self.clone();
		self.timer.set(Some(doc.after_for(self.content, delay, move |doc| {
			chat.timer.set(None);
			chat.step(doc);
		})));
	}

	fn step(self: &Rc<Self>, doc: &mut Document) {
		let starting = self.status.get() == InputMessageStatus::Submitted;
		let next = if starting { 1 } else { self.words.get() + 1 };
		let words: Vec<&str> = self.script.reply.split(' ').collect();
		if next > words.len() {
			self.set_status(doc, InputMessageStatus::Idle);
			return;
		}
		self.words.set(next);
		let text = words[..next].join(" ");
		if starting {
			self.status.set(InputMessageStatus::Streaming);
			self.indicate(doc);
			self.reply.set(Some(say(doc, self.content, ChatFrom::Assistant, &text, &[])));
		} else if let Some(reply) = self.reply.get() {
			chat_message::set_text(doc, reply, &text);
		}
		self.set_status(doc, InputMessageStatus::Streaming);
	}

	/// 队列一处改,卡片堆、输入框和消息区的下内边距一起跟上。
	fn set_queue(&self, doc: &mut Document, queue: Vec<QueuedMessage>) {
		*self.queue.borrow_mut() = queue.clone();
		if let Some(stack) = self.stack.get() {
			queued_stack::set_queue(doc, stack, queue.clone());
		}
		let room = queued_stack::queued_stack_height(queue.len(), Size::Default) + 16.0;
		doc.set_style(self.content, &format!("gap: 12px; padding-bottom: {room}px"));
		if let Some(composer) = self.composer.get() {
			input_message::set_queue(doc, composer, queue);
		}
	}

	fn without(&self, doc: &mut Document, id: &str) {
		let queue = self.queue.borrow().iter().filter(|item| item.id != id).cloned().collect();
		self.set_queue(doc, queue);
	}
}

const HISTORY_TURNS: [Turn; 4] = [
	(ChatFrom::User, "What changed since yesterday?"),
	(
		ChatFrom::Assistant,
		"Two fixes landed: the composer keeps focus after sending, and long file names no longer push the buttons out.",
	),
	(ChatFrom::User, "Anything left before the release?"),
	(
		ChatFrom::Assistant,
		"Only the release notes. The checks are green and the icons have been reviewed in both themes.",
	),
];

fn transcript(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "gap: 8px; height: 440px");
	let (_, content) = thread(doc, area, "padding: 4px 0");
	for (from, text) in HISTORY_TURNS {
		say(doc, content, from, text, &[]);
	}
	let chat = Chat::new(
		Script {
			reply:    "The spring tiers are picked by the size of the moving surface. Small things such as hover fills and tooltips use the fast tier. Selection indicators and switches use the moderate tier. Dialogs use the slow tier, because a large surface needs more time to read as one object. Exits are shorter than entrances and never bounce, and with reduced motion only the fades remain.",
			think_ms: 600.0,
			word_ms:  45.0,
		},
		content,
		InputMessageStatus::Idle,
		true,
	);
	let (stop, send) = (chat.clone(), chat.clone());
	chat.composer.set(Some(
		InputMessage::new()
			.status(InputMessageStatus::Idle)
			.on_stop(move |doc| stop.set_status(doc, InputMessageStatus::Idle))
			.on_send(move |doc, text, _, _| {
				say(doc, send.content, ChatFrom::User, text, &[]);
				if let Some(composer) = send.composer.get() {
					input_message::set_value(doc, composer, "");
				}
				send.words.set(0);
				send.set_status(doc, InputMessageStatus::Submitted);
			})
			.mount(doc, area),
	));
}

fn waiting() -> Vec<QueuedMessage> {
	vec![
		QueuedMessage::new("mockups", "Match these mockups").files([photo(), brief()]),
		QueuedMessage::new("spacing", "Tighten the spacing"),
		QueuedMessage::new(
			"contrast",
			"Check color contrast across the dashboard and propose token values that pass",
		),
	]
}

/// 队列示例的对话与输入框;重置时整个重建。
fn conversation(doc: &mut Document, parent: NodeId) -> Rc<Chat> {
	let (_, content) = thread(doc, parent, "");
	say(doc, content, ChatFrom::User, HISTORY, &[]);
	let chat = Chat::new(
		Script {
			reply:    "Sure. I will start with the frame, then tune the spacing between the field and the action row so the composer reads as one surface.",
			think_ms: 4000.0,
			word_ms:  150.0,
		},
		content,
		InputMessageStatus::Submitted,
		false,
	);
	chat.indicate(doc);

	// 零高的定位行:叠在输入框上方 8px。
	let dock = node(doc, parent, Tag::Div, "position: relative");
	let (change, edit, remove) = (chat.clone(), chat.clone(), chat.clone());
	chat.stack.set(Some(
		QueuedStack::new()
			.queue(waiting())
			.bottom(8.0)
			.morph_to_message(true)
			.on_queue_change(move |doc, queue| change.set_queue(doc, queue))
			.on_edit(move |doc, item| {
				edit.without(doc, &item.id);
				if let Some(composer) = edit.composer.get() {
					input_message::set_value(doc, composer, &item.text);
					input_message::set_files(doc, composer, item.files.clone());
				}
			})
			.on_remove(move |doc, item| remove.without(doc, &item.id))
			.mount(doc, dock),
	));

	let (change, stop, send) = (chat.clone(), chat.clone(), chat.clone());
	chat.composer.set(Some(
		InputMessage::new()
			.default_files([])
			.queue(waiting())
			.on_queue_change(move |doc, queue| change.set_queue(doc, queue))
			.show_queue(false)
			.status(InputMessageStatus::Submitted)
			.left_slot(attach)
			.on_stop(move |doc| stop.set_status(doc, InputMessageStatus::Idle))
			.on_send(move |doc, text, files, queued| {
				say(doc, send.content, ChatFrom::User, text, files);
				send.words.set(0);
				// 出队的消息不动输入框里的草稿。
				if queued.is_none()
					&& let Some(composer) = send.composer.get()
				{
					input_message::set_value(doc, composer, "");
					input_message::set_files(doc, composer, Vec::new());
				}
				send.set_status(doc, InputMessageStatus::Submitted);
			})
			.mount(doc, parent),
	));
	chat.set_queue(doc, waiting());
	chat
}

fn queued_messages(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "height: 408px");
	let bar = node(
		doc,
		area,
		Tag::Div,
		"display: flex; justify-content: flex-end; gap: 4px; padding-bottom: 8px",
	);
	let body = node(doc, area, Tag::Div, "display: flex; flex-direction: column; flex: 1; min-height: 0");
	let chat = Rc::new(RefCell::new(None::<Rc<Chat>>));
	let play = Handle::default();

	let (current, label) = (chat.clone(), play.clone());
	play.set(Some(ghost_button(doc, bar, "Play", move |doc| {
		let Some(chat) = current.borrow().clone() else {
			return;
		};
		chat.playing.set(!chat.playing.get());
		if let Some(play) = label.get() {
			button::set_text(doc, play, if chat.playing.get() { "Pause" } else { "Play" });
		}
		chat.schedule(doc);
	})));
	let (current, label) = (chat.clone(), play.clone());
	ghost_button(doc, bar, "Reset", move |doc| {
		for child in doc.children(body).to_vec() {
			doc.remove(child);
		}
		if let Some(play) = label.get() {
			button::set_text(doc, play, "Play");
		}
		let next = conversation(doc, body);
		current.replace(Some(next));
	});
	let first = conversation(doc, body);
	chat.replace(Some(first));
}

fn left_slot(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "");
	let me = Handle::default();
	let handle = me.clone();
	me.set(Some(
		InputMessage::new()
			.default_files([])
			.left_slot(attach)
			.on_send(move |doc, _, _, _| {
				if let Some(composer) = handle.get() {
					input_message::set_value(doc, composer, "");
					input_message::set_files(doc, composer, Vec::new());
				}
			})
			.mount(doc, area),
	));
}

fn right_slot(doc: &mut Document, parent: NodeId, _props: &Value) {
	const MODELS: [&str; 3] = ["Fast", "Balanced", "Thorough"];
	let area = column(doc, parent, "");
	let me = Handle::default();
	let handle = me.clone();
	me.set(Some(
		InputMessage::new()
			.on_send(move |doc, _, _, _| clear(doc, &handle))
			.right_slot(|doc, slot| {
				let model = Rc::new(Cell::new(1));
				let me = Handle::default();
				let handle = me.clone();
				me.set(Some(ghost_button(doc, slot, MODELS[1], move |doc| {
					model.set((model.get() + 1) % MODELS.len());
					if let Some(picker) = handle.get() {
						button::set_text(doc, picker, MODELS[model.get()]);
					}
				})));
			})
			.mount(doc, area),
	));
}

fn send_handler(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "justify-content: flex-end; gap: 8px; height: 240px");
	let list = node(
		doc,
		area,
		Tag::Div,
		"display: flex; flex-direction: column; gap: 8px; min-height: 0; overflow-y: auto",
	);
	doc.set_attr(list, "data-zx-scroll", "");
	// 有消息才排版:行内的 `display` 会盖过 `hidden`,藏起来时清掉行内样式。
	let bar = node(doc, area, Tag::Div, "");
	doc.set_attr(bar, "hidden", true);
	ghost_button(doc, bar, "Clear", move |doc| {
		for message in doc.children(list).to_vec() {
			doc.remove(message);
		}
		doc.set_style(bar, "");
		doc.set_attr(bar, "hidden", true);
	});
	let me = Handle::default();
	let handle = me.clone();
	me.set(Some(
		InputMessage::new()
			.on_send(move |doc, text, _, _| {
				ChatMessage::new(ChatFrom::User).text(text).mount(doc, list);
				doc.remove_attr(bar, "hidden");
				doc.set_style(bar, "display: flex; justify-content: flex-end");
				clear(doc, &handle);
			})
			.mount(doc, area),
	));
}

fn disabled(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, "");
	InputMessage::new()
		.disabled(true)
		.default_value("This conversation has been archived.")
		.mount(doc, area);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let area = column(doc, parent, "");
	let flag = |key: &str, default: bool| props[key].as_bool().unwrap_or(default);
	let rows = |key: &str, default: u32| {
		props[key].as_u64().and_then(|rows| u32::try_from(rows).ok()).unwrap_or(default)
	};
	let mut composer = InputMessage::new()
		.default_files(if flag("attachments", false) { vec![photo(), brief()] } else { Vec::new() })
		.default_queue([])
		.min_rows(rows("minRows", 1))
		.max_rows(rows("maxRows", 8))
		.placeholder(props["placeholder"].as_str().unwrap_or("Ask anything…"))
		.disabled(flag("disabled", false));
	if let Some(status) = props["status"].as_str().and_then(InputMessageStatus::parse) {
		composer = composer.status(status).on_stop(|_| {});
	}
	if flag("suggestion", true) {
		composer = composer.placeholder_suggestion(SUGGESTION);
	}
	if flag("suggestions", true) {
		composer = composer.suggestions(SUGGESTIONS);
	}
	if flag("history", true) {
		composer = composer.history([HISTORY]);
	}
	if flag("leftSlot", true) {
		composer = composer.left_slot(attach);
	}
	if flag("rightSlot", false) {
		composer = composer.right_slot(|doc, slot| {
			ghost_button(doc, slot, "Balanced", |_| {});
		});
	}
	with_history(composer, doc, area);
}
