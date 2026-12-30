//! `components/chat-message/craft.md` 里用户看得见的行为,裸 `Document`。

use brayer::ui::{Document, NodeId, Tag};
use zerx_ui_brayer::{
	Attachment, Button, ChatFrom, ChatMessage, QueuedMessage, QueuedStack, chat_message,
	glyphs::Glyph, queued_stack, theme,
};

struct Stage {
	doc:  Document,
	now:  f64,
	list: NodeId,
}

impl Stage {
	fn new(list_style: &str) -> Self {
		let mut doc = Document::new();
		doc.set_viewport(600.0, 400.0, 1.0);
		theme::install(&mut doc);
		let list = doc.create(Tag::Div);
		doc.set_style(list, list_style);
		let body = doc.body();
		doc.append(body, list);
		Self { doc, now: 0.0, list }
	}

	fn frame(&mut self, dt: f64) {
		self.now += dt;
		self.doc.begin_layout_batch();
		self.doc.update_document(self.now);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	/// 走到所有过渡结束。
	fn settle(&mut self) {
		for _ in 0..60 {
			self.frame(16.0);
		}
	}

	fn part(&self, root: NodeId, name: &str) -> Option<NodeId> {
		self
			.doc
			.query_all_in(root, &format!("[data-part='{name}']"))
			.expect("selector parses")
			.first()
			.copied()
	}

	fn rect(&mut self, node: NodeId) -> (f32, f32, f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x, r.y, r.w, r.h)
	}
}

const COLUMN: &str = "display: flex; flex-direction: column; gap: 8px; width: 400px";

#[test]
fn chat_message_sides_and_width_limit() {
	let mut stage = Stage::new(COLUMN);
	let list = stage.list;
	let user = ChatMessage::new(ChatFrom::User)
		.text("a long sentence that has to wrap because it is wider than the bubble may grow ".repeat(3))
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	let reply = ChatMessage::new(ChatFrom::Assistant)
		.text("Short.")
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	stage.frame(16.0);
	let (x, _, w, h) = stage.rect(user);
	assert!(w <= 320.0 + 0.5, "at most 80% of the column: {w}");
	assert!((x + w - stage.rect(list).0 - 400.0).abs() < 0.5, "the user sits at the end");
	assert!(h > 40.0, "long text wraps: {h}");
	assert_eq!(stage.rect(reply).0, stage.rect(list).0, "the reply sits at the start");
}

#[test]
fn chat_message_empty_text_renders_no_body() {
	let mut stage = Stage::new(COLUMN);
	let list = stage.list;
	let node = ChatMessage::new(ChatFrom::Assistant).mount(&mut stage.doc, list);
	assert!(stage.part(node, "body").is_none());
	chat_message::set_text(&mut stage.doc, node, "Here");
	chat_message::set_text(&mut stage.doc, node, "Here it is");
	let body = stage.part(node, "body").expect("text brings the body");
	assert_eq!(stage.doc.text_content(body), "Here it is");
	chat_message::set_text(&mut stage.doc, node, "");
	assert!(stage.part(node, "body").is_none());
}

#[test]
fn chat_message_meta_time_for_user_only_and_actions_take_focus() {
	let mut stage = Stage::new(COLUMN);
	let list = stage.list;
	let user = ChatMessage::new(ChatFrom::User)
		.text("Hi")
		.time("Monday 9:12 AM")
		.actions(|doc, parent| {
			Button::icon(Glyph::Pencil).label("Edit message").mount(doc, parent);
		})
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	let reply = ChatMessage::new(ChatFrom::Assistant)
		.text("Hello")
		.time("Monday 9:12 AM")
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	stage.frame(16.0);
	assert!(stage.part(reply, "meta").is_none(), "a reply has no time, so no meta row");
	let meta = stage.part(user, "meta").expect("meta row");
	// 静止时元信息行是透明的,但操作仍能聚焦:键盘用户靠焦点让它显出来。
	let button = stage.doc.query_all_in(meta, "button").expect("selector parses")[0];
	stage.doc.focus(button);
	assert_eq!(stage.doc.focused(), Some(button));
}

#[test]
fn chat_message_entrance_plays_once_and_older_messages_glide() {
	let mut stage = Stage::new(COLUMN);
	let list = stage.list;
	let first = ChatMessage::new(ChatFrom::User)
		.text("First")
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	stage.settle();
	let at = stage.rect(first).1;
	let second = ChatMessage::new(ChatFrom::User).text("Second").mount(&mut stage.doc, list);
	assert!(stage.doc.attr(second, "data-enter").is_some(), "a new message enters");
	stage.settle();
	assert!(stage.doc.attr(second, "data-enter").is_none(), "and only once");
	assert_eq!(stage.rect(first).1, at, "appending below does not move older messages");
	assert!(stage.doc.attr(first, "data-enter").is_none(), "history does not play");
}

#[test]
fn chat_message_takes_over_from_the_queued_card_that_was_sent() {
	let mut stage = Stage::new("position: relative; display: flex; flex-direction: column; width: 400px; height: 300px");
	let list = stage.list;
	let column = stage.doc.create(Tag::Div);
	stage.doc.set_style(column, COLUMN);
	stage.doc.append(list, column);
	let stack = QueuedStack::new()
		.queue([QueuedMessage::new("q", "Ship it")])
		.morph_to_message(true)
		.mount(&mut stage.doc, list);
	stage.settle();
	let card = stage.part(stack, "card").expect("the queued card");
	let from = stage.rect(card);
	queued_stack::set_queue(&mut stage.doc, stack, Vec::new());
	let message = ChatMessage::new(ChatFrom::User).text("Ship it").mount(&mut stage.doc, column);
	// 第一帧布局后接手,第二帧画出起点。
	stage.frame(0.0);
	stage.frame(1.0);
	stage.frame(1.0);
	let body = stage.part(message, "body").expect("body");
	let start = stage.rect(body);
	assert!(
		(start.0 - from.0).abs() < 8.0 && (start.1 - from.1).abs() < 8.0,
		"the bubble starts where the card was: {start:?} vs {from:?}"
	);
	stage.settle();
	assert!(stage.rect(body).1 < from.1 - 100.0, "and ends up in the list");
}

#[test]
fn chat_message_attachments_show_above_the_text() {
	let mut stage = Stage::new(COLUMN);
	let list = stage.list;
	let node = ChatMessage::new(ChatFrom::User)
		.files([
			Attachment::new("photo.png", "image/png", b"not really a png"),
			Attachment::new("brief.pdf", "application/pdf", b"%PDF-1.4"),
		])
		.thumbnail_size(48.0)
		.text("Two files")
		.animate_entrance(false)
		.mount(&mut stage.doc, list);
	stage.frame(16.0);
	let row = stage.part(node, "attachments").expect("attachment row");
	let body = stage.part(node, "body").expect("body");
	assert!(stage.rect(row).1 + stage.rect(row).3 <= stage.rect(body).1);
	assert_eq!(stage.rect(row).3, 48.0);
	// 图片用文件名做无障碍名称,读不出预览的文件也要有名字。
	let image = stage.part(row, "image").expect("an image preview");
	assert!(
		stage
			.doc
			.attr(image, "aria-label")
			.is_some_and(|v| v.text().as_deref() == Some("photo.png"))
	);
	let fallback = stage.part(row, "fallback").expect("pdf shows a document icon");
	assert!(
		stage
			.doc
			.attr(fallback, "aria-label")
			.is_some_and(|v| v.text().as_deref() == Some("brief.pdf"))
	);
}
