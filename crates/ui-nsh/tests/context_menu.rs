//! Context menu 的行为:右键与键盘打开、多个触发区、禁用、点外部只关闭、焦点归还。

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Environment, Os};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::button::button;
use zerx_ui_nsh::context_menu::{context_menu, context_menu_content, context_menu_trigger};
use zerx_ui_nsh::menu::menu_item;

fn note(log: Signal<String>, what: &'static str) -> impl Fn() + Copy + 'static {
    move || {
        log.update(|log| {
            log.push_str(what);
            log.push(';');
        })
    }
}

#[component]
fn Files() -> impl IntoElement {
    let log = signal(String::new());
    let disabled = signal(false);
    view()
        .items_start()
        .child(
            context_menu()
                .disabled(disabled)
                .on_open_change(move |open: &bool| {
                    note(log, if *open { "open" } else { "close" })()
                })
                .child(
                    context_menu_trigger()
                        .on_open(note(log, "brief"))
                        .child(button().on_click(note(log, "row")).child("brief.md")),
                )
                .child(
                    context_menu_trigger()
                        .on_open(note(log, "logo"))
                        .child(button().child("logo.svg")),
                )
                .child(
                    context_menu_content()
                        .child(menu_item().label("Rename").on_select(note(log, "rename")))
                        .child(menu_item().label("Delete").on_select(note(log, "delete"))),
                ),
        )
        .child(
            button()
                .on_click(move || disabled.update(|on| *on = !*on))
                .child("Toggle"),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start() -> Headless {
    start_on(Os::MacOs)
}

fn start_on(os: Os) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os,
            ..Environment::default()
        },
        ..EngineConfig::new(windowed_root::<Files>())
    })
    .unwrap();
    app.wait_for("brief.md").unwrap();
    app
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().pop().unwrap_or_default()
}

fn bounds(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen().layout(selector).unwrap().unwrap().bounds
}

fn gone(app: &mut Headless, selector: &str) {
    app.wait_for_gone(selector, Duration::from_secs(2)).unwrap();
}

fn right_click(app: &mut Headless, selector: &str) {
    app.right_click(selector).unwrap();
    app.wait_for("Rename").unwrap();
    app.settle();
}

#[test]
fn a_right_click_opens_at_the_pointer_and_choosing_closes() {
    let mut app = start();
    right_click(&mut app, "logo.svg");
    let target = bounds(&app, "role:button[logo.svg]").center();
    let menu = bounds(&app, "id:zx-menu");
    // 菜单左上角在指针下方 2px,宽 288
    assert!((menu.origin.x.0 - target.x.0).abs() < 1.0, "{menu:?} {target:?}");
    assert!((menu.origin.y.0 - target.y.0 - 2.0).abs() < 1.0, "{menu:?} {target:?}");
    assert_eq!(menu.size.width.0, 288.0);
    app.press("Delete").unwrap();
    gone(&mut app, "Rename");
    assert_eq!(log(&app), "logo;open;delete;close;");
}

#[test]
fn the_right_clicked_area_reports_and_the_first_row_takes_the_keys() {
    let mut app = start();
    right_click(&mut app, "brief.md");
    app.press_key("enter").unwrap();
    gone(&mut app, "Delete");
    assert_eq!(log(&app), "brief;open;rename;close;");
}

#[test]
fn closing_a_pointer_menu_where_presses_move_focus_stays_alive() {
    let mut app = start_on(Os::Linux);
    right_click(&mut app, "logo.svg");
    app.press_key("escape").unwrap();
    gone(&mut app, "Rename");
    right_click(&mut app, "brief.md");
    app.press("Delete").unwrap();
    gone(&mut app, "Rename");
    assert_eq!(log(&app), "logo;open;close;brief;open;delete;close;");
}

#[test]
fn a_press_outside_only_closes() {
    let mut app = start();
    right_click(&mut app, "logo.svg");
    app.press_at("id:zx-menu-shield", point(px(2.0), px(400.0)))
        .unwrap();
    gone(&mut app, "Rename");
    assert_eq!(log(&app), "logo;open;close;");
}

#[test]
fn shift_f10_opens_below_the_focused_area_and_escape_returns() {
    // macOS 没有这个键
    let mut app = start_on(Os::Linux);
    app.press_key("tab").unwrap();
    app.press_key("shift+f10").unwrap();
    app.wait_for("Rename").unwrap();
    app.settle();
    let area = bounds(&app, "role:button[brief.md]");
    let menu = bounds(&app, "id:zx-menu");
    assert!((menu.origin.x.0 - area.origin.x.0 - 8.0).abs() < 1.0, "{menu:?} {area:?}");
    app.press_key("escape").unwrap();
    gone(&mut app, "Rename");
    // 焦点回到原来那个按钮
    app.press_key("enter").unwrap();
    app.settle();
    assert_eq!(log(&app), "brief;open;close;row;");
}

#[test]
fn disabled_keeps_the_platform_menu_until_enabled_again() {
    let mut app = start();
    app.press("Toggle").unwrap();
    app.right_click("brief.md").unwrap();
    app.settle();
    assert!(!app.shows("Rename"));
    assert_eq!(log(&app), "");
    app.press("Toggle").unwrap();
    right_click(&mut app, "brief.md");
}
