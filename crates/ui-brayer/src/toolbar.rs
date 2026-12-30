//! 工具栏,行为见 `components/toolbar/craft.md`。
//!
//! 项是 ghost [`Button`]:先装 [`Toolbar`],再往里装 [`ToolbarButton`]、[`ToolbarToggle`]、
//! [`ToolbarGroup`] 与 [`ToolbarSeparator`]。整条只有一个 Tab 停靠点,方向键在项之间移动;
//! `brayer::base` 的 `ToggleGroup` 按组各设停靠点,这里不能用它。

use std::rc::Rc;

use brayer::{
	icons::{AnyIcon, IconSet},
	sheet,
	ui::{Document, Event, EventKind, Key, NodeId, Sheet, Tag},
};

use crate::{
	button::{self, Button, ButtonVariant},
	choice,
	kbd::Keys,
	primitives::Highlight,
	theme::{self, Size},
	tooltip::{self, Tooltip, TooltipGroup, TooltipSide},
};

const SHEET: Sheet = sheet!("toolbar.css");

/// 工具栏与组的排列方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarOrientation {
	#[default]
	Horizontal,
	Vertical,
}

impl ToolbarOrientation {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Horizontal => "horizontal",
			Self::Vertical => "vertical",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"horizontal" => Some(Self::Horizontal),
			"vertical" => Some(Self::Vertical),
			_ => None,
		}
	}
}

/// 外框样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarVariant {
	#[default]
	Outline,
	/// 不画框、无内边距,用在别的表面里。
	Ghost,
}

impl ToolbarVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Outline => "outline",
			Self::Ghost => "ghost",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"outline" => Some(Self::Outline),
			"ghost" => Some(Self::Ghost),
			_ => None,
		}
	}
}

/// 组里开关的关系。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarGroupType {
	/// 恰好保持一个选中值,点已选项不取消。
	Single,
	Multiple,
}

/// 工具栏。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct Toolbar {
	label:        String,
	orientation:  ToolbarOrientation,
	variant:      ToolbarVariant,
	loop_focus:   bool,
	size:         Option<Size>,
	tooltip_side: Option<TooltipSide>,
}

impl Toolbar {
	/// `label` 是可访问名称。
	pub fn new(label: impl Into<String>) -> Self {
		Self {
			label:        label.into(),
			orientation:  ToolbarOrientation::Horizontal,
			variant:      ToolbarVariant::Outline,
			loop_focus:   true,
			size:         None,
			tooltip_side: None,
		}
	}

	pub fn orientation(mut self, orientation: ToolbarOrientation) -> Self {
		self.orientation = orientation;
		self
	}

	pub fn variant(mut self, variant: ToolbarVariant) -> Self {
		self.variant = variant;
		self
	}

	/// 方向键在两端是否首尾相接,默认是。
	pub fn loop_focus(mut self, loop_focus: bool) -> Self {
		self.loop_focus = loop_focus;
		self
	}

	/// 固定全部项的尺寸档;不设时跟随外层。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 全部气泡所在的一侧,默认横向在上、纵向在右。
	pub fn tooltip_side(mut self, side: TooltipSide) -> Self {
		self.tooltip_side = Some(side);
		self
	}

	/// 装到 `parent` 下,返回 `role="toolbar"` 的元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		// 整条共用一个气泡。
		let scope = TooltipGroup::new().mount(doc, parent);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-toolbar");
		doc.set_attr(root, "role", "toolbar");
		doc.set_attr(root, "aria-label", self.label);
		if self.orientation == ToolbarOrientation::Vertical {
			doc.set_attr(root, "aria-orientation", "vertical");
		}
		doc.set_attr(root, "data-orientation", self.orientation.as_str());
		doc.set_attr(root, "data-variant", self.variant.as_str());
		if let Some(size) = self.size {
			theme::scope_size(doc, root, Some(size));
		}
		doc.append(scope, root);
		let highlight = Highlight::attach(doc, root);
		doc.set_state(root, Root {
			orientation: self.orientation,
			loop_focus: self.loop_focus,
			tooltip_side: self.tooltip_side.unwrap_or(match self.orientation {
				ToolbarOrientation::Horizontal => TooltipSide::Top,
				ToolbarOrientation::Vertical => TooltipSide::Right,
			}),
			highlight,
			stop: None,
		});
		doc.on(root, EventKind::KeyDown, move |doc, ev| {
			if ev.is_prevented() || ev.mods.primary || ev.mods.secondary || ev.mods.alt || ev.mods.shift
			{
				return;
			}
			// 只有事件源就是本工具栏的项时才处理,输入框里移动光标不受影响。
			let (Some(key), target) = (ev.key, ev.target) else {
				return;
			};
			if !is_item(doc, target) || toolbar_of(doc, target) != Some(root) {
				return;
			}
			if let Some(next) = step(doc, root, target, key) {
				ev.prevent();
				ev.stop();
				doc.focus(next);
			}
		});
		doc.on(root, EventKind::FocusIn, move |doc, ev| {
			let target = ev.target;
			if is_item(doc, target) && toolbar_of(doc, target) == Some(root) {
				if let Some(state) = doc.state_mut::<Root>(root) {
					state.stop = Some(target);
				}
				refresh(doc, root);
			}
		});
		root
	}
}

struct Root {
	orientation:  ToolbarOrientation,
	loop_focus:   bool,
	tooltip_side: TooltipSide,
	highlight:    Highlight,
	/// 上次聚焦过的项。
	stop:         Option<NodeId>,
}

fn toolbar_of(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.ancestors(node).find(|&n| doc.state::<Root>(n).is_some())
}

fn has(doc: &Document, node: NodeId, name: &str) -> bool {
	doc.attr(node, name).is_some_and(|v| v.text().is_some())
}

fn is_item(doc: &Document, node: NodeId) -> bool {
	has(doc, node, "data-toolbar-item")
}

fn disabled(doc: &Document, node: NodeId) -> bool {
	has(doc, node, "disabled")
		|| has(doc, node, "data-disabled")
		|| doc.attr(node, "aria-disabled").and_then(|v| v.text()).is_some_and(|v| v == "true")
}

/// 按文档顺序的项;嵌套工具栏的项归它自己。
fn items(doc: &Document, root: NodeId) -> Vec<NodeId> {
	let mut found = Vec::new();
	let mut stack: Vec<NodeId> = doc.children(root).iter().rev().copied().collect();
	while let Some(node) = stack.pop() {
		if doc.state::<Root>(node).is_some() {
			continue;
		}
		if is_item(doc, node) {
			found.push(node);
		}
		stack.extend(doc.children(node).iter().rev());
	}
	found
}

fn step(doc: &Document, root: NodeId, from: NodeId, key: Key) -> Option<NodeId> {
	let state = doc.state::<Root>(root)?;
	let (back, forward) = match state.orientation {
		ToolbarOrientation::Vertical => (Key::Up, Key::Down),
		ToolbarOrientation::Horizontal if choice::is_rtl(doc, root) => (Key::Right, Key::Left),
		ToolbarOrientation::Horizontal => (Key::Left, Key::Right),
	};
	let mut list = items(doc, root);
	list.retain(|&n| !disabled(doc, n));
	let at = list.iter().position(|&n| n == from)?;
	let last = list.len() - 1;
	let next = match key {
		key if key == forward && at < last => at + 1,
		key if key == forward => {
			if state.loop_focus {
				0
			} else {
				last
			}
		},
		key if key == back && at > 0 => at - 1,
		key if key == back => {
			if state.loop_focus {
				last
			} else {
				0
			}
		},
		Key::Home => 0,
		Key::End => last,
		_ => return None,
	};
	Some(list[next])
}

/// 保证恰好一个 Tab 停靠点。在 [`set_disabled`] 之外改了项的增删或禁用状态后调用。
pub fn refresh(doc: &mut Document, toolbar: NodeId) {
	let Some(last) = doc.state::<Root>(toolbar).map(|root| root.stop) else {
		return;
	};
	let list = items(doc, toolbar);
	let stop = last
		.filter(|&n| list.contains(&n) && !disabled(doc, n))
		.or_else(|| list.iter().copied().find(|&n| !disabled(doc, n)));
	for node in list {
		doc.set_attr(node, "tabindex", if Some(node) == stop { "0" } else { "-1" });
	}
}

/// 把一个可聚焦元素作为项加进它外层的工具栏:参与方向键、唯一停靠点与共用高亮。
///
/// # Panics
/// 外层没有 [`Toolbar`]。
pub fn add_item(doc: &mut Document, item: NodeId) {
	let toolbar = toolbar_of(doc, item).expect("a toolbar item needs a Toolbar around it");
	doc.set_attr(item, "data-toolbar-item", true);
	if let Some(highlight) = doc.state::<Root>(toolbar).map(|root| root.highlight.clone()) {
		highlight.add(doc, item);
	}
	refresh(doc, toolbar);
}

/// 禁用或启用一项。
pub fn set_disabled(doc: &mut Document, item: NodeId, disabled: bool) {
	button::set_disabled(doc, item, disabled);
	if let Some(toolbar) = toolbar_of(doc, item) {
		refresh(doc, toolbar);
	}
}

type Click = Rc<dyn Fn(&mut Document)>;

/// 工具栏按钮。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ToolbarButton {
	text:     String,
	icon:     Option<AnyIcon>,
	leading:  Option<AnyIcon>,
	trailing: Option<AnyIcon>,
	shortcut: Option<Keys>,
	loading:  bool,
	disabled: bool,
	href:     Option<String>,
	on_click: Option<Click>,
}

impl ToolbarButton {
	/// 文字按钮。
	pub fn new(text: impl Into<String>) -> Self {
		Self {
			text:     text.into(),
			icon:     None,
			leading:  None,
			trailing: None,
			shortcut: None,
			loading:  false,
			disabled: false,
			href:     None,
			on_click: None,
		}
	}

	/// 图标按钮;`label` 同时是可访问名称与气泡文字。
	pub fn icon(label: impl Into<String>, icon: impl IconSet) -> Self {
		Self { icon: Some(icon.any()), ..Self::new(label) }
	}

	pub fn leading_icon(mut self, icon: impl IconSet) -> Self {
		self.leading = Some(icon.any());
		self
	}

	pub fn trailing_icon(mut self, icon: impl IconSet) -> Self {
		self.trailing = Some(icon.any());
		self
	}

	/// 只显示,按键绑定由使用者做:图标按钮画在气泡里,文字按钮画在末尾。
	pub fn shortcut(mut self, shortcut: impl Into<Keys>) -> Self {
		self.shortcut = Some(shortcut.into());
		self
	}

	/// 忙碌:显示 spinner、不可点击;之后用 [`button::set_loading`] 改。
	pub fn loading(mut self, loading: bool) -> Self {
		self.loading = loading;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 这一项是链接:渲染成 `<a>`,外观与按钮相同(Web 版的 `asChild`)。别的元素用 [`add_item`]。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 装到工具栏(或其中的组、菜单根)下,返回 `<button>`,有 `href` 时是 `<a>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let icon_only = self.icon.is_some();
		let mut button = match self.icon {
			Some(icon) => Button::icon(icon).label(self.text.clone()),
			None => {
				let mut button = Button::new(self.text.clone());
				if let Some(icon) = self.leading {
					button = button.leading_icon(icon);
				}
				if let Some(icon) = self.trailing {
					button = button.trailing_icon(icon);
				}
				if let Some(shortcut) = self.shortcut.clone() {
					button = button.shortcut(shortcut);
				}
				button
			},
		}
		.variant(ButtonVariant::Ghost)
		.loading(self.loading)
		.disabled(self.disabled);
		if let Some(href) = self.href {
			button = button.href(href);
		}
		if let Some(handler) = self.on_click {
			button = button.on_click(move |doc| handler(doc));
		}
		let node = button.mount(doc, parent);
		if icon_only {
			// 图标按钮跟随工具栏的尺寸档,不用按钮自己的。
			theme::scope_size(doc, node, None);
		}
		add_item(doc, node);
		if icon_only {
			let side = toolbar_of(doc, node)
				.and_then(|toolbar| doc.state::<Root>(toolbar))
				.map_or(TooltipSide::Top, |root| root.tooltip_side);
			let mut tooltip = Tooltip::new(self.text).side(side);
			if let Some(shortcut) = self.shortcut {
				tooltip = tooltip.shortcut(shortcut);
			}
			// 同时是下拉触发器时,菜单打开期间不叠气泡。监听要先于气泡自己的装上。
			for kind in [EventKind::PointerEnter, EventKind::Focus] {
				doc.on(node, kind, move |doc, _| {
					let expanded = doc
						.attr(node, "aria-expanded")
						.and_then(|v| v.text())
						.is_some_and(|v| v == "true");
					tooltip::set_open(doc, node, expanded.then_some(false));
				});
			}
			tooltip.attach(doc, node);
		}
		node
	}
}

type PressedChange = Rc<dyn Fn(&mut Document, bool)>;
type ToggleClick = Rc<dyn Fn(&mut Document, &mut Event)>;

/// 保持按下的开关。在带类型的组里且给了 [`ToolbarToggle::value`] 时状态归组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ToolbarToggle {
	button:    ToolbarButton,
	pressed:   Option<bool>,
	default:   bool,
	value:     Option<String>,
	on_change: Option<PressedChange>,
	on_click:  Option<ToggleClick>,
}

impl ToolbarToggle {
	/// 文字开关。
	pub fn new(text: impl Into<String>) -> Self {
		Self::from_button(ToolbarButton::new(text))
	}

	/// 图标开关。
	pub fn icon(label: impl Into<String>, icon: impl IconSet) -> Self {
		Self::from_button(ToolbarButton::icon(label, icon))
	}

	fn from_button(button: ToolbarButton) -> Self {
		Self { button, pressed: None, default: false, value: None, on_change: None, on_click: None }
	}

	/// 受控的按下状态,与 [`ToolbarToggle::on_pressed_change`] 配合;之后用 [`set_pressed`] 改。
	pub fn pressed(mut self, pressed: bool) -> Self {
		self.pressed = Some(pressed);
		self
	}

	pub fn default_pressed(mut self, pressed: bool) -> Self {
		self.default = pressed;
		self
	}

	/// 在组里的标识。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn shortcut(mut self, shortcut: impl Into<Keys>) -> Self {
		self.button = self.button.shortcut(shortcut);
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.button = self.button.disabled(disabled);
		self
	}

	/// 点击时在状态变化之前调用;对事件调用 `prevent` 则不切换。
	pub fn on_click(mut self, handler: impl Fn(&mut Document, &mut Event) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 不在组里的开关被点击时调用,参数是要切到的状态。
	pub fn on_pressed_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到工具栏或组下,返回 `<button>`。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let group = self.value.is_some().then(|| {
			doc.inclusive_ancestors(parent)
				.take_while(|&n| doc.state::<Root>(n).is_none())
				.find(|&n| doc.state::<Group>(n).is_some_and(|g| g.kind.is_some()))
		});
		let group = group.flatten();
		let node = self.button.mount(doc, parent);
		let mut pressed = self.pressed.unwrap_or(self.default);
		let mut radio = false;
		if let Some(group) = group
			&& let Some(state) = doc.state_mut::<Group>(group)
		{
			state.items.push(node);
			pressed = self.value.as_ref().is_some_and(|v| state.values.contains(v));
			radio = state.kind == Some(ToolbarGroupType::Single);
		}
		if radio {
			doc.set_attr(node, "role", "radio");
		}
		doc.set_state(node, Toggle {
			group,
			value: self.value.unwrap_or_default(),
			pressed,
			controlled: self.pressed.is_some(),
			on_change: self.on_change,
		});
		show(doc, node, pressed);
		if let Some(handler) = self.on_click {
			doc.on(node, EventKind::Click, move |doc, ev| handler(doc, ev));
		}
		doc.on(node, EventKind::Click, move |doc, ev| {
			if !ev.is_prevented() {
				click(doc, node);
			}
		});
		node
	}
}

struct Toggle {
	group:      Option<NodeId>,
	value:      String,
	pressed:    bool,
	controlled: bool,
	on_change:  Option<PressedChange>,
}

/// 开关当前是否按下。
pub fn is_pressed(doc: &Document, toggle: NodeId) -> bool {
	doc.state::<Toggle>(toggle).is_some_and(|state| state.pressed)
}

/// 从代码改开关状态,不触发回调。组里的开关用 [`set_group_value`]。
pub fn set_pressed(doc: &mut Document, toggle: NodeId, pressed: bool) {
	show(doc, toggle, pressed);
}

fn show(doc: &mut Document, node: NodeId, pressed: bool) {
	let Some(state) = doc.state_mut::<Toggle>(node) else {
		return;
	};
	state.pressed = pressed;
	let radio = doc.attr(node, "role").and_then(|v| v.text()).is_some_and(|v| v == "radio");
	doc.set_attr(
		node,
		if radio { "aria-checked" } else { "aria-pressed" },
		if pressed { "true" } else { "false" },
	);
	button::set_active(doc, node, pressed);
	// 按下的开关不参与悬停。
	if pressed {
		doc.set_attr(node, "data-selected", true);
		if let Some(highlight) = toolbar_of(doc, node)
			.and_then(|toolbar| doc.state::<Root>(toolbar))
			.map(|root| root.highlight.clone())
			&& highlight.active() == Some(node)
		{
			highlight.clear(doc);
		}
	} else {
		doc.remove_attr(node, "data-selected");
	}
}

fn click(doc: &mut Document, node: NodeId) {
	let Some(state) = doc.state::<Toggle>(node) else {
		return;
	};
	if let Some(group) = state.group {
		let value = state.value.clone();
		return choose(doc, group, value);
	}
	let (next, controlled, on_change) = (!state.pressed, state.controlled, state.on_change.clone());
	if !controlled {
		show(doc, node, next);
	}
	if let Some(handler) = on_change {
		handler(doc, next);
	}
}

type ValueChange = Rc<dyn Fn(&mut Document, &[String])>;

/// 同向排列的一组项,不加任何外观。给了类型时组里的开关共用一个值。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ToolbarGroup {
	kind:      Option<ToolbarGroupType>,
	label:     Option<String>,
	value:     Option<Vec<String>>,
	default:   Vec<String>,
	on_change: Option<ValueChange>,
}

impl ToolbarGroup {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn kind(mut self, kind: ToolbarGroupType) -> Self {
		self.kind = Some(kind);
		self
	}

	/// 组的可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 受控的选中值;之后用 [`set_group_value`] 改。
	pub fn value<S: Into<String>>(mut self, value: impl IntoIterator<Item = S>) -> Self {
		self.value = Some(value.into_iter().map(Into::into).collect());
		self
	}

	pub fn default_value<S: Into<String>>(mut self, value: impl IntoIterator<Item = S>) -> Self {
		self.default = value.into_iter().map(Into::into).collect();
		self
	}

	/// 点开关使选中值改变时调用。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, &[String]) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回组元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let node = doc.create(Tag::Div);
		doc.add_class(node, "zx-toolbar-group");
		let radio = self.kind == Some(ToolbarGroupType::Single);
		doc.set_attr(node, "role", if radio { "radiogroup" } else { "group" });
		if let Some(label) = self.label {
			doc.set_attr(node, "aria-label", label);
		}
		doc.append(parent, node);
		doc.set_state(node, Group {
			kind:       self.kind,
			controlled: self.value.is_some(),
			values:     self.value.unwrap_or(self.default),
			on_change:  self.on_change,
			items:      Vec::new(),
		});
		node
	}
}

struct Group {
	kind:       Option<ToolbarGroupType>,
	values:     Vec<String>,
	controlled: bool,
	on_change:  Option<ValueChange>,
	items:      Vec<NodeId>,
}

/// 组当前的选中值。
pub fn group_value(doc: &Document, group: NodeId) -> Vec<String> {
	doc.state::<Group>(group).map(|g| g.values.clone()).unwrap_or_default()
}

/// 从代码改组的选中值,不触发回调。
pub fn set_group_value<S: Into<String>>(
	doc: &mut Document,
	group: NodeId,
	value: impl IntoIterator<Item = S>,
) {
	let Some(state) = doc.state_mut::<Group>(group) else {
		return;
	};
	state.values = value.into_iter().map(Into::into).collect();
	for node in state.items.clone() {
		let pressed = doc.state::<Toggle>(node).is_some_and(|toggle| {
			doc.state::<Group>(group).is_some_and(|g| g.values.contains(&toggle.value))
		});
		show(doc, node, pressed);
	}
}

fn choose(doc: &mut Document, group: NodeId, value: String) {
	let Some(state) = doc.state::<Group>(group) else {
		return;
	};
	let on = state.values.contains(&value);
	let next = match state.kind {
		// 单选组不会清空。
		Some(ToolbarGroupType::Single) if on => return,
		Some(ToolbarGroupType::Single) => vec![value],
		_ if on => state.values.iter().filter(|v| **v != value).cloned().collect(),
		_ => state.values.iter().cloned().chain([value]).collect(),
	};
	let (controlled, on_change) = (state.controlled, state.on_change.clone());
	if !controlled {
		set_group_value(doc, group, next.iter().cloned());
	}
	if let Some(handler) = on_change {
		handler(doc, &next);
	}
}

/// 分隔线,方向与工具栏垂直。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolbarSeparator;

impl ToolbarSeparator {
	pub fn new() -> Self {
		Self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let vertical = doc
			.inclusive_ancestors(parent)
			.find_map(|n| doc.state::<Root>(n))
			.is_some_and(|root| root.orientation == ToolbarOrientation::Vertical);
		let node = doc.create(Tag::Div);
		doc.add_class(node, "zx-toolbar-separator");
		doc.set_attr(node, "role", "separator");
		doc.set_attr(node, "aria-orientation", if vertical { "horizontal" } else { "vertical" });
		doc.append(parent, node);
		node
	}
}
