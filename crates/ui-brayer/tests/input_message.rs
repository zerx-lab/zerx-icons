//! `components/input-message/craft.md` 里用户看得见的行为:输入框、队列、附件、叠放卡片与消息滚动。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{
	Blob, DragData, DragKinds, DragOps, DropOp, InputEvent, Key, Modifiers, NodeId, Tag,
};
use field_stage::App;
use zerx_ui_brayer::{
	Attachment, ChatFrom, ChatMessage, FilePick, InputMessage, InputMessageAttach,
	InputMessageStatus, MessageScroller, MessageScrollerButton, MessageScrollerContent,
	MessageScrollerItem, QueuedMessage, QueuedStack, input_message, queued_stack,
};

const SHIFT: Modifiers = Modifiers {
	shift:     true,
	primary:   false,
	secondary: false,
	alt:       false,
	alt_right: false,
};
const ALT: Modifiers = Modifiers {
	shift:     false,
	primary:   false,
	secondary: false,
	alt:       true,
	alt_right: false,
};

type Log = Rc<RefCell<Vec<String>>>;

struct Composer {
	root:     NodeId,
	textarea: NodeId,
	send:     NodeId,
	sent:     Log,
}

/// 发送时记一条 `文字|附件数|出队 id`。
fn mount(app: &mut App, composer: InputMessage) -> Composer {
	let sent = Log::default();
	let log = sent.clone();
	let host = app.host();
	let root = composer
		.on_send(move |_, text, files, queued| {
			log.borrow_mut()
				.push(format!("{text}|{}|{}", files.len(), queued.unwrap_or("-")));
		})
		.mount(&mut app.doc, host);
	app.settle();
	let textarea = app.one(root, "[data-part='textarea']");
	let send = app.one(root, "[data-part='send']");
	Composer { root, textarea, send, sent }
}

fn focus(app: &mut App, c: &Composer) {
	app.doc.focus(c.textarea);
	app.frame(8.0);
}

fn value(app: &App, c: &Composer) -> String {
	input_message::value(&app.doc, c.root).to_owned()
}

fn mode(app: &App, c: &Composer) -> (String, bool) {
	(app.attr(c.send, "data-mode").unwrap_or_default(), app.doc.attr(c.send, "disabled").is_some())
}

fn texts(app: &App, root: NodeId, selector: &str) -> Vec<String> {
	app.all(root, selector).into_iter().map(|node| app.doc.text_content(node)).collect()
}

fn rows(app: &App, c: &Composer) -> Vec<String> {
	texts(app, c.root, "[data-part='queue-row']:not([inert]) [data-part='queue-text']")
}

fn files(app: &App, c: &Composer) -> Vec<String> {
	app.all(c.root, "[data-part='file']:not([inert]) [data-part='file-remove']")
		.into_iter()
		.filter_map(|node| app.attr(node, "aria-label"))
		.collect()
}

fn hidden(app: &App, c: &Composer, part: &str) -> bool {
	let node = app.one(c.root, &format!("[data-part='{part}']"));
	app.doc.attr(node, "hidden").is_some()
}

#[test]
fn input_message_enter_sends_trimmed_text_and_shift_enter_breaks_the_line() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new());
	assert_eq!(mode(&app, &c), ("send".into(), true), "nothing to send");
	focus(&mut app, &c);
	app.type_text("  ");
	app.key(Key::Enter);
	assert!(c.sent.borrow().is_empty(), "blank drafts are not sent");
	app.type_text("one");
	app.key_with(Key::Enter, SHIFT);
	app.type_text("two ");
	assert_eq!(value(&app, &c), "  one\ntwo ");
	assert_eq!(mode(&app, &c), ("send".into(), false));
	app.key(Key::Enter);
	assert_eq!(*c.sent.borrow(), ["one\ntwo|0|-"]);
	assert_eq!(value(&app, &c), "  one\ntwo ", "the owner clears the draft");
	app.click(c.send);
	assert_eq!(c.sent.borrow().len(), 2);
	assert_eq!(app.doc.focused(), Some(c.textarea), "sending keeps the focus in the field");
}

#[test]
fn input_message_composing_keys_belong_to_the_input_method() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().history(["older"]));
	focus(&mut app, &c);
	app.input(InputEvent::Preedit { text: "zhong".into(), cursor: Some((5, 5)) });
	app.key(Key::Enter);
	app.key(Key::Up);
	assert!(c.sent.borrow().is_empty());
	assert_eq!(value(&app, &c), "");
}

#[test]
fn input_message_autogrow_clamps_and_remeasures() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().max_rows(4));
	assert_eq!(app.height(c.textarea), 36.0, "one row plus padding");
	focus(&mut app, &c);
	app.type_text("a");
	for _ in 0..2 {
		app.key_with(Key::Enter, SHIFT);
		app.type_text("a");
	}
	app.settle();
	assert_eq!(app.height(c.textarea), 76.0, "three rows");
	for _ in 0..6 {
		app.key_with(Key::Enter, SHIFT);
		app.type_text("a");
	}
	app.settle();
	assert_eq!(app.height(c.textarea), 80.0, "clamped to four line heights");
	input_message::set_value(&mut app.doc, c.root, "");
	app.settle();
	assert_eq!(app.height(c.textarea), 36.0, "a cleared draft shrinks back");
}

#[test]
fn input_message_controlled_value_returns_to_the_model() {
	let mut app = App::new();
	let typed = Log::default();
	let log = typed.clone();
	let c = mount(
		&mut app,
		InputMessage::new()
			.value("fixed")
			.on_value_change(move |_, value| log.borrow_mut().push(value.into())),
	);
	focus(&mut app, &c);
	app.doc.select_input(c.textarea);
	app.type_text("x");
	assert_eq!(*typed.borrow(), ["x"]);
	assert_eq!(value(&app, &c), "fixed", "a change nobody accepted is undone");
}

#[test]
fn input_message_click_to_focus_skips_controls() {
	let mut app = App::new();
	let c = mount(
		&mut app,
		InputMessage::new().left_slot(|doc, slot| {
			let button = doc.create(Tag::Button);
			doc.set_text(button, "slot");
			doc.append(slot, button);
		}),
	);
	let footer = app.one(c.root, "[data-part='footer']");
	let button = app.one(c.root, "[data-part='left'] button");
	app.click(button);
	assert_eq!(app.doc.focused(), Some(button), "a slot button keeps its own focus");
	let rect = app.doc.rect(footer).raw();
	app.down(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
	app.up(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
	assert_eq!(app.doc.focused(), Some(c.textarea), "blank space focuses the field");
}

#[test]
fn input_message_disabled_takes_no_input() {
	let mut app = App::new();
	let c = mount(
		&mut app,
		InputMessage::new().disabled(true).default_value("archived"),
	);
	assert_eq!(mode(&app, &c), ("send".into(), true));
	app.click(c.send);
	focus(&mut app, &c);
	app.key(Key::Enter);
	assert!(c.sent.borrow().is_empty());
}

#[test]
fn input_message_busy_queues_and_releases_one_message_per_turn() {
	let mut app = App::new();
	let c = mount(
		&mut app,
		InputMessage::new()
			.status(InputMessageStatus::Streaming)
			.default_queue([])
			.on_stop(|_| {}),
	);
	assert_eq!(mode(&app, &c), ("stop".into(), false), "busy with nothing typed");
	focus(&mut app, &c);
	app.type_text("first");
	assert_eq!(mode(&app, &c), ("queue".into(), false));
	app.key(Key::Enter);
	assert_eq!(value(&app, &c), "");
	app.type_text("second");
	app.key(Key::Enter);
	app.settle();
	assert!(c.sent.borrow().is_empty(), "nothing is sent while busy");
	assert_eq!(rows(&app, &c), ["first", "second"]);
	assert_eq!(app.doc.focused(), Some(c.textarea));

	input_message::set_status(&mut app.doc, c.root, InputMessageStatus::Error);
	app.settle();
	assert!(c.sent.borrow().is_empty(), "a failed reply releases nothing");
	input_message::set_status(&mut app.doc, c.root, InputMessageStatus::Ready);
	app.settle();
	assert_eq!(c.sent.borrow().len(), 1);
	assert!(c.sent.borrow()[0].starts_with("first|0|zx-queued-"));
	assert_eq!(rows(&app, &c), ["second"]);
	assert_eq!(
		app.doc.text_content(app.one(c.root, "[role='status']")),
		"Queued message sent. 1 left in queue."
	);
	input_message::set_status(&mut app.doc, c.root, InputMessageStatus::Submitted);
	input_message::set_status(&mut app.doc, c.root, InputMessageStatus::Idle);
	app.settle();
	assert_eq!(c.sent.borrow().len(), 2);
	assert!(hidden(&app, &c, "queue"), "an empty queue takes no space");
}

fn queue_of(texts: &[&str]) -> Vec<QueuedMessage> {
	texts.iter().map(|&text| QueuedMessage::new(text, text)).collect()
}

fn queued(app: &mut App, texts: &[&str]) -> Composer {
	mount(
		app,
		InputMessage::new()
			.status(InputMessageStatus::Streaming)
			.default_queue(queue_of(texts))
			.default_files([]),
	)
}

fn row(app: &App, c: &Composer, id: &str) -> NodeId {
	app.one(c.root, &format!("[data-part='queue-row'][data-id='{id}']:not([inert])"))
}

#[test]
fn input_message_queue_row_keyboard_and_focus() {
	let mut app = App::new();
	let c = queued(&mut app, &["a", "b", "c"]);
	let b = row(&app, &c, "b");
	app.doc.focus(b);
	app.key_with(Key::Up, ALT);
	app.settle();
	assert_eq!(rows(&app, &c), ["b", "a", "c"]);
	assert_eq!(app.doc.focused(), Some(b), "focus follows the moved row");

	app.key(Key::Delete);
	app.settle();
	assert_eq!(rows(&app, &c), ["a", "c"]);
	assert_eq!(app.doc.focused(), Some(row(&app, &c, "a")), "the row now at that index");

	app.key(Key::Enter);
	app.settle();
	assert_eq!(rows(&app, &c), ["c"]);
	assert_eq!(value(&app, &c), "a");
	assert_eq!(app.doc.focused(), Some(c.textarea));

	let last = row(&app, &c, "c");
	let remove = app.one(last, "[data-part='queue-remove']");
	app.click(remove);
	app.settle();
	assert_eq!(rows(&app, &c), Vec::<String>::new());
	assert_eq!(app.doc.focused(), Some(c.textarea));
}

#[test]
fn input_message_queue_rows_reorder_by_dragging() {
	let mut app = App::new();
	let c = queued(&mut app, &["a", "b", "c"]);
	let a = row(&app, &c, "a");
	let (x, y) = app.center(a);
	app.down(x, y);
	for step in 1..=10 {
		app.move_to(x, y + step as f32 * 8.0);
	}
	app.up(x, y + 80.0);
	app.settle();
	assert_eq!(rows(&app, &c), ["b", "c", "a"]);
}

#[test]
fn input_message_suggestions_move_by_keys_and_fill_without_sending() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().suggestions(["alpha", "beta"]));
	let options = app.all(c.root, "[data-part='option']");
	let active = |app: &App| {
		options
			.iter()
			.position(|&option| app.attr(option, "aria-selected").as_deref() == Some("true"))
	};
	focus(&mut app, &c);
	app.key(Key::Down);
	app.key(Key::Down);
	app.key(Key::Down);
	assert_eq!(active(&app), Some(1), "stops at the last row");
	app.key(Key::Up);
	app.key(Key::Up);
	assert_eq!(active(&app), None, "up from the first row leaves the list");
	app.key(Key::Down);
	app.key(Key::Enter);
	app.settle();
	assert_eq!(value(&app, &c), "alpha");
	assert!(c.sent.borrow().is_empty());
	assert!(hidden(&app, &c, "suggestions"), "a draft closes the list");
	input_message::set_value(&mut app.doc, c.root, "");
	app.settle();
	assert!(!hidden(&app, &c, "suggestions"));
	app.click(options[1]);
	app.settle();
	assert_eq!(value(&app, &c), "beta");
	assert_eq!(app.doc.focused(), Some(c.textarea));
}

#[test]
fn input_message_regions_rapid_toggle_settles() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().suggestions(["alpha"]));
	for value in ["x", "", "x", ""] {
		input_message::set_value(&mut app.doc, c.root, value);
		app.run(30.0);
	}
	app.settle();
	assert!(!hidden(&app, &c, "suggestions"));
	assert!(app.height(app.one(c.root, "[data-part='suggestions']")) > 30.0);
}

#[test]
fn input_message_tab_fills_the_placeholder_suggestion() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().placeholder_suggestion("What changed?"));
	focus(&mut app, &c);
	assert_eq!(app.attr(c.textarea, "placeholder").as_deref(), Some(""));
	assert_eq!(
		app.description(c.textarea),
		["Suggested prompt: What changed?. Press Tab to fill it in."]
	);
	app.key(Key::Tab);
	assert_eq!(value(&app, &c), "What changed?");
	assert_eq!(app.doc.focused(), Some(c.textarea));
	assert!(c.sent.borrow().is_empty());
	app.key(Key::Tab);
	assert_ne!(app.doc.focused(), Some(c.textarea), "with a draft Tab moves on");
}

#[test]
fn input_message_history_recall_restores_draft() {
	let mut app = App::new();
	let c = mount(&mut app, InputMessage::new().history(["one", "two"]));
	focus(&mut app, &c);
	app.type_text("draft");
	app.key(Key::Up);
	assert_eq!(value(&app, &c), "two");
	app.key(Key::Up);
	app.key(Key::Up);
	assert_eq!(value(&app, &c), "one", "stays on the oldest");
	app.key(Key::Down);
	app.key(Key::Down);
	assert_eq!(value(&app, &c), "draft");
}

fn png(name: &str) -> Attachment {
	Attachment::new(name, "image/png", b"png")
}

#[test]
fn input_message_accept_dedupe_maxfiles_and_drop() {
	let mut app = App::new();
	let picks: Rc<RefCell<Vec<FilePick>>> = Rc::default();
	let requests = picks.clone();
	input_message::set_file_picker(&mut app.doc, move |_, pick| requests.borrow_mut().push(pick));
	let c = mount(
		&mut app,
		InputMessage::new().default_files([]).max_files(3).left_slot(|doc, slot| {
			InputMessageAttach::new().accept("image/*").mount(doc, slot);
		}),
	);
	let attach = app.one(c.root, "[data-part='attach']");
	app.click(attach);
	let pick = picks.borrow_mut().pop().expect("the button asks for files");
	assert!(pick.multiple());
	assert_eq!(pick.accept(), "image/*", "narrowed for this pick");
	assert!(pick.extensions().contains(&"jpg".to_owned()));
	pick.choose(
		&mut app.doc,
		[
			png("a.png"),
			png("a.png"),
			Attachment::new("notes.txt", "text/plain", b"no"),
			Attachment::new("b.pdf", "application/pdf", b"%PDF"),
		],
	);
	app.settle();
	assert_eq!(files(&app, &c), ["Remove a.png"], "dedupe, accept and the narrowed accept");
	assert_eq!(mode(&app, &c), ("send".into(), false), "attachments alone can be sent");

	// 拖入:只响应带文件的拖动,拖进子元素不算离开。
	let (x, y) = app.center(c.textarea);
	let kinds = DragKinds { files: 1, ..DragKinds::default() };
	let mods = Modifiers::default();
	app.input(InputEvent::DragEnter { x, y, kinds, allowed: DragOps::ALL, mods });
	app.input(InputEvent::DragOver { x, y, allowed: DragOps::ALL, mods });
	assert!(app.doc.attr(c.root, "data-drag-files").is_some());
	assert_eq!(
		app.attr(c.textarea, "placeholder").as_deref(),
		Some("Drop files to attach them")
	);
	let (x, y) = app.center(c.send);
	app.input(InputEvent::DragOver { x, y, allowed: DragOps::ALL, mods });
	assert!(app.doc.attr(c.root, "data-drag-files").is_some(), "still inside");
	let blob = |name: &str, mime: &str| Blob {
		name:  name.into(),
		mime:  mime.into(),
		bytes: b"data".as_slice().into(),
	};
	let data = DragData {
		blobs: vec![
			blob("c.pdf", "application/pdf"),
			blob("d.png", "image/png"),
			blob("e.png", "image/png"),
		],
		..DragData::default()
	};
	app.input(InputEvent::Drop { x, y, data, op: DropOp::Copy });
	app.settle();
	assert!(app.doc.attr(c.root, "data-drag-files").is_none());
	assert_eq!(
		files(&app, &c),
		["Remove a.png", "Remove c.pdf", "Remove d.png"],
		"capped at three"
	);
}

#[test]
fn input_message_remove_attachment_focus_and_send() {
	let mut app = App::new();
	let c = mount(
		&mut app,
		InputMessage::new().default_files([png("a.png"), png("b.png"), png("c.png")]),
	);
	let badge = |app: &App, name: &str| {
		app.one(c.root, &format!("[aria-label='Remove {name}']:not([inert] *)"))
	};
	let b = badge(&app, "b.png");
	app.doc.focus(b);
	app.key(Key::Enter);
	app.settle();
	assert_eq!(files(&app, &c), ["Remove a.png", "Remove c.png"]);
	assert_eq!(app.doc.focused(), Some(badge(&app, "c.png")));
	app.key(Key::Enter);
	app.settle();
	assert_eq!(app.doc.focused(), Some(badge(&app, "a.png")), "otherwise the previous one");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(app.doc.focused(), Some(c.textarea));
	assert!(hidden(&app, &c, "attachments"));
	assert_eq!(mode(&app, &c), ("send".into(), true));
}

#[test]
fn input_message_reduced_motion_opens_regions_at_once() {
	let mut app = App::new();
	app.doc.reduced_motion = true;
	let c = mount(&mut app, InputMessage::new().default_files([]));
	assert!(hidden(&app, &c, "attachments"));
	input_message::set_files(&mut app.doc, c.root, vec![png("a.png")]);
	app.frame(8.0);
	assert_eq!(app.height(app.one(c.root, "[data-part='attachments']")), 84.0);
}

/* ── 叠放卡片 ── */

struct Stack {
	root:    NodeId,
	host:    NodeId,
	queue:   Rc<RefCell<Vec<QueuedMessage>>>,
	removed: Log,
}

fn stack(app: &mut App, texts: &[&str]) -> Stack {
	let host = app.host();
	app.doc.set_style(host, "position: relative; width: 400px; margin-top: 300px");
	let queue = Rc::new(RefCell::new(queue_of(texts)));
	let removed = Log::default();
	let me: Rc<RefCell<Option<NodeId>>> = Rc::default();
	let (changed, handle, model) = (queue.clone(), me.clone(), queue.clone());
	let (log, again) = (removed.clone(), me.clone());
	let root = QueuedStack::new()
		.queue(queue_of(texts))
		.on_queue_change(move |doc, next| {
			*changed.borrow_mut() = next.clone();
			if let Some(root) = *handle.borrow() {
				queued_stack::set_queue(doc, root, next);
			}
		})
		.on_remove(move |doc, item| {
			log.borrow_mut().push(item.id.clone());
			model.borrow_mut().retain(|entry| entry.id != item.id);
			if let Some(root) = *again.borrow() {
				queued_stack::set_queue(doc, root, model.borrow().clone());
			}
		})
		.mount(&mut app.doc, host);
	me.replace(Some(root));
	app.settle();
	Stack { root, host, queue, removed }
}

fn card(app: &App, s: &Stack, id: &str) -> NodeId {
	app.one(s.root, &format!("[data-part='card'][data-id='{id}']:not([data-exiting])"))
}

#[test]
fn queued_stack_expands_for_keyboard_and_reorders_toward_the_back() {
	let mut app = App::new();
	let s = stack(&mut app, &["a", "b", "c", "d"]);
	assert_eq!(app.height(s.root), 44.0 + 2.0 * 12.0, "collapsed: one card and two edges");
	let d = card(&app, &s, "d");
	assert!(app.doc.attr(d, "inert").is_some(), "a hidden card takes no focus");
	app.move_to(1.0, 1.0);
	let a = card(&app, &s, "a");
	app.doc.focus(app.doc.body());
	app.key(Key::Tab);
	app.settle();
	assert_eq!(app.doc.focused(), Some(a));
	assert_eq!(app.height(s.root), 4.0 * 44.0 + 3.0 * 8.0, "expanded");
	app.key_with(Key::Up, ALT);
	app.settle();
	let order: Vec<String> = s.queue.borrow().iter().map(|item| item.id.clone()).collect();
	assert_eq!(order, ["b", "a", "c", "d"], "up moves away from the front");
	assert_eq!(app.doc.focused(), Some(a));
	app.key(Key::Delete);
	app.settle();
	assert_eq!(*s.removed.borrow(), ["a"]);
	assert_eq!(app.doc.focused(), Some(card(&app, &s, "c")));
	let _ = s.host;
}

#[test]
fn queued_stack_expands_on_hover_and_collapses_after() {
	let mut app = App::new();
	let s = stack(&mut app, &["a", "b"]);
	let a = card(&app, &s, "a");
	let (x, y) = app.center(a);
	app.move_to(x, y);
	app.settle();
	assert_eq!(app.height(s.root), 96.0);
	app.move_to(1.0, 1.0);
	app.settle();
	assert_eq!(app.height(s.root), 56.0);
}

/* ── 消息滚动 ── */

struct Thread {
	root:    NodeId,
	view:    NodeId,
	content: NodeId,
}

fn thread(app: &mut App, history: usize) -> Thread {
	let host = app.host();
	app.doc.set_style(host, "display: flex; flex-direction: column; width: 320px; height: 200px");
	let root = MessageScroller::new().mount(&mut app.doc, host);
	app.doc.set_style(root, "flex: 1");
	let content = MessageScrollerContent::new().mount(&mut app.doc, root);
	MessageScrollerButton::new().mount(&mut app.doc, root);
	for index in 0..history {
		add(app, content, index % 2 == 0);
	}
	app.settle();
	let view = app.one(root, "[data-part='viewport']");
	Thread { root, view, content }
}

fn add(app: &mut App, content: NodeId, anchor: bool) -> NodeId {
	let item = MessageScrollerItem::new().anchor(anchor).mount(&mut app.doc, content);
	ChatMessage::new(ChatFrom::Assistant)
		.text("A line of the conversation.")
		.animate_entrance(false)
		.mount(&mut app.doc, item);
	app.doc.set_style(item, "height: 60px; flex: none");
	item
}

fn scrolled(app: &mut App, t: &Thread) -> f32 {
	app.doc.rect(t.view);
	app.doc.node(t.view).scroll.y
}

#[test]
fn message_scroller_follows_only_at_end() {
	let mut app = App::new();
	let t = thread(&mut app, 8);
	assert_eq!(scrolled(&mut app, &t), 280.0, "history starts at the end");
	assert!(app.all(t.root, "[data-part='to-end']").is_empty());
	add(&mut app, t.content, false);
	app.settle();
	assert_eq!(scrolled(&mut app, &t), 340.0, "follows new content");

	app.doc.scroll_to(t.view, 0.0, 100.0, brayer::ui::ScrollBehavior::Instant);
	app.settle();
	add(&mut app, t.content, false);
	app.settle();
	assert_eq!(scrolled(&mut app, &t), 100.0, "a reader who scrolled up stays put");
	let button = app.one(t.root, "[data-part='to-end']");
	app.click(button);
	app.run(1200.0);
	assert_eq!(scrolled(&mut app, &t), 400.0);
	assert!(app.all(t.root, "[data-part='to-end']").is_empty(), "gone at the end");
}

#[test]
fn message_scroller_anchor_slides_the_new_turn_to_the_top() {
	let mut app = App::new();
	let t = thread(&mut app, 8);
	let item = add(&mut app, t.content, true);
	app.run(1200.0);
	let top = app.doc.rect(item).raw().y - app.doc.rect(t.view).raw().y;
	assert!((top - 16.0).abs() < 1.0, "the sent message sits under a peek of the previous: {top}");
}
