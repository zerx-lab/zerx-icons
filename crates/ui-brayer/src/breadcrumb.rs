//! 面包屑,行为见 `components/breadcrumb/craft.md`。
//!
//! 按顺序装 [`Breadcrumb`]、其中的 [`BreadcrumbList`]、每步一个 [`BreadcrumbItem`],项里放
//! [`BreadcrumbLink`]、[`BreadcrumbButton`] 或 [`BreadcrumbPage`]。开菜单的步骤先装
//! `DropdownMenu`,把按钮装在菜单根下。

use std::rc::Rc;

use brayer::{
	base::{Button as BaseButton, Link, LinkOpen},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag},
};

use crate::{
	glyphs::Glyph,
	measure,
	primitives::{Highlight, resize},
	theme::{self, Size},
	tooltip::{self, Tooltip, TooltipSide},
};

const SHEET: Sheet = sheet!("breadcrumb.css");

/// 步骤菜单的弹层加这个类,宽度随内容(Web 版的 `BREADCRUMB_MENU`)。
pub const BREADCRUMB_MENU: &str = "zx-breadcrumb-menu";

/// 还没画过省略号时按它估宽。
const ELLIPSIS_WIDTH: f32 = 44.0;

/// 步骤之间的分隔符。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BreadcrumbSeparator {
	/// chevron,开菜单的步骤上会转向下。
	#[default]
	Chevron,
	/// 换成一段文字,如 `/`,不旋转。
	Text(String),
	/// 不画分隔符。
	None,
}

/// 整条面包屑:`<nav>` 与共用的悬停高亮。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct Breadcrumb {
	label:     String,
	size:      Option<Size>,
	separator: BreadcrumbSeparator,
}

impl Default for Breadcrumb {
	fn default() -> Self {
		Self {
			label:     "Breadcrumb".to_owned(),
			size:      None,
			separator: BreadcrumbSeparator::Chevron,
		}
	}
}

impl Breadcrumb {
	pub fn new() -> Self {
		Self::default()
	}

	/// 可访问名称,默认 `Breadcrumb`。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = label.into();
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn separator(mut self, separator: BreadcrumbSeparator) -> Self {
		self.separator = separator;
		self
	}

	/// 装到 `parent` 下,返回 `<nav>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let nav = doc.create(Tag::Nav);
		doc.add_class(nav, "zx-breadcrumb");
		doc.set_attr(nav, "aria-label", self.label);
		if self.separator == BreadcrumbSeparator::None {
			doc.set_attr(nav, "data-separator", "none");
		}
		if let Some(size) = self.size {
			theme::scope_size(doc, nav, Some(size));
		}
		doc.append(parent, nav);
		// 当前页带 `aria-disabled` 但同样要亮;禁用的按钮有原生 `disabled`,仍不亮。
		let highlight = Highlight::attach(doc, nav).include_aria_disabled();
		doc.set_state(nav, Root { separator: self.separator, highlight });
		nav
	}
}

struct Root {
	separator: BreadcrumbSeparator,
	highlight: Highlight,
}

type OnHidden = Rc<dyn Fn(&mut Document, usize)>;

/// 步骤列表,单行不换行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct BreadcrumbList {
	count:     Option<usize>,
	on_hidden: Option<OnHidden>,
}

impl BreadcrumbList {
	pub fn new() -> Self {
		Self::default()
	}

	/// 溢出折叠:`count` 是完整路径的步数(含当前页)。应当隐藏的步数变化时调用 `on_change`,
	/// 由它按新的步数重建列表:第 0 步、一个省略号(代表第 1 到 `hidden` 步)、其余步骤。
	pub fn collapse(
		mut self,
		count: usize,
		on_change: impl Fn(&mut Document, usize) + 'static,
	) -> Self {
		self.count = Some(count);
		self.on_hidden = Some(Rc::new(on_change));
		self
	}

	/// 装到 `nav`([`Breadcrumb::mount`] 的返回值)下,返回 `<ol>`。
	pub fn mount(self, doc: &mut Document, nav: NodeId) -> NodeId {
		let list = doc.create(Tag::Ol);
		doc.add_class(list, "zx-breadcrumb-list");
		doc.append(nav, list);
		doc.set_state(list, List {
			nav,
			count: self.count,
			on_hidden: self.on_hidden,
			widths: Vec::new(),
			ellipsis: ELLIPSIS_WIDTH,
			reported: 0,
			scheduled: false,
		});
		if self.count.is_some() {
			resize::watch(doc, nav, move |doc| schedule(doc, list));
			schedule(doc, list);
		}
		list
	}
}

struct List {
	nav:       NodeId,
	count:     Option<usize>,
	on_hidden: Option<OnHidden>,
	/// 每步的宽度按下标记着:藏起来的步骤用上次显示时的值,放得下就立即回来。
	widths:    Vec<f32>,
	ellipsis:  f32,
	reported:  usize,
	scheduled: bool,
}

/// 绘制前量一次。
fn schedule(doc: &mut Document, list: NodeId) {
	let Some(state) = doc.state_mut::<List>(list) else {
		return;
	};
	if state.count.is_none() || state.scheduled {
		return;
	}
	state.scheduled = true;
	doc.after_layout(list, move |doc| measure(doc, list));
}

fn measure(doc: &mut Document, list: NodeId) {
	let Some(state) = doc.state_mut::<List>(list) else {
		return;
	};
	state.scheduled = false;
	let (nav, Some(total), ellipsis) = (state.nav, state.count, state.ellipsis) else {
		return;
	};
	let available = doc.client_size(nav).w;
	if available <= 0.0 {
		return;
	}
	let items: Vec<NodeId> = doc
		.children(list)
		.iter()
		.copied()
		.filter(|&n| doc.state::<Item>(n).is_some())
		.collect();
	let at = items.iter().position(|&n| doc.state::<Item>(n).is_some_and(|i| i.ellipsis));
	let mut measured = Vec::with_capacity(items.len());
	let mut ellipsis = ellipsis;
	for (index, &item) in items.iter().enumerate() {
		let width = doc.box_size(item).w;
		if at == Some(index) {
			ellipsis = width;
			continue;
		}
		// 省略号之后的项从末尾倒数出它是第几步。
		let step = match at {
			Some(at) if index > at => total.saturating_sub(items.len() - index),
			_ => index,
		};
		// 当前页是唯一会被挤扁的,把截掉的部分加回去。
		let current = doc.state::<Item>(item).and_then(|i| i.current);
		let cut = current.map_or(0.0, |label| {
			(measure::natural_width(doc, label) - doc.box_size(label).w).max(0.0)
		});
		measured.push((step, width + cut));
	}
	let Some(state) = doc.state_mut::<List>(list) else {
		return;
	};
	state.ellipsis = ellipsis;
	state.widths.resize(total, 0.0);
	for (step, width) in measured {
		if let Some(slot) = state.widths.get_mut(step) {
			*slot = width;
		}
	}
	let mut sum: f32 = state.widths.iter().sum();
	let mut hidden = 0;
	if sum > available + 0.5 {
		sum += ellipsis;
		let mut step = 1;
		while step + 2 <= total.saturating_sub(1) && sum > available + 0.5 {
			sum -= state.widths[step];
			hidden += 1;
			step += 1;
		}
	}
	if hidden == state.reported {
		return;
	}
	state.reported = hidden;
	if let Some(handler) = state.on_hidden.clone() {
		handler(doc, hidden);
	}
}

/// 一步。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct BreadcrumbItem;

impl BreadcrumbItem {
	pub fn new() -> Self {
		Self
	}

	/// 装到 `list` 下,返回 `<li>`。
	pub fn mount(self, doc: &mut Document, list: NodeId) -> NodeId {
		let item = doc.create(Tag::Li);
		doc.add_class(item, "zx-breadcrumb-item");
		doc.append(list, item);
		doc.set_state(item, Item { ellipsis: false, current: None });
		schedule(doc, list);
		item
	}
}

struct Item {
	ellipsis: bool,
	/// 当前页的文字,量折叠时要把被截掉的宽度加回去。
	current:  Option<NodeId>,
}

/// crumb 的共同部分。
struct Crumb {
	/// 可截断的文字部件。
	label: Option<NodeId>,
}

fn icon_part(doc: &mut Document, crumb: NodeId, icon: AnyIcon) {
	let slot = doc.create(Tag::Span);
	doc.add_class(slot, "zx-crumb-icon");
	doc.set_attr(slot, "aria-hidden", "true");
	doc.append(crumb, slot);
	IconHandle::mount(icon, doc, slot);
}

/// 图标、文字、分隔符,并登记到整条的高亮;有文字的被截断时用气泡显示全名。
fn finish(doc: &mut Document, crumb: NodeId, icon: Option<AnyIcon>, text: &str) -> Option<NodeId> {
	doc.add_class(crumb, "zx-crumb");
	if let Some(icon) = icon {
		icon_part(doc, crumb, icon);
	}
	let label = (!text.is_empty()).then(|| {
		let label = doc.create(Tag::Span);
		doc.add_class(label, "zx-crumb-label");
		doc.set_text(label, text);
		doc.append(crumb, label);
		label
	});
	separator(doc, crumb);
	doc.set_state(crumb, Crumb { label });
	let root = doc.ancestors(crumb).find_map(|n| {
		doc.state::<Root>(n).map(|root| root.highlight.clone())
	});
	if let Some(highlight) = root {
		highlight.add(doc, crumb);
	}
	if let Some(label) = label {
		for kind in [EventKind::PointerEnter, EventKind::Focus] {
			// 指针进入或聚焦的那一刻读一次;自己的菜单开着时不叠气泡。
			doc.on(crumb, kind, move |doc, _| {
				let expanded = doc
					.attr(crumb, "aria-expanded")
					.and_then(|v| v.text())
					.is_some_and(|v| v == "true");
				let cut = !expanded && measure::is_cut(doc, label);
				tooltip::set_open(doc, crumb, (!cut).then_some(false));
			});
		}
		Tooltip::new(text)
			.side(TooltipSide::Bottom)
			.open(false)
			.on_open_change(move |doc, open| {
				// 悬停打开菜单比气泡快:菜单开着时气泡收回。
				let expanded = doc
					.attr(crumb, "aria-expanded")
					.and_then(|v| v.text())
					.is_some_and(|v| v == "true");
				if open && expanded {
					tooltip::set_open(doc, crumb, Some(false));
				}
			})
			.attach(doc, crumb);
	}
	label
}

fn separator(doc: &mut Document, crumb: NodeId) {
	let Some(kind) = doc
		.ancestors(crumb)
		.find_map(|n| doc.state::<Root>(n).map(|root| root.separator.clone()))
	else {
		return;
	};
	if kind == BreadcrumbSeparator::None {
		return;
	}
	let node = doc.create(Tag::Span);
	doc.add_class(node, "zx-crumb-separator");
	doc.set_attr(node, "aria-hidden", "true");
	doc.append(crumb, node);
	if let BreadcrumbSeparator::Text(text) = kind {
		doc.set_text(node, &text);
	} else {
		doc.set_attr(node, "data-chevron", true);
		Glyph::ChevronRight.mount(doc, node);
	}
}

/// crumb 所在的项;菜单根等包装层不算。
fn item_of(doc: &Document, crumb: NodeId) -> Option<NodeId> {
	doc.ancestors(crumb).find(|&n| doc.state::<Item>(n).is_some())
}

/// 换一个 crumb 的文字,例如在步骤菜单里换了一步。
pub fn set_text(doc: &mut Document, crumb: NodeId, text: &str) {
	let Some(label) = doc.state::<Crumb>(crumb).and_then(|c| c.label) else {
		return;
	};
	doc.set_text(label, text);
	if let Some(list) = item_of(doc, crumb).and_then(|item| doc.parent(item)) {
		schedule(doc, list);
	}
}

type Click = Rc<dyn Fn(&mut Document)>;

/// 链接步骤。打开地址由应用处理 `brayer::base::LinkOpen`。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct BreadcrumbLink {
	text:     String,
	href:     String,
	icon:     Option<AnyIcon>,
	label:    Option<String>,
	on_click: Option<Click>,
}

impl BreadcrumbLink {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = href.into();
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 可访问名称,只有图标的链接要给。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 跟随链接时调用;打开地址仍由应用处理 `LinkOpen`。
	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 装到 `item` 下,返回 `<a>`。
	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let mut props = Link::default().href(self.href);
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let link = doc.mount_component::<Link>(item, props);
		finish(doc, link, self.icon, &self.text);
		if let Some(handler) = self.on_click {
			doc.on_action::<LinkOpen>(link, move |doc, _| {
				handler(doc);
				false
			});
		}
		link
	}
}

/// 按钮步骤:开菜单或就地展开。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct BreadcrumbButton {
	text:     String,
	icon:     Option<AnyIcon>,
	label:    Option<String>,
	ellipsis: bool,
	disabled: bool,
	on_click: Option<Click>,
}

impl BreadcrumbButton {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	/// 代表折叠起来的中间步骤的省略号;名称默认 `Show hidden steps`。
	pub fn ellipsis() -> Self {
		Self { ellipsis: true, ..Self::default() }
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent`(项,或项里的菜单根)下,返回 `<button>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let mut props = BaseButton::default().disabled(self.disabled);
		let label =
			self.label.or_else(|| self.ellipsis.then(|| "Show hidden steps".to_owned()));
		if let Some(label) = label {
			props = props.label(label);
		}
		let button = doc.mount_component::<BaseButton>(parent, props);
		doc.set_attr(button, "type", "button");
		if self.ellipsis {
			if let Some(item) = item_of(doc, button)
				&& let Some(state) = doc.state_mut::<Item>(item)
			{
				state.ellipsis = true;
			}
			let mark = doc.create(Tag::Span);
			doc.add_class(mark, "zx-crumb-ellipsis");
			doc.append(button, mark);
			Glyph::Dots.mount(doc, mark);
			let more = doc.create(Tag::Span);
			doc.add_class(more, "zx-crumb-sr");
			doc.set_text(more, "More");
			doc.append(mark, more);
		}
		finish(doc, button, self.icon, &self.text);
		// 装在菜单根里时记下触发器宽度,菜单的最小宽度是它和 8rem 中较大者。
		if item_of(doc, button) != Some(parent) {
			resize::watch(doc, button, move |doc| {
				let width = format!("{}px", doc.box_size(button).w);
				doc.style(parent).var("--zx-crumb-anchor", &width);
			});
		}
		if let Some(handler) = self.on_click {
			doc.on(button, EventKind::Click, move |doc, _| handler(doc));
		}
		button
	}
}

/// 当前页:不可点、不可聚焦。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct BreadcrumbPage {
	text: String,
	icon: Option<AnyIcon>,
}

impl BreadcrumbPage {
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), icon: None }
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 装到 `item` 下,返回元素。
	pub fn mount(self, doc: &mut Document, item: NodeId) -> NodeId {
		let page = doc.create(Tag::Span);
		doc.add_class(page, "zx-crumb-page");
		doc.set_attr(page, "role", "link");
		doc.set_attr(page, "aria-disabled", "true");
		doc.set_attr(page, "aria-current", "page");
		doc.append(item, page);
		// 只有当前页所在的项收缩,在原地截断。
		doc.add_class(item, "zx-breadcrumb-current");
		let label = finish(doc, page, self.icon, &self.text);
		if let Some(state) = doc.state_mut::<Item>(item) {
			state.current = label;
		}
		page
	}
}
