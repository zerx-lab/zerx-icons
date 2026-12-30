//! 示例登记表:组件名 → 示例 id → 渲染函数。
//!
//! 每个组件一个模块,导出 `COMPONENT`;模块里每个示例是一个函数,名称为示例 id 的 snake_case,
//! 官网按函数名截取源码展示。需要跨帧的状态用 `window.use_keyed_state`。

mod autocomplete;
mod accordion;
mod ask_user_questions;
mod badge;
mod banner;
mod breadcrumb;
mod button;
mod calendar;
mod card;
mod color_picker;
mod carousel_dots;
mod chat_message;
mod code_block;
mod checkbox;
mod checkbox_group;
mod combobox;
mod command_menu;
mod context_menu;
mod data_table;
mod date_picker;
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
mod radio_group;
mod sample_files;
mod select;
mod sidebar;
mod slider;
mod switch;
mod table;
mod table_of_contents;
mod tabs;
mod textarea;
mod thinking_indicator;
mod thinking_steps;
mod toolbar;
mod tooltip;

use gpui_kit::{AnyElement, App, Window};
use serde_json::Value;

/// `props` 只有 `playground` 用得到,其余示例收到 `Value::Null`。
pub type DemoFn = fn(Value, &mut Window, &mut App) -> AnyElement;

pub struct Component {
    /// kebab-case 组件名。
    pub name: &'static str,
    /// (示例 id, 渲染函数)。
    pub demos: &'static [(&'static str, DemoFn)],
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
    color_picker::COMPONENT,
    carousel_dots::COMPONENT,
    chat_message::COMPONENT,
    code_block::COMPONENT,
    checkbox::COMPONENT,
    checkbox_group::COMPONENT,
    combobox::COMPONENT,
    command_menu::COMPONENT,
    context_menu::COMPONENT,
    data_table::COMPONENT,
    date_picker::COMPONENT,
    dialog::COMPONENT,
    dropdown::COMPONENT,
    field::COMPONENT,
    input::COMPONENT,
    input_copy::COMPONENT,
    input_group::COMPONENT,
    input_message::COMPONENT,
    kbd::COMPONENT,
    number_field::COMPONENT,
    radio_group::COMPONENT,
    select::COMPONENT,
    sidebar::COMPONENT,
    slider::COMPONENT,
    switch::COMPONENT,
    table::COMPONENT,
    table_of_contents::COMPONENT,
    tabs::COMPONENT,
    textarea::COMPONENT,
    thinking_indicator::COMPONENT,
    thinking_steps::COMPONENT,
    placeholder::COMPONENT,
    toolbar::COMPONENT,
    tooltip::COMPONENT,
];

pub fn find(component: &str, demo: &str) -> Option<DemoFn> {
    COMPONENTS
        .iter()
        .find(|entry| entry.name == component)?
        .demos
        .iter()
        .find(|(id, _)| *id == demo)
        .map(|&(_, render)| render)
}
