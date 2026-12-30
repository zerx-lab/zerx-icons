//! ThinkingSteps,行为见 `components/thinking-steps/craft.md`。
//!
//! 依次装标题和面板,步骤装进面板,步骤内的内容装进步骤:
//!
//! ```ignore
//! let steps = ThinkingSteps::new().mount(doc, parent);
//! ThinkingStepsHeader::new().mount(doc, steps);
//! let content = ThinkingStepsContent::new().mount(doc, steps);
//! let step = ThinkingStep::new("Read 3 pages").mount(doc, content);
//! ThinkingStepDetails::new("Opened 6 files").details(files).mount(doc, step);
//! ```
//!
//! 链接不自己打开:应用处理 [`brayer::base::LinkOpen`]。

use std::{rc::Rc, time::Duration};

use brayer::{
	base::{Collapsible, CollapsibleChange, CollapsibleTrigger, Link},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, NodeId, Sheet, Tag, css::Property},
};

use crate::{
	badge::{Badge, BadgeColor, BadgeVariant},
	glyphs::Glyph,
	input::unique_id,
	primitives::{Tier, collapse},
	theme::{self, Size},
	thinking_indicator::SHIMMER,
};

const SHEET: Sheet = sheet!("thinking_steps.css");

type OnOpenChange = Rc<dyn Fn(&mut Document, bool)>;

/// 步骤状态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThinkingStepStatus {
	#[default]
	Complete,
	/// 进行中:标签扫光,末尾加 `…`。
	Active,
	/// 完全不显示;改成其他值就是流式追加一步。
	Pending,
	Upcoming,
	/// 只改颜色,失败原因要写在文字里。
	Error,
}

impl ThinkingStepStatus {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Complete => "complete",
			Self::Active => "active",
			Self::Pending => "pending",
			Self::Upcoming => "upcoming",
			Self::Error => "error",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"complete" => Some(Self::Complete),
			"active" => Some(Self::Active),
			"pending" => Some(Self::Pending),
			"upcoming" => Some(Self::Upcoming),
			"error" => Some(Self::Error),
			_ => None,
		}
	}
}

/// 只放行 `http(s)://` 与以单个 `/` 开头的站内路径:地址常来自模型。
pub fn safe_href(href: &str) -> bool {
	if href.contains(['\t', '\n', '\r']) {
		return false;
	}
	let starts = |prefix: &str| {
		href
			.get(..prefix.len())
			.is_some_and(|head| head.eq_ignore_ascii_case(prefix))
	};
	starts("http://")
		|| starts("https://")
		|| (href.starts_with('/') && !href[1..].starts_with(['/', '\\']))
}

/// 根。打开状态:受控 `open` > 读者最后一次手动开合 > `running` > `default_open`。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ThinkingSteps {
	open:           Option<bool>,
	default_open:   Option<bool>,
	running:        Option<bool>,
	size:           Option<Size>,
	on_open_change: Option<OnOpenChange>,
}

struct Root {
	controlled: Option<bool>,
	manual:     Option<bool>,
	running:    Option<bool>,
	default:    bool,
	/// 面板的 `id`,标题行的 `aria-controls` 指向它。
	panel_id:   String,
	/// 标题行里扫光的那层文字。
	title:      Option<NodeId>,
	panel:      Option<NodeId>,
	on_change:  Option<OnOpenChange>,
}

impl Root {
	fn open(&self) -> bool {
		self.controlled
			.or(self.manual)
			.or(self.running)
			.unwrap_or(self.default)
	}
}

impl ThinkingSteps {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的打开状态;之后用 [`set_open`] 更新。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	/// 默认 `true`。
	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = Some(open);
		self
	}

	/// 任务进行中:标题扫光、展开,结束(`false`)后自动收起;读者手动开合过就以他为准。
	/// 之后用 [`set_running`] 更新。
	pub fn running(mut self, running: bool) -> Self {
		self.running = Some(running);
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 读者点标题开合时回报想要的状态。
	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 装到 `parent` 下,返回根节点。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHIMMER);
		theme::use_sheet(doc, &SHEET);
		let state = Root {
			controlled: self.open,
			manual:     None,
			running:    self.running,
			default:    self.default_open.unwrap_or(true),
			panel_id:   unique_id(doc),
			title:      None,
			panel:      None,
			on_change:  self.on_open_change,
		};
		let props = Collapsible::default().open(state.open());
		let root = doc.mount_component::<Collapsible>(parent, props);
		doc.add_class(root, "zx-thinking-steps");
		theme::scope_size(doc, root, self.size);
		doc.set_state(root, state);
		doc.on_action::<CollapsibleChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			let open = change.open;
			let Some(state) = doc.state_mut::<Root>(root) else {
				return true;
			};
			state.manual = Some(open);
			let on_change = state.on_change.clone();
			apply(doc, root);
			if let Some(handler) = on_change {
				handler(doc, open);
			}
			true
		});
		root
	}
}

fn apply(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<Root>(root) else {
		return;
	};
	let (open, running, title, panel) =
		(state.open(), state.running == Some(true), state.title, state.panel);
	doc.patch_component::<Collapsible>(root, Collapsible::default().open(open));
	if let Some(title) = title {
		shimmer(doc, title, running);
	}
	if let Some(panel) = panel {
		collapse::set_open(doc, panel, open);
		if open {
			// 收着时追加的步骤这时才撑开。
			for step in query(doc, panel, "[data-part='step']:not([hidden])") {
				collapse::set_open(doc, step, true);
			}
		}
	}
}

fn query(doc: &Document, root: NodeId, selector: &str) -> Vec<NodeId> {
	doc.query_all_in(root, selector).expect("selector parses")
}

fn shimmer(doc: &mut Document, node: NodeId, on: bool) {
	if on {
		doc.set_attr(node, "data-zx-shimmer", "");
	} else {
		doc.remove_attr(node, "data-zx-shimmer");
	}
}

/// 设置受控的打开状态;`None` 交还给组件。
pub fn set_open(doc: &mut Document, root: NodeId, open: Option<bool>) {
	if let Some(state) = doc.state_mut::<Root>(root) {
		state.controlled = open;
		apply(doc, root);
	}
}

/// 更新进行中状态。
pub fn set_running(doc: &mut Document, root: NodeId, running: bool) {
	if let Some(state) = doc.state_mut::<Root>(root) {
		state.running = Some(running);
		apply(doc, root);
	}
}

/// 当前是否展开。
pub fn is_open(doc: &Document, root: NodeId) -> bool {
	doc.state::<Root>(root).is_some_and(Root::open)
}

fn span(doc: &mut Document, parent: NodeId, part: &'static str) -> NodeId {
	element(doc, Tag::Span, parent, part)
}

fn div(doc: &mut Document, parent: NodeId, part: &'static str) -> NodeId {
	element(doc, Tag::Div, parent, part)
}

fn element(doc: &mut Document, tag: Tag, parent: NodeId, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

/// 标题行的部件。
#[derive(Clone, Copy)]
struct Disclosure {
	sizer: NodeId,
	title: NodeId,
	meta:  NodeId,
}

fn disclosure(doc: &mut Document, parent: NodeId, text: &str) -> (NodeId, Disclosure) {
	let trigger =
		doc.mount_component::<CollapsibleTrigger>(parent, CollapsibleTrigger::default());
	doc.set_attr(trigger, "type", "button");
	doc.set_attr(trigger, "data-part", "header");
	let label = span(doc, trigger, "label");
	let sizer = span(doc, label, "sizer");
	doc.set_attr(sizer, "aria-hidden", "true");
	doc.set_text(sizer, text);
	let title = span(doc, label, "title");
	doc.set_text(title, text);
	let meta = span(doc, trigger, "meta");
	doc.set_attr(meta, "hidden", true);
	let chevron = Glyph::ChevronRight.mount(doc, trigger);
	doc.set_attr(chevron, "data-part", "chevron");
	(trigger, Disclosure { sizer, title, meta })
}

/// 建一个内容常驻的面板,返回(面板,内容元素)。
fn panel(doc: &mut Document, parent: NodeId, id: String) -> (NodeId, NodeId) {
	let panel = div(doc, parent, "panel");
	doc.set_attr(panel, "id", id);
	let wrapper = doc.create(Tag::Div);
	doc.append(panel, wrapper);
	let content = div(doc, wrapper, "content");
	(panel, content)
}

/// 标题行:文字、次要信息和箭头,整行开合面板。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug, Default)]
pub struct ThinkingStepsHeader {
	title: Option<String>,
	meta:  Option<String>,
}

/// 装在根上,供 [`set_title`] 与 [`set_meta`] 找到标题行。
struct Header(Disclosure);

impl ThinkingStepsHeader {
	pub fn new() -> Self {
		Self::default()
	}

	/// 默认 `Thinking`。
	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = Some(title.into());
		self
	}

	/// 标题后的次要文字,如时长或数量。
	pub fn meta(mut self, meta: impl Into<String>) -> Self {
		self.meta = Some(meta.into());
		self
	}

	/// 装到 [`ThinkingSteps::mount`] 返回的根下,返回标题按钮。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let (trigger, parts) =
			disclosure(doc, root, self.title.as_deref().unwrap_or("Thinking"));
		if let Some(state) = doc.state_mut::<Root>(root) {
			state.title = Some(parts.title);
			let (running, id) = (state.running == Some(true), state.panel_id.clone());
			shimmer(doc, parts.title, running);
			doc.set_attr(trigger, "aria-controls", id);
		}
		doc.set_state(trigger, Header(parts));
		if let Some(meta) = self.meta {
			write_meta(doc, parts.meta, Some(&meta));
		}
		trigger
	}
}

/// 换标题文字;`header` 是 [`ThinkingStepsHeader::mount`] 的返回值。
pub fn set_title(doc: &mut Document, header: NodeId, title: &str) {
	if let Some(&Header(parts)) = doc.state::<Header>(header) {
		doc.set_text(parts.sizer, title);
		doc.set_text(parts.title, title);
	}
}

/// 换标题后的次要文字,`None` 去掉;`header` 是 [`ThinkingStepsHeader::mount`] 的返回值。
pub fn set_meta(doc: &mut Document, header: NodeId, meta: Option<&str>) {
	if let Some(&Header(parts)) = doc.state::<Header>(header) {
		write_meta(doc, parts.meta, meta);
	}
}

fn write_meta(doc: &mut Document, node: NodeId, meta: Option<&str>) {
	doc.set_text(node, meta.unwrap_or_default());
	doc.set_attr(node, "hidden", meta.is_none());
}

/// 面板。直接放文字即推理过程,放步骤则纵向排列。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug, Default)]
pub struct ThinkingStepsContent {
	text: Option<String>,
}

impl ThinkingStepsContent {
	pub fn new() -> Self {
		Self::default()
	}

	/// 纯文本的推理过程。
	pub fn text(mut self, text: impl Into<String>) -> Self {
		self.text = Some(text.into());
		self
	}

	/// 装到根下,返回内容节点。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let (open, id) = doc
			.state::<Root>(root)
			.map_or((true, String::new()), |state| (state.open(), state.panel_id.clone()));
		let (panel, content) = panel(doc, root, id);
		if let Some(text) = self.text {
			doc.set_text(content, &text);
		}
		collapse::attach(doc, panel, Tier::Moderate, open);
		if let Some(state) = doc.state_mut::<Root>(root) {
			state.panel = Some(panel);
		}
		content
	}
}

/// 一个步骤。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ThinkingStep {
	label:       String,
	icon:        Option<AnyIcon>,
	hide_icon:   bool,
	description: Option<String>,
	meta:        Option<String>,
	href:        Option<String>,
	status:      ThinkingStepStatus,
	delay:       Option<Duration>,
	last:        bool,
}

struct Step {
	body:      NodeId,
	column:    NodeId,
	connector: NodeId,
	label:     String,
	/// 显示标签文字的节点:有链接时是链接。
	text:      NodeId,
	/// 有链接时单独放省略号,链接的下划线不带上它。
	tail:      Option<NodeId>,
}

impl ThinkingStep {
	pub fn new(label: impl Into<String>) -> Self {
		Self { label: label.into(), ..Self::default() }
	}

	/// 不给时显示圆点。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 传 `false` 时一律显示圆点。
	pub fn show_icon(mut self, show: bool) -> Self {
		self.hide_icon = !show;
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	pub fn meta(mut self, meta: impl Into<String>) -> Self {
		self.meta = Some(meta.into());
		self
	}

	/// 把标签做成链接;过不了 [`safe_href`] 的地址当纯文本。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	pub fn status(mut self, status: ThinkingStepStatus) -> Self {
		self.status = status;
		self
	}

	/// 内容淡入前的延迟,默认 80ms。
	pub fn delay(mut self, delay: Duration) -> Self {
		self.delay = Some(delay);
		self
	}

	/// 最后一步不画连接线。
	pub fn last(mut self, last: bool) -> Self {
		self.last = last;
		self
	}

	/// 装到 [`ThinkingStepsContent::mount`] 返回的内容节点下,返回步骤节点。
	pub fn mount(self, doc: &mut Document, content: NodeId) -> NodeId {
		let step = doc.create(Tag::Div);
		doc.set_attr(step, "data-part", "step");
		let wrapper = doc.create(Tag::Div);
		doc.append(step, wrapper);
		let body = div(doc, wrapper, "body");
		if let Some(delay) = self.delay {
			let ms = format!("{}ms", delay.as_millis());
			doc.style(body).var("--zx-step-delay", ms.as_str());
		}

		let rail = span(doc, body, "rail");
		doc.set_attr(rail, "aria-hidden", "true");
		match self.icon.filter(|_| !self.hide_icon) {
			Some(icon) => {
				let slot = span(doc, rail, "icon");
				IconHandle::mount(icon, doc, slot);
			},
			None => {
				span(doc, rail, "dot");
			},
		}
		let connector = span(doc, rail, "connector");
		doc.set_attr(connector, "hidden", self.last);

		let column = div(doc, body, "column");
		let line = div(doc, column, "line");
		let label = span(doc, line, "step-label");
		let (text, tail) = match self.href.filter(|href| safe_href(href)) {
			Some(href) => {
				let props = Link::default()
					.href(href)
					.label(format!("{} (opens in a new tab)", self.label));
				let link = doc.mount_component::<Link>(label, props);
				doc.set_attr(link, "data-part", "link");
				(link, Some(span(doc, label, "tail")))
			},
			None => (label, None),
		};
		if let Some(meta) = self.meta {
			let node = span(doc, line, "meta");
			doc.set_text(node, &meta);
		}
		if let Some(description) = self.description {
			let node = div(doc, column, "description");
			doc.set_text(node, &description);
		}

		doc.append(content, step);
		collapse::attach(doc, step, Tier::Slow, false);
		doc.set_state(step, Step { body, column, connector, label: self.label, text, tail });
		set_status(doc, step, self.status);
		step
	}
}

/// 改步骤状态。从 `Pending` 改为其他值就是追加这一步,带进场动画。
pub fn set_status(doc: &mut Document, step: NodeId, status: ThinkingStepStatus) {
	let Some(state) = doc.state::<Step>(step) else {
		return;
	};
	let (body, text, tail) = (state.body, state.text, state.tail);
	let active = status == ThinkingStepStatus::Active;
	let ellipsis = if active { "…" } else { "" };
	let shown = match tail {
		Some(_) => state.label.clone(),
		None => format!("{}{ellipsis}", state.label),
	};
	doc.set_attr(body, "data-status", status.as_str());
	doc.set_text(text, &shown);
	shimmer(doc, text, active);
	if let Some(tail) = tail {
		doc.set_text(tail, ellipsis);
		shimmer(doc, tail, active);
	}

	let pending = status == ThinkingStepStatus::Pending;
	doc.set_attr(step, "hidden", pending);
	if pending {
		return;
	}
	// 面板收着时停在 0,展开时再撑开(见 `apply`)。
	let panel_open = doc
		.inclusive_ancestors(step)
		.find(|&node| {
			doc.attr(node, "data-part")
				.and_then(|v| v.text())
				.is_some_and(|v| v == "panel")
		})
		.is_none_or(|panel| collapse::is_open(doc, panel));
	if panel_open {
		collapse::set_open(doc, step, true);
	}
}

/// 改这一步是不是最后一步。
pub fn set_last(doc: &mut Document, step: NodeId, last: bool) {
	if let Some(connector) = doc.state::<Step>(step).map(|state| state.connector) {
		doc.set_attr(connector, "hidden", last);
	}
}

/// 步骤里放子内容的那一列;`parent` 不是步骤时就是它自己。
pub fn column(doc: &Document, parent: NodeId) -> NodeId {
	doc.state::<Step>(parent)
		.map_or(parent, |step| step.column)
}

/// 步骤里的二级折叠,状态独立于根,默认收起。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug, Default)]
pub struct ThinkingStepDetails {
	summary:      String,
	details:      Vec<String>,
	default_open: bool,
}

impl ThinkingStepDetails {
	pub fn new(summary: impl Into<String>) -> Self {
		Self { summary: summary.into(), ..Self::default() }
	}

	/// 面板里逐行的小字。
	pub fn details<I: IntoIterator<Item: Into<String>>>(mut self, details: I) -> Self {
		self.details = details.into_iter().map(Into::into).collect();
		self
	}

	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = open;
		self
	}

	/// 装到步骤下,返回面板内容节点(自定义内容接在各行之后)。
	pub fn mount(self, doc: &mut Document, step: NodeId) -> NodeId {
		let parent = column(doc, step);
		let props = Collapsible::default().default_open(self.default_open);
		let root = doc.mount_component::<Collapsible>(parent, props);
		doc.set_attr(root, "data-part", "details");
		let (trigger, _) = disclosure(doc, root, &self.summary);
		let id = unique_id(doc);
		doc.set_attr(trigger, "aria-controls", id.clone());
		let (panel, content) = panel(doc, root, id);
		for line in &self.details {
			let node = div(doc, content, "detail");
			doc.set_text(node, line);
		}
		collapse::attach(doc, panel, Tier::Moderate, self.default_open);
		doc.on_action::<CollapsibleChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			collapse::set_open(doc, panel, change.open);
			true
		});
		content
	}
}

/// 来源徽章的容器。
pub struct ThinkingStepSources;

impl ThinkingStepSources {
	/// 装到步骤下,返回放 [`ThinkingStepSource`] 的行。
	pub fn mount(doc: &mut Document, step: NodeId) -> NodeId {
		let parent = column(doc, step);
		div(doc, parent, "sources")
	}
}

/// 一个来源徽章,进场时淡入放大。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct ThinkingStepSource {
	text:  String,
	color: BadgeColor,
	delay: Duration,
}

impl ThinkingStepSource {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), color: BadgeColor::Gray, delay: Duration::ZERO }
	}

	pub fn color(mut self, color: BadgeColor) -> Self {
		self.color = color;
		self
	}

	/// 进场延迟。
	pub fn delay(mut self, delay: Duration) -> Self {
		self.delay = delay;
		self
	}

	pub fn mount(self, doc: &mut Document, sources: NodeId) -> NodeId {
		let node = doc.create(Tag::Span);
		doc.set_attr(node, "data-part", "source");
		enter_delay(doc, node, self.delay);
		Badge::new(self.text)
			.variant(BadgeVariant::Solid)
			.color(self.color)
			.size(Size::Compact)
			.mount(doc, node);
		doc.append(sources, node);
		node
	}
}

fn enter_delay(doc: &mut Document, node: NodeId, delay: Duration) {
	if !delay.is_zero() {
		let ms = format!("{}ms", delay.as_millis());
		doc.style(node).var("--zx-enter-delay", ms.as_str());
	}
}

/// 步骤里的图片和图注。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct ThinkingStepImage {
	src:     String,
	ratio:   f32,
	alt:     Option<String>,
	caption: Option<String>,
	delay:   Duration,
}

impl ThinkingStepImage {
	/// `src` 是 CSS `url()` 认的地址;`width`、`height` 是图片自身的尺寸,只用来定比例。
	pub fn new(src: impl Into<String>, width: u16, height: u16) -> Self {
		Self {
			src:     src.into(),
			ratio:   f32::from(height) / f32::from(width.max(1)),
			alt:     None,
			caption: None,
			delay:   Duration::ZERO,
		}
	}

	pub fn alt(mut self, alt: impl Into<String>) -> Self {
		self.alt = Some(alt.into());
		self
	}

	pub fn caption(mut self, caption: impl Into<String>) -> Self {
		self.caption = Some(caption.into());
		self
	}

	/// 进场延迟。
	pub fn delay(mut self, delay: Duration) -> Self {
		self.delay = delay;
		self
	}

	/// 装到步骤下,返回根节点。
	pub fn mount(self, doc: &mut Document, step: NodeId) -> NodeId {
		let parent = column(doc, step);
		let figure = div(doc, parent, "figure");
		enter_delay(doc, figure, self.delay);
		let frame = span(doc, figure, "frame");
		let picture = div(doc, frame, "picture");
		// 百分比的 padding 按容器宽度算,框的高度由此跟着比例走。
		let padding = format!("{}%", self.ratio * 100.0);
		doc.style(picture).text(Property::PaddingTop, &padding);
		// 引号、反斜杠和换行会截断 `url("…")`,转义后整段仍是一个地址。
		let mut url = String::with_capacity(self.src.len() + 7);
		url.push_str("url(\"");
		for c in self.src.chars() {
			if matches!(c, '"' | '\\') {
				url.push('\\');
			}
			if !matches!(c, '\n' | '\r') {
				url.push(c);
			}
		}
		url.push_str("\")");
		doc.style(picture).text(Property::BackgroundImage, &url);
		match self.alt.filter(|alt| !alt.is_empty()) {
			Some(alt) => {
				doc.set_attr(picture, "role", "img");
				doc.set_attr(picture, "aria-label", alt);
			},
			None => doc.set_attr(picture, "aria-hidden", "true"),
		}
		if let Some(caption) = self.caption {
			let node = div(doc, figure, "caption");
			doc.set_text(node, &caption);
		}
		figure
	}
}
