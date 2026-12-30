//! Dialog:压暗页面后弹出的面板。行为与数值见 `components/dialog/craft.md`。
//!
//! [`Dialog`] 只持有状态(`display: contents` 的节点),其余部件挂在它下面,嵌套关系与 Web 版相同。
//! 面板保留在原来的位置,靠框架的顶层(top layer)盖住窗口,随所在子树一起卸载。
//!
//! ```ignore
//! let dialog = Dialog::new().mount(doc, parent);
//! let trigger = Button::new("Open dialog").mount(doc, dialog);
//! DialogTrigger::attach(doc, trigger);
//! let content = DialogContent::new().mount(doc, dialog);
//! let header = DialogHeader::new().mount(doc, content);
//! DialogTitle::new("Create teamspace").mount(doc, header);
//! ```

use std::{rc::Rc, time::Duration};

use brayer::{
	sheet,
	ui::{
		Document, Event, EventKind, Key, NodeId, PointerType, Sheet, Tag, TimerId,
		css::Property,
		top_layer::{InputTrap, LayerTier},
	},
};

use crate::{
	button::{Button, ButtonSize, ButtonVariant},
	glyphs::Glyph,
	primitives::{PresenceKind, Tier, presence},
	theme,
};

const SHEET: Sheet = sheet!("dialog.css");

/// 加在 [`DialogContent::class`] 上:标题和按钮不动,只滚字段。字段装进 [`scroll_area`],
/// 表单容器用类名 `zx-dialog-form`。
pub const DIALOG_SCROLLABLE: &str = "zx-dialog-scrollable";
/// 加在 [`DialogContent::class`] 上:左栏右面板的固定高度布局,部件类名见 `dialog.css` 的设置对话框一节。
pub const DIALOG_SETTINGS: &str = "zx-dialog-settings";
/// 加在标题或说明上:只给读屏。
pub const DIALOG_SR_ONLY: &str = "zx-dialog-sr-only";

/// 滚动渐隐的长度。
const FADE: f32 = 48.0;

/// 退场动画停摆时,兜底卸载比退场时长多留的时间。
const FALLBACK_SLACK: Duration = Duration::from_millis(100);

const PANEL: &str = "zx-dialog-panel";

type OnOpenChange = Rc<dyn Fn(&mut Document, bool)>;

/// 面板的最大宽度。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
	#[default]
	Sm,
	Lg,
	Xl,
}

impl DialogSize {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"sm" => Some(Self::Sm),
			"lg" => Some(Self::Lg),
			"xl" => Some(Self::Xl),
			_ => None,
		}
	}

	const fn as_str(self) -> &'static str {
		match self {
			Self::Sm => "sm",
			Self::Lg => "lg",
			Self::Xl => "xl",
		}
	}
}

/// 面板在视口里的位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogPosition {
	#[default]
	Center,
	/// 顶边固定在视口 12% 高度处,内容高度变化时不动。
	Top,
}

impl DialogPosition {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"center" => Some(Self::Center),
			"top" => Some(Self::Top),
			_ => None,
		}
	}

	const fn as_str(self) -> &'static str {
		match self {
			Self::Center => "center",
			Self::Top => "top",
		}
	}
}

/// 挂在 [`Dialog`] 节点上。
struct State {
	id:             u64,
	open:           bool,
	controlled:     bool,
	modal:          bool,
	on_open_change: Option<OnOpenChange>,
	parts:          Option<Parts>,
	triggers:       Vec<NodeId>,
	/// 刚点过的触发器,以及是不是触屏点的;打开时取走。
	pending:        Option<(NodeId, bool)>,
	/// 关闭后焦点回到哪里。
	opener:         Option<NodeId>,
	fallback:       Option<TimerId>,
}

#[derive(Clone, Copy)]
struct Parts {
	root:      NodeId,
	scrim:     NodeId,
	panel:     NodeId,
	contained: bool,
}

/// 整个文档的对话框记录。
#[derive(Default)]
struct Registry {
	/// 打开着的对话框,后打开的在后。
	open:   Vec<NodeId>,
	ids:    u64,
	hooked: bool,
}

/// 对话框的根:只持有状态。
#[derive(Clone)]
pub struct Dialog {
	open:           Option<bool>,
	default_open:   bool,
	modal:          bool,
	on_open_change: Option<OnOpenChange>,
}

impl Default for Dialog {
	fn default() -> Self {
		Self { open: None, default_open: false, modal: true, on_open_change: None }
	}
}

impl Dialog {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的打开状态:用户操作只调用 `on_open_change`,之后用 [`set_open`] 更新。
	#[must_use]
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	/// 非受控时的初始状态。
	#[must_use]
	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = open;
		self
	}

	/// 打开时是否困住焦点、锁定页面并对读屏隐藏其余内容。默认 `true`。
	#[must_use]
	pub fn modal(mut self, modal: bool) -> Self {
		self.modal = modal;
		self
	}

	#[must_use]
	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 返回对话框节点,触发器与 [`DialogContent`] 都挂在它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		hook(doc);
		let registry = doc.ext::<Registry>();
		registry.ids += 1;
		let id = registry.ids;
		let dialog = doc.create(Tag::Div);
		doc.add_class(dialog, "zx-dialog");
		doc.append(parent, dialog);
		doc.set_state(dialog, State {
			id,
			open: self.open.unwrap_or(self.default_open),
			controlled: self.open.is_some(),
			modal: self.modal,
			on_open_change: self.on_open_change,
			parts: None,
			triggers: Vec::new(),
			pending: None,
			opener: None,
			fallback: None,
		});
		dialog
	}
}

/// 对话框当前是否打开(退场中算关闭)。
pub fn is_open(doc: &Document, dialog: NodeId) -> bool {
	doc.state::<State>(dialog).is_some_and(|state| state.open)
}

/// 由应用打开或关闭,不调用 `on_open_change`。
pub fn set_open(doc: &mut Document, dialog: NodeId, open: bool) {
	let Some(state) = doc.state_mut::<State>(dialog) else { return };
	if state.open == open {
		return;
	}
	state.open = open;
	if open {
		present(doc, dialog);
	} else {
		dismiss(doc, dialog);
	}
	sync_triggers(doc, dialog);
}

/// 用户要求打开或关闭:受控时只报告。
fn request(doc: &mut Document, dialog: NodeId, open: bool) {
	let Some(state) = doc.state::<State>(dialog) else { return };
	if state.open == open {
		return;
	}
	let controlled = state.controlled;
	let report = state.on_open_change.clone();
	if !controlled {
		set_open(doc, dialog, open);
	}
	if let Some(report) = report {
		report(doc, open);
	}
}

fn owner(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.state::<State>(n).is_some())
}

fn within(doc: &Document, node: NodeId, ancestor: NodeId) -> bool {
	doc.inclusive_ancestors(node).any(|n| n == ancestor)
}

fn panel_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.inclusive_ancestors(node).find(|&n| doc.has_class(n, PANEL))
}

fn disabled(doc: &Document, node: NodeId) -> bool {
	doc.attr(node, "disabled").is_some() || doc.attr(node, "data-disabled").is_some()
}

fn present(doc: &mut Document, dialog: NodeId) {
	let focused = doc.focused();
	let Some(state) = doc.state_mut::<State>(dialog) else { return };
	let Some(parts) = state.parts else { return };
	let pending = state.pending.take();
	let touch = pending.is_some_and(|(_, touch)| touch);
	let opener = pending.map(|(node, _)| node).or(focused);
	state.opener = opener;
	let modal = state.modal;
	let fallback = state.fallback.take();
	if let Some(timer) = fallback {
		doc.cancel_timer_for(dialog, timer);
	}
	if !doc.is_attached(parts.root) {
		return;
	}
	doc.remove_attr(parts.root, "hidden");
	presence::show(doc, parts.scrim);
	presence::show(doc, parts.panel);
	let substrate = doc.parent(dialog).unwrap_or(dialog);
	theme::dialog_surface(doc, parts.panel, substrate);
	// 非模态的 contained 对话框留在容器里,不进顶层,才能被容器裁剪。
	if modal || !parts.contained {
		let trap = if modal { InputTrap::Modal } else { InputTrap::None };
		doc.show_top_layer(parts.root, LayerTier::Modal, trap);
		doc.set_layer_return_focus(parts.root, opener);
	}
	let open = &mut doc.ext::<Registry>().open;
	open.retain(|&n| n != dialog);
	open.push(dialog);
	// Tab 能走到哪些元素要等样式算完才知道。
	doc.after_layout(parts.panel, move |doc| {
		if !is_open(doc, dialog) || doc.focused().is_some_and(|f| within(doc, f, parts.panel)) {
			return;
		}
		let first = if touch { None } else { doc.tab_stops(parts.panel).first().copied() };
		doc.focus(first.unwrap_or(parts.panel));
	});
}

fn dismiss(doc: &mut Document, dialog: NodeId) {
	let Some(state) = doc.state::<State>(dialog) else { return };
	let Some(parts) = state.parts else { return };
	let (modal, opener) = (state.modal, state.opener);
	doc.ext::<Registry>().open.retain(|&n| n != dialog);
	// 面板里还开着的对话框跟着关。
	let nested: Vec<NodeId> = doc.ext::<Registry>().open.clone();
	for inner in nested.into_iter().rev() {
		if doc.contains(inner) && within(doc, inner, parts.panel) {
			request(doc, inner, false);
		}
	}
	if !doc.is_attached(parts.root) {
		return;
	}
	// 焦点归还与解除锁定在这一帧完成,不等退场。
	if modal || !parts.contained {
		doc.retire_top_layer(parts.root);
	} else if doc.focused().is_none_or(|f| within(doc, f, parts.root)) {
		match opener.filter(|&n| doc.is_attached(n)) {
			Some(opener) => doc.focus(opener),
			None => doc.blur(),
		}
	}
	let wait = (Tier::Slow.exit() + FALLBACK_SLACK).as_secs_f64() * 1000.0;
	let timer = doc.after_for(dialog, wait, move |doc| finish(doc, dialog));
	if let Some(state) = doc.state_mut::<State>(dialog) {
		state.fallback = Some(timer);
	}
	presence::hide(doc, parts.scrim);
	presence::exit(doc, parts.panel, move |doc| finish(doc, dialog));
}

/// 退场结束:从顶层撤下并隐藏。
fn finish(doc: &mut Document, dialog: NodeId) {
	let Some(state) = doc.state_mut::<State>(dialog) else { return };
	if state.open {
		return;
	}
	let Some(parts) = state.parts else { return };
	let fallback = state.fallback.take();
	if let Some(timer) = fallback {
		doc.cancel_timer_for(dialog, timer);
	}
	for node in [parts.scrim, parts.panel] {
		presence::cancel(doc, node);
		doc.set_attr(node, "hidden", true);
	}
	doc.hide_top_layer(parts.root);
	doc.set_attr(parts.root, "hidden", true);
}

fn sync_triggers(doc: &mut Document, dialog: NodeId) {
	let Some(state) = doc.state::<State>(dialog) else { return };
	let open = state.open;
	for trigger in state.triggers.clone() {
		if doc.contains(trigger) {
			doc.set_attr(trigger, "aria-expanded", if open { "true" } else { "false" });
		}
	}
}

/// 最上面那个打开着的对话框。
fn topmost(doc: &mut Document) -> Option<NodeId> {
	while let Some(&dialog) = doc.ext::<Registry>().open.last() {
		if doc.is_attached(dialog) && is_open(doc, dialog) {
			return Some(dialog);
		}
		doc.ext::<Registry>().open.pop();
	}
	None
}

/// 非模态对话框:在面板外按下时关掉最上面一层,按下本身照常送达。
fn press_outside(doc: &mut Document, target: NodeId) {
	let Some(dialog) = topmost(doc) else { return };
	let Some(state) = doc.state::<State>(dialog) else { return };
	let Some(parts) = state.parts else { return };
	if state.modal
		|| within(doc, target, parts.panel)
		|| state.triggers.iter().any(|&t| within(doc, target, t))
	{
		return;
	}
	// 面板里打开的下拉等弹层挂在别处,按在上面不算面板外。
	if doc.top_layer().is_some_and(|top| top != parts.root && within(doc, target, top)) {
		return;
	}
	request(doc, dialog, false);
}

/// 装一次文档级监听。
fn hook(doc: &mut Document) {
	let registry = doc.ext::<Registry>();
	if registry.hooked {
		return;
	}
	registry.hooked = true;
	let root = doc.root();
	doc.on_capture(root, EventKind::PointerDown, |doc, ev| {
		if ev.pointer.kind != PointerType::Touch {
			press_outside(doc, ev.target);
		}
	});
	// 触屏按下可能是滚动的开始,等点击成立再关。
	doc.on_capture(root, EventKind::Click, |doc, ev| {
		if ev.pointer.kind == PointerType::Touch && ev.clicks > 0 {
			press_outside(doc, ev.target);
		}
	});
	// contained 的非模态对话框不在顶层,框架的 Escape 轮不到它。
	doc.on(root, EventKind::KeyDown, |doc, ev| {
		if ev.key != Some(Key::Escape) || ev.is_prevented() || doc.top_layer().is_some() {
			return;
		}
		let Some(dialog) = topmost(doc) else { return };
		let contained = doc.state::<State>(dialog).is_some_and(|state| {
			!state.modal && state.parts.is_some_and(|parts| parts.contained)
		});
		if contained {
			ev.prevent();
			request(doc, dialog, false);
		}
	});
}

/// 打开和关闭对话框的控件。
pub struct DialogTrigger {
	text: String,
}

impl DialogTrigger {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	/// 渲染一个原生 `button`。`parent` 要在某个 [`Dialog`] 里面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = button(doc, parent, &self.text);
		Self::attach(doc, node);
		node
	}

	/// 把触发行为合并到已有控件上(Web 版的 `asChild`)。
	///
	/// # Panics
	/// `node` 不在任何 [`Dialog`] 里面时。
	pub fn attach(doc: &mut Document, node: NodeId) {
		let dialog = owner(doc, node).expect("DialogTrigger goes inside a Dialog");
		let Some(state) = doc.state_mut::<State>(dialog) else { return };
		state.triggers.push(node);
		let id = state.id;
		doc.set_attr(node, "aria-haspopup", "dialog");
		doc.set_attr(node, "aria-controls", format!("zx-dialog-{id}"));
		sync_triggers(doc, dialog);
		doc.on(node, EventKind::Click, move |doc, ev| {
			if disabled(doc, node) {
				return;
			}
			let touch = ev.pointer.kind == PointerType::Touch && ev.clicks > 0;
			if let Some(state) = doc.state_mut::<State>(dialog) {
				state.pending = Some((node, touch));
			}
			let open = !is_open(doc, dialog);
			request(doc, dialog, open);
			// 受控方没有打开时,别让下一次打开用上这次的触发器。
			if !is_open(doc, dialog)
				&& let Some(state) = doc.state_mut::<State>(dialog)
			{
				state.pending = None;
			}
		});
	}
}

/// 关闭对话框的控件,放在对话框里任意位置。
pub struct DialogClose {
	text: String,
}

impl DialogClose {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	/// 渲染一个原生 `button`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = button(doc, parent, &self.text);
		Self::attach(doc, node);
		node
	}

	/// 把关闭行为合并到已有控件上(Web 版的 `asChild`)。
	///
	/// # Panics
	/// `node` 不在任何 [`Dialog`] 里面时。
	pub fn attach(doc: &mut Document, node: NodeId) {
		let dialog = owner(doc, node).expect("DialogClose goes inside a Dialog");
		doc.on(node, EventKind::Click, move |doc, _| {
			if !disabled(doc, node) {
				request(doc, dialog, false);
			}
		});
	}
}

fn button(doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
	let node = doc.create(Tag::Button);
	doc.add_class(node, "zx-dialog-button");
	doc.set_attr(node, "type", "button");
	doc.set_text(node, text);
	doc.append(parent, node);
	node
}

/// scrim、面板与右上角的关闭按钮。
#[derive(Clone)]
pub struct DialogContent {
	size:              DialogSize,
	position:          DialogPosition,
	show_close_button: bool,
	contained:         bool,
	class:             Option<String>,
}

impl Default for DialogContent {
	fn default() -> Self {
		Self {
			size:              DialogSize::Sm,
			position:          DialogPosition::Center,
			show_close_button: true,
			contained:         false,
			class:             None,
		}
	}
}

impl DialogContent {
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn size(mut self, size: DialogSize) -> Self {
		self.size = size;
		self
	}

	#[must_use]
	pub fn position(mut self, position: DialogPosition) -> Self {
		self.position = position;
		self
	}

	#[must_use]
	pub fn show_close_button(mut self, show: bool) -> Self {
		self.show_close_button = show;
		self
	}

	/// 画在最近的已定位祖先里,而不是盖住整个窗口。通常配合 [`Dialog::modal`]`(false)`。
	#[must_use]
	pub fn contained(mut self, contained: bool) -> Self {
		self.contained = contained;
		self
	}

	/// 加在面板上的类名,用来改内边距、高度和排布。
	#[must_use]
	pub fn class(mut self, class: impl Into<String>) -> Self {
		self.class = Some(class.into());
		self
	}

	/// 返回放内容的节点;它是 `display: contents`,子元素直接按面板排布。
	///
	/// # Panics
	/// `parent` 不在任何 [`Dialog`] 里面时。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let dialog = owner(doc, parent).expect("DialogContent goes inside a Dialog");
		let Some(state) = doc.state::<State>(dialog) else { unreachable!("owner has the state") };
		let (id, open, modal) = (state.id, state.open, state.modal);

		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-dialog-root");
		doc.set_attr(root, "data-position", self.position.as_str());
		doc.set_attr(root, "hidden", true);
		if self.contained {
			doc.add_class(root, "zx-dialog-contained");
		}
		if !modal {
			doc.add_class(root, "zx-dialog-non-modal");
		}
		// 嵌套时内层不再叠一层 scrim。
		if panel_of(doc, dialog).is_some() {
			doc.add_class(root, "zx-dialog-nested");
		}

		let scrim = doc.create(Tag::Div);
		doc.add_class(scrim, "zx-dialog-scrim");
		doc.set_attr(scrim, "aria-hidden", "true");
		doc.set_attr(scrim, "hidden", true);
		doc.append(root, scrim);

		let panel = doc.create(Tag::Div);
		doc.add_class(panel, PANEL);
		if let Some(class) = &self.class {
			doc.add_class(panel, class);
		}
		doc.set_attr(panel, "id", format!("zx-dialog-{id}"));
		doc.set_attr(panel, "role", "dialog");
		if modal {
			doc.set_attr(panel, "aria-modal", "true");
		}
		doc.set_attr(panel, "tabindex", "-1");
		doc.set_attr(panel, "data-size", self.size.as_str());
		doc.set_attr(panel, "hidden", true);
		doc.append(root, panel);

		let body = doc.create(Tag::Div);
		doc.add_class(body, "zx-dialog-body");
		doc.append(panel, body);
		// 关闭按钮排在内容之后,打开时焦点优先落在内容里。
		if self.show_close_button {
			let close = Button::icon(Glyph::Close)
				.variant(ButtonVariant::Ghost)
				.size(ButtonSize::IconCompact)
				.label("Close")
				.on_click(move |doc| request(doc, dialog, false))
				.mount(doc, panel);
			doc.add_class(close, "zx-dialog-close");
		}
		doc.append(parent, root);

		presence::attach(doc, scrim, PresenceKind::Fade, Tier::Slow);
		presence::attach(doc, panel, PresenceKind::Dialog, Tier::Slow);

		// 鼠标和笔按下即关;触屏等点击成立。
		doc.on(scrim, EventKind::PointerDown, move |doc, ev| press_backdrop(doc, ev, dialog));
		doc.on(scrim, EventKind::Click, move |doc, ev| {
			if ev.pointer.kind == PointerType::Touch {
				request(doc, dialog, false);
			}
		});
		// 模态时框架把面板外的输入都交给顶层的根(contained 时 scrim 盖不满窗口)。
		doc.on(root, EventKind::PointerDown, move |doc, ev| {
			if ev.target == root {
				press_backdrop(doc, ev, dialog);
			}
		});
		doc.on_layer_dismiss(root, move |doc| request(doc, dialog, false));

		if let Some(state) = doc.state_mut::<State>(dialog) {
			state.parts = Some(Parts { root, scrim, panel, contained: self.contained });
		}
		if open {
			if doc.is_attached(root) {
				present(doc, dialog);
			} else {
				doc.after_layout(root, move |doc| {
					if is_open(doc, dialog) {
						present(doc, dialog);
					}
				});
			}
			sync_triggers(doc, dialog);
		}
		body
	}
}

fn press_backdrop(doc: &mut Document, ev: &mut Event, dialog: NodeId) {
	ev.stop();
	if ev.pointer.kind != PointerType::Touch {
		// 按下的默认行为会挪走焦点,盖掉刚归还给触发器的焦点。
		ev.prevent();
		request(doc, dialog, false);
	}
}

/// 标题与说明,纵向排列。
#[derive(Clone, Copy, Default)]
pub struct DialogHeader;

impl DialogHeader {
	pub fn new() -> Self {
		Self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		block(doc, parent, Tag::Div, "zx-dialog-header")
	}
}

/// 操作按钮,靠行尾对齐。
#[derive(Clone, Copy, Default)]
pub struct DialogFooter;

impl DialogFooter {
	pub fn new() -> Self {
		Self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		block(doc, parent, Tag::Div, "zx-dialog-footer")
	}
}

/// 给对话框命名的标题。每个对话框都要有,不需要显示时视觉隐藏。
pub struct DialogTitle {
	text: String,
}

impl DialogTitle {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = block(doc, parent, Tag::H2, "zx-dialog-title");
		doc.set_text(node, &self.text);
		describe(doc, node, "aria-labelledby", "title");
		node
	}
}

/// 标题下的说明文字。
pub struct DialogDescription {
	text: String,
}

impl DialogDescription {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = block(doc, parent, Tag::P, "zx-dialog-description");
		doc.set_text(node, &self.text);
		describe(doc, node, "aria-describedby", "description");
		node
	}
}

fn block(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

/// 带上下渐隐的滚动区,返回放内容的节点:朝还能滚的方向化开,到头的一边保持实色。
pub fn scroll_area(doc: &mut Document, parent: NodeId) -> NodeId {
	let area = block(doc, parent, Tag::Div, "zx-dialog-scroll");
	let content = block(doc, area, Tag::Div, "zx-dialog-scroll-content");
	doc.on(area, EventKind::Scroll, move |doc, _| fade_edges(doc, area));
	// 视口高度和内容高度任一变化都要重算。
	doc.observe_size(area, |doc, area, _| fade_edges(doc, area));
	doc.observe_size(content, move |doc, _, _| fade_edges(doc, area));
	content
}

fn fade_edges(doc: &mut Document, area: NodeId) {
	let max = doc.max_scroll(area).y;
	let offset = doc.node(area).scroll.y;
	// 离哪一端越近,那一端越接近实色。
	let start = 1.0 - (offset / FADE).clamp(0.0, 1.0);
	let end = 1.0 - ((max - offset) / FADE).clamp(0.0, 1.0);
	let mut style = doc.style(area);
	if start >= 1.0 && end >= 1.0 {
		style.clear(Property::MaskImage);
	} else {
		let mask = format!(
			"linear-gradient(to bottom, rgb(0 0 0 / {start}), #000 {FADE}px, \
			 #000 calc(100% - {FADE}px), rgb(0 0 0 / {end}))"
		);
		style.text(Property::MaskImage, &mask);
	}
}

/// 让所在面板的 `attribute` 指向 `node`。
fn describe(doc: &mut Document, node: NodeId, attribute: &str, suffix: &str) {
	let Some(panel) = panel_of(doc, node) else { return };
	let Some(id) = doc.attr(panel, "id").and_then(|v| v.text()).map(|v| format!("{v}-{suffix}"))
	else {
		return;
	};
	doc.set_attr(panel, attribute, id.clone());
	doc.set_attr(node, "id", id);
}
