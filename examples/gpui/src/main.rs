mod gallery;

use gallery::Gallery;
use gpui_kit::*;

fn main() {
    gpui_kit::application().with_assets(gallery::assets()).run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, gallery::SIZE, cx)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Gallery::default())).detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
