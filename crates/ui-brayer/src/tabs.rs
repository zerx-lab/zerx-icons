//! 标签页,行为见 `components/tabs/craft.md`。
//!
//! 语义、roving tabindex 与手动激活来自 `brayer::base` 的 `Tabs`;按顺序装 [`Tabs`]、其中的
//! [`TabsList`]、列表里的 [`TabsItem`] 与各自的 [`TabsPanel`]。

use std::rc::Rc;

use brayer::{
	base::{Tab, TabList, TabPanel, Tabs as BaseTabs, TabsChange},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, EventKind, Key, NodeId, Sheet, Tag, css::Property},
};

use crate::{
	choice::{self, FocusRing},
	primitives::{Highlight, Indicator, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("tabs.css");

/// 项间距。
const GAP: f32 = 2.0;
/// 溢出时两端渐隐的宽度,与样式里的 `scroll-padding` 一致。
const FADE: f32 = 32.0;

type Change = Rc<dyn Fn(&mut Document, &str)>;

/// 状态根。自身不占布局。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Tabs {
	value:         Option<String>,
	default_value: String,
	active_label:  bool,
	size:          Option<Size>,
	on_change:     Option<Change>,
}

impl Tabs {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的选中值,与 [`Tabs::on_change`] 配合。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	/// 非受控时初始选中的值;不设时选第一个。
	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	/// 只有选中的 tab 显示文字,其他只显示图标。
	pub fn active_label(mut self, active_label: bool) -> Self {
		self.active_label = active_label;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 点击、Enter 或 Space 选中另一个 tab 时调用。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let mut props = BaseTabs::default().manual(true).default_value(self.default_value);
		if let Some(value) = &self.value {
			props = props.value(value.clone());
		}
		let root = doc.mount_component::<BaseTabs>(parent, props);
		doc.add_class(root, "zx-tabs");
		if let Some(size) = self.size {
			theme::scope_size(doc, root, Some(size));
		}
		let counter = &mut doc.ext::<Counter>().0;
		*counter += 1;
		let prefix = format!("zx-tabs-{counter}");
		doc.set_state(root, Root {
			prefix,
			active_label: self.active_label,
			controlled: self.value.is_some(),
			on_change: self.on_change,
			items: Vec::new(),
			lists: Vec::new(),
		});
		doc.on_action::<TabsChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			let Some(state) = doc.state::<Root>(root) else {
				return true;
			};
			let on_change = state.on_change.clone();
			if !state.controlled {
				sync(doc, root);
			}
			if let Some(handler) = on_change {
				handler(doc, &change.value);
			}
			true
		});
		root
	}
}

#[derive(Default)]
struct Counter(u32);

struct Root {
	prefix:       String,
	active_label: bool,
	controlled:   bool,
	on_change:    Option<Change>,
	items:        Vec<Item>,
	lists:        Vec<NodeId>,
}

#[derive(Clone)]
struct Item {
	node:  NodeId,
	value: String,
	label: String,
	list:  NodeId,
	/// 文字的裁切层与文字本身。
	wrap:  NodeId,
	text:  NodeId,
	/// 图标槽;没有图标的 tab 始终显示文字。
	icon:  Option<NodeId>,
}

#[derive(Clone)]
struct List {
	tabs:      NodeId,
	highlight: Highlight,
	indicator: Indicator,
	ring:      FocusRing,
}

/// 当前选中的值。
pub fn value_of(doc: &Document, tabs: NodeId) -> String {
	BaseTabs::value_of(doc, tabs).unwrap_or_default().to_owned()
}

/// 改选中值;受控时父级用它把新值写回来。
pub fn set_value(doc: &mut Document, tabs: NodeId, value: &str) {
	let Some(controlled) = doc.state::<Root>(tabs).map(|state| state.controlled) else {
		return;
	};
	doc.patch_component::<BaseTabs>(tabs, BaseTabs::default().manual(true).value(value));
	// 非受控时给一次值之后仍由自己保存。
	if !controlled {
		doc.patch_component::<BaseTabs>(tabs, BaseTabs::default().manual(true));
	}
	sync(doc, tabs);
}

fn root_of(doc: &Document, node: NodeId) -> NodeId {
	doc.inclusive_ancestors(node)
		.find(|&n| doc.state::<Root>(n).is_some())
		.expect("a tabs list and its panels need Tabs around them")
}

/// 一组 tab 按钮。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct TabsList {
	label: Option<String>,
}

impl TabsList {
	pub fn new() -> Self {
		Self::default()
	}

	/// 列表的可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 装到 `parent` 下,`parent` 要在某个 [`Tabs`] 里。返回 `role="tablist"` 的元素。
	///
	/// # Panics
	/// 外层没有 [`Tabs`] 时。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let tabs = root_of(doc, parent);
		let mut props = TabList::default();
		if let Some(label) = self.label {
			props = props.label(label);
		}
		let list = doc.mount_component::<TabList>(parent, props);
		doc.add_class(list, "zx-tabs-list");
		let active_label = doc.state::<Root>(tabs).is_some_and(|s| s.active_label);
		if active_label {
			doc.set_attr(list, "data-active-label", true);
		}

		// 悬停药丸不横穿选中项;选中药丸画在它下面。
		let highlight = Highlight::attach(doc, list);
		highlight.add_class(doc, "zx-tabs-highlight");
		let mut indicator = Indicator::attach(doc, list);
		if active_label {
			indicator = indicator.measure_with(move |doc, item| folded_rect(doc, tabs, list, item));
		}
		let ring = FocusRing::attach(doc, list);
		doc.set_state(list, List { tabs, highlight, indicator, ring });
		if let Some(state) = doc.state_mut::<Root>(tabs) {
			state.lists.push(list);
		}

		// 基础组件的左右键不看文字方向。
		doc.on_capture(list, EventKind::KeyDown, move |doc, ev| {
			if choice::is_rtl(doc, list) {
				ev.key = match ev.key {
					Some(Key::Left) => Some(Key::Right),
					Some(Key::Right) => Some(Key::Left),
					other => other,
				};
			}
		});
		doc.on(list, EventKind::Scroll, move |doc, _| fade_edges(doc, list));
		resize::watch(doc, list, move |doc| fade_edges(doc, list));
		list
	}
}

/// 一个 tab。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct TabsItem {
	value: String,
	label: String,
	icon:  Option<AnyIcon>,
}

impl TabsItem {
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), icon: None }
	}

	/// 文字前的图标。
	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	/// 装进 [`TabsList`],返回 `role="tab"` 的按钮。
	///
	/// # Panics
	/// `list` 不是 [`TabsList`] 挂载出的元素时。
	pub fn mount(self, doc: &mut Document, list: NodeId) -> NodeId {
		let parts = doc.state::<List>(list).expect("a tab needs a TabsList").clone();
		let tabs = parts.tabs;
		let node = doc.mount_component::<Tab>(list, Tab::default().value(self.value.clone()));
		doc.add_class(node, "zx-tab");
		let icon = self.icon.map(|icon| {
			let slot = doc.create(Tag::Span);
			doc.set_attr(slot, "data-part", "icon");
			doc.set_attr(slot, "aria-hidden", "true");
			doc.append(node, slot);
			IconHandle::mount(icon, doc, slot);
			slot
		});
		let wrap = doc.create(Tag::Span);
		doc.set_attr(wrap, "data-part", "label");
		doc.append(node, wrap);
		let text = choice::stacked_text(doc, wrap, &self.label);

		let prefix = doc.state::<Root>(tabs).map(|s| s.prefix.clone()).unwrap_or_default();
		let key = id_key(&self.value);
		doc.set_attr(node, "id", format!("{prefix}-tab-{key}"));
		doc.set_attr(node, "aria-controls", format!("{prefix}-panel-{key}"));
		if let Some(state) = doc.state_mut::<Root>(tabs) {
			state.items.push(Item {
				node,
				value: self.value,
				label: self.label,
				list,
				wrap,
				text,
				icon,
			});
		}
		parts.highlight.add(doc, node);
		parts.ring.add(doc, node);
		resize::watch(doc, text, move |doc| fold(doc, tabs, node));
		sync(doc, tabs);
		node
	}
}

/// 一个 tab 对应的面板,未选中时隐藏。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct TabsPanel {
	value: String,
}

impl TabsPanel {
	pub fn new(value: impl Into<String>) -> Self {
		Self { value: value.into() }
	}

	/// 装到 `parent` 下,`parent` 要在某个 [`Tabs`] 里。内容装进返回的元素。
	///
	/// # Panics
	/// 外层没有 [`Tabs`] 时。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let tabs = root_of(doc, parent);
		let panel = doc.mount_component::<TabPanel>(parent, TabPanel::default().value(self.value.clone()));
		doc.add_class(panel, "zx-tabs-panel");
		doc.set_attr(panel, "tabindex", "-1");
		let prefix = doc.state::<Root>(tabs).map(|s| s.prefix.clone()).unwrap_or_default();
		let key = id_key(&self.value);
		doc.set_attr(panel, "id", format!("{prefix}-panel-{key}"));
		doc.set_attr(panel, "aria-labelledby", format!("{prefix}-tab-{key}"));
		panel
	}
}

/// `aria-controls` 按空格分隔多个 id,值里的空白要换掉。
fn id_key(value: &str) -> String {
	value.replace(char::is_whitespace, "-")
}

/// 把选中值写到指示器、悬停高亮与各项的文字上。
fn sync(doc: &mut Document, tabs: NodeId) {
	let value = value_of(doc, tabs);
	let Some(state) = doc.state::<Root>(tabs) else {
		return;
	};
	let lists = state.lists.clone();
	let items = state.items.clone();
	for list in lists {
		let Some(parts) = doc.state::<List>(list).cloned() else {
			continue;
		};
		let selected = items
			.iter()
			.find(|item| item.list == list && item.value == value)
			.map(|item| item.node);
		parts.indicator.select(doc, selected);
		// 指针下的 tab 刚被选中:悬停药丸让给选中药丸。
		if selected.is_some() && parts.highlight.active() == selected {
			parts.highlight.clear(doc);
		}
	}
	for item in items {
		fold(doc, tabs, item.node);
	}
}

/// `activeLabel`:未选中且有图标的 tab 把文字收到 0。
fn fold(doc: &mut Document, tabs: NodeId, node: NodeId) {
	let value = value_of(doc, tabs);
	let Some(state) = doc.state::<Root>(tabs) else {
		return;
	};
	let Some(item) = state.items.iter().find(|item| item.node == node) else {
		return;
	};
	if !state.active_label || item.icon.is_none() {
		return;
	}
	let (open, wrap, text) = (item.value == value, item.wrap, item.text);
	let label = item.label.clone();
	doc.set_attr(wrap, "data-state", if open { "open" } else { "closed" });
	if open {
		doc.remove_attr(node, "aria-label");
		// 目标必须是实测的布局宽;量到之前留给样式的 `auto`,挂载时不播动画。
		let zoom = doc.current_zoom(text);
		let width = doc.box_size(text).w / zoom;
		if width > 0.0 {
			doc.style(wrap).set(Property::Width, width);
		}
	} else {
		doc.set_attr(node, "aria-label", label);
		doc.style(wrap).set(Property::Width, 0.0);
	}
}

/// 收展完成后 `item` 的矩形。指示器直接滑向它,不逐帧追正在变宽的按钮。
fn folded_rect(
	doc: &Document,
	tabs: NodeId,
	list: NodeId,
	selected: NodeId,
) -> Option<(f32, f32, f32, f32)> {
	let state = doc.state::<Root>(tabs)?;
	let inset = match theme::size_of(doc, list) {
		Size::Default => 8.0,
		Size::Compact => 6.0,
	};
	let width = |item: &Item| {
		let Some(icon) = item.icon else {
			return doc.box_size(item.node).w;
		};
		let style = &doc.node(item.node).style().computed;
		let pad = style.px(Property::PaddingLeft, 0.0) + style.px(Property::PaddingRight, 0.0);
		let text = if item.node == selected { inset + doc.box_size(item.text).w } else { 0.0 };
		pad + doc.box_size(icon).w + text
	};
	let items: Vec<&Item> = state.items.iter().filter(|item| item.list == list).collect();
	let at = items.iter().position(|item| item.node == selected)?;
	let size = doc.box_size(selected);
	let own = width(items[at]);
	if size.h <= 0.0 || own <= 0.0 {
		return None;
	}
	let before: f32 = items[..at].iter().map(|item| width(item) + GAP).sum();
	let first = items.first()?.node;
	let start = doc.offset_in(first, list);
	let x = if choice::is_rtl(doc, list) {
		start.x + doc.box_size(first).w - before - own
	} else {
		start.x + before
	};
	Some((x, doc.offset_in(selected, list).y, own, size.h))
}

/// 还能滚动的一侧做渐隐,到头的一侧保持清晰。
fn fade_edges(doc: &mut Document, list: NodeId) {
	let max = doc.max_scroll(list).x;
	let offset = doc.node(list).scroll.x.abs();
	let start = 1.0 - (offset / FADE).clamp(0.0, 1.0);
	let end = 1.0 - ((max - offset) / FADE).clamp(0.0, 1.0);
	let direction = if choice::is_rtl(doc, list) { "to left" } else { "to right" };
	let mut style = doc.style(list);
	if start >= 1.0 && end >= 1.0 {
		style.clear(Property::MaskImage);
	} else {
		let mask = format!(
			"linear-gradient({direction}, rgb(0 0 0 / {start}), #000 {FADE}px, \
			 #000 calc(100% - {FADE}px), rgb(0 0 0 / {end}))"
		);
		style.text(Property::MaskImage, &mask);
	}
}
