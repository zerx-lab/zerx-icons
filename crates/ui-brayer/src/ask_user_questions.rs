//! AskUserQuestions,行为见 `components/ask-user-questions/craft.md`。
//!
//! 一次问一题:单选点行即进下一题;多选与自由输入靠页脚按钮或 ⌘/Ctrl+Enter 提交。
//!
//! ```ignore
//! AskUserQuestions::new([AskUserQuestion::new("Pick a plan")
//!     .option(AskUserOption::new("Free"))
//!     .option(AskUserOption::new("Team"))])
//!     .on_complete(|doc, answers| {})
//!     .mount(doc, parent);
//! ```

use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use brayer::{
	base::Input as BaseInput,
	icons::{IconHandle, IconSet},
	sheet,
	ui::{Document, ElementState, Event, EventKind, Key, NodeId, Sheet, Tag},
};

use crate::{
	button::{self, Button, ButtonSize, ButtonVariant},
	choice::{self, FocusRing},
	glyphs::Glyph,
	input::unique_id,
	kbd::{self, Keys},
	primitives::{Highlight, Layout, LayoutItem, Merge, Tier, height, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("ask_user_questions.css");

const OTHER_PLACEHOLDER: &str = "Type your own answer…";
const FREE_PLACEHOLDER: &str = "Type your answer…";

/// 一个选项。没有 `id` 时用 `o-{下标}`。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AskUserOption {
	id:          Option<String>,
	title:       String,
	description: Option<String>,
}

impl AskUserOption {
	pub fn new(title: impl Into<String>) -> Self {
		Self { title: title.into(), ..Self::default() }
	}

	/// 写入答案的值。
	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}
}

/// 选项标题与描述的排法。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskUserLayout {
	#[default]
	Inline,
	Stacked,
}

impl AskUserLayout {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Inline => "inline",
			Self::Stacked => "stacked",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"inline" => Some(Self::Inline),
			"stacked" => Some(Self::Stacked),
			_ => None,
		}
	}
}

/// 序号在哪一侧。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskUserChipPosition {
	#[default]
	Right,
	Left,
}

impl AskUserChipPosition {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Right => "right",
			Self::Left => "left",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"right" => Some(Self::Right),
			"left" => Some(Self::Left),
			_ => None,
		}
	}
}

type Validate = Rc<dyn Fn(&str) -> Option<String>>;

/// 一个问题。没有 `id` 时用 `q-{下标}`。
#[derive(Clone, Default)]
pub struct AskUserQuestion {
	id:                    Option<String>,
	title:                 String,
	options:               Vec<AskUserOption>,
	multi_select:          bool,
	allow_other:           bool,
	other_placeholder:     Option<String>,
	unskippable:           bool,
	next_label:            Option<String>,
	layout:                AskUserLayout,
	chip_position:         AskUserChipPosition,
	free_text:             bool,
	free_text_placeholder: Option<String>,
	single_line:           bool,
	validate:              Option<Validate>,
}

impl AskUserQuestion {
	pub fn new(title: impl Into<String>) -> Self {
		Self { title: title.into(), ..Self::default() }
	}

	/// 答案的键。
	pub fn id(mut self, id: impl Into<String>) -> Self {
		self.id = Some(id.into());
		self
	}

	pub fn option(mut self, option: AskUserOption) -> Self {
		self.options.push(option);
		self
	}

	pub fn options(mut self, options: impl IntoIterator<Item = AskUserOption>) -> Self {
		self.options.extend(options);
		self
	}

	/// 可以选多项,页脚出现提交按钮。
	pub fn multi_select(mut self, multi: bool) -> Self {
		self.multi_select = multi;
		self
	}

	/// 选项后追加一行自定义回答。
	pub fn allow_other(mut self, allow: bool) -> Self {
		self.allow_other = allow;
		self
	}

	pub fn other_placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.other_placeholder = Some(placeholder.into());
		self
	}

	/// 默认可以跳过。
	pub fn skippable(mut self, skippable: bool) -> Self {
		self.unskippable = !skippable;
		self
	}

	/// 提交按钮的文字;默认 `Continue`,末题 `Finish`。
	pub fn next_label(mut self, label: impl Into<String>) -> Self {
		self.next_label = Some(label.into());
		self
	}

	pub fn layout(mut self, layout: AskUserLayout) -> Self {
		self.layout = layout;
		self
	}

	pub fn chip_position(mut self, position: AskUserChipPosition) -> Self {
		self.chip_position = position;
		self
	}

	/// 整题只用文本框作答,忽略选项。
	pub fn free_text(mut self, free: bool) -> Self {
		self.free_text = free;
		self
	}

	pub fn free_text_placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.free_text_placeholder = Some(placeholder.into());
		self
	}

	/// 默认多行;关掉后是单行,Enter 直接提交。
	pub fn free_text_multiline(mut self, multiline: bool) -> Self {
		self.single_line = !multiline;
		self
	}

	/// 只在提交时运行;返回文字则拦下换题并显示。
	pub fn free_text_validate(mut self, validate: impl Fn(&str) -> Option<String> + 'static) -> Self {
		self.validate = Some(Rc::new(validate));
		self
	}

	fn mode(&self) -> Mode {
		if self.free_text {
			Mode::Text
		} else if self.multi_select {
			Mode::Multi
		} else {
			Mode::Single
		}
	}

	fn option_id(&self, index: usize) -> String {
		self.options[index].id.clone().unwrap_or_else(|| format!("o-{index}"))
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
	Single,
	Multi,
	Text,
}

/// 一题的回答。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AskUserAnswer {
	pub question_id:  String,
	pub selected_ids: Vec<String>,
	/// 自定义或自由输入的文字。
	pub other_text:   Option<String>,
	pub skipped:      bool,
}

impl AskUserAnswer {
	/// 去掉首尾空白后的文字。
	fn text(&self) -> &str {
		self.other_text.as_deref().map_or("", str::trim)
	}
}

/// 问题 id → 回答。
pub type AskUserAnswers = BTreeMap<String, AskUserAnswer>;

type OnIndex = Rc<dyn Fn(&mut Document, usize)>;
type OnAnswers = Rc<dyn Fn(&mut Document, &AskUserAnswers)>;
type OnSkip = Rc<dyn Fn(&mut Document, &str, usize)>;

#[derive(Clone, Default)]
struct Handlers {
	index:    Option<OnIndex>,
	answers:  Option<OnAnswers>,
	complete: Option<OnAnswers>,
	skip:     Option<OnSkip>,
}

/// 问卷卡片。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct AskUserQuestions {
	questions:             Vec<AskUserQuestion>,
	current_index:         Option<usize>,
	default_current_index: usize,
	answers:               Option<AskUserAnswers>,
	default_answers:       AskUserAnswers,
	handlers:              Handlers,
	skip_label:            Option<String>,
	size:                  Option<Size>,
}

impl AskUserQuestions {
	/// 按顺序给出问题。
	pub fn new(questions: impl IntoIterator<Item = AskUserQuestion>) -> Self {
		Self { questions: questions.into_iter().collect(), ..Self::default() }
	}

	/// 受控的题目下标;之后用 [`set_current_index`] 更新。
	pub fn current_index(mut self, index: usize) -> Self {
		self.current_index = Some(index);
		self
	}

	pub fn default_current_index(mut self, index: usize) -> Self {
		self.default_current_index = index;
		self
	}

	pub fn on_current_index_change(mut self, f: impl Fn(&mut Document, usize) + 'static) -> Self {
		self.handlers.index = Some(Rc::new(f));
		self
	}

	/// 受控的答案;之后用 [`set_answers`] 更新。
	pub fn answers(mut self, answers: AskUserAnswers) -> Self {
		self.answers = Some(answers);
		self
	}

	pub fn default_answers(mut self, answers: AskUserAnswers) -> Self {
		self.default_answers = answers;
		self
	}

	pub fn on_answers_change(mut self, f: impl Fn(&mut Document, &AskUserAnswers) + 'static) -> Self {
		self.handlers.answers = Some(Rc::new(f));
		self
	}

	/// 最后一题作答或跳过后调用。
	pub fn on_complete(mut self, f: impl Fn(&mut Document, &AskUserAnswers) + 'static) -> Self {
		self.handlers.complete = Some(Rc::new(f));
		self
	}

	/// 跳过某题时调用,参数是题目 id 与下标。
	pub fn on_skip(mut self, f: impl Fn(&mut Document, &str, usize) + 'static) -> Self {
		self.handlers.skip = Some(Rc::new(f));
		self
	}

	pub fn skip_label(mut self, label: impl Into<String>) -> Self {
		self.skip_label = Some(label.into());
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 装到 `parent` 下,返回卡片根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = element(doc, parent, Tag::Div, None);
		doc.add_class(root, "zx-ask-user-questions");
		theme::scope_size(doc, root, self.size);
		if self.questions.is_empty() {
			let empty = element(doc, root, Tag::P, Some("empty"));
			doc.set_text(empty, "No questions.");
			return root;
		}

		let counter = element(doc, root, Tag::Div, Some("counter"));
		let region = element(doc, root, Tag::Div, Some("region"));
		let content = element(doc, region, Tag::Div, Some("region-content"));
		follow_height(doc, region, content);
		let footer = element(doc, root, Tag::Div, Some("footer"));
		// 错误信息占住中间,把 Skip 与提交按钮推到行尾。
		let middle = element(doc, footer, Tag::Div, Some("footer-middle"));

		doc.set_state(root, State {
			questions: self.questions.into(),
			controlled_index: self.current_index.is_some(),
			index: self.current_index.unwrap_or(self.default_current_index),
			controlled_answers: self.answers.is_some(),
			answers: self.answers.unwrap_or(self.default_answers),
			handlers: self.handlers,
			skip_label: self.skip_label.unwrap_or_else(|| "Skip".to_owned()),
			error: None,
			restore: false,
			counter,
			content,
			footer,
			middle,
			layout: None,
			actions: [None; 3],
			shown: None,
		});

		doc.on_capture(root, EventKind::KeyDown, move |doc, ev| submit_chord(doc, root, ev));
		doc.on(root, EventKind::KeyDown, move |doc, ev| key_down(doc, root, ev));
		register(doc, root);
		render(doc, root);
		root
	}
}

/// 改受控的题目下标。
pub fn set_current_index(doc: &mut Document, node: NodeId, index: usize) {
	if let Some(state) = doc.state_mut::<State>(node) {
		state.index = index;
		render(doc, node);
	}
}

/// 改受控的答案。
pub fn set_answers(doc: &mut Document, node: NodeId, answers: AskUserAnswers) {
	if let Some(state) = doc.state_mut::<State>(node) {
		state.answers = answers;
		render(doc, node);
	}
}

struct State {
	questions:          Rc<[AskUserQuestion]>,
	index:              usize,
	answers:            AskUserAnswers,
	controlled_index:   bool,
	controlled_answers: bool,
	handlers:           Handlers,
	skip_label:         String,
	error:              Option<String>,
	/// 换题后把焦点带到新题第一行(换题前焦点环正显示着)。
	restore:            bool,
	counter:            NodeId,
	content:            NodeId,
	footer:             NodeId,
	middle:             NodeId,
	layout:             Option<Layout>,
	/// Back、Skip、提交按钮的外壳。
	actions:            [Option<NodeId>; 3],
	shown:              Option<Shown>,
}

/// 当前画出来的题。
#[derive(Clone)]
struct Shown {
	id:    String,
	node:  NodeId,
	/// 选项行与自定义行所在的组;自由输入题为 `None`。
	rows:  Option<Rows>,
	/// 自由输入题的文本框,或自定义行的文本框。
	field: Option<NodeId>,
	/// 自由输入题的容器。
	free:  Option<NodeId>,
}

#[derive(Clone)]
struct Rows {
	node:  NodeId,
	/// 选项行,后面是自定义行(有的话)。
	items: Vec<NodeId>,
	merge: Merge,
}

/// 当前题号、题目和回答。写入总基于最新值,连续快速操作不丢。
struct Current {
	questions: Rc<[AskUserQuestion]>,
	index:     usize,
	id:        String,
	answer:    AskUserAnswer,
}

impl Current {
	fn question(&self) -> &AskUserQuestion {
		&self.questions[self.index]
	}

	fn can_submit(&self) -> bool {
		let filled = !self.answer.text().is_empty();
		if self.question().mode() == Mode::Text {
			filled
		} else {
			filled || !self.answer.selected_ids.is_empty()
		}
	}
}

fn current(doc: &Document, root: NodeId) -> Option<Current> {
	let state = doc.state::<State>(root)?;
	let index = state.index.min(state.questions.len() - 1);
	let id = state.questions[index].id.clone().unwrap_or_else(|| format!("q-{index}"));
	let answer = state.answers.get(&id).cloned().unwrap_or_else(|| AskUserAnswer {
		question_id: id.clone(),
		..AskUserAnswer::default()
	});
	Some(Current { questions: state.questions.clone(), index, id, answer })
}

/// 写一题的答案,返回含这次改动的全部答案。
fn write(doc: &mut Document, root: NodeId, answer: AskUserAnswer) -> AskUserAnswers {
	let Some(state) = doc.state_mut::<State>(root) else {
		return AskUserAnswers::new();
	};
	let mut answers = state.answers.clone();
	answers.insert(answer.question_id.clone(), answer);
	if !state.controlled_answers {
		state.answers.clone_from(&answers);
	}
	let handler = state.handlers.answers.clone();
	render(doc, root);
	if let Some(handler) = handler {
		handler(doc, &answers);
	}
	answers
}

fn go(doc: &mut Document, root: NodeId, next: usize) {
	// 只有焦点环正显示着(键盘操作)才把焦点带到新题。
	let rows = doc.state::<State>(root).and_then(|s| s.shown.as_ref()?.rows.as_ref().map(|r| r.node));
	let restore = doc.focused().is_some_and(|focused| {
		doc.node(focused).element_state.contains(ElementState::FOCUS_VISIBLE)
			&& doc.inclusive_ancestors(focused).any(|n| Some(n) == rows)
	});
	let Some(state) = doc.state_mut::<State>(root) else {
		return;
	};
	state.restore = restore;
	state.error = None;
	if !state.controlled_index {
		state.index = next;
	}
	let handler = state.handlers.index.clone();
	render(doc, root);
	if let Some(handler) = handler {
		handler(doc, next);
	}
}

fn advance(doc: &mut Document, root: NodeId, from: &Current, answers: &AskUserAnswers) {
	if from.index + 1 < from.questions.len() {
		go(doc, root, from.index + 1);
	} else if let Some(handler) = doc.state::<State>(root).and_then(|s| s.handlers.complete.clone()) {
		handler(doc, answers);
	}
}

fn select(doc: &mut Document, root: NodeId, option: usize) {
	let Some(current) = current(doc, root) else {
		return;
	};
	let question = current.question();
	if question.mode() == Mode::Text || option >= question.options.len() {
		return;
	}
	let id = question.option_id(option);
	let mut answer = current.answer.clone();
	answer.skipped = false;
	if question.mode() == Mode::Multi {
		match answer.selected_ids.iter().position(|other| *other == id) {
			Some(at) => {
				answer.selected_ids.remove(at);
			},
			None => answer.selected_ids.push(id),
		}
		write(doc, root, answer);
		return;
	}
	if answer.text().is_empty() {
		answer.other_text = None;
	}
	answer.selected_ids = vec![id];
	let answers = write(doc, root, answer);
	advance(doc, root, &current, &answers);
}

fn submit(doc: &mut Document, root: NodeId) {
	let Some(current) = current(doc, root) else {
		return;
	};
	if !current.can_submit() {
		return;
	}
	let question = current.question();
	let mode = question.mode();
	let text = current.answer.text();
	let other_text = (!text.is_empty()).then(|| text.to_owned());
	let selected_ids = match mode {
		Mode::Multi => current.answer.selected_ids.clone(),
		// 单选行点了就提交了,这里只剩文字。
		Mode::Single if text.is_empty() => return,
		Mode::Single => Vec::new(),
		Mode::Text => {
			if let Some(message) = question.validate.as_ref().and_then(|validate| validate(text)) {
				set_error(doc, root, Some(message));
				return;
			}
			Vec::new()
		},
	};
	let answers = write(doc, root, AskUserAnswer {
		question_id: current.id.clone(),
		selected_ids,
		other_text,
		skipped: false,
	});
	advance(doc, root, &current, &answers);
}

fn skippable(current: &Current) -> bool {
	current.questions.len() > 1 && !current.question().unskippable
}

fn skip(doc: &mut Document, root: NodeId) {
	let Some(current) = current(doc, root) else {
		return;
	};
	if !skippable(&current) {
		return;
	}
	let answers = write(doc, root, AskUserAnswer { skipped: true, ..current.answer.clone() });
	if let Some(handler) = doc.state::<State>(root).and_then(|s| s.handlers.skip.clone()) {
		handler(doc, &current.id, current.index);
	}
	advance(doc, root, &current, &answers);
}

fn back(doc: &mut Document, root: NodeId) {
	if let Some(current) = current(doc, root)
		&& current.index > 0
	{
		go(doc, root, current.index - 1);
	}
}

fn type_text(doc: &mut Document, root: NodeId, value: String) {
	let Some(current) = current(doc, root) else {
		return;
	};
	let mode = current.question().mode();
	let mut answer = current.answer;
	// 单选里自定义回答与选项互斥。
	if mode == Mode::Single && !value.trim().is_empty() {
		answer.selected_ids.clear();
	}
	answer.other_text = Some(value);
	answer.skipped = false;
	if mode == Mode::Text {
		set_error(doc, root, None);
	}
	write(doc, root, answer);
}

fn set_error(doc: &mut Document, root: NodeId, error: Option<String>) {
	if let Some(state) = doc.state_mut::<State>(root) {
		state.error = error;
		render_error(doc, root);
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: Option<&'static str>) -> NodeId {
	let node = doc.create(tag);
	if let Some(part) = part {
		doc.set_attr(node, "data-part", part);
	}
	doc.append(parent, node);
	node
}

fn flag(doc: &mut Document, node: NodeId, name: &'static str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

/// 换题或文本换行改变内容高度时,问题区弹到新高度。
fn follow_height(doc: &mut Document, region: NodeId, content: NodeId) {
	let last = Rc::new(Cell::new(0.0_f32));
	resize::watch(doc, content, move |doc| {
		let height = doc.box_size(content).h;
		let before = last.replace(height);
		if before <= 0.0 || (before - height).abs() < 0.5 {
			return;
		}
		let drawn = height::hold(doc, region);
		// 上一次动画还没走完时从画着的高度出发。
		let from = if (drawn - height).abs() < 0.5 { before } else { drawn };
		height::release(doc, region, from, Tier::Slow);
	});
}

/// 按状态更新画面;题目换了就整块重建。
fn render(doc: &mut Document, root: NodeId) {
	let Some(current) = current(doc, root) else {
		return;
	};
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let (counter, content) = (state.counter, state.content);
	let shown = state.shown.clone();
	doc.set_text(counter, &format!("Question {} of {}", current.index + 1, current.questions.len()));

	if let Some(shown) = shown.as_ref().filter(|shown| shown.id == current.id) {
		update(doc, shown, &current);
		render_footer(doc, root, &current);
		render_error(doc, root);
		return;
	}

	let first = shown.is_none();
	if let Some(old) = shown {
		doc.remove(old.node);
	}
	let shown = build(doc, root, content, &current);
	update(doc, &shown, &current);
	let Some(state) = doc.state_mut::<State>(root) else {
		return;
	};
	// 外部换题(受控)时错误也要清掉。
	if !first {
		state.error = None;
	}
	let restore = std::mem::take(&mut state.restore);
	state.shown = Some(shown.clone());
	render_footer(doc, root, &current);
	render_error(doc, root);
	if current.question().mode() == Mode::Text {
		if let Some(field) = shown.field {
			doc.focus(field);
		}
	} else if restore && let Some(rows) = &shown.rows {
		if current.question().options.is_empty() {
			if let Some(field) = shown.field {
				doc.focus(field);
			}
		} else if let Some(&item) = rows.items.first() {
			doc.focus(item);
		}
	}
}

fn build(doc: &mut Document, root: NodeId, content: NodeId, current: &Current) -> Shown {
	let question = current.question();
	let mode = question.mode();
	let node = element(doc, content, Tag::Div, Some("question"));
	let title = element(doc, node, Tag::H3, Some("title"));
	let title_id = unique_id(doc);
	doc.set_attr(title, "id", title_id.clone());
	doc.set_text(title, &question.title);

	if mode == Mode::Text {
		let free = element(doc, node, Tag::Div, Some("free"));
		flag(doc, free, "data-multiline", !question.single_line);
		let placeholder = question.free_text_placeholder.as_deref().unwrap_or(FREE_PLACEHOLDER);
		let field = mount_field(doc, root, free, current, placeholder, &question.title);
		doc.on(free, EventKind::Click, move |doc, _| doc.focus(field));
		return Shown {
			id: current.id.clone(),
			node,
			rows: None,
			field: Some(field),
			free: Some(free),
		};
	}

	let group = element(doc, node, Tag::Div, Some("rows"));
	doc.set_attr(group, "role", if mode == Mode::Multi { "group" } else { "radiogroup" });
	doc.set_attr(group, "aria-labelledby", title_id);
	doc.set_attr(group, "data-mode", if mode == Mode::Multi { "multi" } else { "single" });
	doc.set_attr(group, "data-layout", question.layout.as_str());
	doc.set_attr(group, "data-chip", question.chip_position.as_str());
	let highlight = Highlight::attach(doc, group).include_selected();
	let merge = Merge::attach(doc, group);
	let left = question.chip_position == AskUserChipPosition::Left;
	let single = mode == Mode::Single;

	let mut items = Vec::with_capacity(question.options.len() + 1);
	for (index, option) in question.options.iter().enumerate() {
		let item = element(doc, group, Tag::Div, Some("item"));
		doc.set_attr(item, "role", if single { "radio" } else { "checkbox" });
		if left {
			mount_slot(doc, item, index);
		}
		let text = element(doc, item, Tag::Span, Some("text"));
		let label = element(doc, text, Tag::Span, Some("label"));
		for sizer in [true, false] {
			let layer = element(doc, label, Tag::Span, None);
			if sizer {
				doc.set_attr(layer, "aria-hidden", "true");
			}
			doc.set_text(layer, &option.title);
		}
		if let Some(description) = &option.description {
			let space = doc.create_text(" ");
			doc.append(text, space);
			let node = element(doc, text, Tag::Span, Some("description"));
			doc.set_text(node, description);
		}
		let slot = if left {
			single.then(|| element(doc, item, Tag::Span, Some("end")))
		} else {
			Some(mount_slot(doc, item, index))
		};
		if let Some(slot) = slot.filter(|_| single) {
			let arrow = element(doc, slot, Tag::Span, Some("arrow"));
			doc.set_attr(arrow, "aria-hidden", "true");
			IconHandle::mount(Glyph::ArrowRight.any(), doc, arrow);
		}
		doc.on(item, EventKind::Click, move |doc, _| select(doc, root, index));
		items.push(item);
	}

	let mut field = None;
	if question.allow_other {
		let index = question.options.len();
		let item = element(doc, group, Tag::Div, Some("item"));
		doc.set_attr(item, "data-other", true);
		if left {
			mount_slot(doc, item, index);
		}
		let text = element(doc, item, Tag::Span, Some("text"));
		let placeholder = question.other_placeholder.as_deref().unwrap_or(OTHER_PLACEHOLDER);
		let area = mount_field(doc, root, text, current, placeholder, placeholder);
		let slot = if left {
			single.then(|| element(doc, item, Tag::Span, Some("end")))
		} else {
			Some(mount_slot(doc, item, index))
		};
		if let Some(slot) = slot.filter(|_| single) {
			let arrow = element(doc, slot, Tag::Button, Some("arrow"));
			doc.set_attr(arrow, "type", "button");
			doc.set_attr(arrow, "data-submit", true);
			doc.set_attr(arrow, "tabindex", "-1");
			doc.set_attr(arrow, "aria-label", "Submit answer");
			IconHandle::mount(Glyph::ArrowRight.any(), doc, arrow);
			doc.on(arrow, EventKind::Click, move |doc, ev| {
				ev.stop();
				submit(doc, root);
			});
		}
		// 超过一行半时行改为顶对齐;序号格的高度正好在一行与两行之间。
		let chip = question.chip_position;
		resize::watch(doc, area, move |doc| {
			let slot = match chip {
				AskUserChipPosition::Left => doc.children(item).first(),
				AskUserChipPosition::Right => doc.children(item).last(),
			};
			if let Some(&slot) = slot {
				let multiline = doc.box_size(area).h > doc.box_size(slot).h;
				flag(doc, item, "data-multiline", multiline);
			}
		});
		doc.on(item, EventKind::Click, move |doc, _| doc.focus(area));
		items.push(item);
		field = Some(area);
	}

	for &item in &items {
		highlight.add(doc, item);
	}
	// 环后装,画在各行上面;自定义行不画环。
	let ring = FocusRing::attach(doc, group);
	for &item in &items[..question.options.len()] {
		ring.add(doc, item);
	}
	if let Some(area) = field {
		doc.on(area, EventKind::FocusIn, move |doc, _| ring.hide(doc));
	}

	Shown {
		id: current.id.clone(),
		node,
		rows: Some(Rows { node: group, items, merge }),
		field,
		free: None,
	}
}

/// 固定尺寸的序号格。
fn mount_slot(doc: &mut Document, item: NodeId, index: usize) -> NodeId {
	let slot = element(doc, item, Tag::Span, Some("slot"));
	let chip = element(doc, slot, Tag::Span, Some("chip"));
	doc.set_attr(chip, "aria-hidden", "true");
	doc.set_text(chip, &(index + 1).to_string());
	slot
}

fn mount_field(
	doc: &mut Document,
	root: NodeId,
	parent: NodeId,
	current: &Current,
	placeholder: &str,
	label: &str,
) -> NodeId {
	let props = BaseInput::default()
		.multiline(true)
		.default_value(current.answer.other_text.as_deref().unwrap_or(""))
		.placeholder(placeholder.to_owned())
		.label(label.to_owned());
	let field = doc.mount_component::<BaseInput>(parent, props);
	doc.set_attr(field, "data-part", "field");
	doc.set_attr(field, "rows", "1");
	doc.on(field, EventKind::Input, move |doc, _| {
		let value = doc.input_value(field).to_owned();
		type_text(doc, root, value);
	});
	field
}

/// 同一题内把选中、值与停靠点写到元素上。
fn update(doc: &mut Document, shown: &Shown, current: &Current) {
	let question = current.question();
	let answer = &current.answer;
	let filled = !answer.text().is_empty();
	if let Some(rows) = &shown.rows {
		let selected: Vec<bool> = (0..question.options.len())
			.map(|index| answer.selected_ids.contains(&question.option_id(index)))
			.collect();
		// 整组只占一个 Tab 停靠点:第一个已选行,否则第一行。
		let stop = selected.iter().position(|&on| on).unwrap_or(0);
		for (index, (&item, &on)) in rows.items.iter().zip(&selected).enumerate() {
			flag(doc, item, "data-selected", on);
			doc.set_attr(item, "aria-checked", if on { "true" } else { "false" });
			doc.set_attr(item, "tabindex", if index == stop { "0" } else { "-1" });
		}
		if let Some(&other) = rows.items.get(question.options.len()) {
			flag(doc, other, "data-selected", filled);
		}
		rows.merge.update(doc, &rows.items);
	}
	if let Some(free) = shown.free {
		flag(doc, free, "data-filled", filled);
	}
	if let Some(field) = shown.field {
		let value = answer.other_text.as_deref().unwrap_or("");
		if doc.input_value(field) != value {
			doc.set_input_value(field, value);
		}
	}
}

fn render_error(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let (middle, error) = (state.middle, state.error.clone());
	let field = state.shown.as_ref().and_then(|shown| shown.field);
	let node = doc.children(middle).first().copied();
	match error {
		Some(message) => {
			let node = node.unwrap_or_else(|| {
				let node = element(doc, middle, Tag::P, Some("error"));
				let id = unique_id(doc);
				doc.set_attr(node, "id", id);
				doc.set_attr(node, "role", "alert");
				node
			});
			doc.set_text(node, &message);
			let id = doc.attr(node, "id").and_then(|v| v.text().map(|v| v.into_owned()));
			if let (Some(field), Some(id)) = (field, id) {
				doc.set_attr(field, "aria-invalid", "true");
				doc.set_attr(field, "aria-describedby", id);
			}
		},
		None => {
			if let Some(node) = node {
				doc.remove(node);
			}
			if let Some(field) = field {
				doc.remove_attr(field, "aria-invalid");
				doc.remove_attr(field, "aria-describedby");
			}
		},
	}
}

/// Layout 里的键:Back、中间的错误位、Skip、提交。
const BACK: usize = 0;
const SKIP: usize = 1;
const SUBMIT: usize = 2;

fn render_footer(doc: &mut Document, root: NodeId, current: &Current) {
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let question = current.question();
	let wanted = [current.index > 0, skippable(current), question.mode() != Mode::Single];
	let (footer, middle, mut actions) = (state.footer, state.middle, state.actions);
	let layout = state.layout.clone();
	let skip_label = state.skip_label.clone();

	let mut items = Vec::with_capacity(4);
	for (kind, key) in [(BACK, 1), (SKIP, 3), (SUBMIT, 4)] {
		if kind == SKIP {
			items.push(LayoutItem::new(2, middle));
		}
		if !wanted[kind] {
			continue;
		}
		// 退场中的按钮还在文档里,接着用它;播完已经删掉的重新建。
		let node = match actions[kind].filter(|&node| doc.contains(node)) {
			Some(node) => node,
			None => {
				let node = mount_action(doc, root, footer, kind, &skip_label);
				// 首次显示不播进场。
				flag(doc, node, "data-enter", layout.is_some());
				actions[kind] = Some(node);
				node
			},
		};
		items.push(LayoutItem::new(key, node));
	}
	if wanted[SUBMIT]
		&& let Some(node) = actions[SUBMIT]
		&& let Some(&control) = doc.children(node).first()
	{
		let last = current.index + 1 == current.questions.len();
		let label = question.next_label.as_deref().unwrap_or(if last { "Finish" } else { "Continue" });
		button::set_text(doc, control, label);
		button::set_disabled(doc, control, !current.can_submit());
	}
	let layout = match layout {
		Some(layout) => {
			layout.set(doc, &items);
			layout
		},
		None => {
			// 建按钮时追加在末尾,首次显示按顺序摆好。
			for item in &items {
				doc.append(footer, item.node);
			}
			Layout::attach(doc, footer, &items)
		},
	};
	if let Some(state) = doc.state_mut::<State>(root) {
		state.actions = actions;
		state.layout = Some(layout);
	}
}

fn mount_action(
	doc: &mut Document,
	root: NodeId,
	footer: NodeId,
	kind: usize,
	skip_label: &str,
) -> NodeId {
	let node = element(doc, footer, Tag::Span, Some("action"));
	let button = match kind {
		BACK => Button::new("Back")
			.variant(ButtonVariant::Ghost)
			.leading_icon(Glyph::ArrowLeft)
			.on_click(move |doc| back(doc, root)),
		SKIP => Button::new(skip_label)
			.variant(ButtonVariant::Ghost)
			.trailing_icon(Glyph::ArrowRight)
			.on_click(move |doc| skip(doc, root)),
		_ => {
			let key = if kbd::is_mac(doc, footer) { "⌘↵" } else { "⌃↵" };
			Button::new("Continue")
				.shortcut(Keys::Caps(vec![key.to_owned()]))
				.on_click(move |doc| submit(doc, root))
		},
	};
	button.size(ButtonSize::Compact).mount(doc, node);
	node
}

fn composing(doc: &Document, node: NodeId) -> bool {
	doc.node(node).input().preedit().is_some()
}

/// ⌘/Ctrl+Enter 在卡内任意处提交;捕获阶段拦下,聚焦的按钮和行不再响应。
fn submit_chord(doc: &mut Document, root: NodeId, ev: &mut Event) {
	if ev.key != Some(Key::Enter) || !ev.mods.primary || composing(doc, ev.target) {
		return;
	}
	if current(doc, root).is_none_or(|current| current.question().mode() == Mode::Single) {
		return;
	}
	ev.prevent();
	ev.stop();
	submit(doc, root);
}

fn key_down(doc: &mut Document, root: NodeId, ev: &mut Event) {
	if ev.is_prevented() || ev.mods.alt || composing(doc, ev.target) {
		return;
	}
	let (Some(key), Some(current)) = (ev.key, current(doc, root)) else {
		return;
	};
	let Some(shown) = doc.state::<State>(root).and_then(|state| state.shown.clone()) else {
		return;
	};
	let question = current.question();
	let area = shown.field.filter(|&field| field == ev.target);
	let Some(rows) = shown.rows else {
		// 自由输入:单行时 Enter 直接提交。
		if area.is_some() && key == Key::Enter && !ev.mods.shift && question.single_line {
			ev.prevent();
			submit(doc, root);
		}
		return;
	};
	let Some(at) = doc
		.inclusive_ancestors(ev.target)
		.find_map(|n| rows.items.iter().position(|&item| item == n))
	else {
		return;
	};
	// 文本框里 ↑/↓ 只在光标到头时离开。
	let caret_at = |doc: &Document, field: NodeId, offset: usize| {
		let input = doc.node(field).input();
		input.caret() == offset && input.anchor() == offset
	};
	let len = rows.items.len();
	let next = match key {
		Key::Down => {
			if let Some(field) = area
				&& !caret_at(doc, field, doc.input_value(field).len())
			{
				return;
			}
			Some((at + 1) % len)
		},
		Key::Up => {
			if let Some(field) = area
				&& !caret_at(doc, field, 0)
			{
				return;
			}
			Some((at + len - 1) % len)
		},
		_ if area.is_some() => {
			// 单选的自定义行:Enter 提交,Shift+Enter 换行;多选的 Enter 就是换行。
			if key == Key::Enter && !ev.mods.shift && question.mode() == Mode::Single {
				ev.prevent();
				submit(doc, root);
			}
			return;
		},
		Key::Home => Some(0),
		Key::End => Some(len - 1),
		Key::Left | Key::Right => {
			ev.prevent();
			ev.stop();
			if (key == Key::Right) != choice::is_rtl(doc, root) {
				skip(doc, root);
			} else {
				back(doc, root);
			}
			return;
		},
		Key::Space | Key::Enter => {
			if ev.mods.primary || ev.mods.secondary {
				return;
			}
			ev.prevent();
			ev.stop();
			if !ev.repeat {
				select(doc, root, at);
			}
			return;
		},
		_ => return,
	};
	ev.prevent();
	ev.stop();
	if let Some(next) = next {
		match shown.field.filter(|_| next == question.options.len()) {
			Some(field) => doc.focus(field),
			None => doc.focus(rows.items[next]),
		}
	}
}

/// 挂载顺序;数字键只由其中一个实例响应。
#[derive(Default)]
struct Instances {
	listening: bool,
	roots:     Vec<NodeId>,
}

fn register(doc: &mut Document, root: NodeId) {
	let mut roots = std::mem::take(&mut doc.ext::<Instances>().roots);
	roots.retain(|&n| doc.contains(n));
	roots.push(root);
	let instances = doc.ext::<Instances>();
	instances.roots = roots;
	if !std::mem::replace(&mut instances.listening, true) {
		let top = doc.root();
		doc.on(top, EventKind::KeyDown, digit);
	}
}

/// 含焦点的实例;焦点在包住若干实例的容器上时取其中最后挂载的,否则取最后挂载的。
fn responder(doc: &mut Document) -> Option<NodeId> {
	let roots = std::mem::take(&mut doc.ext::<Instances>().roots);
	let focused = doc.focused();
	let newest = || roots.iter().rev().copied().filter(|&n| doc.is_attached(n));
	let found = focused
		.and_then(|focused| {
			newest()
				.find(|&root| doc.inclusive_ancestors(focused).any(|n| n == root))
				.or_else(|| newest().find(|&root| doc.inclusive_ancestors(root).any(|n| n == focused)))
		})
		.or_else(|| newest().next());
	doc.ext::<Instances>().roots = roots;
	found
}

fn digit(doc: &mut Document, ev: &mut Event) {
	let mods = ev.mods;
	if ev.is_prevented() || mods.primary || mods.secondary || mods.alt || mods.shift {
		return;
	}
	let Some(Key::Char(c @ '1'..='9')) = ev.key else {
		return;
	};
	// 在文本框里数字就是打字。
	let typing = matches!(doc.node(ev.target).tag(), Some(Tag::Input | Tag::Textarea))
		|| doc
			.inclusive_ancestors(ev.target)
			.find_map(|n| doc.attr(n, "contenteditable")?.text().map(|v| v != "false"))
			.unwrap_or(false);
	if typing {
		return;
	}
	let Some(root) = responder(doc) else {
		return;
	};
	let Some(current) = current(doc, root) else {
		return;
	};
	let question = current.question();
	if question.mode() == Mode::Text {
		return;
	}
	let at = c as usize - '1' as usize;
	if at < question.options.len() {
		ev.prevent();
		select(doc, root, at);
	} else if at == question.options.len()
		&& let Some(field) = doc.state::<State>(root).and_then(|s| s.shown.as_ref()?.field)
	{
		ev.prevent();
		doc.focus(field);
	}
}
