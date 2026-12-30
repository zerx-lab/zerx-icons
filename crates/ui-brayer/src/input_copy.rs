//! InputCopy,行为见 `components/input-copy/craft.md`。
//!
//! 点击整行把值写进系统剪贴板(`Document::copy`,框架不回报成败,所以没有失败状态),对号显示
//! 2000ms。语义、键盘与焦点来自 `brayer::base` 的 `Button`,icon 变体套 [`Tooltip`]。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	base::Button as BaseButton,
	icons::{IconData, IconHandle, IconSet, IconStyle, Size as IconSize},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag, TimerId},
};

use crate::{
	Tooltip,
	glyphs::Glyph,
	input::unique_id,
	primitives::{SwapKind, swap},
	theme::{self, Size},
	tooltip,
};

const SHEET: Sheet = sheet!("input_copy.css");

/// 结果显示多久(ms)。
const RESET_AFTER_MS: f64 = 2000.0;
const HINT_IDLE: &str = "Copy to clipboard";
const COPIED: &str = "Copied";

/// 对号,画布比例同参照。
#[derive(Clone, Copy)]
struct Mark;

impl IconSet for Mark {
	fn data(self) -> &'static IconData {
		const DATA: &IconData = &IconData {
			name:   "input-copy-check",
			source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="2 4 20 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12L10 16L18 8"/></svg>"#,
			size:   IconSize::new(14.0, 14.0),
			style:  IconStyle::Stroke,
		};
		DATA
	}
}

/// 复制结果怎样显示。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputCopyVariant {
	/// 只换图标,配 tooltip。
	#[default]
	Icon,
	/// 图标加文字。
	Button,
}

impl InputCopyVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Icon => "icon",
			Self::Button => "button",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"icon" => Some(Self::Icon),
			"button" => Some(Self::Button),
			_ => None,
		}
	}
}

/// 操作区在值的哪一侧。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputCopyAlign {
	#[default]
	Right,
	Left,
}

impl InputCopyAlign {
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

type OnCopy = Rc<dyn Fn(&mut Document)>;

/// 可复制的值。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct InputCopy {
	value:    String,
	label:    Option<String>,
	variant:  InputCopyVariant,
	align:    InputCopyAlign,
	size:     Option<Size>,
	disabled: bool,
	on_copy:  Option<OnCopy>,
}

impl InputCopy {
	pub fn new(value: impl Into<String>) -> Self {
		Self { value: value.into(), ..Self::default() }
	}

	/// 值上方的标签。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn variant(mut self, variant: InputCopyVariant) -> Self {
		self.variant = variant;
		self
	}

	pub fn align(mut self, align: InputCopyAlign) -> Self {
		self.align = align;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 每次复制后调用。
	pub fn on_copy(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_copy = Some(Rc::new(handler));
		self
	}

	/// 返回根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = part(doc, parent, Tag::Div, "input-copy");
		doc.add_class(root, "zx-input-copy");
		doc.set_attr(root, "data-variant", self.variant.as_str());
		doc.set_attr(root, "data-align", self.align.as_str());
		theme::scope_size(doc, root, self.size);
		if self.disabled {
			doc.set_attr(root, "data-disabled", true);
		}
		let label = self.label.filter(|label| !label.is_empty()).map(|text| {
			let label = part(doc, root, Tag::Span, "input-copy-label");
			let id = unique_id(doc);
			doc.set_attr(label, "id", id.clone());
			doc.set_text(label, &text);
			id
		});

		let button = doc.mount_component::<BaseButton>(root, BaseButton::default().disabled(self.disabled));
		doc.set_attr(button, "data-part", "input-copy-button");
		let idle_name = if let Some(label) = &label {
			let id = unique_id(doc);
			doc.set_attr(button, "id", id.clone());
			doc.set_attr(button, "aria-labelledby", format!("{id} {label}"));
			"Copy"
		} else {
			HINT_IDLE
		};
		doc.set_attr(button, "aria-label", idle_name);

		let text = |doc: &mut Document| {
			let value = part(doc, button, Tag::Span, "input-copy-value");
			let mark = part(doc, value, Tag::Mark, "input-copy-mark");
			doc.set_text(mark, &self.value);
		};
		if self.align == InputCopyAlign::Right {
			text(doc);
		}
		let action = part(doc, button, Tag::Span, "input-copy-action");
		doc.set_attr(action, "aria-hidden", "true");
		let swapper = part(doc, action, Tag::Span, "input-copy-swap");
		let items = ["idle", "copied"].map(|status| {
			let item = part(doc, swapper, Tag::Span, "swap-item");
			doc.set_attr(item, "data-item", status);
			let icon = if status == "idle" {
				Glyph::Copy.mount(doc, item)
			} else {
				IconHandle::mount(Mark, doc, item).root
			};
			if self.variant == InputCopyVariant::Button {
				let text = part(doc, item, Tag::Span, "input-copy-text");
				let sizer = part(doc, text, Tag::Span, "input-copy-sizer");
				doc.set_text(sizer, COPIED);
				let visible = part(doc, text, Tag::Span, "input-copy-visible");
				doc.set_text(visible, if status == "idle" { "Copy" } else { COPIED });
			}
			(item, icon)
		});
		swap::attach(doc, swapper, SwapKind::Icon, items[0].0);
		if self.align == InputCopyAlign::Left {
			text(doc);
		}

		let hint = (self.variant == InputCopyVariant::Icon).then(|| {
			let hint = Hint::default();
			let build = hint.clone();
			Tooltip::rich(move |doc, node| {
				// 一行纯文字,不用富内容的上下内边距。
				doc.remove_class(node, "zx-tooltip-rich");
				let text = doc.create(Tag::Span);
				doc.add_class(text, "zx-tooltip-text");
				doc.set_text(text, build.text.borrow().as_ref());
				doc.append(node, text);
				build.node.set(Some(text));
			})
			.delay_duration(500.0)
			.side_offset(2.0)
			.attach(doc, button);
			hint
		});

		doc.set_state(root, State {
			value: self.value,
			button,
			idle_name,
			items: [items[0].0, items[1].0],
			mark: items[1].1,
			hint,
			copied: false,
			timer: None,
			inside: false,
			shown_on_press: false,
			on_copy: self.on_copy,
		});
		listen(doc, root, button);
		root
	}
}

/// tooltip 的文字与气泡里显示它的节点。
#[derive(Clone)]
struct Hint {
	text: Rc<RefCell<&'static str>>,
	node: Rc<Cell<Option<NodeId>>>,
}

impl Default for Hint {
	fn default() -> Self {
		Self { text: Rc::new(RefCell::new(HINT_IDLE)), node: Rc::default() }
	}
}

impl Hint {
	/// 只在气泡将要可见时换字,退场途中不换。
	fn set(&self, doc: &mut Document, copied: bool) {
		let text = if copied { COPIED } else { HINT_IDLE };
		*self.text.borrow_mut() = text;
		if let Some(node) = self.node.get().filter(|&node| doc.contains(node)) {
			doc.set_text(node, text);
		}
	}
}

struct State {
	value:          String,
	button:         NodeId,
	idle_name:      &'static str,
	/// copy、对号。
	items:          [NodeId; 2],
	mark:           NodeId,
	hint:           Option<Hint>,
	copied:         bool,
	timer:          Option<TimerId>,
	inside:         bool,
	shown_on_press: bool,
	on_copy:        Option<OnCopy>,
}

/// 现在是否显示着复制成功。
pub fn is_copied(doc: &Document, root: NodeId) -> bool {
	doc.state::<State>(root).is_some_and(|state| state.copied)
}

fn listen(doc: &mut Document, root: NodeId, button: NodeId) {
	// 捕获阶段:要赶在 tooltip 因按下而关闭之前读。
	doc.on_capture(root, EventKind::PointerDown, move |doc, _| {
		let shown = tooltip::is_open(doc, button);
		if let Some(state) = doc.state_mut::<State>(root) {
			state.shown_on_press = shown;
		}
	});
	doc.on(root, EventKind::PointerEnter, move |doc, ev| {
		if ev.target == root {
			pointer(doc, root, true);
		}
	});
	doc.on(root, EventKind::PointerLeave, move |doc, ev| {
		if ev.target == root {
			pointer(doc, root, false);
		}
	});
	doc.on(button, EventKind::FocusIn, move |doc, _| refresh_hint(doc, root));
	doc.on(button, EventKind::FocusOut, move |doc, _| force(doc, root, None));
	doc.on(button, EventKind::Click, move |doc, ev| {
		if doc.attr(button, "disabled").is_some() {
			return;
		}
		let Some(state) = doc.state_mut::<State>(root) else { return };
		// 键盘激活视为气泡不可见:点击从不凭空弹出提示。
		let shown = ev.clicks > 0 && std::mem::take(&mut state.shown_on_press);
		copy(doc, root, shown);
	});
}

fn pointer(doc: &mut Document, root: NodeId, inside: bool) {
	if let Some(state) = doc.state_mut::<State>(root) {
		state.inside = inside;
	}
	if inside {
		refresh_hint(doc, root);
	}
	force(doc, root, None);
}

/// 强制打开或关闭气泡;`None` 回到按悬停与焦点。
fn force(doc: &mut Document, root: NodeId, open: Option<bool>) {
	let Some(state) = doc.state::<State>(root) else { return };
	let button = state.button;
	if state.hint.is_some() {
		tooltip::set_open(doc, button, open);
	}
}

fn refresh_hint(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	if let Some(hint) = state.hint.clone() {
		let copied = state.copied;
		hint.set(doc, copied);
	}
}

fn copy(doc: &mut Document, root: NodeId, show_hint: bool) {
	let Some(state) = doc.state_mut::<State>(root) else { return };
	let again = std::mem::replace(&mut state.copied, true);
	let (value, button, item, mark) =
		(state.value.clone(), state.button, state.items[1], state.mark);
	let (timer, on_copy) = (state.timer.take(), state.on_copy.clone());
	doc.copy(value);
	// 换一个新节点,描绘从头播放;已经显示对号时连进场一起重播。
	let fresh = IconHandle::mount(Mark, doc, item).root;
	doc.insert_before(item, fresh, Some(mark));
	doc.remove(mark);
	doc.set_attr(fresh, "data-draw", true);
	if again {
		doc.set_attr(fresh, "data-replay", true);
	}
	swap::show(doc, doc.parent(item).unwrap_or(item), item);
	doc.set_attr(button, "aria-label", COPIED);
	if show_hint {
		refresh_hint(doc, root);
	}
	force(doc, root, Some(show_hint));
	if let Some(timer) = timer {
		doc.cancel_timer_for(root, timer);
	}
	let timer = doc.after_for(root, RESET_AFTER_MS, move |doc| reset(doc, root));
	if let Some(state) = doc.state_mut::<State>(root) {
		state.mark = fresh;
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
	let (button, item, name, inside) = (state.button, state.items[0], state.idle_name, state.inside);
	if let Some(swapper) = doc.parent(item) {
		swap::show(doc, swapper, item);
	}
	doc.set_attr(button, "aria-label", name);
	// 指针还停在上面(或焦点还在)时保持关闭,离开再回来才恢复。
	let held = inside || doc.focused() == Some(button);
	force(doc, root, held.then_some(false));
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}
