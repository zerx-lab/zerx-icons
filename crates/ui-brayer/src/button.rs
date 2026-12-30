//! 按钮,行为见 `components/button/craft.md`。
//!
//! 语义、键盘与焦点来自 `brayer::base` 的 `Button`;有 `href` 时换成它的 `Link`,打开链接由应用
//! 处理 `LinkOpen`。装载后用 [`set_loading`]、[`set_disabled`]、[`set_active`] 改状态。

use std::rc::Rc;

use brayer::{
	base::{Button as BaseButton, Link, LinkOpen},
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, SvgElement, Tag},
};

use crate::{
	kbd::{self, KbdTone, Keys},
	primitives::press,
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("button.css");

/// 按钮样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
	#[default]
	Primary,
	Secondary,
	Tertiary,
	Ghost,
	Destructive,
}

impl ButtonVariant {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Primary => "primary",
			Self::Secondary => "secondary",
			Self::Tertiary => "tertiary",
			Self::Ghost => "ghost",
			Self::Destructive => "destructive",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"primary" => Some(Self::Primary),
			"secondary" => Some(Self::Secondary),
			"tertiary" => Some(Self::Tertiary),
			"ghost" => Some(Self::Ghost),
			"destructive" => Some(Self::Destructive),
			_ => None,
		}
	}
}

/// 按钮尺寸;两个 `Icon` 档是正方形,只放一个图标。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
	Default,
	Compact,
	Icon,
	IconCompact,
}

impl ButtonSize {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"default" => Some(Self::Default),
			"compact" => Some(Self::Compact),
			"icon" => Some(Self::Icon),
			"icon-compact" => Some(Self::IconCompact),
			_ => None,
		}
	}

	const fn icon_only(self) -> bool {
		matches!(self, Self::Icon | Self::IconCompact)
	}

	const fn density(self) -> Size {
		match self {
			Self::Default | Self::Icon => Size::Default,
			Self::Compact | Self::IconCompact => Size::Compact,
		}
	}
}

/// 原生按钮类型。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonType {
	#[default]
	Button,
	Submit,
	Reset,
}

impl ButtonType {
	const fn as_str(self) -> &'static str {
		match self {
			Self::Button => "button",
			Self::Submit => "submit",
			Self::Reset => "reset",
		}
	}
}

type Click = Rc<dyn Fn(&mut Document)>;

/// 按钮。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Button {
	text:     String,
	icon:     Option<AnyIcon>,
	variant:  ButtonVariant,
	size:     Option<ButtonSize>,
	loading:  bool,
	active:   bool,
	disabled: bool,
	leading:  Option<AnyIcon>,
	trailing: Option<AnyIcon>,
	shortcut: Option<Keys>,
	href:     Option<String>,
	external: bool,
	kind:     ButtonType,
	label:    Option<String>,
	on_click: Option<Click>,
}

impl Button {
	/// 带文字的按钮。
	pub fn new(text: impl Into<String>) -> Self {
		Self { text: text.into(), ..Self::default() }
	}

	/// 只有一个图标的按钮,默认 [`ButtonSize::Icon`];必须再给 [`Button::label`]。
	pub fn icon(icon: impl IconSet) -> Self {
		Self { icon: Some(icon.any()), size: Some(ButtonSize::Icon), ..Self::default() }
	}

	pub fn variant(mut self, variant: ButtonVariant) -> Self {
		self.variant = variant;
		self
	}

	/// 不设时高度跟随外层的尺寸档。
	pub fn size(mut self, size: ButtonSize) -> Self {
		self.size = Some(size);
		self
	}

	/// 忙碌:显示 spinner、不可点击、宽度不变。
	pub fn loading(mut self, loading: bool) -> Self {
		self.loading = loading;
		self
	}

	/// 固定成“保持按下”色。
	pub fn active(mut self, active: bool) -> Self {
		self.active = active;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn leading_icon(mut self, icon: impl IconSet) -> Self {
		self.leading = Some(icon.any());
		self
	}

	pub fn trailing_icon(mut self, icon: impl IconSet) -> Self {
		self.trailing = Some(icon.any());
		self
	}

	/// 显示在文字后的键帽,按所写拆分,不做平台换算,也不绑定按键。icon 尺寸忽略。
	pub fn shortcut(mut self, shortcut: impl Into<Keys>) -> Self {
		self.shortcut = Some(shortcut.into());
		self
	}

	/// 有值时按链接处理。
	pub fn href(mut self, href: impl Into<String>) -> Self {
		self.href = Some(href.into());
		self
	}

	/// 在新标签页打开 `href`。
	pub fn external(mut self, external: bool) -> Self {
		self.external = external;
		self
	}

	pub fn button_type(mut self, kind: ButtonType) -> Self {
		self.kind = kind;
		self
	}

	/// 可访问名称,仅图标按钮必填。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 点击、Enter 或 Space 时调用。
	pub fn on_click(mut self, handler: impl Fn(&mut Document) + 'static) -> Self {
		self.on_click = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回根元素(`<button>`,有 `href` 时是 `<a>`)。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let icon_only = self.size.is_some_and(ButtonSize::icon_only);
		let root = if self.href.is_some() {
			doc.mount_component::<Link>(parent, Link::default())
		} else {
			doc.mount_component::<BaseButton>(parent, BaseButton::default())
		};
		doc.add_class(root, "zx-button");
		doc.set_attr(root, "data-variant", self.variant.as_str());
		if let Some(size) = self.size {
			// 组件自己的尺寸优先于外层:在根上重设尺寸 token。
			theme::scope_size(doc, root, Some(size.density()));
		}
		if self.href.is_none() {
			doc.set_attr(root, "type", self.kind.as_str());
		}
		if self.active {
			doc.set_attr(root, "data-active", true);
		}

		let surface = part(doc, root, Tag::Span, "surface");
		doc.set_attr(surface, "aria-hidden", "true");
		let content = part(doc, root, Tag::Span, "content");
		let mut text = None;
		if icon_only {
			doc.set_attr(root, "data-icon-only", true);
			if let Some(glyph) = self.icon.or(self.leading) {
				icon_part(doc, content, "icon", glyph);
			}
		} else {
			if let Some(glyph) = self.leading {
				doc.set_attr(root, "data-leading", true);
				icon_part(doc, content, "leading-icon", glyph);
			}
			let label = part(doc, content, Tag::Span, "label");
			doc.set_text(label, &self.text);
			text = Some(label);
			if let Some(glyph) = self.trailing {
				doc.set_attr(root, "data-trailing", true);
				icon_part(doc, content, "trailing-icon", glyph);
			}
			let caps = match self.shortcut {
				Some(Keys::Combo(combo)) => kbd::split_shortcut(&combo),
				Some(Keys::Caps(caps)) => caps.into_iter().filter(|c| !c.is_empty()).collect(),
				None => Vec::new(),
			};
			if !caps.is_empty() {
				doc.set_attr(root, "data-trailing", true);
				doc.set_attr(root, "aria-keyshortcuts", kbd::aria_key_shortcuts(&caps));
				let tone = if self.variant == ButtonVariant::Primary {
					KbdTone::Inverted
				} else {
					KbdTone::Default
				};
				let group = kbd::mount_group(doc, content, &caps, tone);
				doc.set_attr(group, "data-part", "shortcut");
				doc.set_attr(group, "aria-hidden", "true");
			}
		}

		press::attach(doc, root);
		if let Some(handler) = self.on_click {
			if self.href.is_some() {
				// 链接的点击和 Enter 都以 `LinkOpen` 报告;继续向上冒泡,由应用打开。
				doc.on_action::<LinkOpen>(root, move |doc, _| {
					handler(doc);
					false
				});
			} else {
				doc.on(root, EventKind::Click, move |doc, _| handler(doc));
			}
		}

		doc.set_state(root, State {
			href: self.href,
			external: self.external,
			label: self.label,
			disabled: self.disabled,
			loading: self.loading,
			content,
			text,
			spinner: None,
		});
		apply(doc, root);
		root
	}
}

/// 装载后仍会变的部分。
struct State {
	href:     Option<String>,
	external: bool,
	label:    Option<String>,
	disabled: bool,
	loading:  bool,
	content:  NodeId,
	/// 文字部件;图标按钮没有。
	text:     Option<NodeId>,
	spinner:  Option<NodeId>,
}

/// 换按钮文字;图标按钮没有文字,调用无效。
pub fn set_text(doc: &mut Document, button: NodeId, text: &str) {
	if let Some(label) = doc.state::<State>(button).and_then(|state| state.text) {
		doc.set_text(label, text);
	}
}

/// 切换忙碌状态。
pub fn set_loading(doc: &mut Document, button: NodeId, loading: bool) {
	if let Some(state) = doc.state_mut::<State>(button) {
		state.loading = loading;
		apply(doc, button);
	}
}

/// 切换禁用状态。
pub fn set_disabled(doc: &mut Document, button: NodeId, disabled: bool) {
	if let Some(state) = doc.state_mut::<State>(button) {
		state.disabled = disabled;
		apply(doc, button);
	}
}

/// 固定或取消“保持按下”色。
pub fn set_active(doc: &mut Document, button: NodeId, active: bool) {
	if active {
		doc.set_attr(button, "data-active", true);
	} else {
		doc.remove_attr(button, "data-active");
	}
}

/// 把禁用与忙碌状态写到元素上。
fn apply(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let (loading, inert) = (state.loading, state.disabled || state.loading);
	let (href, external, label) = (state.href.clone(), state.external, state.label.clone());
	let (content, spinner) = (state.content, state.spinner);

	if let Some(href) = href {
		let mut props = Link::default().href(href).disabled(inert);
		if let Some(label) = label {
			props = props.label(label);
		}
		doc.patch_component::<Link>(root, props);
		// 按压原语按 `disabled` / `data-disabled` 判断,链接没有前者。
		doc.set_attr(root, "data-disabled", inert);
		if external && !inert {
			doc.set_attr(root, "target", "_blank");
			doc.set_attr(root, "rel", "noopener noreferrer");
		} else {
			doc.remove_attr(root, "target");
			doc.remove_attr(root, "rel");
		}
	} else {
		let mut props = BaseButton::default().disabled(inert);
		if let Some(label) = label {
			props = props.label(label);
		}
		doc.patch_component::<BaseButton>(root, props);
	}

	if inert {
		doc.remove_attr(root, "data-pressed");
	}
	if loading {
		doc.set_attr(root, "aria-busy", "true");
		if spinner.is_none() {
			let spinner = mount_spinner(doc, content);
			if let Some(state) = doc.state_mut::<State>(root) {
				state.spinner = Some(spinner);
			}
		}
	} else {
		doc.remove_attr(root, "aria-busy");
		if let Some(spinner) = spinner {
			doc.remove(spinner);
			if let Some(state) = doc.state_mut::<State>(root) {
				state.spinner = None;
			}
		}
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag) -> NodeId {
	let node = doc.create(tag);
	doc.append(parent, node);
	node
}

fn part(doc: &mut Document, parent: NodeId, tag: Tag, name: &'static str) -> NodeId {
	let node = element(doc, parent, tag);
	doc.set_attr(node, "data-part", name);
	node
}

fn icon_part(doc: &mut Document, parent: NodeId, name: &'static str, icon: AnyIcon) {
	let slot = part(doc, parent, Tag::Span, name);
	doc.set_attr(slot, "aria-hidden", "true");
	IconHandle::mount(icon, doc, slot);
}

fn mount_spinner(doc: &mut Document, content: NodeId) -> NodeId {
	let spinner = part(doc, content, Tag::Span, "spinner");
	doc.set_attr(spinner, "aria-hidden", "true");
	let svg = element(doc, spinner, Tag::Svg);
	doc.set_attr(svg, "viewBox", "0 0 16 16");
	let turn = element(doc, svg, Tag::SvgElement(SvgElement::G));
	let arc = element(doc, turn, Tag::SvgElement(SvgElement::Circle));
	for (name, value) in [("cx", "8"), ("cy", "8"), ("r", "6.25"), ("pathLength", "100")] {
		doc.set_attr(arc, name, value);
	}
	spinner
}
