//! `ZxTheme` 的明暗要同时作用于 NSH 自己的配色,TSX 的 token 类才会跟着变。

use nsh_core::platform::ColorScheme;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::theme::{Mode, is_dark, zx_theme};

#[component]
fn App() -> impl IntoElement {
    let mode = signal(Mode::System);
    on_key("d", move |_| mode.set(Mode::Dark));
    on_key("l", move |_| mode.set(Mode::Light));
    on_key("s", move |_| mode.set(Mode::System));
    zx_theme()
        .mode(mode)
        .child(text(move || format!("nsh {} zx {}", dark(), is_dark())))
}

#[test]
fn mode_switches_the_color_scheme_of_nsh() {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<App>())).unwrap();
    app.wait_for("nsh false zx false").unwrap();

    app.press_key("d").unwrap();
    app.wait_for("nsh true zx true").unwrap();

    // 系统是深色时,强制浅色仍然是浅色;回到 system 后跟随系统
    app.set_environment("dark", |env| env.color_scheme = ColorScheme::Dark)
        .unwrap();
    app.press_key("l").unwrap();
    app.wait_for("nsh false zx false").unwrap();
    app.press_key("s").unwrap();
    app.wait_for("nsh true zx true").unwrap();
}
