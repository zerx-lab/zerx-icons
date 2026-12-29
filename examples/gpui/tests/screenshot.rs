//! 用 gpui 的离屏渲染画出示例,写到 `target/screenshots`:浅色与深色各一张静止、两张播放途中、一张播放之后。

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[path = "../src/gallery.rs"]
mod gallery;

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn main() {
    println!("screenshot: 跳过,gpui 在这个平台上没有离屏渲染");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn main() {
    use std::{path::Path, sync::Arc, time::Duration};

    use gpui_kit::{
        AppContext, HeadlessAppContext,
        component::{Theme, ThemeMode},
        platform::{current_headless_renderer, current_platform},
    };

    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/screenshots");
    std::fs::create_dir_all(&directory).unwrap();
    for (name, mode) in [("light", ThemeMode::Light), ("dark", ThemeMode::Dark)] {
        let mut cx = HeadlessAppContext::with_platform(current_platform(true).text_system(), Arc::new(gallery::assets()), current_headless_renderer);
        cx.update(|cx| {
            gpui_kit::init(cx);
            Theme::change(mode, None, cx);
        });
        let window = cx.open_window(gallery::SIZE, |_, cx| cx.new(|_| gallery::Gallery::default())).unwrap();
        for (step, playing, wait) in [("still", false, 0), ("start", true, 0), ("early", true, 90), ("late", true, 160), ("held", true, 1500), ("back", false, 1500)] {
            cx.update(|cx| {
                window.update(cx, |gallery, _, cx| {
                    gallery.playing = playing;
                    cx.notify();
                })
            })
            .unwrap();
            cx.run_until_parked();
            cx.advance_clock(Duration::from_millis(wait));
            cx.update(|cx| window.update(cx, |_, window, _| window.refresh())).unwrap();
            cx.run_until_parked();
            let path = directory.join(format!("{name}-{step}.png"));
            cx.capture_screenshot(window.into()).unwrap().save(&path).unwrap();
            println!("{}", path.display());
        }
    }
}
