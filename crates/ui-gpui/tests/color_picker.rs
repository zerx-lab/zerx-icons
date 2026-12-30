//! 颜色换算与 `ColorPicker`:色相在灰阶时保留、通道编辑、拖动、键盘、格式切换、色板与弹层。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Modifiers, MouseButton, Pixels, Render, TestAppContext,
    VisualTestContext, Window, div, point, px,
};
use zerx_ui_gpui::*;

#[test]
fn parses_every_notation_and_formats_back() {
    let hex = |input: &str| normalize_color(input);
    assert_eq!(hex("#6B97FF").as_deref(), Some("#6b97ffff"));
    assert_eq!(hex("6b9").as_deref(), Some("#66bb99ff"));
    assert_eq!(hex("rgba(0, 0, 0, 0.5)").as_deref(), Some("#00000080"));
    assert_eq!(hex("rgb(100% 0% 0% / 50%)").as_deref(), Some("#ff000080"));
    assert_eq!(hex("hsl(120deg, 100%, 50%)").as_deref(), Some("#00ff00ff"));
    assert_eq!(hex("oklch(100% 0 0)").as_deref(), Some("#ffffffff"));
    for bad in ["red", "#12", "rgb(1,2)", "rgb(inf,0,0)", "rgb(1,2,3,4,5)"] {
        assert_eq!(hex(bad), None, "{bad}");
    }

    let color = parse_hsva("#6B97FF", 0.0).expect("颜色");
    assert_eq!(format_color(color, ColorFormat::Hex, None), "#6b97ff");
    assert_eq!(format_color(color, ColorFormat::Rgb, None), "rgb(107, 151, 255)");
    assert_eq!(format_color(color, ColorFormat::Hsl, None), "hsl(222, 100%, 71%)");
    let oklch = format_color(color, ColorFormat::Oklch, None);
    assert_eq!(normalize_color(&oklch).as_deref(), Some("#6b97ffff"));
}

#[test]
fn gray_keeps_the_hue_through_edits() {
    let blue = parse_hsva("#6B97FF", 0.0).expect("颜色");
    // 灰阶解析沿用给定色相;`hsl()` 自带色相。
    assert_eq!(parse_hsva("#808080", blue.h).expect("灰").h, blue.h);
    assert_eq!(parse_hsva("hsl(40, 0%, 50%)", blue.h).expect("灰").h, 40.0);
    assert_eq!(parse_hsva("oklch(60% 0 123)", blue.h).expect("灰").h, blue.h);

    let spec = |format, at: usize| color_channels(format)[at];
    let state = ColorState {
        color: blue,
        ok_hue: None,
    };
    let gray = set_channel(state, &spec(ColorFormat::Hsl, 1), 0.0);
    assert_eq!((gray.color.s, gray.color.h.round()), (0.0, blue.h.round()));
    // 色相回绕:361→1、−1→359、360 保持。
    let hue = spec(ColorFormat::Hsl, 0);
    assert_eq!(limit_channel(361.0, &hue), 1.0);
    assert_eq!(limit_channel(-1.0, &hue), 359.0);
    assert_eq!(limit_channel(360.0, &hue), 360.0);
    assert_eq!(set_channel(gray, &hue, 200.0).color.h, 200.0);
    // OKLCH 色相黏住键入的值。
    let typed = set_channel(state, &spec(ColorFormat::Oklch, 2), 90.0);
    assert_eq!(
        channel_value(typed.color, ColorChannel::OkH, typed.ok_hue),
        90.0
    );
}

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui_kit::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(300));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} 应当在画面上"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

type Log = Rc<RefCell<Vec<String>>>;

fn picker(
    log: &Log,
    build: impl Fn(ColorPicker) -> ColorPicker + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let log = log.clone();
    move |_, _| {
        let log = log.clone();
        build(ColorPicker::new("picker").on_value_change(move |value, _, _, _| {
            log.borrow_mut().push(value.to_owned())
        }))
        .into_any_element()
    }
}

fn last(log: &Log) -> String {
    log.borrow().last().cloned().unwrap_or_default()
}

#[gpui_kit::test]
fn dragging_the_square_sets_saturation_and_brightness(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, picker(&log, |p| p.default_value("#ff0000")));
    let square = bounds(cx, "zx-color-square");
    cx.simulate_mouse_down(square.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(last(&log), "#804040");
    // 拖出左下角:饱和度、明度夹在 0。
    let outside = point(square.left() - px(40.), square.bottom() + px(40.));
    cx.simulate_mouse_move(outside, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(last(&log), "#000000");
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    // 黑色上色相仍是红:往右上拖回纯红。
    keys(cx, "shift-up shift-up shift-up shift-up shift-up shift-up shift-up shift-up shift-up shift-up");
    keys(cx, "shift-right shift-right shift-right shift-right shift-right shift-right shift-right shift-right shift-right shift-right");
    assert_eq!(last(&log), "#ff0000");
}

#[gpui_kit::test]
fn typed_hex_and_channel_keys_commit(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| p.default_format(ColorFormat::Rgb).default_value("#102030")),
    );
    // 第一个通道是红:点开编辑,上下键步进,Shift 大步。
    click(cx, "zx-color-scrub-1");
    keys(cx, "up");
    assert_eq!(last(&log), "rgb(17, 32, 48)");
    keys(cx, "shift-down");
    assert_eq!(last(&log), "rgb(7, 32, 48)");
    cx.simulate_input("999");
    keys(cx, "enter");
    assert_eq!(last(&log), "rgb(255, 32, 48)", "超出范围夹住");
    let count = log.borrow().len();
    cx.simulate_input("12");
    keys(cx, "escape");
    assert_eq!(log.borrow().len(), count, "Esc 丢弃草稿");
}

#[gpui_kit::test]
fn scrubbing_a_channel_changes_it_without_focus(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| p.default_format(ColorFormat::Rgb).default_value("#102030")),
    );
    let start = bounds(cx, "zx-color-scrub-2").center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let to = point(start.x + px(10.), start.y);
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(last(&log), "rgb(16, 42, 48)");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds("zx-color-scrub-2").is_some(), "拖过就不进入编辑");
}

#[gpui_kit::test]
fn swatch_and_format_menu_report_in_the_new_format(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(
        cx,
        picker(&log, |p| p.default_value("#6B97FF").swatches(["#ff3b30"])),
    );
    click(cx, "zx-color-swatch-0");
    assert_eq!(last(&log), "#ff3b30");
    click(cx, "zx-color-format");
    click(cx, "zx-menu-row-RGB");
    assert_eq!(last(&log), "rgb(255, 59, 48)", "换格式按新格式回调");
    assert!(cx.debug_bounds("zx-color-field-4").is_some(), "RGBA 四个字段");
}

#[gpui_kit::test]
fn popover_opens_on_the_square_and_escape_returns(cx: &mut TestAppContext) {
    let open_log = Rc::new(RefCell::new(Vec::new()));
    let seen = open_log.clone();
    let cx = open(cx, move |_, _| {
        let seen = seen.clone();
        ColorPickerPopover::new("popover")
            .default_value("#6B97FF")
            .on_open_change(move |open, _, _| seen.borrow_mut().push(open))
            .into_any_element()
    });
    click(cx, "zx-color-trigger");
    assert!(cx.debug_bounds("zx-color-square").is_some());
    keys(cx, "escape");
    assert_eq!(*open_log.borrow(), [true, false]);
    assert!(cx.debug_bounds("zx-color-square").is_none());
    // 焦点回到触发器,回车再打开。
    keys(cx, "enter");
    assert_eq!(*open_log.borrow(), [true, false, true]);
}

#[gpui_kit::test]
fn popover_flips_above_and_never_covers_the_trigger(cx: &mut TestAppContext) {
    // 触发器贴着窗口底部;`height` 决定上方放不放得下整个面板。
    let cx = open(cx, |_, _| {
        div()
            .h_full()
            .flex()
            .flex_col()
            .justify_end()
            .child(ColorPickerPopover::new("popover").default_value("#6B97FF"))
            .into_any_element()
    });
    for height in [900., 260.] {
        cx.simulate_resize(gpui_kit::size(px(600.), px(height)));
        settle(cx);
        click(cx, "zx-color-trigger");
        let trigger = bounds(cx, "zx-color-trigger");
        let panel = bounds(cx, "zx-popover");
        assert!(panel.bottom() <= trigger.top(), "{height}: {panel:?} {trigger:?}");
        assert!(panel.top() >= px(0.), "{height}: {panel:?}");
        keys(cx, "escape");
    }
}
