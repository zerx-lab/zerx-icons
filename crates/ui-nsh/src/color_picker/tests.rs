use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

/// 日志:每次回调追加一段,`;` 分隔。
fn push(log: Signal<String>, entry: impl AsRef<str>) {
    log.update(|log| {
        log.push_str(entry.as_ref());
        log.push(';');
    });
}

fn frame(log: Signal<String>, child: impl IntoElement) -> impl IntoElement {
    view()
        .w(px(500.0))
        .h(px(700.0))
        .items_start()
        .child(child)
        .child(text(move || log.get()).test_id("log"))
}

fn record(log: Signal<String>) -> impl Fn(&ColorPickerEvent) + 'static {
    move |event: &ColorPickerEvent| {
        if let ColorPickerEvent::ValueChange(value, _) = event {
            push(log, value);
        }
    }
}

#[component]
fn PanelApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        color_picker()
            .swatches(Some(vec![
                "#000000".into(),
                "#FF3B30".into(),
                "#6b97ff".into(),
            ]))
            .on_value_change(record(log))
            .on_format_change(move |format: &ColorFormat| push(log, format.name())),
    )
}

/// 父组件原样回传字符串。
#[component]
fn ControlledApp() -> impl IntoElement {
    let log = signal(String::new());
    let value = signal(SharedString::from("#6B97FF"));
    frame(
        log,
        view()
            .child(
                color_picker()
                    .value(move || Some(value.get()))
                    .default_format(ColorFormat::Oklch)
                    .on_value_change(move |event: &ColorPickerEvent| {
                        if let ColorPickerEvent::ValueChange(next, _) = event {
                            value.set(next.clone());
                            push(log, next);
                        }
                    }),
            )
            .child(
                view()
                    .focusable(true)
                    .role(AccessibilityRole::Button)
                    .label("Set gray")
                    .on_press(move |_: &PressEvent| value.set("#808080".into()))
                    .child(text("Set gray")),
            ),
    )
}

#[component]
fn PopoverApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        color_picker_popover()
            .trigger_label("Fill")
            .on_value_change(move |event: &ColorPickerPopoverEvent| {
                if let ColorPickerPopoverEvent::ValueChange(value, _) = event {
                    push(log, value);
                }
            })
            .on_open_change(move |open: &bool| push(log, if *open { "open" } else { "close" })),
    )
}

#[component]
fn RemovableApp() -> impl IntoElement {
    let log = signal(String::new());
    frame(
        log,
        color_picker_popover()
            .trigger_show_remove(true)
            .on_open_change(move |open: &bool| push(log, if *open { "open" } else { "close" }))
            .on_trigger_remove(move |_: &()| push(log, "remove")),
    )
}

fn start<C: Component<Props: Default>>() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn entries(app: &Headless) -> Vec<String> {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
        .split_terminator(';')
        .map(str::to_owned)
        .collect()
}

fn last(app: &Headless) -> String {
    entries(app).pop().unwrap_or_default()
}

fn settle(app: &mut Headless) {
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    settle(app);
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    settle(app);
}

fn drag(app: &mut Headless, selector: &str, dx: f32, dy: f32) {
    app.drag(selector, point(px(dx), px(dy)), DragOptions::default())
        .unwrap();
    settle(app);
}

fn shown(app: &Headless, label: &str) -> String {
    app.screen()
        .input_text(&format!("label:{label}"))
        .unwrap()
        .unwrap_or_default()
        .to_owned()
}

/// 全选删掉再键入,停在编辑态。
fn type_into(app: &mut Headless, label: &str, typed: &str) {
    let selector = format!("label:{label}");
    app.clear(&selector).unwrap();
    app.type_text(&selector, typed).unwrap();
    settle(app);
}

fn count(app: &Headless, selector: &str) -> usize {
    app.screen().count(selector).unwrap()
}

#[test]
fn the_square_maps_the_pointer_and_clamps_outside_it() {
    let mut app = start::<PanelApp>();
    // 拖出右下角:s=1、v=0
    drag(&mut app, "id:zx-color-square", 500.0, 500.0);
    assert_eq!(last(&app), "#000000");
    // 拖出左上角:s=0、v=1
    drag(&mut app, "id:zx-color-square", -500.0, -500.0);
    assert_eq!(last(&app), "#ffffff");
    // 按在正中:s=0.5、v=0.5,色相没丢
    drag(&mut app, "id:zx-color-square", 0.0, 0.0);
    assert_eq!(last(&app), "#405380");
}

#[test]
fn arrows_move_the_square_by_one_and_ten_percent() {
    let mut app = start::<PanelApp>();
    key(&mut app, "tab");
    key(&mut app, "left");
    // 默认色 s≈0.58、v=1
    assert_eq!(last(&app), "#6e99ff");
    key(&mut app, "shift+left");
    assert_eq!(last(&app), "#87abff");
    key(&mut app, "down");
    assert_eq!(last(&app), "#86a9fc");
}

#[test]
fn the_rails_step_with_arrows_and_alpha_shows_in_the_value() {
    let mut app = start::<PanelApp>();
    key(&mut app, "tab");
    key(&mut app, "tab");
    key(&mut app, "home");
    assert_eq!(last(&app), "#ff6b6b");
    key(&mut app, "tab");
    key(&mut app, "home");
    assert_eq!(last(&app), "#ff6b6b00");
    assert_eq!(shown(&app, "Alpha"), "0%");
}

#[test]
fn page_keys_on_a_rail_step_by_ten_not_a_tenth_of_the_range() {
    let mut app = start::<PanelApp>();
    key(&mut app, "tab");
    key(&mut app, "tab");
    // 色相 0..360:`PageUp` 走 10,不是 36
    key(&mut app, "home");
    key(&mut app, "pageup");
    assert_eq!(last(&app), "#ff846b");
}

#[test]
fn tab_goes_from_the_format_row_straight_into_the_hex_input() {
    let mut app = start::<PanelApp>();
    // 方块、色相、透明度、格式、(取色器)、hex、透明度数值:外框不占一站
    let stops = 6 + usize::from(count(&app, "label:Pick color from screen") > 0);
    for _ in 0..stops {
        key(&mut app, "tab");
    }
    key(&mut app, "down");
    assert_eq!(shown(&app, "Alpha"), "99%");
}

#[test]
fn the_hex_field_commits_on_enter_and_reverts_invalid_text() {
    let mut app = start::<PanelApp>();
    assert_eq!(shown(&app, "Hex"), "6B97FF");
    type_into(&mut app, "Hex", "f00");
    // 键入不即时生效
    assert_eq!(entries(&app), Vec::<String>::new());
    key(&mut app, "enter");
    assert_eq!(last(&app), "#ff0000");
    assert_eq!(shown(&app, "Hex"), "FF0000");
    type_into(&mut app, "Hex", "red");
    key(&mut app, "enter");
    assert_eq!(shown(&app, "Hex"), "FF0000");
    assert_eq!(entries(&app), ["#ff0000"]);
    // `Escape` 丢弃草稿
    type_into(&mut app, "Hex", "0f0");
    key(&mut app, "escape");
    assert_eq!(shown(&app, "Hex"), "FF0000");
    assert_eq!(entries(&app), ["#ff0000"]);
}

#[test]
fn picking_a_format_reemits_the_same_color_and_swaps_the_fields() {
    let mut app = start::<PanelApp>();
    press(&mut app, "label:Color format");
    press(&mut app, "role:menuitemradio[RGB]");
    assert_eq!(entries(&app), ["RGB", "rgb(107, 151, 255)"]);
    assert_eq!(count(&app, "label:Hex"), 0);
    assert_eq!(shown(&app, "Red"), "107");
    assert_eq!(shown(&app, "Blue"), "255");
    assert_eq!(count(&app, "role:menuitemradio[RGB]"), 0);
}

#[test]
fn channel_fields_scrub_click_to_edit_and_step_with_keys() {
    let mut app = start::<PanelApp>();
    press(&mut app, "label:Color format");
    press(&mut app, "role:menuitemradio[RGB]");
    // 横向拖改数:每 px 一步
    drag(&mut app, "id:zx-color-scrub-red", 40.0, 0.0);
    let scrubbed: u32 = shown(&app, "Red").parse().unwrap();
    assert!((135..=147).contains(&scrubbed), "{scrubbed}");
    drag(&mut app, "id:zx-color-scrub-red", -400.0, 0.0);
    assert_eq!(shown(&app, "Red"), "0");
    // 不拖就松开是编辑
    press(&mut app, "id:zx-color-scrub-green");
    key(&mut app, "up");
    assert_eq!(shown(&app, "Green"), "152");
    key(&mut app, "shift+down");
    assert_eq!(shown(&app, "Green"), "142");
    key(&mut app, "end");
    assert_eq!(shown(&app, "Green"), "255");
    // 越界夹住,失焦提交
    type_into(&mut app, "Blue", "900");
    key(&mut app, "enter");
    assert_eq!(shown(&app, "Blue"), "255");
    type_into(&mut app, "Alpha", "50");
    key(&mut app, "tab");
    assert_eq!(last(&app), "rgba(0, 255, 255, 0.5)");
}

#[test]
fn a_hue_typed_past_the_range_wraps() {
    let mut app = start::<PanelApp>();
    press(&mut app, "label:Color format");
    press(&mut app, "role:menuitemradio[HSL]");
    type_into(&mut app, "Hue", "361");
    key(&mut app, "enter");
    assert_eq!(shown(&app, "Hue"), "1");
}

#[test]
fn a_swatch_writes_its_color_and_marks_itself_without_losing_the_hue() {
    let mut app = start::<PanelApp>();
    let selected = |app: &Headless, label: &str| {
        app.screen()
            .selected(&format!("label:{label}"))
            .unwrap()
    };
    assert!(selected(&app, "Select color #6b97ff"));
    press(&mut app, "label:Select color #000000");
    assert_eq!(last(&app), "#000000");
    assert!(selected(&app, "Select color #000000"));
    assert!(!selected(&app, "Select color #6b97ff"));
    // 黑色里色相还在:拖到右上角回到原色相的纯色
    drag(&mut app, "id:zx-color-square", 500.0, -500.0);
    assert_eq!(last(&app), "#004cff");
}

#[test]
fn a_controlled_echo_keeps_the_hue_and_a_foreign_value_replaces_the_color() {
    let mut app = start::<ControlledApp>();
    // 色度调到 0 再调回来
    type_into(&mut app, "Chroma", "0");
    key(&mut app, "enter");
    assert_eq!(last(&app), "oklch(69.3% 0.000 265.2)");
    type_into(&mut app, "Chroma", "0.1");
    key(&mut app, "enter");
    assert_eq!(last(&app), "oklch(69.3% 0.100 265.2)");
    press(&mut app, "label:Set gray");
    assert_eq!(shown(&app, "Chroma"), "0.00");
}

#[test]
fn the_popover_opens_and_escape_returns_focus_to_the_trigger() {
    let mut app = start::<PopoverApp>();
    assert_eq!(count(&app, "id:zx-color-picker"), 0);
    press(&mut app, "label:Fill 6B97FF");
    assert_eq!(count(&app, "id:zx-color-picker"), 1);
    // 焦点在色彩方块上
    key(&mut app, "left");
    assert_eq!(last(&app), "#6e99ff");
    key(&mut app, "escape");
    assert_eq!(count(&app, "id:zx-color-picker"), 0);
    assert_eq!(last(&app), "close");
    // 焦点回触发器:回车再次打开
    key(&mut app, "enter");
    assert_eq!(last(&app), "open");
}

#[test]
fn escape_in_a_field_keeps_the_popover_open() {
    let mut app = start::<PopoverApp>();
    press(&mut app, "label:Fill 6B97FF");
    type_into(&mut app, "Hex", "000");
    key(&mut app, "escape");
    assert_eq!(count(&app, "id:zx-color-picker"), 1);
    assert_eq!(shown(&app, "Hex"), "6B97FF");
}

#[test]
fn a_press_outside_closes_and_toggle_spam_ends_on_the_last_press() {
    let mut app = start::<PopoverApp>();
    press(&mut app, "label:Fill 6B97FF");
    // 下方那块遮挡层
    app.press_at("id:zx-popover-cover >> nth=1", point(px(400.0), px(400.0)))
        .unwrap();
    settle(&mut app);
    assert_eq!(count(&app, "id:zx-color-picker"), 0);
    // 退场中重新打开
    for _ in 0..5 {
        app.press("label:Fill 6B97FF").unwrap();
        app.fast_forward(Duration::from_millis(20)).unwrap();
    }
    settle(&mut app);
    assert_eq!(count(&app, "id:zx-color-picker"), 1);
    assert_eq!(last(&app), "open");
}

#[test]
fn the_remove_button_does_not_open_the_panel() {
    let mut app = start::<RemovableApp>();
    press(&mut app, "label:Remove color");
    assert_eq!(entries(&app), ["remove"]);
    assert_eq!(count(&app, "id:zx-color-picker"), 0);
    press(&mut app, "label:6B97FF");
    assert_eq!(count(&app, "id:zx-color-picker"), 1);
    // 打开时移除按钮仍可点
    press(&mut app, "label:Remove color");
    assert_eq!(entries(&app), ["remove", "open", "remove"]);
}

#[test]
fn the_eyedropper_appears_only_where_supported_and_a_cancel_changes_nothing() {
    let mut app = start::<PanelApp>();
    assert_eq!(count(&app, "label:Pick color from screen"), 0);
    app.on_screen_color(None).unwrap();
    settle(&mut app);
    press(&mut app, "label:Pick color from screen");
    assert_eq!(entries(&app), Vec::<String>::new());
    app.on_screen_color(Some(rgb(0x00FF00).into())).unwrap();
    press(&mut app, "label:Pick color from screen");
    assert_eq!(last(&app), "#00ff00");
}

#[test]
fn reduced_motion_still_opens_closes_and_drags() {
    let mut app = start::<PopoverApp>();
    app.set_environment("reduceMotion", |env| env.reduce_motion = true)
        .unwrap();
    settle(&mut app);
    press(&mut app, "label:Fill 6B97FF");
    drag(&mut app, "id:zx-color-square", 500.0, 500.0);
    assert_eq!(last(&app), "#000000");
    key(&mut app, "escape");
    assert_eq!(count(&app, "id:zx-color-picker"), 0);
}
