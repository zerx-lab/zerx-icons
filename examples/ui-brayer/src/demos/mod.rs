//! 示例注册表:组件名 → 示例 id → 渲染函数。每个组件一个模块,模块导出 [`Component`],这里登记一行。

mod accordion;
mod ask_user_questions;
mod autocomplete;
mod badge;
mod banner;
mod breadcrumb;
mod button;
mod calendar;
mod card;
mod carousel_dots;
mod chat_message;
mod sample_files;
mod checkbox;
mod checkbox_group;
mod code_block;
mod color_picker;
mod combobox;
mod command_menu;
mod context_menu;
mod data_table;
mod date_picker;
mod select;
mod radio_group;
mod sidebar;
mod slider;
mod switch;
mod table;
mod table_of_contents;
mod tabs;
mod dialog;
mod dropdown;
mod field;
mod input;
mod input_copy;
mod input_group;
mod input_message;
mod kbd;
mod number_field;
mod placeholder;
mod textarea;
mod thinking_indicator;
mod thinking_steps;
mod toolbar;
mod tooltip;

use brayer::ui::{Document, NodeId};
use serde_json::Value;

/// 把示例装进 `parent`。`props` 是 playground 的属性对象,其他示例收到 `null`。
pub type Render = fn(doc: &mut Document, parent: NodeId, props: &Value);

pub struct Component {
	/// 组件名,kebab-case,与 `components/<name>` 一致。
	pub name:  &'static str,
	/// (示例 id, 渲染函数),id 与 `meta.json` 一致。
	pub demos: &'static [(&'static str, Render)],
}

pub const COMPONENTS: &[Component] = &[
	accordion::COMPONENT,
	ask_user_questions::COMPONENT,
	autocomplete::COMPONENT,
	badge::COMPONENT,
	banner::COMPONENT,
	breadcrumb::COMPONENT,
	button::COMPONENT,
	calendar::COMPONENT,
	card::COMPONENT,
	carousel_dots::COMPONENT,
	chat_message::COMPONENT,
	checkbox::COMPONENT,
	checkbox_group::COMPONENT,
	code_block::COMPONENT,
	color_picker::COMPONENT,
	combobox::COMPONENT,
	command_menu::COMPONENT,
	context_menu::COMPONENT,
	data_table::COMPONENT,
	date_picker::COMPONENT,
	select::COMPONENT,
	radio_group::COMPONENT,
	sidebar::COMPONENT,
	slider::COMPONENT,
	switch::COMPONENT,
	table::COMPONENT,
	table_of_contents::COMPONENT,
	tabs::COMPONENT,
	dialog::COMPONENT,
	dropdown::COMPONENT,
	field::COMPONENT,
	input::COMPONENT,
	input_copy::COMPONENT,
	input_group::COMPONENT,
	input_message::COMPONENT,
	number_field::COMPONENT,
	kbd::COMPONENT,
	placeholder::COMPONENT,
	textarea::COMPONENT,
	thinking_indicator::COMPONENT,
	thinking_steps::COMPONENT,
	toolbar::COMPONENT,
	tooltip::COMPONENT,
];

pub fn find(component: &str, demo: &str) -> Option<Render> {
	COMPONENTS
		.iter()
		.find(|c| c.name == component)?
		.demos
		.iter()
		.find_map(|&(id, render)| (id == demo).then_some(render))
}
