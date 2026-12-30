#[cfg(not(target_family = "wasm"))]
fn main() {
    zerx_ui_gpui_example::run();
}

// wasm 的入口是 `web` 模块导出的函数。
#[cfg(target_family = "wasm")]
fn main() {}
