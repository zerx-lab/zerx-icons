//! Zerx UI 的 gpui 示例应用:编译成 wasm 时一次显示一个示例,供官网嵌入;原生运行时列出全部示例。

pub mod demos;
#[cfg(not(target_family = "wasm"))]
mod gallery;
#[cfg(target_family = "wasm")]
mod web;

#[cfg(not(target_family = "wasm"))]
pub use gallery::run;

use gpui_kit::{App, Div, Styled as _, div};
use zerx_ui_gpui::{ActiveZx as _, SANS, color};

/// 铺满窗口的页面:底色与默认文字样式。
fn page(cx: &App) -> Div {
    let colors = cx.zx().colors();
    div()
        .size_full()
        .font_family(SANS)
        .bg(color(colors.background))
        .text_color(color(colors.foreground))
}
