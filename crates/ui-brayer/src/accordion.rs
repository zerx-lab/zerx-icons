//! 手风琴,行为见 `components/accordion/craft.md`。
//!
//! 先装 [`Accordion`],再按顺序装 [`AccordionItem`];`AccordionItem::mount` 返回内容节点。

use std::rc::Rc;

use brayer::{
	base::{Accordion as BaseAccordion, AccordionChange, Collapsible, CollapsibleTrigger},
	sheet,
	ui::{Document, NodeId, Sheet, Tag},
};

use crate::{
	choice::{FocusRing, stacked_text},
	glyphs::Glyph,
	input::unique_id,
	primitives::{Highlight, Tier, collapse},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("accordion.css");

/// 同时能展开几项。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionType {
	#[default]
	Single,
	Multiple,
}

/// 展开项的中性底什么时候显示。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionHighlight {
	/// 整个展开项一直着色。
	#[default]
	Item,
	/// 只在指针停在展开项的触发行上时着色触发行。
	Trigger,
}

type OnValueChange = Rc<dyn Fn(&mut Document, &[String])>;

/// 手风琴的根。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Accordion {
	kind:          AccordionType,
	fixed:         bool,
	value:         Option<Vec<String>>,
	default_value: Vec<String>,
	group:         bool,
	highlight:     AccordionHighlight,
	size:          Option<Size>,
	on_change:     Option<OnValueChange>,
}

impl Accordion {
	/// 独立使用:每行自己的悬停底与焦点环。
	pub fn new() -> Self {
		Self::default()
	}

	/// 整组共用一个滑动高亮和焦点环。
	pub fn group() -> Self {
		Self { group: true, ..Self::default() }
	}

	pub fn kind(mut self, kind: AccordionType) -> Self {
		self.kind = kind;
		self
	}

	/// 默认 `true`。传 `false` 时单开模式不能收起已展开的项。
	pub fn collapsible(mut self, collapsible: bool) -> Self {
		self.fixed = !collapsible;
		self
	}

	/// 受控的展开项;之后用 [`set_value`] 更新。
	pub fn value<I: IntoIterator<Item: Into<String>>>(mut self, value: I) -> Self {
		self.value = Some(value.into_iter().map(Into::into).collect());
		self
	}

	/// 非受控时的初始展开项。
	pub fn default_value<I: IntoIterator<Item: Into<String>>>(mut self, value: I) -> Self {
		self.default_value = value.into_iter().map(Into::into).collect();
		self
	}

	pub fn highlight(mut self, highlight: AccordionHighlight) -> Self {
		self.highlight = highlight;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 用户开合某项时回报应当展开的全部值。
	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &[String]) + 'static) -> Self {
		self.on_change = Some(Rc::new(f));
		self
	}

	/// 装到 `parent` 下,返回根节点。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let controlled = self.value.is_some();
		let mut open = self.value.unwrap_or(self.default_value);
		if self.kind == AccordionType::Single {
			open.truncate(1);
		}
		let root = doc.mount_component::<BaseAccordion>(parent, base(self.kind, open.clone()));
		doc.add_class(root, "zx-accordion");
		if self.group {
			doc.set_attr(root, "data-group", true);
		}
		theme::scope_size(doc, root, self.size);
		let shared = self
			.group
			.then(|| (Highlight::attach(doc, root), FocusRing::attach(doc, root)));
		doc.set_state(root, Root {
			kind: self.kind,
			fixed: self.fixed,
			open,
			controlled,
			highlight: self.highlight,
			shared,
			items: Vec::new(),
			on_change: self.on_change,
		});
		// 基础组件一直受控:展开项由这里决定,`collapsible` 才能拦住收起。
		doc.on_action::<AccordionChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			let Some(state) = doc.state::<Root>(root) else {
				return true;
			};
			if state.fixed && state.kind == AccordionType::Single && change.value.is_empty() {
				return true;
			}
			let controlled = state.controlled;
			let on_change = state.on_change.clone();
			if !controlled {
				apply(doc, root, change.value.clone());
			}
			if let Some(handler) = on_change {
				handler(doc, &change.value);
			}
			true
		});
		root
	}
}

fn base(kind: AccordionType, open: Vec<String>) -> BaseAccordion {
	BaseAccordion::default().value(open).multiple(kind == AccordionType::Multiple)
}

struct Root {
	kind:       AccordionType,
	fixed:      bool,
	open:       Vec<String>,
	controlled: bool,
	highlight:  AccordionHighlight,
	shared:     Option<(Highlight, FocusRing)>,
	/// 每项的值和它的可折叠容器。
	items:      Vec<(String, NodeId)>,
	on_change:  Option<OnValueChange>,
}

fn apply(doc: &mut Document, root: NodeId, open: Vec<String>) {
	let Some(state) = doc.state_mut::<Root>(root) else {
		return;
	};
	state.open = open;
	let kind = state.kind;
	let open = state.open.clone();
	let items = state.items.clone();
	doc.patch_component::<BaseAccordion>(root, base(kind, open.clone()));
	for (value, panel) in items {
		collapse::set_open(doc, panel, open.contains(&value));
	}
}

/// 设置展开项(受控用法),不触发回调。
pub fn set_value<I: IntoIterator<Item: Into<String>>>(doc: &mut Document, root: NodeId, value: I) {
	let mut value: Vec<String> = value.into_iter().map(Into::into).collect();
	if doc.state::<Root>(root).is_some_and(|state| state.kind == AccordionType::Single) {
		value.truncate(1);
	}
	apply(doc, root, value);
}

/// 当前展开项。
pub fn value(doc: &Document, root: NodeId) -> &[String] {
	doc.state::<Root>(root).map_or(&[], |state| &state.open)
}

/// 一项:触发行加内容。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Debug)]
pub struct AccordionItem {
	value:    String,
	title:    String,
	disabled: bool,
}

impl AccordionItem {
	pub fn new(value: impl Into<String>, title: impl Into<String>) -> Self {
		Self { value: value.into(), title: title.into(), disabled: false }
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 装到 [`Accordion::mount`] 返回的根下,返回内容节点。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let Some(state) = doc.state::<Root>(root) else {
			return root;
		};
		let mode = state.highlight;
		let shared = state.shared.clone();
		let open = state.open.contains(&self.value);

		let props = Collapsible::default().value(self.value.clone()).disabled(self.disabled);
		let item = doc.mount_component::<Collapsible>(root, props);
		doc.add_class(item, "zx-accordion-item");
		doc.set_attr(item, "data-highlight", match mode {
			AccordionHighlight::Item => "item",
			AccordionHighlight::Trigger => "trigger",
		});
		if self.disabled {
			doc.set_attr(item, "data-disabled", true);
		}
		let tint = doc.create(Tag::Div);
		doc.add_class(tint, "zx-accordion-tint");
		doc.set_attr(tint, "aria-hidden", "true");
		doc.append(item, tint);

		let header = doc.create(Tag::H3);
		doc.add_class(header, "zx-accordion-header");
		doc.append(item, header);
		let trigger =
			doc.mount_component::<CollapsibleTrigger>(header, CollapsibleTrigger::default());
		doc.add_class(trigger, "zx-accordion-trigger");
		doc.set_attr(trigger, "type", "button");
		stacked_text(doc, trigger, &self.title);
		let chevron = doc.create(Tag::Span);
		doc.add_class(chevron, "zx-accordion-chevron");
		doc.set_attr(chevron, "aria-hidden", "true");
		doc.append(trigger, chevron);
		Glyph::ChevronRight.mount(doc, chevron);

		let panel = doc.create(Tag::Div);
		doc.add_class(panel, "zx-accordion-panel");
		doc.set_attr(panel, "role", "region");
		doc.append(item, panel);
		let trigger_id = unique_id(doc);
		doc.set_attr(panel, "aria-labelledby", trigger_id.clone());
		doc.set_attr(trigger, "id", trigger_id);
		let panel_id = unique_id(doc);
		doc.set_attr(trigger, "aria-controls", panel_id.clone());
		doc.set_attr(panel, "id", panel_id);
		let content = doc.create(Tag::Div);
		doc.append(panel, content);
		let body = doc.create(Tag::Div);
		doc.add_class(body, "zx-accordion-body");
		doc.append(content, body);
		collapse::attach(doc, panel, Tier::Fast, open);

		if let Some((hover, ring)) = shared {
			hover.add(doc, trigger);
			ring.add(doc, trigger);
		}
		if let Some(state) = doc.state_mut::<Root>(root) {
			state.items.push((self.value, panel));
		}
		body
	}
}
