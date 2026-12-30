//! `InputMessage`:聊天输入框,同组还有打开文件选择器的 `InputMessageAttach`。手感记录见
//! `components/input-message/craft.md`。
//!
//! ```ignore
//! let composer = InputMessage::new()
//!     .default_files([])
//!     .left_slot(|doc, left| {
//!         InputMessageAttach::new().mount(doc, left);
//!     })
//!     .on_send(|doc, text, files, _queued| { /* 发出去,再 input_message::set_value(doc, composer, "") */ })
//!     .mount(doc, parent);
//! ```
//!
//! 文件选择器挂在应用的 `System` 上,组件库拿不到:应用在 `boot` 里用 [`set_file_picker`] 接上。
//! 拖入文件不需要接线。

use std::{cell::Cell, rc::Rc};

use brayer::{
	base::Input as BaseInput,
	sheet,
	ui::{
		Document, DropOp, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
	},
};

use crate::{
	button::{Button, ButtonSize, ButtonVariant},
	chat_message,
	combobox::{child, set_flag},
	file_thumbnail::{Attachment, FileThumbnail, TYPES},
	glyphs::Glyph,
	primitives::{
		Drag, DragOptions, Highlight, Layout, LayoutItem, Tier, collapse,
		drag::{Axis, reorder_index},
		height, press, swap,
	},
	queued_stack::{QueuedMessage, queued_message_text},
	theme::{self, Size},
	tokens::Spring,
	tooltip::{Tooltip, TooltipGroup, TooltipSide},
};

const SHEET: Sheet = sheet!("input_message.css");

/// `accept` 的默认值。
pub const INPUT_MESSAGE_ACCEPT: &str = "image/png,image/jpeg,application/pdf";
const PLACEHOLDER: &str = "Ask anything…";
const DROP_PLACEHOLDER: &str = "Drop files to attach them";

/// 回复的状态。`Streaming` 与 `Submitted` 算忙。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputMessageStatus {
	#[default]
	Idle,
	Streaming,
	Submitted,
	Ready,
	Error,
}

impl InputMessageStatus {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"idle" => Some(Self::Idle),
			"streaming" => Some(Self::Streaming),
			"submitted" => Some(Self::Submitted),
			"ready" => Some(Self::Ready),
			"error" => Some(Self::Error),
			_ => None,
		}
	}
}

fn busy(status: Option<InputMessageStatus>) -> bool {
	matches!(status, Some(InputMessageStatus::Streaming | InputMessageStatus::Submitted))
}

/// `accept` 为空或含 `*/*` 收任意;`type/*` 按前缀;`.ext` 按扩展名;其余按 MIME 全等。
pub fn accepts(file: &Attachment, accept: &str) -> bool {
	let mut rules = accept.split(',').map(str::trim).filter(|rule| !rule.is_empty()).peekable();
	rules.peek().is_none()
		|| rules.any(|rule| {
			if rule == "*/*" {
				true
			} else if let Some(extension) = rule.strip_prefix('.') {
				file.name()
					.rsplit_once('.')
					.is_some_and(|(_, found)| found.eq_ignore_ascii_case(extension))
			} else if let Some(kind) = rule.strip_suffix('*') {
				file.mime().starts_with(kind)
			} else {
				file.mime() == rule
			}
		})
}

type Build = Rc<dyn Fn(&mut Document, NodeId)>;
type OnText = Rc<dyn Fn(&mut Document, &str)>;
type OnSend = Rc<dyn Fn(&mut Document, &str, &[Attachment], Option<&str>)>;
type OnFiles = Rc<dyn Fn(&mut Document, Vec<Attachment>)>;
type OnQueue = Rc<dyn Fn(&mut Document, Vec<QueuedMessage>)>;
type OnStop = Rc<dyn Fn(&mut Document)>;

/* ── 文件选择器 ── */

type Pick = Rc<dyn Fn(&mut Document, FilePick)>;

#[derive(Default)]
struct Picker(Option<Pick>);

/// 一次文件选择请求。应用打开系统对话框,拿到结果后调用 [`FilePick::choose`]。
pub struct FilePick {
	composer: NodeId,
	accept:   String,
	narrowed: Option<String>,
	multiple: bool,
}

impl FilePick {
	/// 这次选择收哪些类型。
	pub fn accept(&self) -> &str {
		self.narrowed.as_deref().unwrap_or(&self.accept)
	}

	pub fn multiple(&self) -> bool {
		self.multiple
	}

	/// [`FilePick::accept`] 换成不带点的扩展名,给系统对话框做过滤;收任意文件时是 `["*"]`。
	pub fn extensions(&self) -> Vec<String> {
		let mut extensions = Vec::new();
		for rule in self.accept().split(',').map(str::trim) {
			if rule == "*/*" {
				return vec!["*".into()];
			}
			if let Some(extension) = rule.strip_prefix('.') {
				extensions.push(extension.to_owned());
				continue;
			}
			let prefix = rule.strip_suffix('*');
			extensions.extend(
				TYPES
					.iter()
					.filter(|(_, mime)| match prefix {
						Some(prefix) => mime.starts_with(prefix),
						None => *mime == rule,
					})
					.map(|(extension, _)| (*extension).to_owned()),
			);
		}
		if extensions.is_empty() {
			extensions.push("*".into());
		}
		extensions
	}

	/// 交回选中的文件;类型不符、重复和超出上限的会被丢掉。
	pub fn choose(self, doc: &mut Document, files: impl IntoIterator<Item = Attachment>) {
		if doc.contains(self.composer) {
			add_files(doc, self.composer, files, self.narrowed.as_deref());
		}
	}
}

/// 接上系统文件选择器,`InputMessageAttach` 点击时调用。对整个文档生效。
pub fn set_file_picker(doc: &mut Document, picker: impl Fn(&mut Document, FilePick) + 'static) {
	doc.ext::<Picker>().0 = Some(Rc::new(picker));
}

/* ── InputMessageAttach ── */

/// 打开文件选择器的按钮,放进 `InputMessage` 的插槽里。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct InputMessageAttach {
	accept:   Option<String>,
	label:    Option<String>,
	children: Option<Build>,
}

impl InputMessageAttach {
	pub fn new() -> Self {
		Self::default()
	}

	/// 只收窄这个按钮发起的选择。
	pub fn accept(mut self, accept: impl Into<String>) -> Self {
		self.accept = Some(accept.into());
		self
	}

	/// 无障碍名称与提示,默认 `Attach files`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 按钮内容,默认加号。
	pub fn children(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.children = Some(Rc::new(build));
		self
	}

	/// 返回 `<button>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let label = self.label.as_deref().unwrap_or("Attach files");
		let button = Button::icon(Glyph::Plus)
			.variant(ButtonVariant::Ghost)
			.size(ButtonSize::IconCompact)
			.label(label)
			.mount(doc, parent);
		doc.set_attr(button, "data-part", "attach");
		if let Some(accept) = self.accept {
			doc.set_attr(button, "data-accept", accept);
		}
		if let Some(build) = &self.children {
			let content = doc
				.query_all_in(button, "[data-part='content']")
				.expect("selector parses")[0];
			for node in doc.children(content).to_vec() {
				doc.remove(node);
			}
			build(doc, content);
		}
		Tooltip::new(label).attach(doc, button);
		button
	}
}

/* ── InputMessage ── */

/// 聊天输入框。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct InputMessage {
	size:            Option<Size>,
	value:           Option<String>,
	default_value:   String,
	placeholder:     Option<String>,
	label:           Option<String>,
	left:            Option<Build>,
	right:           Option<Build>,
	disabled:        bool,
	min_rows:        Option<u32>,
	max_rows:        Option<u32>,
	no_focus:        bool,
	send_label:      Option<String>,
	files:           Option<Vec<Attachment>>,
	default_files:   Option<Vec<Attachment>>,
	accept:          Option<String>,
	max_files:       Option<usize>,
	preview_size:    Option<f32>,
	status:          Option<InputMessageStatus>,
	queue:           Option<Vec<QueuedMessage>>,
	default_queue:   Option<Vec<QueuedMessage>>,
	hide_queue:      bool,
	history:         Vec<String>,
	suggestion:      Option<String>,
	suggestions:     Vec<String>,
	on_value_change: Option<OnText>,
	on_send:         Option<OnSend>,
	on_files_change: Option<OnFiles>,
	on_stop:         Option<OnStop>,
	on_queue_change: Option<OnQueue>,
}

impl InputMessage {
	pub fn new() -> Self {
		Self::default()
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: impl Into<Option<Size>>) -> Self {
		self.size = size.into();
		self
	}

	/// 受控的草稿:每次改动后回到它,由回调里的 [`set_value`] 接受。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(handler));
		self
	}

	/// 发送时调用,参数是去掉首尾空白的草稿、附件,以及出队消息的 id。组件不清空草稿。
	pub fn on_send(
		mut self,
		handler: impl Fn(&mut Document, &str, &[Attachment], Option<&str>) + 'static,
	) -> Self {
		self.on_send = Some(Rc::new(handler));
		self
	}

	/// 默认 `Ask anything…`。
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = Some(placeholder.into());
		self
	}

	/// 文本框的无障碍名称,默认 `Message`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 操作行左侧的内容。
	pub fn left_slot(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.left = Some(Rc::new(build));
		self
	}

	/// 发送按钮左边的内容。
	pub fn right_slot(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.right = Some(Rc::new(build));
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 默认 1。
	pub fn min_rows(mut self, rows: u32) -> Self {
		self.min_rows = Some(rows);
		self
	}

	/// 默认 8,超过后滚动。
	pub fn max_rows(mut self, rows: u32) -> Self {
		self.max_rows = Some(rows);
		self
	}

	/// 按下外框空白处时聚焦文本框,默认开。
	pub fn click_to_focus(mut self, click_to_focus: bool) -> Self {
		self.no_focus = !click_to_focus;
		self
	}

	/// 发送按钮的无障碍名称,默认 `Send`。
	pub fn send_label(mut self, label: impl Into<String>) -> Self {
		self.send_label = Some(label.into());
		self
	}

	/// 受控的附件:改动只经 [`InputMessage::on_files_change`],由 [`set_files`] 写回。
	pub fn files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
		self.files = Some(files.into_iter().collect());
		self
	}

	/// 非受控的初始附件;传了它(或 `on_files_change`)才能添加附件。
	pub fn default_files(mut self, files: impl IntoIterator<Item = Attachment>) -> Self {
		self.default_files = Some(files.into_iter().collect());
		self
	}

	pub fn on_files_change(
		mut self,
		handler: impl Fn(&mut Document, Vec<Attachment>) + 'static,
	) -> Self {
		self.on_files_change = Some(Rc::new(handler));
		self
	}

	/// 默认 `image/png,image/jpeg,application/pdf`。
	pub fn accept(mut self, accept: impl Into<String>) -> Self {
		self.accept = Some(accept.into());
		self
	}

	pub fn max_files(mut self, max: usize) -> Self {
		self.max_files = Some(max);
		self
	}

	/// 附件缩略图边长(px),默认 80。
	pub fn file_preview_size(mut self, size: f32) -> Self {
		self.preview_size = Some(size);
		self
	}

	/// 回复状态;不设就没有忙态、排队和停止。
	pub fn status(mut self, status: impl Into<Option<InputMessageStatus>>) -> Self {
		self.status = status.into();
		self
	}

	/// 忙且提供了它时,发送按钮变成停止。
	pub fn on_stop(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_stop = Some(Rc::new(handler));
		self
	}

	/// 受控的队列:改动只经 [`InputMessage::on_queue_change`],由 [`set_queue`] 写回。
	pub fn queue(mut self, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
		self.queue = Some(queue.into_iter().collect());
		self
	}

	pub fn default_queue(mut self, queue: impl IntoIterator<Item = QueuedMessage>) -> Self {
		self.default_queue = Some(queue.into_iter().collect());
		self
	}

	pub fn on_queue_change(
		mut self,
		handler: impl Fn(&mut Document, Vec<QueuedMessage>) + 'static,
	) -> Self {
		self.on_queue_change = Some(Rc::new(handler));
		self
	}

	/// 是否显示内置的队列行,默认显示。
	pub fn show_queue(mut self, show: bool) -> Self {
		self.hide_queue = !show;
		self
	}

	/// 上下键回溯的历史,旧的在前。
	pub fn history<S: Into<String>>(mut self, history: impl IntoIterator<Item = S>) -> Self {
		self.history = history.into_iter().map(Into::into).collect();
		self
	}

	/// 草稿为空时显示、按 Tab 填入的建议。
	pub fn placeholder_suggestion(mut self, suggestion: impl Into<String>) -> Self {
		self.suggestion = Some(suggestion.into()).filter(|s: &String| !s.is_empty());
		self
	}

	/// 草稿为空时列在下方的建议。
	pub fn suggestions<S: Into<String>>(mut self, items: impl IntoIterator<Item = S>) -> Self {
		self.suggestions = items.into_iter().map(Into::into).collect();
		self
	}

	/// 返回根元素。
	pub fn mount(mut self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let value = self.value.clone().unwrap_or_else(|| std::mem::take(&mut self.default_value));
		let files = self.files.clone().or_else(|| self.default_files.clone()).unwrap_or_default();
		let queue = self.queue.clone().or_else(|| self.default_queue.clone()).unwrap_or_default();
		let history = std::mem::take(&mut self.history);
		let status = self.status;
		let config = Rc::new(self);

		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-input-message");
		theme::scope_size(doc, root, config.size);
		set_flag(doc, root, "data-click-to-focus", !config.no_focus);
		set_flag(doc, root, "data-disabled", config.disabled);
		if cfg!(any(target_os = "ios", target_os = "android")) {
			doc.set_attr(root, "data-touch", "");
		}
		doc.append(parent, root);

		let queue_list = (!config.hide_queue
			&& (config.on_queue_change.is_some() || config.default_queue.is_some()))
		.then(|| {
			let (region, content) = region(doc, root, "queue", status.is_some() && !queue.is_empty());
			let container = child(doc, content, Tag::Div, "queue-list");
			List { region, container, layout: Layout::attach(doc, container, &[]) }
		});
		let file_list = config.attachable().then(|| {
			let (region, content) = region(doc, root, "attachments", !files.is_empty());
			let group = TooltipGroup::new().mount(doc, content);
			let container = child(doc, group, Tag::Div, "file-list");
			List { region, container, layout: Layout::attach(doc, container, &[]) }
		});

		let field = child(doc, root, Tag::Div, "field");
		let textarea = doc.mount_component::<BaseInput>(
			field,
			BaseInput::default()
				.multiline(true)
				.default_value(&value)
				.label(config.label.clone().unwrap_or_else(|| "Message".into()))
				.disabled(config.disabled),
		);
		doc.set_attr(textarea, "data-part", "textarea");
		doc.set_attr(textarea, "dir", "auto");
		let mut style = doc.style(textarea);
		style.var("--zx-composer-min-rows", &config.min_rows.unwrap_or(1).to_string());
		style.var("--zx-composer-max-rows", &config.max_rows.unwrap_or(8).to_string());
		let ghost = config.suggestion.as_ref().map(|suggestion| {
			let layer = child(doc, field, Tag::Div, "ghost");
			doc.set_attr(layer, "aria-hidden", "true");
			let line = child(doc, layer, Tag::Div, "ghost-line");
			let text = child(doc, line, Tag::Span, "ghost-text");
			doc.set_text(text, suggestion);
			let key = child(doc, line, Tag::Span, "ghost-key");
			doc.set_text(key, "Tab");
			let hint = child(doc, field, Tag::Span, "sr");
			doc.set_text(hint, &format!("Suggested prompt: {suggestion}. Press Tab to fill it in."));
			let id = format!("zx-composer-{}", chat_message::serial(doc));
			doc.set_attr(hint, "id", id);
			[layer, hint]
		});

		let footer = child(doc, root, Tag::Div, "footer");
		let left = child(doc, footer, Tag::Div, "left");
		if let Some(build) = &config.left {
			build(doc, left);
		}
		let right = child(doc, footer, Tag::Div, "right");
		if let Some(build) = &config.right {
			build(doc, right);
		}
		let send = child(doc, right, Tag::Button, "send");
		doc.set_attr(send, "type", "button");
		let icon = child(doc, send, Tag::Span, "send-icon");
		let arrow = child(doc, icon, Tag::Span, "swap-item");
		Glyph::ArrowUp.mount(doc, arrow);
		let stop = child(doc, icon, Tag::Span, "swap-item");
		child(doc, stop, Tag::Span, "stop");
		swap::attach(doc, icon, swap::Kind::Icon, arrow);
		press::attach(doc, send);

		let suggestions = (!config.suggestions.is_empty())
			.then(|| suggestion_list(doc, root, &config.suggestions, value.is_empty()));

		let announce = child(doc, root, Tag::Span, "sr");
		doc.set_attr(announce, "role", "status");
		doc.set_attr(announce, "aria-live", "polite");

		doc.set_state(root, Composer {
			config,
			nodes: Nodes {
				textarea,
				ghost,
				send,
				arrow,
				stop,
				icon,
				announce,
				files: file_list,
				queue: queue_list,
				suggestions,
			},
			value,
			files,
			queue,
			status,
			history,
			history_index: None,
			stash: String::new(),
			drag_depth: 0,
			thumbs: Vec::new(),
			rows: Vec::new(),
		});
		listen(doc, root, textarea);
		render_files(doc, root, false);
		render_queue(doc, root, false);
		refresh(doc, root);
		root
	}

	fn attachable(&self) -> bool {
		self.on_files_change.is_some() || self.default_files.is_some()
	}
}

#[derive(Clone)]
struct List {
	region:    NodeId,
	container: NodeId,
	layout:    Layout,
}

#[derive(Clone)]
struct Suggestions {
	region:    NodeId,
	highlight: Highlight,
	options:   Rc<[NodeId]>,
}

#[derive(Clone)]
struct Nodes {
	textarea:    NodeId,
	/// 幽灵层与读屏提示。
	ghost:       Option<[NodeId; 2]>,
	send:        NodeId,
	arrow:       NodeId,
	stop:        NodeId,
	icon:        NodeId,
	announce:    NodeId,
	files:       Option<List>,
	queue:       Option<List>,
	suggestions: Option<Suggestions>,
}

/// 列表里挂着的一项。
struct Mounted<T> {
	item: T,
	node: NodeId,
	key:  u64,
}

struct Composer {
	config:        Rc<InputMessage>,
	nodes:         Nodes,
	value:         String,
	files:         Vec<Attachment>,
	queue:         Vec<QueuedMessage>,
	status:        Option<InputMessageStatus>,
	history:       Vec<String>,
	history_index: Option<usize>,
	stash:         String,
	/// 拖入的文件进入与离开元素的次数差。
	drag_depth:    u32,
	thumbs:        Vec<Mounted<Attachment>>,
	rows:          Vec<Mounted<QueuedMessage>>,
}

impl Composer {
	fn queueable(&self) -> bool {
		self.status.is_some()
			&& (self.config.on_queue_change.is_some() || self.config.default_queue.is_some())
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
	Send,
	Queue,
	Stop,
}

/// 发送按钮的模式、是否禁用和无障碍名称。
fn send_state(composer: &Composer, value: &str) -> (Mode, bool, String) {
	let config = &composer.config;
	let busy = busy(composer.status);
	let ready = !config.disabled && (!value.trim().is_empty() || !composer.files.is_empty());
	if busy && ready && composer.queueable() {
		(Mode::Queue, false, "Queue message".into())
	} else if busy && config.on_stop.is_some() {
		(Mode::Stop, config.disabled, "Stop".into())
	} else {
		(Mode::Send, !ready, config.send_label.clone().unwrap_or_else(|| "Send".into()))
	}
}

fn nodes(doc: &Document, root: NodeId) -> Option<Nodes> {
	doc.state::<Composer>(root).map(|composer| composer.nodes.clone())
}

/* ── 可折叠区域 ── */

/// 收起后等退场走完才隐藏。
struct Hiding(brayer::ui::TimerId);

/// 建一个区域,返回它和它的内容元素。
fn region(doc: &mut Document, root: NodeId, part: &str, open: bool) -> (NodeId, NodeId) {
	let region = child(doc, root, Tag::Div, part);
	let content = child(doc, region, Tag::Div, "region-content");
	collapse::attach(doc, region, Tier::Moderate, open);
	if !open {
		doc.set_attr(region, "hidden", true);
	}
	(region, content)
}

fn open_region(doc: &mut Document, region: NodeId) {
	if let Some(Hiding(timer)) = doc.take_state::<Hiding>(region) {
		doc.cancel_timer_for(region, timer);
	}
	if doc.attr(region, "hidden").is_some() {
		doc.remove_attr(region, "hidden");
		// 先按收起的高度排一次版,开合才有起点。
		doc.rect(region);
	}
	collapse::set_open(doc, region, true);
}

fn close_region(doc: &mut Document, region: NodeId, done: impl FnOnce(&mut Document) + 'static) {
	if !collapse::is_open(doc, region) {
		return;
	}
	collapse::set_open(doc, region, false);
	let ms = Tier::Moderate.exit().as_secs_f64() * 1000.0;
	let timer = doc.after_for(region, ms, move |doc| {
		doc.take_state::<Hiding>(region);
		doc.set_attr(region, "hidden", true);
		done(doc);
	});
	doc.set_state(region, Hiding(timer));
}

/* ── 附件与队列列表 ── */

/// 把 `list` 换成 `items`:同一项沿用节点,返回新的挂载表。
fn reconcile<T: Clone>(
	doc: &mut Document,
	list: &List,
	mut old: Vec<Mounted<T>>,
	items: &[T],
	open: bool,
	same: impl Fn(&T, &T) -> bool,
	mut build: impl FnMut(&mut Document, NodeId, &T),
	mut update: impl FnMut(&mut Document, NodeId, usize, &T, &T),
) -> Vec<Mounted<T>> {
	let next: Vec<Mounted<T>> = items
		.iter()
		.enumerate()
		.map(|(index, item)| {
			let found = old
				.iter()
				.position(|mounted| same(&mounted.item, item) && doc.contains(mounted.node));
			let mounted = match found {
				Some(at) => old.swap_remove(at),
				None => {
					let node = doc.create(Tag::Div);
					if open {
						doc.set_attr(node, "data-enter", "");
					}
					doc.append(list.container, node);
					build(doc, node, item);
					Mounted { item: item.clone(), node, key: chat_message::serial(doc) }
				},
			};
			update(doc, mounted.node, index, &mounted.item, item);
			Mounted { item: item.clone(), ..mounted }
		})
		.collect();
	let layout: Vec<LayoutItem> = next.iter().map(|m| LayoutItem::new(m.key, m.node)).collect();
	if open {
		list.layout.set(doc, &layout);
	} else {
		list.layout.place(doc, &layout);
	}
	next
}

fn render_files(doc: &mut Document, root: NodeId, animate: bool) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let Some(list) = composer.nodes.files.clone() else {
		return;
	};
	let files = composer.files.clone();
	let size = composer.config.preview_size.unwrap_or(80.0);
	if files.is_empty() {
		// 收起期间缩略图留在原处,随区域一起裁掉。
		let emptied = list.clone();
		close_region(doc, list.region, move |doc| {
			emptied.layout.place(doc, &[]);
			if let Some(composer) = doc.state_mut::<Composer>(root) {
				composer.thumbs.clear();
			}
		});
		return;
	}
	let open = animate && collapse::is_open(doc, list.region);
	let from = open.then(|| height::hold(doc, list.region));
	let old = doc
		.state_mut::<Composer>(root)
		.map(|composer| std::mem::take(&mut composer.thumbs))
		.unwrap_or_default();
	let next = reconcile(
		doc,
		&list,
		old,
		&files,
		open,
		|a, b| a == b,
		|doc, node, file| thumbnail(doc, node, file, size),
		|_, _, _, _, _| {},
	);
	if let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.thumbs = next;
	}
	match from {
		Some(from) => height::release(doc, list.region, from, Tier::Moderate),
		None => open_region(doc, list.region),
	}
}

fn thumbnail(doc: &mut Document, node: NodeId, file: &Attachment, size: f32) {
	doc.set_attr(node, "data-part", "file");
	FileThumbnail::new(file.clone()).size(size).mount(doc, node);
	let remove = child(doc, node, Tag::Button, "file-remove");
	doc.set_attr(remove, "type", "button");
	doc.set_attr(remove, "aria-label", format!("Remove {}", file.name()));
	Glyph::Close.mount(doc, remove);
	press::attach(doc, remove);
	Tooltip::new("Remove").side(TooltipSide::Top).attach(doc, remove);
}

fn render_queue(doc: &mut Document, root: NodeId, animate: bool) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let Some(list) = composer.nodes.queue.clone() else {
		return;
	};
	let queue = if composer.queueable() { composer.queue.clone() } else { Vec::new() };
	if queue.is_empty() {
		let emptied = list.clone();
		close_region(doc, list.region, move |doc| {
			emptied.layout.place(doc, &[]);
			if let Some(composer) = doc.state_mut::<Composer>(root) {
				composer.rows.clear();
			}
		});
		return;
	}
	let open = animate && collapse::is_open(doc, list.region);
	let from = open.then(|| height::hold(doc, list.region));
	let old = doc
		.state_mut::<Composer>(root)
		.map(|composer| std::mem::take(&mut composer.rows))
		.unwrap_or_default();
	let count = queue.len();
	let next = reconcile(
		doc,
		&list,
		old,
		&queue,
		open,
		|a, b| a.id == b.id,
		|doc, node, item| row(doc, root, node, item),
		|doc, node, index, before, item| {
			if before != item {
				fill_row(doc, node, item);
			}
			let label =
				format!("Queued message {} of {count}: {}", index + 1, queued_message_text(item));
			doc.set_attr(node, "aria-label", label);
		},
	);
	if let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.rows = next;
	}
	match from {
		Some(from) => height::release(doc, list.region, from, Tier::Moderate),
		None => open_region(doc, list.region),
	}
}

fn row(doc: &mut Document, root: NodeId, node: NodeId, item: &QueuedMessage) {
	doc.set_attr(node, "data-part", "queue-row");
	doc.set_attr(node, "data-id", item.id.clone());
	doc.set_attr(node, "tabindex", "0");
	doc.set_attr(node, "role", "group");
	fill_row(doc, node, item);
	// 上一次判断换位时画出的位置。
	let last = Rc::new(Cell::new(None::<f32>));
	let released = last.clone();
	let canceled = last.clone();
	Drag::attach(
		doc,
		node,
		DragOptions::default()
			.axis(Axis::Y)
			.snap_y([0.0])
			.spring(Spring::FAST)
			.on_move(move |doc, _| dragged(doc, root, node, &last))
			.on_release(move |_, _| released.set(None))
			.on_cancel(move |_| canceled.set(None)),
	);
}

fn fill_row(doc: &mut Document, node: NodeId, item: &QueuedMessage) {
	for part in doc.children(node).to_vec() {
		doc.remove(part);
	}
	if !item.files.is_empty() {
		let files = child(doc, node, Tag::Span, "queue-files");
		Glyph::Image.mount(doc, files);
		if !item.text.is_empty() {
			let count = child(doc, files, Tag::Span, "queue-count");
			doc.set_text(count, &item.files.len().to_string());
		}
	}
	let label = queued_message_text(item);
	let text = child(doc, node, Tag::Span, "queue-text");
	doc.set_attr(text, "dir", "auto");
	doc.set_text(text, &label);
	let remove = child(doc, node, Tag::Button, "queue-remove");
	doc.set_attr(remove, "type", "button");
	doc.set_attr(remove, "aria-label", format!("Remove queued message: {label}"));
	Glyph::Close.mount(doc, remove);
	press::attach(doc, remove);
	// 按钮上按下不启动拖动。
	doc.on(remove, EventKind::PointerDown, |_, ev| ev.prevent());
}

/// 拖着的行越过相邻行就实时重排。
fn dragged(doc: &mut Document, root: NodeId, node: NodeId, last: &Cell<Option<f32>>) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let Some(layout) = composer.nodes.queue.as_ref().map(|list| list.layout.clone()) else {
		return;
	};
	let rows: Vec<NodeId> = composer.rows.iter().map(|row| row.node).collect();
	let Some(index) = rows.iter().position(|&row| row == node) else {
		return;
	};
	let id = composer.rows[index].item.id.clone();
	let drawn = doc.rect(node).raw();
	let slots: Vec<(f32, f32)> = rows
		.iter()
		.map(|&row| {
			let slot = layout.slot(doc, row);
			(slot.y, slot.h)
		})
		.collect();
	let moved = drawn.y - last.replace(Some(drawn.y)).unwrap_or(slots[index].0);
	let to = reorder_index(&slots, index, (drawn.y, drawn.h), moved);
	if to != index {
		move_queued(doc, root, &id, to);
	}
}

/* ── 建议列表 ── */

fn suggestion_list(
	doc: &mut Document,
	root: NodeId,
	items: &[String],
	open: bool,
) -> Suggestions {
	let (region, content) = region(doc, root, "suggestions", open);
	let listbox = child(doc, content, Tag::Div, "listbox");
	doc.set_attr(listbox, "role", "listbox");
	doc.set_attr(listbox, "aria-label", "Suggested prompts");
	let highlight = Highlight::attach(doc, listbox);
	let id = chat_message::serial(doc);
	let options = items
		.iter()
		.enumerate()
		.map(|(index, text)| {
			let option = child(doc, listbox, Tag::Div, "option");
			doc.set_attr(option, "id", format!("zx-composer-{id}-option-{index}"));
			doc.set_attr(option, "role", "option");
			doc.set_attr(option, "aria-selected", "false");
			if index == 0 {
				doc.set_attr(option, "data-first", "");
			}
			let label = child(doc, option, Tag::Span, "option-text");
			doc.set_text(label, text);
			let hint = child(doc, option, Tag::Span, "hint");
			doc.set_attr(hint, "aria-hidden", "true");
			let enter = Glyph::CornerDownLeft.mount(doc, hint);
			doc.set_attr(enter, "data-part", "hint-enter");
			let down = Glyph::ArrowDown.mount(doc, hint);
			doc.set_attr(down, "data-part", "hint-down");
			highlight.add(doc, option);
			option
		})
		.collect();
	Suggestions { region, highlight, options }
}

/// 键盘点亮第几项;`None` 熄灭。
fn activate(doc: &mut Document, textarea: NodeId, list: &Suggestions, index: Option<usize>) {
	for (at, &option) in list.options.iter().enumerate() {
		doc.set_attr(option, "aria-selected", if Some(at) == index { "true" } else { "false" });
	}
	let option = index.map(|index| list.options[index]);
	let id = option.and_then(|option| {
		doc.attr(option, "id").and_then(|v| v.text().map(|id| id.into_owned()))
	});
	match id {
		Some(id) => doc.set_attr(textarea, "aria-activedescendant", id),
		None => doc.remove_attr(textarea, "aria-activedescendant"),
	}
	list.highlight.set_active(doc, option);
}

/// 无修饰键时列表先吃方向键、回车和 Esc。返回是否处理了。
fn navigate(doc: &mut Document, root: NodeId, key: Key) -> bool {
	let Some(nodes) = nodes(doc, root) else {
		return false;
	};
	let Some(list) = nodes.suggestions.filter(|list| collapse::is_open(doc, list.region)) else {
		return false;
	};
	let active = list.highlight.active();
	let index = active.and_then(|active| list.options.iter().position(|&option| option == active));
	match (key, index) {
		(Key::Down, _) => {
			let next = index.map_or(0, |index| (index + 1).min(list.options.len() - 1));
			activate(doc, nodes.textarea, &list, Some(next));
		},
		(Key::Up, Some(index)) => activate(doc, nodes.textarea, &list, index.checked_sub(1)),
		(Key::Escape, Some(_)) => activate(doc, nodes.textarea, &list, None),
		(Key::Enter, Some(index)) => fill(doc, root, index),
		_ => return false,
	}
	true
}

fn fill(doc: &mut Document, root: NodeId, index: usize) {
	let text = doc
		.state::<Composer>(root)
		.and_then(|composer| composer.config.suggestions.get(index).cloned());
	if let Some(text) = text {
		set_draft(doc, root, &text);
	}
}

/* ── 草稿 ── */

/// 文字、状态或附件变了之后,对齐占位层、发送按钮和建议列表。
fn refresh(doc: &mut Document, root: NodeId) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let nodes = composer.nodes.clone();
	let value = doc.input_value(nodes.textarea);
	let empty = value.is_empty();
	let (mode, disabled, label) = send_state(composer, value);
	let dragging = composer.drag_depth > 0;
	let ghost = empty && !dragging && nodes.ghost.is_some();
	let placeholder = if dragging {
		DROP_PLACEHOLDER.to_owned()
	} else if ghost {
		String::new()
	} else {
		composer.config.placeholder.clone().unwrap_or_else(|| PLACEHOLDER.into())
	};

	doc.set_attr(nodes.textarea, "placeholder", placeholder);
	if let Some([layer, hint]) = nodes.ghost {
		set_flag(doc, layer, "hidden", !ghost);
		set_flag(doc, hint, "hidden", !ghost);
		let id = ghost
			.then(|| doc.attr(hint, "id").and_then(|v| v.text().map(|id| id.into_owned())))
			.flatten();
		match id {
			Some(id) => doc.set_attr(nodes.textarea, "aria-describedby", id),
			None => doc.remove_attr(nodes.textarea, "aria-describedby"),
		}
	}
	set_flag(doc, root, "data-drag-files", dragging);

	let name = match mode {
		Mode::Send => "send",
		Mode::Queue => "queue",
		Mode::Stop => "stop",
	};
	doc.set_attr(nodes.send, "data-mode", name);
	doc.set_attr(nodes.send, "aria-label", label);
	set_flag(doc, nodes.send, "disabled", disabled);
	let shown = if mode == Mode::Stop { nodes.stop } else { nodes.arrow };
	swap::show(doc, nodes.icon, shown);

	if let Some(list) = &nodes.suggestions
		&& empty != collapse::is_open(doc, list.region)
	{
		if empty {
			open_region(doc, list.region);
			list.highlight.refresh(doc);
		} else {
			activate(doc, nodes.textarea, list, None);
			close_region(doc, list.region, |_| {});
		}
	}
}

/// 文本框里的字变了:交给使用者,受控时没被接受就退回。
fn changed(doc: &mut Document, root: NodeId) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let textarea = composer.nodes.textarea;
	let controlled = composer.config.value.is_some();
	let callback = composer.config.on_value_change.clone();
	let text = doc.input_value(textarea).to_owned();
	if !controlled && let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.value = text.clone();
	}
	if let Some(callback) = callback {
		callback(doc, &text);
	}
	// 组字中途退回会打断输入法。
	if controlled
		&& doc.node(textarea).input().preedit().is_none()
		&& let Some(model) = doc.state::<Composer>(root).map(|composer| composer.value.clone())
		&& doc.input_value(textarea) != model
	{
		doc.set_input_value(textarea, &model);
	}
	refresh(doc, root);
}

/// 程序改草稿:光标停在末尾,焦点回到文本框。
fn set_draft(doc: &mut Document, root: NodeId, text: &str) {
	let Some(nodes) = nodes(doc, root) else {
		return;
	};
	doc.set_input_value(nodes.textarea, text);
	doc.focus(nodes.textarea);
	changed(doc, root);
}

/// 上下键回溯历史。返回是否处理了。
fn recall(doc: &mut Document, root: NodeId, key: Key) -> bool {
	let Some(composer) = doc.state::<Composer>(root) else {
		return false;
	};
	let textarea = composer.nodes.textarea;
	let value = doc.input_value(textarea);
	let input = doc.node(textarea).input();
	let (caret, anchor) = (input.caret(), input.anchor());
	let count = composer.history.len();
	let index = composer.history_index;
	let next = match key {
		Key::Up if !value[..caret.min(anchor)].contains('\n') => match index {
			// 已在最旧一条时放行原生行为。
			Some(0) => return false,
			Some(index) => Some(index - 1),
			None => count.checked_sub(1),
		},
		Key::Down if !value[caret.max(anchor)..].contains('\n') => match index {
			Some(index) => (index + 1 < count).then_some(index + 1),
			None => return false,
		},
		_ => return false,
	};
	let stash = (index.is_none()).then(|| value.to_owned());
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return false;
	};
	if let Some(stash) = stash {
		composer.stash = stash;
	}
	composer.history_index = next;
	let text = next.map_or_else(|| composer.stash.clone(), |next| composer.history[next].clone());
	set_draft(doc, root, &text);
	true
}

/* ── 发送与队列 ── */

fn submit(doc: &mut Document, root: NodeId) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let text = doc.input_value(composer.nodes.textarea).trim().to_owned();
	if composer.config.disabled || (text.is_empty() && composer.files.is_empty()) {
		return;
	}
	let queue = composer.queueable() && busy(composer.status);
	let files = composer.files.clone();
	let send = composer.config.on_send.clone();
	if let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.history_index = None;
	}
	if queue {
		let id = format!("zx-queued-{}", chat_message::serial(doc));
		let mut next = doc.state::<Composer>(root).map(|c| c.queue.clone()).unwrap_or_default();
		let attached = !files.is_empty();
		next.push(QueuedMessage { id, text, files });
		change_queue(doc, root, next);
		if attached {
			change_files(doc, root, Vec::new());
		}
		set_draft(doc, root, "");
	} else if let Some(send) = send {
		send(doc, &text, &files, None);
	}
}

fn change_queue(doc: &mut Document, root: NodeId, next: Vec<QueuedMessage>) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let callback = composer.config.on_queue_change.clone();
	if composer.config.queue.is_none() {
		set_queue(doc, root, next.clone());
	}
	if let Some(callback) = callback {
		callback(doc, next);
	}
}

fn change_files(doc: &mut Document, root: NodeId, next: Vec<Attachment>) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let callback = composer.config.on_files_change.clone();
	if composer.config.files.is_none() {
		set_files(doc, root, next.clone());
	}
	if let Some(callback) = callback {
		callback(doc, next);
	}
}

/// 一次只发一条;使用者在 `on_send` 里把状态置回忙,下一轮结束再发下一条。
fn dispatch(doc: &mut Document, root: NodeId) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let Some((head, rest)) = composer.queue.split_first() else {
		return;
	};
	let (head, rest) = (head.clone(), rest.to_vec());
	let announce = composer.nodes.announce;
	let send = composer.config.on_send.clone();
	let left = rest.len();
	change_queue(doc, root, rest);
	let mut text = String::from("Queued message sent.");
	if left > 0 {
		text = format!("{text} {left} left in queue.");
	}
	doc.set_text(announce, &text);
	if let Some(send) = send {
		send(doc, &head.text, &head.files, Some(&head.id));
	}
}

fn queued(doc: &Document, root: NodeId, id: &str) -> Option<(usize, Vec<QueuedMessage>)> {
	let queue = &doc.state::<Composer>(root)?.queue;
	let index = queue.iter().position(|item| item.id == id)?;
	Some((index, queue.clone()))
}

fn edit_queued(doc: &mut Document, root: NodeId, id: &str) {
	let Some((index, mut next)) = queued(doc, root, id) else {
		return;
	};
	let mut item = next.remove(index);
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return;
	};
	composer.history_index = None;
	let attachable = composer.config.attachable();
	item.files.truncate(composer.config.max_files.unwrap_or(usize::MAX));
	change_queue(doc, root, next);
	if attachable {
		change_files(doc, root, item.files);
	}
	set_draft(doc, root, &item.text);
}

fn remove_queued(doc: &mut Document, root: NodeId, id: &str) {
	let Some((index, mut next)) = queued(doc, root, id) else {
		return;
	};
	next.remove(index);
	let neighbour = next.get(index).or_else(|| next.last()).map(|item| item.id.clone());
	let target = doc.state::<Composer>(root).map(|composer| {
		composer
			.rows
			.iter()
			.find(|row| Some(&row.item.id) == neighbour.as_ref())
			.map_or(composer.nodes.textarea, |row| row.node)
	});
	if let Some(target) = target {
		doc.focus(target);
	}
	change_queue(doc, root, next);
}

fn move_queued(doc: &mut Document, root: NodeId, id: &str, to: usize) {
	let Some((index, mut next)) = queued(doc, root, id) else {
		return;
	};
	if to >= next.len() || to == index {
		return;
	}
	let item = next.remove(index);
	next.insert(to, item);
	change_queue(doc, root, next);
}

/* ── 附件 ── */

fn add_files(
	doc: &mut Document,
	root: NodeId,
	added: impl IntoIterator<Item = Attachment>,
	narrowed: Option<&str>,
) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let config = &composer.config;
	if !config.attachable() || config.disabled {
		return;
	}
	let accept = config.accept.as_deref().unwrap_or(INPUT_MESSAGE_ACCEPT);
	let mut next = composer.files.clone();
	for file in added {
		if !next.contains(&file)
			&& accepts(&file, accept)
			&& narrowed.is_none_or(|narrowed| accepts(&file, narrowed))
		{
			next.push(file);
		}
	}
	next.truncate(config.max_files.unwrap_or(usize::MAX));
	if next.len() != composer.files.len() {
		change_files(doc, root, next);
	}
}

fn remove_file(doc: &mut Document, root: NodeId, node: NodeId) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let Some(file) = composer.thumbs.iter().find(|t| t.node == node).map(|t| &t.item) else {
		return;
	};
	let Some(index) = composer.files.iter().position(|f| f == file) else {
		return;
	};
	let mut next = composer.files.clone();
	next.remove(index);
	let neighbour = next.get(index).or_else(|| next.last());
	let target = neighbour
		.and_then(|neighbour| composer.thumbs.iter().find(|t| t.item == *neighbour))
		.map(|thumb| thumb.node);
	let textarea = composer.nodes.textarea;
	let target = target
		.and_then(|node| {
			doc.query_all_in(node, "[data-part='file-remove']")
				.expect("selector parses")
				.first()
				.copied()
		})
		.unwrap_or(textarea);
	doc.focus(target);
	change_files(doc, root, next);
}

fn pick(doc: &mut Document, root: NodeId, narrowed: Option<String>) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let config = &composer.config;
	if !config.attachable() || config.disabled {
		return;
	}
	let request = FilePick {
		composer: root,
		accept: config.accept.clone().unwrap_or_else(|| INPUT_MESSAGE_ACCEPT.into()),
		narrowed,
		multiple: config.max_files != Some(1),
	};
	if let Some(picker) = doc.ext::<Picker>().0.clone() {
		picker(doc, request);
	}
}

/* ── 事件 ── */

/// `node` 往上到 `root` 为止第一个 `data-part` 在 `parts` 里的元素。
fn part_at(doc: &Document, root: NodeId, node: NodeId, parts: &[&str]) -> Option<(NodeId, String)> {
	doc.inclusive_ancestors(node).take_while(|&n| n != root).find_map(|n| {
		let part = doc.attr(n, "data-part")?.text()?;
		parts.contains(&&*part).then(|| (n, part.into_owned()))
	})
}

/// 按在这些东西上时不接管焦点。
fn is_control(doc: &Document, node: NodeId) -> bool {
	matches!(
		doc.node(node).tag(),
		Some(Tag::Button | Tag::A | Tag::Input | Tag::Textarea | Tag::Label)
	) || doc.attr(node, "contenteditable").is_some()
		|| doc
			.attr(node, "role")
			.and_then(|v| v.text())
			.is_some_and(|role| role == "button" || role == "listbox")
		|| doc.attr(node, "data-part").and_then(|v| v.text()).is_some_and(|part| part == "queue")
}

fn key_down(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	let textarea = composer.nodes.textarea;
	// 组字中的按键全部留给输入法。
	if doc.node(textarea).input().preedit().is_some() {
		ev.stop();
		return;
	}
	let Some(key) = ev.key else {
		return;
	};
	let mods = ev.mods;
	let modified = mods.shift || mods.alt || mods.primary || mods.secondary;
	if !modified && navigate(doc, root, key) {
		ev.prevent();
		ev.stop();
		return;
	}
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	if !modified
		&& key == Key::Tab
		&& doc.input_value(textarea).is_empty()
		&& let Some(suggestion) = composer.config.suggestion.clone()
	{
		ev.prevent();
		set_draft(doc, root, &suggestion);
		return;
	}
	if !modified && !composer.history.is_empty() && recall(doc, root, key) {
		ev.prevent();
		return;
	}
	if key == Key::Enter && !mods.shift {
		ev.prevent();
		submit(doc, root);
	}
}

fn click(doc: &mut Document, root: NodeId, ev: &Event) {
	const PARTS: [&str; 5] = ["option", "send", "attach", "file-remove", "queue-remove"];
	let Some((node, part)) = part_at(doc, root, ev.target, &PARTS) else {
		return;
	};
	let Some(composer) = doc.state::<Composer>(root) else {
		return;
	};
	match part.as_str() {
		"option" => {
			let index = composer
				.nodes
				.suggestions
				.as_ref()
				.and_then(|list| list.options.iter().position(|&option| option == node));
			if let Some(index) = index {
				fill(doc, root, index);
			}
		},
		"send" => {
			let textarea = composer.nodes.textarea;
			let (mode, disabled, _) = send_state(composer, doc.input_value(textarea));
			if disabled {
				return;
			}
			if mode == Mode::Stop {
				if let Some(stop) = composer.config.on_stop.clone() {
					stop(doc);
				}
			} else {
				submit(doc, root);
				doc.focus(textarea);
			}
		},
		"attach" => {
			let narrowed =
				doc.attr(node, "data-accept").and_then(|v| v.text().map(|v| v.into_owned()));
			pick(doc, root, narrowed);
		},
		"file-remove" => {
			if let Some(file) = doc.parent(node) {
				remove_file(doc, root, file);
			}
		},
		_ => {
			let id = doc
				.parent(node)
				.and_then(|row| doc.attr(row, "data-id"))
				.and_then(|v| v.text().map(|v| v.into_owned()));
			if let Some(id) = id {
				remove_queued(doc, root, &id);
			}
		},
	}
}

/// `node` 本身是队列行时返回它的 id。
fn row_id(doc: &Document, node: NodeId) -> Option<String> {
	doc.attr(node, "data-part")
		.and_then(|v| v.text())
		.filter(|part| part == "queue-row")?;
	doc.attr(node, "data-id").and_then(|v| v.text().map(|v| v.into_owned()))
}

fn row_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let target = ev.target;
	let (Some(id), Some(key)) = (row_id(doc, target), ev.key) else {
		return;
	};
	match key {
		Key::Enter | Key::F(2) => edit_queued(doc, root, &id),
		Key::Delete | Key::Backspace => remove_queued(doc, root, &id),
		Key::Up | Key::Down if ev.mods.alt => {
			let Some((index, _)) = queued(doc, root, &id) else {
				return;
			};
			let to = if key == Key::Up { index.checked_sub(1) } else { Some(index + 1) };
			if let Some(to) = to {
				move_queued(doc, root, &id, to);
				// 重排可能把焦点所在的行挪出又挪回。
				doc.focus(target);
			}
		},
		_ => return,
	}
	ev.prevent();
}

/// 带文件的拖动且能接收。
fn droppable(doc: &Document, root: NodeId, ev: &Event) -> bool {
	ev.kinds.files > 0
		&& doc
			.state::<Composer>(root)
			.is_some_and(|c| !c.config.disabled && c.config.attachable())
}

fn set_drag_depth(doc: &mut Document, root: NodeId, next: impl FnOnce(u32) -> u32) {
	if let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.drag_depth = next(composer.drag_depth);
		refresh(doc, root);
	}
}

fn listen(doc: &mut Document, root: NodeId, textarea: NodeId) {
	doc.on(textarea, EventKind::Input, move |doc, _| {
		let Some(composer) = doc.state_mut::<Composer>(root) else {
			return;
		};
		composer.history_index = None;
		if let Some(list) = composer.nodes.suggestions.clone() {
			activate(doc, textarea, &list, None);
		}
		changed(doc, root);
	});
	doc.on(textarea, EventKind::KeyDown, move |doc, ev| key_down(doc, root, ev));
	doc.on(textarea, EventKind::FocusOut, move |doc, _| {
		if let Some(list) = nodes(doc, root).and_then(|nodes| nodes.suggestions) {
			activate(doc, textarea, &list, None);
		}
	});

	doc.on(root, EventKind::PointerDown, move |doc, ev| {
		if ev.pointer.kind == PointerType::Touch {
			doc.set_attr(root, "data-touch", "");
		}
		let target = ev.target;
		// 点建议行时焦点留在文本框。
		if part_at(doc, root, target, &["listbox"]).is_some() {
			ev.prevent();
			return;
		}
		let takes = doc
			.state::<Composer>(root)
			.is_some_and(|c| !c.config.no_focus && !c.config.disabled);
		if takes
			&& ev.button == PointerButton::Primary
			&& !doc.inclusive_ancestors(target).take_while(|&n| n != root).any(|n| is_control(doc, n))
		{
			ev.prevent();
			doc.focus(textarea);
		}
	});
	doc.on(root, EventKind::Click, move |doc, ev| click(doc, root, ev));
	doc.on(root, EventKind::KeyDown, move |doc, ev| row_key(doc, root, ev));
	doc.on(root, EventKind::DblClick, move |doc, ev| {
		if part_at(doc, root, ev.target, &["queue-remove"]).is_some() {
			return;
		}
		let id = part_at(doc, root, ev.target, &["queue-row"]).and_then(|(row, _)| row_id(doc, row));
		if let Some(id) = id {
			edit_queued(doc, root, &id);
		}
	});

	// 进入新元素的事件先于离开旧元素的,按次数差判断是否还在框内。
	doc.on(root, EventKind::DragEnter, move |doc, ev| {
		if droppable(doc, root, ev) {
			set_drag_depth(doc, root, |depth| depth + 1);
		}
	});
	doc.on(root, EventKind::DragLeave, move |doc, ev| {
		if droppable(doc, root, ev) {
			set_drag_depth(doc, root, |depth| depth.saturating_sub(1));
		}
	});
	doc.on(root, EventKind::DragOver, move |doc, ev| {
		if droppable(doc, root, ev) {
			ev.set_drop_operation(Some(DropOp::Copy));
		}
	});
	doc.on(root, EventKind::Drop, move |doc, ev| {
		if !droppable(doc, root, ev) {
			return;
		}
		ev.prevent();
		let files: Vec<Attachment> = ev.data.as_ref().map_or_else(Vec::new, |data| {
			data.files
				.iter()
				.filter_map(Attachment::from_path)
				.chain(data.blobs.iter().map(Attachment::from_blob))
				.collect()
		});
		set_drag_depth(doc, root, |_| 0);
		add_files(doc, root, files, None);
	});
}

/* ── 使用者改状态 ── */

/// 当前草稿。
pub fn value(doc: &Document, root: NodeId) -> &str {
	doc.state::<Composer>(root).map_or("", |c| doc.input_value(c.nodes.textarea))
}

/// 换草稿(受控时接受改动,或发送后清空)。
pub fn set_value(doc: &mut Document, root: NodeId, value: &str) {
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return;
	};
	value.clone_into(&mut composer.value);
	let textarea = composer.nodes.textarea;
	if doc.input_value(textarea) != value {
		doc.set_input_value(textarea, value);
	}
	refresh(doc, root);
}

/// 换附件。
pub fn set_files(doc: &mut Document, root: NodeId, files: Vec<Attachment>) {
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return;
	};
	composer.files = files;
	render_files(doc, root, true);
	refresh(doc, root);
}

/// 换队列。
pub fn set_queue(doc: &mut Document, root: NodeId, queue: Vec<QueuedMessage>) {
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return;
	};
	composer.queue = queue;
	render_queue(doc, root, true);
	refresh(doc, root);
}

/// 换回复状态。回复结束(出错不算)或从出错状态恢复时发出队首。
pub fn set_status(
	doc: &mut Document,
	root: NodeId,
	status: impl Into<Option<InputMessageStatus>>,
) {
	let status = status.into();
	let Some(composer) = doc.state_mut::<Composer>(root) else {
		return;
	};
	let previous = std::mem::replace(&mut composer.status, status);
	let released = composer.queueable()
		&& if busy(previous) {
			!busy(status) && status != Some(InputMessageStatus::Error)
		} else {
			previous == Some(InputMessageStatus::Error)
				&& matches!(status, Some(InputMessageStatus::Idle | InputMessageStatus::Ready))
		};
	render_queue(doc, root, true);
	refresh(doc, root);
	if released {
		dispatch(doc, root);
	}
}

/// 换历史,退出回溯。
pub fn set_history<S: Into<String>>(
	doc: &mut Document,
	root: NodeId,
	history: impl IntoIterator<Item = S>,
) {
	if let Some(composer) = doc.state_mut::<Composer>(root) {
		composer.history = history.into_iter().map(Into::into).collect();
		composer.history_index = None;
	}
}
