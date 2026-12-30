//! 单选组,行为见 `components/radio-group/craft.md`。
//!
//! 语义、roving tabindex 与方向键来自 `brayer::base` 的 `RadioGroup` / `Radio`。基础组件一直按受控
//! 方式使用,选中值由本组件保存;RTL 下左右方向键在这里对调。

use std::rc::Rc;

use brayer::{
	base::{Radio, RadioGroup as BaseRadioGroup, RadioGroupChange},
	sheet,
	ui::{Document, EventKind, Key, NodeId, Sheet, Tag},
};

use crate::{
	choice::{self, FocusRing},
	primitives::{Highlight, Indicator},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("radio_group.css");

type Change = Rc<dyn Fn(&mut Document, &str)>;

/// 单选组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct RadioGroup {
	items:         Vec<(String, String)>,
	value:         Option<String>,
	default_value: Option<String>,
	size:          Option<Size>,
	label:         Option<String>,
	on_change:     Option<Change>,
}

impl RadioGroup {
	pub fn new() -> Self {
		Self::default()
	}

	/// 追加一行;`value` 在组内唯一,`label` 是行文字。
	pub fn item(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
		self.items.push((value.into(), label.into()));
		self
	}

	/// 受控的选中值,与 [`RadioGroup::on_change`] 配合;没有匹配的项就什么都不选。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	/// 非受控时初始选中的值。
	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = Some(value.into());
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 这组选项的可访问名称。
	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 点击或键盘改变选中项时调用。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回 `role="radiogroup"` 的根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let group = doc.mount_component::<BaseRadioGroup>(parent, BaseRadioGroup::default());
		doc.add_class(group, "zx-choice-group");
		doc.add_class(group, "zx-radio-group");
		if let Some(size) = self.size {
			theme::scope_size(doc, group, Some(size));
		}

		// 整组一个选中底色,画在悬停高亮下面;选中行照常参与悬停。
		let highlight = Highlight::attach(doc, group).include_selected();
		let indicator = Indicator::attach(doc, group);
		let rows: Vec<(NodeId, String)> = self
			.items
			.into_iter()
			.map(|(value, label)| {
				let row = doc.mount_component::<Radio>(
					group,
					Radio::default().value(value.clone()).label(label.clone()),
				);
				doc.add_class(row, "zx-choice");
				let circle = doc.children(row)[0];
				doc.add_class(circle, "zx-radio-circle");
				let dot = doc.create(Tag::Span);
				doc.add_class(dot, "zx-radio-dot");
				doc.append(circle, dot);
				choice::stacked_text(doc, row, &label);
				highlight.add(doc, row);
				(row, value)
			})
			.collect();
		let ring = FocusRing::attach(doc, group);
		for &(row, _) in &rows {
			ring.add(doc, row);
		}

		doc.set_state(group, State {
			rows,
			controlled: self.value.is_some(),
			value: self.value.or(self.default_value).unwrap_or_default(),
			label: self.label,
			on_change: self.on_change,
			indicator,
		});
		apply(doc, group);

		doc.on_action::<RadioGroupChange>(group, move |doc, change| {
			if change.target != group {
				return false;
			}
			let Some(state) = doc.state_mut::<State>(group) else {
				return true;
			};
			let on_change = state.on_change.clone();
			if !state.controlled {
				state.value.clone_from(&change.value);
				apply(doc, group);
			}
			if let Some(handler) = on_change {
				handler(doc, &change.value);
			}
			true
		});
		// 基础组件的左右键不看文字方向。
		doc.on_capture(group, EventKind::KeyDown, move |doc, ev| {
			let step = match ev.key {
				Some(Key::Left) => 1,
				Some(Key::Right) => -1,
				_ => return,
			};
			if ev.mods.primary || ev.mods.secondary || ev.mods.alt || !choice::is_rtl(doc, group) {
				return;
			}
			let Some(state) = doc.state::<State>(group) else {
				return;
			};
			let focused = doc.focused();
			let Some(at) = state.rows.iter().position(|row| Some(row.0) == focused) else {
				return;
			};
			let len = state.rows.len() as isize;
			let next = state.rows[(at as isize + step).rem_euclid(len) as usize].0;
			ev.prevent();
			ev.stop();
			doc.focus(next);
			doc.click(next);
		});
		group
	}
}

struct State {
	rows:       Vec<(NodeId, String)>,
	value:      String,
	controlled: bool,
	label:      Option<String>,
	on_change:  Option<Change>,
	indicator:  Indicator,
}

/// 当前选中的值;没有选中项时为空串。
pub fn value_of(doc: &Document, group: NodeId) -> String {
	doc.state::<State>(group)
		.map_or_else(String::new, |state| state.value.clone())
}

/// 改选中值;受控时父级用它把新值写回来。
pub fn set_value(doc: &mut Document, group: NodeId, value: &str) {
	if let Some(state) = doc.state_mut::<State>(group) {
		value.clone_into(&mut state.value);
		apply(doc, group);
	}
}

fn apply(doc: &mut Document, group: NodeId) {
	let Some(state) = doc.state::<State>(group) else {
		return;
	};
	let indicator = state.indicator.clone();
	let selected = state.rows.iter().find(|row| row.1 == state.value).map(|row| row.0);
	let mut props = BaseRadioGroup::default().value(state.value.clone());
	if let Some(label) = &state.label {
		props = props.label(label.clone());
	}
	doc.patch_component::<BaseRadioGroup>(group, props);
	indicator.select(doc, selected);
}
