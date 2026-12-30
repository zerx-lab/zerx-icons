//! CodeBlock,行为见 `components/code-block/craft.md`。
//!
//! 代码或命令输出:头部(语言或标题、复制按钮)加可滚动的代码区,按 [`crate::code_tokenizer`]
//! 上色。复制用 `Document::copy`;框架不回报成败,所以没有网页版的 `Copy failed` 状态。
//!
//! ```ignore
//! CodeBlock::new("const a = 1;").language("ts").line_numbers(true).mount(doc, parent);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	icons::{IconData, IconHandle, IconSet, IconStyle, Size as IconSize},
	sheet,
	ui::{
		Document, EventKind, Key, NodeId, PointerType, ScrollBehavior, Sheet, Tag, TimerId,
		css::Property,
	},
};

use crate::{
	Button, ButtonSize, ButtonVariant, Tooltip,
	code_tokenizer::{CodeToken, CodeTokenType, token_lines, tokenize},
	glyphs::Glyph,
	primitives::{SwapKind, resize, swap},
	theme::{self, Size},
	tooltip,
};

const SHEET: Sheet = sheet!("code_block.css");

/// 复制结果显示多久(ms)。
const RESULT_MS: f64 = 2000.0;
/// 边缘渐隐长度。
const FADE: f32 = 48.0;
/// 方向键一次滚动的距离。
const STEP: f32 = 40.0;

/// 对勾,画布比例同参照。
#[derive(Clone, Copy)]
struct Check;

impl IconSet for Check {
	fn data(self) -> &'static IconData {
		const DATA: &IconData = &IconData {
			name:   "code-block-check",
			source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="2 4 20 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12L10 16L18 8"/></svg>"#,
			size:   IconSize::new(14.0, 11.2),
			style:  IconStyle::Stroke,
		};
		DATA
	}
}

type Callback = Rc<dyn Fn(&mut Document)>;
type Content = Rc<dyn Fn(&mut Document, NodeId)>;

/// 代码块。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CodeBlock {
	code:         String,
	language:     Option<String>,
	title:        Option<String>,
	plain:        bool,
	line_numbers: bool,
	wrap:         bool,
	hide_header:  bool,
	max_height:   Option<f32>,
	size:         Option<Size>,
	content:      Option<Content>,
	on_copy:      Option<Callback>,
}

impl CodeBlock {
	pub fn new(code: impl Into<String>) -> Self {
		Self { code: code.into(), ..Self::default() }
	}

	/// 决定头部文字和高亮语法。
	pub fn language(mut self, language: impl Into<String>) -> Self {
		self.language = Some(language.into());
		self
	}

	/// 头部文字,优先于语言名;空串等于没给。
	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = Some(title.into());
		self
	}

	/// 是否用内置分词器上色,默认开。
	pub fn highlight(mut self, highlight: bool) -> Self {
		self.plain = !highlight;
		self
	}

	pub fn line_numbers(mut self, line_numbers: bool) -> Self {
		self.line_numbers = line_numbers;
		self
	}

	/// 长行换行;默认横向滚动。
	pub fn wrap(mut self, wrap: bool) -> Self {
		self.wrap = wrap;
		self
	}

	/// 去掉头部,复制按钮浮在右上角。
	pub fn hide_header(mut self, hide: bool) -> Self {
		self.hide_header = hide;
		self
	}

	/// 代码区高度上限(px),超出后纵向滚动。
	pub fn max_height(mut self, height: f32) -> Self {
		self.max_height = Some(height);
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 用自己搭的内容代替内置渲染;复制的仍是 `code`,行号忽略。
	pub fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	/// 复制后调用。
	pub fn on_copy(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_copy = Some(Rc::new(handler));
		self
	}

	/// 返回根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-code-block");
		theme::scope_size(doc, root, self.size);
		doc.set_attr(root, "data-wrap", self.wrap);
		doc.set_attr(root, "data-headerless", self.hide_header);
		let numbered = self.line_numbers && self.content.is_none();
		doc.set_attr(root, "data-numbered", numbered);
		doc.append(parent, root);

		let bar = if self.hide_header {
			root
		} else {
			let header = part(doc, root, Tag::Div, "header");
			let title = part(doc, header, Tag::Span, "title");
			doc.set_attr(title, "dir", "auto");
			let text = self.title.as_deref().filter(|t| !t.is_empty());
			doc.set_text(title, text.or(self.language.as_deref()).unwrap_or(""));
			header
		};
		let copy = copy_button(doc, bar);

		let body = part(doc, root, Tag::Div, "body");
		doc.set_attr(body, "dir", "ltr");
		doc.set_attr(body, "tabindex", "0");
		if let Some(height) = self.max_height {
			doc.set_style(body, &format!("max-height: {height}px"));
		}
		let vertical = self.max_height.is_some();
		let (scrolled, code) = match &self.content {
			Some(build) => {
				build(doc, body);
				(body, None)
			},
			None => {
				let pre = part(doc, body, Tag::Pre, "pre");
				let code = part(doc, pre, Tag::Code, "code");
				(pre, Some(code))
			},
		};

		let status = part(doc, root, Tag::Span, "sr");
		doc.set_attr(status, "role", "status");
		doc.set_attr(status, "aria-live", "polite");

		doc.set_state(root, State {
			source: self.code,
			language: self.language,
			plain: self.plain,
			numbered,
			code,
			copy,
			status,
			timer: None,
			hovered: false,
			focused: false,
			copied: false,
			on_copy: self.on_copy,
		});
		render(doc, root);
		listen(doc, root);
		scrolling(doc, body, scrolled, vertical);
		root
	}
}

/// 换代码(比如流式追加),按原来的语言重新分词;内容相同时什么都不做。
pub fn set_code(doc: &mut Document, root: NodeId, code: &str) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	if state.source == code {
		return;
	}
	code.clone_into(&mut state.source);
	render(doc, root);
}

struct State {
	source:   String,
	language: Option<String>,
	plain:    bool,
	numbered: bool,
	/// 内置渲染的 `<code>`;用 [`CodeBlock::content`] 时没有。
	code:     Option<NodeId>,
	copy:     Copy,
	status:   NodeId,
	timer:    Option<TimerId>,
	hovered:  bool,
	/// 键盘焦点在复制按钮上。
	focused:  bool,
	/// 对号正在显示。
	copied:   bool,
	on_copy:  Option<Callback>,
}

/// 复制按钮与它会变的部分。
#[derive(Clone)]
struct Copy {
	button: NodeId,
	/// 复制图标、对号两格。
	items:  [NodeId; 2],
	mark:   NodeId,
	/// tooltip 的文字,气泡每次打开时读。
	tip:    Rc<RefCell<&'static str>>,
	bubble: Rc<Cell<Option<NodeId>>>,
}

impl Copy {
	fn set_tip(&self, doc: &mut Document, text: &'static str) {
		*self.tip.borrow_mut() = text;
		if let Some(node) = self.bubble.get().filter(|&node| doc.contains(node)) {
			doc.set_text(node, text);
		}
	}
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

fn copy_button(doc: &mut Document, parent: NodeId) -> Copy {
	let button = Button::new("")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::IconCompact)
		.label("Copy code")
		.mount(doc, parent);
	doc.set_attr(button, "data-part", "copy");
	let content = doc
		.query_all_in(button, "[data-part='content']")
		.ok()
		.and_then(|found| found.first().copied())
		.unwrap_or(button);
	let swapper = part(doc, content, Tag::Span, "copy-swap");
	doc.set_attr(swapper, "aria-hidden", "true");
	let items = [part(doc, swapper, Tag::Span, "swap-item"), part(doc, swapper, Tag::Span, "swap-item")];
	Glyph::Copy.mount(doc, items[0]);
	doc.set_attr(items[1], "data-result", "copied");
	let mark = IconHandle::mount(Check, doc, items[1]).root;
	swap::attach(doc, swapper, SwapKind::Icon, items[0]);

	let tip = Rc::new(RefCell::new("Copy"));
	let bubble = Rc::new(Cell::new(None));
	let (text, node) = (tip.clone(), bubble.clone());
	Tooltip::rich(move |doc, host| {
		// 一行纯文字,不用富内容的上下内边距。
		doc.remove_class(host, "zx-tooltip-rich");
		let label = doc.create(Tag::Span);
		doc.add_class(label, "zx-tooltip-text");
		doc.set_text(label, text.borrow().as_ref());
		doc.append(host, label);
		node.set(Some(label));
	})
	.attach(doc, button);
	Copy { button, items, mark, tip, bubble }
}

fn render(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let Some(code) = state.code else { return };
	let numbered = state.numbered;
	let source = if numbered {
		state.source.strip_suffix('\n').unwrap_or(&state.source)
	} else {
		&state.source
	}
	.to_owned();
	let language = state.language.as_deref().filter(|_| !state.plain);
	let tokens = tokenize(&source, language);
	for child in doc.children(code).to_vec() {
		doc.remove(child);
	}
	if !numbered {
		spans(doc, code, &source, &tokens);
		return;
	}
	let lines = token_lines(&source, &tokens);
	let width = format!("width: {}ch", lines.len().to_string().len());
	for (index, (_, tokens)) in lines.iter().enumerate() {
		let line = part(doc, code, Tag::Span, "line");
		let number = part(doc, line, Tag::Span, "number");
		doc.set_attr(number, "aria-hidden", "true");
		doc.set_style(number, &width);
		doc.set_text(number, &(index + 1).to_string());
		let text = part(doc, line, Tag::Span, "text");
		spans(doc, text, &source, tokens);
	}
}

/// `plain` 直接是文字,其余套一层带 `data-token` 的 `span`。
fn spans(doc: &mut Document, parent: NodeId, source: &str, tokens: &[CodeToken]) {
	for token in tokens {
		let text = doc.create_text(&source[token.range.clone()]);
		if token.kind == CodeTokenType::Plain {
			doc.append(parent, text);
		} else {
			let span = doc.create(Tag::Span);
			doc.set_attr(span, "data-token", token.kind.as_str());
			doc.append(span, text);
			doc.append(parent, span);
		}
	}
}

fn listen(doc: &mut Document, root: NodeId) {
	let Some(button) = doc.state::<State>(root).map(|state| state.copy.button) else { return };
	doc.on(button, EventKind::Click, move |doc, _| copy(doc, root));
	doc.on(button, EventKind::PointerEnter, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch {
			engage(doc, root, |state| state.hovered = true);
		}
	});
	doc.on(button, EventKind::PointerLeave, move |doc, _| {
		engage(doc, root, |state| state.hovered = false);
	});
	doc.on(button, EventKind::FocusIn, move |doc, _| {
		let visible = doc.matches(button, ":focus-visible");
		engage(doc, root, |state| state.focused = visible);
	});
	doc.on(button, EventKind::FocusOut, move |doc, _| {
		engage(doc, root, |state| state.focused = false);
	});
}

/// 指针或键盘焦点进出按钮。
fn engage(doc: &mut Document, root: NodeId, change: impl FnOnce(&mut State)) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	let was = state.hovered || state.focused;
	change(state);
	let engaged = state.hovered || state.focused;
	if engaged == was {
		return;
	}
	let (copy, copied) = (state.copy.clone(), state.copied);
	// 失败的提示淡出时保持原字,下一次悬停或聚焦才复位。
	if engaged && !copied {
		copy.set_tip(doc, "Copy");
	}
	tooltip::set_open(doc, copy.button, (engaged && copied).then_some(true));
}

fn copy(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	let again = std::mem::replace(&mut state.copied, true);
	let (source, copy, status) = (state.source.clone(), state.copy.clone(), state.status);
	let (timer, on_copy) = (state.timer.take(), state.on_copy.clone());
	let engaged = state.hovered || state.focused;
	doc.copy(source);
	// 换一个新节点,描画从头播放。
	let fresh = IconHandle::mount(Check, doc, copy.items[1]).root;
	doc.insert_before(copy.items[1], fresh, Some(copy.mark));
	doc.remove(copy.mark);
	doc.set_attr(fresh, "data-draw", true);
	if again {
		doc.set_attr(fresh, "data-replay", true);
	}
	if let Some(swapper) = doc.parent(copy.items[1]) {
		swap::show(doc, swapper, copy.items[1]);
	}
	doc.set_text(status, "Copied");
	copy.set_tip(doc, "Copied");
	tooltip::set_open(doc, copy.button, engaged.then_some(true));
	if let Some(timer) = timer {
		doc.cancel_timer_for(root, timer);
	}
	let timer = doc.after_for(root, RESULT_MS, move |doc| reset(doc, root));
	if let Some(state) = doc.state_mut::<State>(root) {
		state.copy.mark = fresh;
		state.timer = Some(timer);
	}
	if let Some(on_copy) = on_copy {
		on_copy(doc);
	}
}

fn reset(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	state.copied = false;
	state.timer = None;
	let (copy, status) = (state.copy.clone(), state.status);
	let engaged = state.hovered || state.focused;
	if let Some(swapper) = doc.parent(copy.items[0]) {
		swap::show(doc, swapper, copy.items[0]);
	}
	doc.set_text(status, "");
	// 指针还停在上面时保持关闭,离开再回来才恢复。
	tooltip::set_open(doc, copy.button, engaged.then_some(false));
}

/// 代码区的边缘渐隐与键盘滚动。`content` 是尺寸随代码变化的节点。
fn scrolling(doc: &mut Document, body: NodeId, content: NodeId, vertical: bool) {
	doc.on(body, EventKind::Scroll, move |doc, _| fade_edges(doc, body, vertical));
	resize::watch(doc, body, move |doc| fade_edges(doc, body, vertical));
	if content != body {
		resize::watch(doc, content, move |doc| fade_edges(doc, body, vertical));
	}
	doc.on(body, EventKind::KeyDown, move |doc, ev| {
		let mods = ev.mods;
		if ev.target != body || mods.primary || mods.secondary || mods.alt {
			return;
		}
		let max = doc.max_scroll(body);
		let at = doc.node(body).scroll;
		let page = doc.client_size(body).h * 0.875;
		let (x, y) = match ev.key {
			Some(Key::Left) => (at.x - STEP, at.y),
			Some(Key::Right) => (at.x + STEP, at.y),
			Some(Key::Up) => (at.x, at.y - STEP),
			Some(Key::Down) => (at.x, at.y + STEP),
			Some(Key::PageUp) => (at.x, at.y - page),
			Some(Key::PageDown) => (at.x, at.y + page),
			Some(Key::Home) => (at.x, 0.0),
			Some(Key::End) => (at.x, max.y),
			_ => return,
		};
		let (x, y) = (x.clamp(0.0, max.x), y.clamp(0.0, max.y));
		// 滚不动时把按键留给外层。
		if (x, y) != (at.x, at.y) {
			ev.prevent();
			doc.scroll_to(body, x, y, ScrollBehavior::Instant);
		}
	});
}

/// 只在还有内容的一侧渐隐;离哪一端越近,那一端越接近实色。
fn fade_edges(doc: &mut Document, body: NodeId, vertical: bool) {
	let (max, at) = (doc.max_scroll(body), doc.node(body).scroll);
	let (max, at, to) = if vertical { (max.y, at.y, "bottom") } else { (max.x, at.x, "right") };
	let start = 1.0 - (at / FADE).clamp(0.0, 1.0);
	let end = 1.0 - ((max - at) / FADE).clamp(0.0, 1.0);
	let mut style = doc.style(body);
	if start >= 1.0 && end >= 1.0 {
		style.clear(Property::MaskImage);
	} else {
		let mask = format!(
			"linear-gradient(to {to}, rgb(0 0 0 / {start}), #000 {FADE}px, \
			 #000 calc(100% - {FADE}px), rgb(0 0 0 / {end}))"
		);
		style.text(Property::MaskImage, &mask);
	}
}
