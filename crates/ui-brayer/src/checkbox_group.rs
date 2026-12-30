//! 复选框组,行为见 `components/checkbox-group/craft.md`。
//!
//! 每行是一个 `brayer::base` 的 `Checkbox`,整行可点、各自是一个 Tab 停靠点。选中状态按 value 管理。

use std::rc::Rc;

use brayer::{
	base::{Checkbox as BaseCheckbox, CheckboxChange},
	sheet,
	ui::{Document, EventKind, Key, NodeId, Sheet, Tag},
};

use crate::{
	checkbox,
	choice::{self, FocusRing},
	primitives::{Highlight, Merge},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("checkbox_group.css");

type Change = Rc<dyn Fn(&mut Document, &[String])>;

/// 复选框组。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CheckboxGroup {
	items:         Vec<(String, String)>,
	value:         Option<Vec<String>>,
	default_value: Vec<String>,
	size:          Option<Size>,
	label:         Option<String>,
	on_change:     Option<Change>,
}

impl CheckboxGroup {
	pub fn new() -> Self {
		Self::default()
	}

	/// 追加一行;`value` 在组内唯一,`label` 是行文字。
	pub fn item(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
		self.items.push((value.into(), label.into()));
		self
	}

	/// 受控的已选项,与 [`CheckboxGroup::on_change`] 配合。
	pub fn value<V: Into<String>>(mut self, value: impl IntoIterator<Item = V>) -> Self {
		self.value = Some(value.into_iter().map(Into::into).collect());
		self
	}

	/// 非受控时初始选中的项。
	pub fn default_value<V: Into<String>>(mut self, value: impl IntoIterator<Item = V>) -> Self {
		self.default_value = value.into_iter().map(Into::into).collect();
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

	/// 每次切换后调用,参数按行顺序排列。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, &[String]) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回 `role="group"` 的根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &checkbox::SHEET);
		theme::use_sheet(doc, &SHEET);
		let group = doc.create(Tag::Div);
		doc.add_class(group, "zx-choice-group");
		doc.add_class(group, "zx-checkbox-group");
		doc.set_attr(group, "role", "group");
		if let Some(label) = &self.label {
			doc.set_attr(group, "aria-label", label.clone());
		}
		if let Some(size) = self.size {
			theme::scope_size(doc, group, Some(size));
		}
		doc.append(parent, group);

		// 选中的行照常参与悬停,高亮叠在选中底色上。色块后装,画在高亮下面。
		let highlight = Highlight::attach(doc, group).include_selected();
		let merge = Merge::attach(doc, group);
		let rows: Vec<Row> = self
			.items
			.into_iter()
			.map(|(value, label)| {
				let node = mount_row(doc, group, &label);
				highlight.add(doc, node);
				Row { node, value, label }
			})
			.collect();
		let ring = FocusRing::attach(doc, group);
		for row in &rows {
			ring.add(doc, row.node);
		}

		doc.set_state(group, State {
			rows,
			controlled: self.value.is_some(),
			value: self.value.unwrap_or(self.default_value),
			on_change: self.on_change,
			merge,
		});
		apply(doc, group);
		group
	}
}

struct Row {
	node:  NodeId,
	value: String,
	label: String,
}

struct State {
	rows:       Vec<Row>,
	value:      Vec<String>,
	controlled: bool,
	on_change:  Option<Change>,
	merge:      Merge,
}

/// 当前已选中的值。
pub fn value_of(doc: &Document, group: NodeId) -> Vec<String> {
	doc.state::<State>(group)
		.map_or_else(Vec::new, |state| state.value.clone())
}

/// 改已选项;受控时父级用它把新值写回来。
pub fn set_value<V: Into<String>>(
	doc: &mut Document,
	group: NodeId,
	value: impl IntoIterator<Item = V>,
) {
	if let Some(state) = doc.state_mut::<State>(group) {
		state.value = value.into_iter().map(Into::into).collect();
		apply(doc, group);
	}
}

fn mount_row(doc: &mut Document, group: NodeId, label: &str) -> NodeId {
	let row = doc.mount_component::<BaseCheckbox>(group, BaseCheckbox::default());
	doc.add_class(row, "zx-choice");
	// 方框用基础组件的指示器,它的 `data-state` 跟着选中走。
	let mark = doc.children(row)[0];
	doc.add_class(mark, "zx-checkbox");
	doc.set_attr(mark, "data-part", "box");
	checkbox::mount_mark(doc, mark);
	choice::stacked_text(doc, row, label);

	doc.on_action::<CheckboxChange>(row, move |doc, change| {
		if change.target == row {
			toggle(doc, group, row);
		}
		true
	});
	// Space 与 Enter 都在按下时切换;方向键只移动焦点。
	doc.on(row, EventKind::KeyDown, move |doc, ev| {
		if ev.target != row || ev.mods.primary || ev.mods.secondary || ev.mods.alt {
			return;
		}
		match ev.key {
			Some(Key::Enter | Key::Space) => {
				ev.prevent();
				if !ev.repeat {
					doc.click(row);
				}
			},
			Some(key @ (Key::Up | Key::Down | Key::Home | Key::End)) => {
				ev.prevent();
				move_focus(doc, group, row, key);
			},
			_ => {},
		}
	});
	doc.on(row, EventKind::KeyUp, |_, ev| {
		if ev.key == Some(Key::Space) {
			ev.prevent();
		}
	});
	row
}

fn move_focus(doc: &mut Document, group: NodeId, from: NodeId, key: Key) {
	let Some(state) = doc.state::<State>(group) else {
		return;
	};
	let len = state.rows.len();
	let Some(at) = state.rows.iter().position(|row| row.node == from) else {
		return;
	};
	let next = match key {
		Key::Down => (at + 1) % len,
		Key::Up => (at + len - 1) % len,
		Key::Home => 0,
		_ => len - 1,
	};
	let next = state.rows[next].node;
	doc.focus(next);
}

fn toggle(doc: &mut Document, group: NodeId, row: NodeId) {
	let Some(state) = doc.state_mut::<State>(group) else {
		return;
	};
	let Some(value) = state.rows.iter().find(|r| r.node == row).map(|r| r.value.clone()) else {
		return;
	};
	let mut rest = state.value.clone();
	match rest.iter().position(|v| *v == value) {
		Some(at) => {
			rest.remove(at);
		},
		None => rest.push(value),
	}
	// 按行顺序排列;不在行里的旧值留在末尾。
	let mut next: Vec<String> = Vec::with_capacity(rest.len());
	for row in &state.rows {
		if let Some(at) = rest.iter().position(|v| *v == row.value) {
			next.push(rest.remove(at));
		}
	}
	next.append(&mut rest);
	let on_change = state.on_change.clone();
	if !state.controlled {
		state.value.clone_from(&next);
		apply(doc, group);
	}
	if let Some(handler) = on_change {
		handler(doc, &next);
	}
}

fn apply(doc: &mut Document, group: NodeId) {
	let Some(state) = doc.state::<State>(group) else {
		return;
	};
	let merge = state.merge.clone();
	let rows: Vec<(NodeId, bool, String)> = state
		.rows
		.iter()
		.map(|row| (row.node, state.value.contains(&row.value), row.label.clone()))
		.collect();
	for (node, on, label) in &rows {
		doc.patch_component::<BaseCheckbox>(
			*node,
			BaseCheckbox::default().checked(*on).label(label.clone()),
		);
		if *on {
			doc.set_attr(*node, "data-selected", true);
		} else {
			doc.remove_attr(*node, "data-selected");
		}
	}
	let nodes: Vec<NodeId> = rows.iter().map(|row| row.0).collect();
	merge.update(doc, &nodes);
}
