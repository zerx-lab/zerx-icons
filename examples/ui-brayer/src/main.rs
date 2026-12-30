//! `cargo run` 打开示例列表;`cargo run -- <component> <demo>` 只打开一个示例;
//! `cargo run -- shot --theme both` 按 `goldens/` 里的脚本离屏截图。

#[cfg(not(target_arch = "wasm32"))]
use zerx_ui_brayer_demo::main;

/// 网页版的入口是库导出的 `mount`,没有命令行。
#[cfg(target_arch = "wasm32")]
fn main() {}
