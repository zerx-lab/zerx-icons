//! 官网里的实时预览:一次只显示一个示例。页面与应用之间的胶水在 `web/index.html`。

use std::cell::RefCell;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use wasm_bindgen::prelude::*;
use zerx_ui_gpui::{Radius, SANS, ThemeMode, ZxSize, ZxTheme, reset_wheel_areas};

use crate::demos::{self, DemoFn};

#[wasm_bindgen]
extern "C" {
    /// 页面定义的函数,把消息转给父页面。
    #[wasm_bindgen(js_name = zerxPost)]
    fn post(kind: &str, message: Option<String>);
}

thread_local! {
    static APP: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

struct Props(Value);

impl Global for Props {}

struct LiveView {
    demo: DemoFn,
}

impl Render for LiveView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        reset_wheel_areas(cx);
        let props = cx.global::<Props>().0.clone();
        let demo = (self.demo)(props, window, cx);
        // 同网页的 `place-items: safe center`:放得下时居中,比预览区高时从顶部内边距开始。
        crate::page(cx).flex().flex_col().p_4().child(
            div()
                .flex()
                .flex_grow(1.)
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(demo),
        )
    }
}

/// `query` 是页面地址里的查询参数:`component`、`demo`、`theme`、`accent`、`radius`、`size`、`props`。
#[wasm_bindgen]
pub fn run(query: &str) {
    gpui_kit::platform::web_init();
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        post("zerx:error", Some(info.to_string()));
    }));

    let query: Value = serde_json::from_str(query).unwrap_or_default();
    let component = query["component"].as_str().unwrap_or_default();
    let demo = query["demo"].as_str().unwrap_or_default();
    let Some(demo) = demos::find(component, demo) else {
        return post("zerx:error", Some(format!("unknown demo: {component}/{demo}")));
    };
    let props: Value = query["props"]
        .as_str()
        .and_then(|json| serde_json::from_str(json).ok())
        .unwrap_or_default();

    let app = gpui_kit::platform::single_threaded_web()
        .run_embedded(move |cx| launch(demo, &query, props, cx));
    APP.set(Some(app));
}

fn launch(demo: DemoFn, config: &Value, props: Value, cx: &mut App) {
    zerx_ui_gpui::init(cx);
    cx.set_global(Props(props));
    apply_config(config, cx);

    let window = cx.open_window(WindowOptions::default(), move |window, cx| {
        let view = cx.new(|_| LiveView { demo });
        cx.new(|cx| gpui_kit::base::Root::new(view, window, cx).font_family(SANS))
    });
    cx.spawn(async move |_| match window.await {
        Ok(_) => post("zerx:ready", None),
        Err(error) => post("zerx:error", Some(format!("{error:#}"))),
    })
    .detach();
}

/// 父页面发来的 `zerx:config` 消息(JSON)。
#[wasm_bindgen]
pub fn receive(message: &str) {
    let Ok(mut message) = serde_json::from_str::<Value>(message) else {
        return;
    };
    APP.with_borrow(|app| {
        let Some(app) = app else {
            return;
        };
        // 经 `AsyncApp` 更新,改动引起的重绘才会立即派发。
        app.to_async().update(|cx| {
            // 图形环境还在初始化。
            if !cx.has_global::<Props>() {
                return;
            }
            if let Some(props) = message.get_mut("props") {
                cx.set_global(Props(props.take()));
            }
            apply_config(&message["config"], cx);
        });
    });
}

/// 窗口坐标 (`x`, `y`) 处的滚轮是否归应用;否则页面应当照常滚动。
#[wasm_bindgen]
pub fn wants_wheel(x: f32, y: f32) -> bool {
    APP.with_borrow(|app| {
        app.as_ref()
            .is_some_and(|app| app.update(|cx| zerx_ui_gpui::wants_wheel(point(px(x), px(y)), cx)))
    })
}

fn apply_config(config: &Value, cx: &mut App) {
    ZxTheme::update(cx, |theme| {
        if let Some(mode) = config["theme"].as_str() {
            theme.mode = if mode == "dark" {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
        }
        if let Some(accent) = config["accent"].as_str().and_then(parse_color) {
            theme.accent = accent;
        }
        theme.radius = match config["radius"].as_str() {
            Some("sharp") => Radius::Sharp,
            Some("rounded") => Radius::Rounded,
            Some("pill") => Radius::Pill,
            _ => theme.radius,
        };
        theme.size = match config["size"].as_str() {
            Some("default") => ZxSize::Default,
            Some("compact") => ZxSize::Compact,
            _ => theme.size,
        };
    });
}

/// `#RRGGBB` 或 `#RRGGBBAA`,返回 `0xRRGGBBAA`。
fn parse_color(text: &str) -> Option<u32> {
    let hex = text.strip_prefix('#')?;
    let value = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some(value << 8 | 0xff),
        8 => Some(value),
        _ => None,
    }
}
