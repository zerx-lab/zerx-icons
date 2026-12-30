//! 卡片与卡片组,行为见 `components/card/craft.md`。
//!
//! 整卡可点时用一个铺满的 `brayer::base` `Button`(有 `href` 时是 `Link`,打开链接由应用处理
//! `LinkOpen`),卡内按钮是它的兄弟节点。一组卡片共用一个二维 [`Highlight`]。
//!
//! 部件按书写顺序装到卡片(或它的 `CardHeader` 等容器)下;横向带图的卡片里,图片之外的部件
//! 自动收进一个垂直居中的列。

use std::rc::Rc;

use brayer::{
	base::{Button as BaseButton, Link, LinkOpen},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag, css::Property},
};

use crate::{
	glyphs::Glyph,
	primitives::{Highlight, press, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("card.css");

/// 卡片内纵向堆叠或横向一行。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardOrientation {
	#[default]
	Card,
	Inline,
}

impl CardOrientation {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Card => "card",
			Self::Inline => "inline",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"card" => Some(Self::Card),
			"inline" => Some(Self::Inline),
			_ => None,
		}
	}
}

/// 组的描边:整组一个框;`separated` 时每张卡一个框。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardBorder {
	#[default]
	None,
	Outlined,
}

impl CardBorder {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"none" => Some(Self::None),
			"outlined" => Some(Self::Outlined),
			_ => None,
		}
	}
}

/// [`CardButton`] 的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardButtonVariant {
	Primary,
	Secondary,
	#[default]
	Ghost,
	Link,
}

impl CardButtonVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Primary => "primary",
			Self::Secondary => "secondary",
			Self::Ghost => "ghost",
			Self::Link => "link",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"primary" => Some(Self::Primary),
			"secondary" => Some(Self::Secondary),
			"ghost" => Some(Self::Ghost),
			"link" => Some(Self::Link),
			_ => None,
		}
	}
}

/// [`CardButton`] 图标在文字的哪一侧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardIconPosition {
	Start,
	End,
}

type Handler = Rc<dyn Fn(&mut Document)>;

/// 卡片组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug)]
pub struct CardGroup {
	orientation: CardOrientation,
	columns:     usize,
	border:      CardBorder,
	separated:   bool,
	fluid_hover: bool,
}

impl Default for CardGroup {
	fn default() -> Self {
		Self {
			orientation: CardOrientation::Card,
			columns:     1,
			border:      CardBorder::None,
			separated:   false,
			fluid_hover: true,
		}
	}
}

struct Group {
	orientation: CardOrientation,
	columns:     usize,
	separated:   bool,
	outlined:    bool,
	highlight:   Option<Highlight>,
	/// 上一次画分隔线时亮着的卡。
	active:      Option<NodeId>,
}

impl CardGroup {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn orientation(mut self, orientation: CardOrientation) -> Self {
		self.orientation = orientation;
		self
	}

	pub fn columns(mut self, columns: usize) -> Self {
		self.columns = columns.max(1);
		self
	}

	pub fn border(mut self, border: CardBorder) -> Self {
		self.border = border;
		self
	}

	pub fn separated(mut self, separated: bool) -> Self {
		self.separated = separated;
		self
	}

	/// 可点击卡片间滑动的共用悬停高亮,默认开。
	pub fn fluid_hover(mut self, fluid_hover: bool) -> Self {
		self.fluid_hover = fluid_hover;
		self
	}

	/// 装到 `parent` 下,返回组元素;卡片装在它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-card-group");
		let outlined = self.border == CardBorder::Outlined;
		if self.separated {
			doc.set_attr(root, "data-separated", true);
		}
		if outlined {
			doc.set_attr(root, "data-outlined", true);
		}
		doc.style(root).text(
			Property::GridTemplateColumns,
			&format!("repeat({}, minmax(0, 1fr))", self.columns),
		);
		doc.append(parent, root);

		let highlight = self.fluid_hover.then(|| {
			let highlight = Highlight::attach(doc, root).include_selected().pointer_only();
			highlight.add_class(doc, "zx-card-highlight");
			// 挂在高亮自己的监听之后:读到的是它这次事件后亮着的卡。
			for kind in [EventKind::PointerMove, EventKind::PointerLeave, EventKind::Scroll] {
				doc.on(root, kind, move |doc, _| follow(doc, root));
			}
			highlight
		});
		doc.set_state(root, Group {
			orientation: self.orientation,
			columns: self.columns,
			separated: self.separated,
			outlined,
			highlight,
			active: None,
		});
		// 卡片增删与换行。
		resize::watch(doc, root, move |doc| divide(doc, root));
		root
	}
}

/// 亮着的卡换了才重画分隔线。
fn follow(doc: &mut Document, group: NodeId) {
	let Some(state) = doc.state::<Group>(group) else { return };
	let active = state.highlight.as_ref().and_then(Highlight::active);
	if active != state.active {
		divide(doc, group);
	}
}

/// 不分离时每张卡画自己的下线与末端线,紧邻亮着或选中卡片的线不画。
fn divide(doc: &mut Document, group: NodeId) {
	let Some(state) = doc.state::<Group>(group) else { return };
	let (columns, separated) = (state.columns, state.separated);
	let active = state.highlight.as_ref().and_then(Highlight::active);
	let cards: Vec<NodeId> = doc
		.children(group)
		.iter()
		.copied()
		.filter(|&n| doc.state::<CardState>(n).is_some())
		.collect();
	// 多张选中时只让出第一张旁边的线。
	let selected = cards
		.iter()
		.position(|&card| doc.state::<CardState>(card).is_some_and(|s| s.selected));
	let lit = |i: usize| {
		selected == Some(i) || cards.get(i).is_some_and(|&card| active == Some(card))
	};
	let count = cards.len();
	for (i, &card) in cards.iter().enumerate() {
		let divided = !separated && !lit(i);
		let bottom = divided && i / columns < (count - 1) / columns && !lit(i + columns);
		let end = divided && i % columns < columns - 1 && i + 1 < count && !lit(i + 1);
		flag(doc, card, "data-divider-bottom", bottom);
		flag(doc, card, "data-divider-end", end);
	}
	if let Some(state) = doc.state_mut::<Group>(group) {
		state.active = active;
	}
}

fn flag(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

/// 卡片。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct Card {
	href:             Option<String>,
	external:         bool,
	label:            Option<String>,
	selected:         bool,
	disabled:         bool,
	dismissible:      bool,
	dismiss_on_hover: bool,
	size:             Option<Size>,
	on_click:         Option<Handler>,
	on_dismiss:       Option<Handler>,
}

impl Default for Card {
	fn default() -> Self {
		Self {
			href:             None,
			external:         false,
			label:            None,
			selected:         false,
			disabled:         false,
			dismissible:      false,
			dismiss_on_hover: true,
			size:             None,
			on_click:         None,
			on_dismiss:       None,
		}
	}
}

struct CardState {
	orientation: CardOrientation,
	/// 铺满整卡的链接或按钮。
	overlay:     Option<NodeId>,
	link:        bool,
	/// 调用方没给名称时,覆盖元素用标题命名。
	labelled:    bool,
	/// 横向带图时,图片之外的部件所在的列。
	column:      Option<NodeId>,
	dismiss:     Option<NodeId>,
	/// 选中底色。
	fill:        Option<NodeId>,
	selected:    bool,
}

impl Card {
	pub fn new() -> Self {
		Self::default()
	}

	/// 整卡作为链接。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	/// 在新标签页打开 `href`。
	pub fn external(mut self, external: bool) -> Self {
		self.external = external;
		self
	}

	/// 覆盖链接或按钮的可访问名称;不给时用标题。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn selected(mut self, selected: bool) -> Self {
		self.selected = selected;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn dismissible(mut self, dismissible: bool) -> Self {
		self.dismissible = dismissible;
		self
	}

	/// 关闭按钮只在悬停或焦点在卡内时显示,默认开。
	pub fn dismiss_on_hover(mut self, on_hover: bool) -> Self {
		self.dismiss_on_hover = on_hover;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 让整张卡片成为按钮;有 `href` 时挂在链接上。
	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 按下关闭按钮时调用,移除卡片由调用方完成。
	pub fn on_dismiss(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_dismiss = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent`(卡片组或任意元素)下,返回卡片元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let group = doc.state::<Group>(parent).map(|g| {
			(g.orientation, g.separated, g.outlined, g.highlight.clone())
		});
		let orientation = group.as_ref().map_or(CardOrientation::Card, |g| g.0);
		let clickable = !self.disabled && (self.href.is_some() || self.on_click.is_some());

		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-card");
		doc.set_attr(root, "data-orientation", orientation.as_str());
		// single:单独的卡;tile:分离且描边;bare:分离无框;cell:连成一块。
		let shape = match &group {
			None => "single",
			Some((_, false, ..)) => "cell",
			Some((_, true, true, _)) => "tile",
			Some(_) => "bare",
		};
		doc.set_attr(root, "data-shape", shape);
		theme::scope_size(doc, root, self.size);
		let highlight = group.and_then(|g| g.3);
		// 只有点了有反应的卡亮起来:组里进共用高亮,单独的卡自己给底色。
		let hoverable = clickable
			&& (highlight.is_some() || doc.state::<Group>(parent).is_none());
		flag(doc, root, "data-hoverable", hoverable);
		if self.disabled {
			doc.set_attr(root, "data-disabled", true);
			doc.set_attr(root, "aria-disabled", "true");
		}
		if self.dismissible {
			let mode = if self.dismiss_on_hover { "hover" } else { "always" };
			doc.set_attr(root, "data-dismissible", mode);
		}

		let link = self.href.is_some();
		let labelled = self.label.is_some();
		let overlay = clickable.then(|| {
			let overlay = if let Some(href) = self.href {
				let mut props = Link::default().href(href);
				if let Some(label) = self.label {
					props = props.label(label);
				}
				let overlay = doc.mount_component::<Link>(root, props);
				if self.external {
					doc.set_attr(overlay, "target", "_blank");
					doc.set_attr(overlay, "rel", "noopener noreferrer");
				}
				if let Some(handler) = self.on_click {
					// 链接的点击和 Enter 都以 `LinkOpen` 报告;继续向上冒泡,由应用打开。
					doc.on_action::<LinkOpen>(overlay, move |doc, _| {
						handler(doc);
						false
					});
				}
				overlay
			} else {
				let mut props = BaseButton::default();
				if let Some(label) = self.label {
					props = props.label(label);
				}
				let overlay = doc.mount_component::<BaseButton>(root, props);
				doc.set_attr(overlay, "type", "button");
				if let Some(handler) = self.on_click {
					doc.on(overlay, EventKind::Click, move |doc, _| handler(doc));
				}
				overlay
			};
			doc.set_attr(overlay, "data-part", "overlay");
			overlay
		});

		let dismiss = self.dismissible.then(|| {
			let props = BaseButton::default().label("Dismiss");
			let dismiss = doc.mount_component::<BaseButton>(root, props);
			doc.set_attr(dismiss, "type", "button");
			doc.set_attr(dismiss, "data-part", "dismiss");
			Glyph::Close.mount(doc, dismiss);
			if let Some(handler) = self.on_dismiss {
				doc.on(dismiss, EventKind::Click, move |doc, _| handler(doc));
			}
			dismiss
		});

		doc.set_state(root, CardState {
			orientation,
			overlay,
			link,
			labelled,
			column: None,
			dismiss,
			fill: None,
			selected: false,
		});
		doc.append(parent, root);
		if hoverable && let Some(highlight) = highlight {
			highlight.add(doc, root);
		}
		set_selected(doc, root, self.selected);
		if doc.state::<Group>(parent).is_some() {
			divide(doc, parent);
		}
		root
	}
}

/// 切换持久选中:底色、半粗标题,相邻分隔线隐藏。
pub fn set_selected(doc: &mut Document, card: NodeId, selected: bool) {
	let Some(state) = doc.state_mut::<CardState>(card) else { return };
	if state.selected == selected {
		return;
	}
	state.selected = selected;
	let (overlay, link, fill) = (state.overlay, state.link, state.fill);
	flag(doc, card, "data-selected", selected);
	if let Some(overlay) = overlay.filter(|_| !link) {
		if selected {
			doc.set_attr(overlay, "aria-pressed", "true");
		} else {
			doc.remove_attr(overlay, "aria-pressed");
		}
	}
	let fill = if selected {
		let fill = doc.create(Tag::Span);
		doc.set_attr(fill, "data-part", "fill");
		doc.set_attr(fill, "aria-hidden", "true");
		let first = doc.children(card).first().copied();
		doc.insert_before(card, fill, first);
		Some(fill)
	} else {
		if let Some(fill) = fill {
			doc.remove(fill);
		}
		None
	};
	if let Some(state) = doc.state_mut::<CardState>(card) {
		state.fill = fill;
	}
	if let Some(group) = doc.parent(card) {
		divide(doc, group);
	}
}

/// 部件装到卡片上时排在关闭按钮之前(或进图片旁的列),装到别的容器上时照常追加。
fn place(doc: &mut Document, parent: NodeId, node: NodeId) {
	match doc.state::<CardState>(parent).map(|s| (s.column, s.dismiss)) {
		Some((Some(column), _)) => doc.append(column, node),
		Some((None, dismiss)) => doc.insert_before(parent, node, dismiss),
		None => doc.append(parent, node),
	}
}

fn part(doc: &mut Document, parent: NodeId, name: &'static str) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let node = doc.create(Tag::Div);
	doc.set_attr(node, "data-part", name);
	place(doc, parent, node);
	node
}

macro_rules! sections {
	($($(#[$doc:meta])* $name:ident $part:literal),+ $(,)?) => {
		$(
			$(#[$doc])*
			#[must_use = "调用 `mount` 才会显示"]
			#[derive(Clone, Copy, Debug, Default)]
			pub struct $name;

			impl $name {
				pub const fn new() -> Self {
					Self
				}

				/// 装到 `parent` 下,返回这个容器。
				pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
					part(doc, parent, $part)
				}
			}
		)+
	};
}

sections! {
	/// 头部:`CardMedia`、标题、说明与右上角的 `CardAction`。
	CardHeader "header",
	/// 头部下方的正文。
	CardContent "content",
	/// 操作区:横向卡片在行尾,其他在内容下方。
	CardFooter "footer",
	/// 固定在头部右上角、可单独点击的控件;装在 [`CardHeader`] 下。
	CardAction "action",
}

/// 标题,装在 [`CardHeader`] 下。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct CardTitle {
	text: String,
}

impl CardTitle {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let title = part(doc, parent, "title");
		let id = format!("zx-card-title-{title:?}");
		doc.set_attr(title, "id", id.clone());
		// 两层叠放:看不见的半粗副本占住宽度,换字重时不重排。
		for name in ["title-sizer", "title-text"] {
			let span = doc.create(Tag::Span);
			doc.set_attr(span, "data-part", name);
			if name == "title-sizer" {
				doc.set_attr(span, "aria-hidden", "true");
			}
			doc.set_text(span, &self.text);
			doc.append(title, span);
		}
		let overlay = doc
			.inclusive_ancestors(title)
			.find_map(|n| doc.state::<CardState>(n))
			.filter(|card| !card.labelled)
			.and_then(|card| card.overlay);
		if let Some(overlay) = overlay {
			doc.set_attr(overlay, "aria-labelledby", id);
		}
		title
	}
}

/// 弱化的说明文字,装在 [`CardHeader`] 下。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct CardDescription {
	text: String,
}

impl CardDescription {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into() }
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = part(doc, parent, "description");
		doc.set_text(node, &self.text);
		node
	}
}

/// 浅色方块里的图标,或一个、两个(连线)logo。纵向装在 [`CardHeader`] 下,横向装在卡片下。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct CardMedia {
	icon:     Option<AnyIcon>,
	logo:     Option<String>,
	second:   Option<String>,
	logo_alt: Option<String>,
	size:     f32,
	accent:   bool,
}

impl CardMedia {
	fn empty() -> Self {
		Self {
			icon:     None,
			logo:     None,
			second:   None,
			logo_alt: None,
			size:     22.0,
			accent:   false,
		}
	}

	pub fn icon(icon: impl IconSet) -> Self {
		Self { icon: Some(icon.any()), ..Self::empty() }
	}

	/// 图片地址(任何 CSS `url()` 认的地址)。
	pub fn logo(src: impl Into<String>) -> Self {
		Self { logo: Some(src.into()), ..Self::empty() }
	}

	/// 第二个 logo,与第一个连成一对。
	pub fn pair(mut self, src: impl Into<String>) -> Self {
		self.second = Some(src.into());
		self
	}

	/// 第一个 logo 的替代文字。
	pub fn logo_alt(mut self, alt: impl Into<String>) -> Self {
		self.logo_alt = Some(alt.into());
		self
	}

	/// logo 边长,默认 22。
	pub fn size(mut self, size: f32) -> Self {
		self.size = size;
		self
	}

	/// 图标方块用强调色,仅在卡片没有悬停底色时生效。
	pub fn accent(mut self, accent: bool) -> Self {
		self.accent = accent;
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let media = part(doc, parent, "media");
		let Some(first) = self.logo else {
			doc.set_attr(media, "data-kind", "icon");
			flag(doc, media, "data-accent", self.accent);
			if let Some(icon) = self.icon {
				IconHandle::mount(icon, doc, media);
			}
			return media;
		};
		doc.set_attr(media, "data-kind", "logo");
		logo(doc, media, &first, self.logo_alt.as_deref(), self.size);
		if let Some(second) = self.second {
			let link = doc.create(Tag::Span);
			doc.set_attr(link, "data-part", "link");
			doc.set_attr(link, "aria-hidden", "true");
			doc.append(media, link);
			logo(doc, media, &second, None, self.size);
		}
		media
	}
}

fn logo(doc: &mut Document, media: NodeId, src: &str, alt: Option<&str>, size: f32) {
	let node = image(doc, "logo", src, alt);
	doc.style(node).set(Property::Width, size).set(Property::Height, size);
	doc.append(media, node);
}

/// 图片画成背景:框架的 `<img>` 不加载地址,CSS `url()` 才会。
fn image(doc: &mut Document, name: &'static str, src: &str, alt: Option<&str>) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_attr(node, "data-part", name);
	let mut url = String::with_capacity(src.len() + 7);
	url.push_str("url(\"");
	for c in src.chars() {
		match c {
			'"' | '\\' => {
				url.push('\\');
				url.push(c);
			},
			'\n' | '\r' => {},
			_ => url.push(c),
		}
	}
	url.push_str("\")");
	doc.style(node).text(Property::BackgroundImage, &url);
	match alt.filter(|alt| !alt.is_empty()) {
		Some(alt) => {
			doc.set_attr(node, "role", "img");
			doc.set_attr(node, "aria-label", alt.to_owned());
		},
		None => doc.set_attr(node, "aria-hidden", "true"),
	}
	node
}

/// 图片:纵向卡片顶部 16:9 的横幅,横向卡片起始侧 160px 的方图。装在卡片下。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct CardImage {
	src: String,
	alt: Option<String>,
}

impl CardImage {
	/// 图片地址(任何 CSS `url()` 认的地址)。
	pub fn new(src: impl Into<String>) -> Self {
		Self { src: src.into(), alt: None }
	}

	pub fn alt(mut self, alt: impl Into<String>) -> Self {
		self.alt = Some(alt.into());
		self
	}

	pub fn mount(self, doc: &mut Document, card: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let node = image(doc, "image", &self.src, self.alt.as_deref());
		let Some(state) = doc.state::<CardState>(card) else {
			doc.append(card, node);
			return node;
		};
		let (inline, column, dismiss, overlay, fill) = (
			state.orientation == CardOrientation::Inline,
			state.column,
			state.dismiss,
			state.overlay,
			state.fill,
		);
		doc.set_attr(card, "data-image", true);
		if !inline {
			place(doc, card, node);
			return node;
		}
		let column = column.unwrap_or_else(|| {
			let column = doc.create(Tag::Div);
			doc.set_attr(column, "data-part", "column");
			// 图片之前写下的部件也进这一列。
			let parts: Vec<NodeId> = doc
				.children(card)
				.iter()
				.copied()
				.filter(|&n| Some(n) != dismiss && Some(n) != overlay && Some(n) != fill)
				.collect();
			for part in parts {
				doc.append(column, part);
			}
			doc.insert_before(card, column, dismiss);
			if let Some(state) = doc.state_mut::<CardState>(card) {
				state.column = Some(column);
			}
			column
		});
		doc.insert_before(card, node, Some(column));
		node
	}
}

/// 图标加标题与说明的一行,装在 [`CardContent`] 下。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CardFeature {
	icon:        Option<AnyIcon>,
	title:       String,
	description: String,
}

impl CardFeature {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = title.into();
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = description.into();
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let feature = part(doc, parent, "feature");
		if let Some(icon) = self.icon {
			let slot = span(doc, feature, "feature-icon");
			doc.set_attr(slot, "aria-hidden", "true");
			IconHandle::mount(icon, doc, slot);
		}
		let text = span(doc, feature, "feature-text");
		let title = span(doc, text, "feature-title");
		doc.set_text(title, &self.title);
		let description = span(doc, text, "feature-description");
		doc.set_text(description, &self.description);
		feature
	}
}

fn span(doc: &mut Document, parent: NodeId, name: &'static str) -> NodeId {
	let node = doc.create(Tag::Span);
	doc.set_attr(node, "data-part", name);
	doc.append(parent, node);
	node
}

/// 卡内按钮,装在 [`CardFooter`] 下(也可单独用)。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CardButton {
	text:          String,
	variant:       CardButtonVariant,
	href:          Option<String>,
	external:      bool,
	icon:          Option<AnyIcon>,
	icon_position: Option<CardIconPosition>,
	disabled:      bool,
	on_click:      Option<Handler>,
}

impl CardButton {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	pub fn variant(mut self, variant: CardButtonVariant) -> Self {
		self.variant = variant;
		self
	}

	/// 有值时渲染为链接。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	/// 新标签页打开,并追加外链箭头。
	pub fn external(mut self, external: bool) -> Self {
		self.external = external;
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 默认:`external` 时在末端,否则起始侧。
	pub fn icon_position(mut self, position: CardIconPosition) -> Self {
		self.icon_position = Some(position);
		self
	}

	/// 链接形式忽略它:要禁用就不要给 `href`。
	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 点击、Enter 或 Space(链接只有前两个)时调用。
	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let link = self.href.is_some();
		let root = if let Some(href) = self.href {
			let root = doc.mount_component::<Link>(parent, Link::default().href(href));
			if self.external {
				doc.set_attr(root, "target", "_blank");
				doc.set_attr(root, "rel", "noopener noreferrer");
			}
			root
		} else {
			let props = BaseButton::default().disabled(self.disabled);
			let root = doc.mount_component::<BaseButton>(parent, props);
			doc.set_attr(root, "type", "button");
			root
		};
		doc.add_class(root, "zx-card-button");
		doc.set_attr(root, "data-variant", self.variant.as_str());

		let side = self.icon.map(|_| {
			self.icon_position.unwrap_or(if self.external {
				CardIconPosition::End
			} else {
				CardIconPosition::Start
			})
		});
		let icon = |doc: &mut Document, at| {
			if let Some(icon) = self.icon.filter(|_| side == Some(at)) {
				let slot = span(doc, root, "icon");
				doc.set_attr(slot, "aria-hidden", "true");
				IconHandle::mount(icon, doc, slot);
			}
		};
		icon(doc, CardIconPosition::Start);
		let label = span(doc, root, "label");
		doc.set_text(label, &self.text);
		icon(doc, CardIconPosition::End);
		if self.external {
			let slot = span(doc, root, "external");
			doc.set_attr(slot, "aria-hidden", "true");
			Glyph::ArrowRight.mount(doc, slot);
		}

		press::attach(doc, root);
		if let Some(handler) = self.on_click {
			if link {
				doc.on_action::<LinkOpen>(root, move |doc, _| {
					handler(doc);
					false
				});
			} else {
				doc.on(root, EventKind::Click, move |doc, _| handler(doc));
			}
		}
		root
	}
}
