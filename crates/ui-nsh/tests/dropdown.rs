//! Dropdown 的行为:开合、键盘、焦点归还、点外部、子菜单、多选与搜索。

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Environment, Os};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::button::button;
use zerx_ui_nsh::dropdown::{
    dropdown, dropdown_content, dropdown_menu, dropdown_search, dropdown_sub,
    dropdown_sub_content, dropdown_sub_trigger, dropdown_trigger,
};
use zerx_ui_nsh::menu::menu_item;

/// 记下发生过什么,画在屏幕上给测试读。
fn note(log: Signal<String>, what: &'static str) -> impl Fn() + Copy + 'static {
    move || {
        log.update(|log| {
            log.push_str(what);
            log.push(';');
        })
    }
}

#[component]
fn Actions() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            dropdown_menu()
                .on_open_change(move |open: &bool| {
                    note(log, if *open { "open" } else { "close" })()
                })
                .child(dropdown_trigger().child(button().child("Options")))
                .child(
                    dropdown_content()
                        .child(menu_item().label("Edit").on_select(note(log, "edit")))
                        .child(
                            menu_item()
                                .label("Move")
                                .disabled(true)
                                .on_select(note(log, "move")),
                        )
                        .child(menu_item().label("Archive").on_select(note(log, "archive")))
                        .child(
                            dropdown_sub()
                                .child(dropdown_sub_trigger().label("Share"))
                                .child(dropdown_sub_content().child(
                                    menu_item().label("Copy link").on_select(note(log, "link")),
                                )),
                        ),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn Columns() -> impl IntoElement {
    let name = signal(false);
    let status = signal(false);
    let query = signal(SharedString::default());
    let shown = move |label: &str| label.to_lowercase().contains(&*query.get().to_lowercase());
    view().items_start().child(
        dropdown_menu()
            .child(dropdown_trigger().child(button().child("Columns")))
            .child(
                dropdown_content()
                    .multiple(true)
                    .child(
                        dropdown_search()
                            .value(move || Some(query.get()))
                            .on_value_change(move |next: &SharedString| query.set(next.clone())),
                    )
                    .child(when(
                        move || shown("Name"),
                        move || {
                            menu_item()
                                .label("Name")
                                .checked(move || Some(name.get()))
                                .on_select(move || name.update(|on| *on = !*on))
                        },
                    ))
                    .child(when(
                        move || shown("Status"),
                        move || {
                            menu_item()
                                .label("Status")
                                .checked(move || Some(status.get()))
                                .on_select(move || status.update(|on| *on = !*on))
                        },
                    )),
            ),
    )
}

#[component]
fn Inline() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            dropdown()
                .child(menu_item().label("List").on_select(note(log, "list")))
                .child(menu_item().label("Board").disabled(true))
                .child(menu_item().label("Calendar").on_select(note(log, "calendar"))),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start<T: Component>(ready: &str) -> Headless
where
    T::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            ..Environment::default()
        },
        ..EngineConfig::new(windowed_root::<T>())
    })
    .unwrap();
    app.wait_for(ready).unwrap();
    // 行的位置量到之后键盘顺序才有
    app.settle();
    app
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().remove(0)
}

fn gone(app: &mut Headless, selector: &str) {
    app.wait_for_gone(selector, Duration::from_secs(2)).unwrap();
}

/// Tab 到 trigger,再用回车打开。
fn open_by_keyboard(app: &mut Headless) {
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Archive").unwrap();
}

#[test]
fn a_press_opens_the_menu_and_choosing_a_row_closes_it() {
    let mut app = start::<Actions>("Options");
    assert!(!app.shows("Edit"));
    app.press("Options").unwrap();
    app.wait_for("Edit").unwrap();
    app.press("Edit").unwrap();
    gone(&mut app, "Edit");
    assert_eq!(log(&app), "open;edit;close;");
}

#[test]
fn arrows_skip_disabled_rows_and_enter_chooses() {
    let mut app = start::<Actions>("Options");
    open_by_keyboard(&mut app);
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    gone(&mut app, "Edit");
    assert_eq!(log(&app), "open;archive;close;");
}

#[test]
fn typing_jumps_to_the_row_that_starts_with_it() {
    let mut app = start::<Actions>("Options");
    open_by_keyboard(&mut app);
    app.press_key("a").unwrap();
    app.press_key("enter").unwrap();
    gone(&mut app, "Edit");
    assert_eq!(log(&app), "open;archive;close;");
}

#[test]
fn escape_closes_and_puts_the_focus_back_on_the_trigger() {
    let mut app = start::<Actions>("Options");
    open_by_keyboard(&mut app);
    app.press_key("escape").unwrap();
    gone(&mut app, "Edit");
    // 回车按的是 trigger,菜单又开了
    app.press_key("enter").unwrap();
    app.wait_for("Edit").unwrap();
    assert_eq!(log(&app), "open;close;open;");
}

#[test]
fn every_opening_moves_the_focus_into_the_menu() {
    let mut app = start::<Actions>("Options");
    app.press_key("tab").unwrap();
    for _ in 0..3 {
        app.press_key("enter").unwrap();
        app.wait_for("Archive").unwrap();
        app.settle();
        // 焦点在菜单里:回车选中首行,而不是再按一次 trigger
        app.press_key("enter").unwrap();
        gone(&mut app, "Edit");
    }
    // 子菜单挂在父面板上,重开之后也要接得上
    for _ in 0..2 {
        app.press_key("enter").unwrap();
        app.wait_for("Archive").unwrap();
        app.settle();
        app.press_key("end").unwrap();
        app.press_key("right").unwrap();
        app.wait_for("Copy link").unwrap();
        app.settle();
        app.press_key("enter").unwrap();
        gone(&mut app, "Edit");
    }
    assert_eq!(
        log(&app),
        "open;edit;close;".repeat(3) + &"open;link;close;".repeat(2)
    );
}

#[test]
fn a_submenu_left_by_escape_opens_again_with_the_next_menu() {
    let mut app = start::<Actions>("Options");
    app.press_key("tab").unwrap();
    for _ in 0..3 {
        app.press_key("enter").unwrap();
        app.wait_for("Archive").unwrap();
        app.settle();
        app.press_key("end").unwrap();
        app.press_key("right").unwrap();
        app.wait_for("Copy link").unwrap();
        app.settle();
        app.press_key("escape").unwrap();
        gone(&mut app, "Copy link");
        app.press_key("escape").unwrap();
        gone(&mut app, "Edit");
    }
}

#[test]
fn a_press_outside_closes_the_menu() {
    let mut app = start::<Actions>("Options");
    app.press("Options").unwrap();
    app.wait_for("Edit").unwrap();
    app.press("id:zx-menu-shield").unwrap();
    gone(&mut app, "Edit");
    assert_eq!(log(&app), "open;close;");
}

#[test]
fn the_keyboard_opens_and_leaves_a_submenu() {
    let mut app = start::<Actions>("Options");
    open_by_keyboard(&mut app);
    app.press_key("end").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("Copy link").unwrap();
    app.press_key("left").unwrap();
    gone(&mut app, "Copy link");
    assert!(app.shows("Edit"));
    // 焦点回到触发行,Escape 只关一层
    app.press_key("enter").unwrap();
    app.wait_for("Copy link").unwrap();
    app.press_key("escape").unwrap();
    gone(&mut app, "Copy link");
    assert!(app.shows("Edit"));
}

#[test]
fn a_press_opens_a_submenu_and_choosing_inside_closes_everything() {
    let mut app = start::<Actions>("Options");
    app.press("Options").unwrap();
    app.wait_for("Share").unwrap();
    app.press("Share").unwrap();
    app.wait_for("Copy link").unwrap();
    app.press("Copy link").unwrap();
    gone(&mut app, "Edit");
    gone(&mut app, "Copy link");
    assert_eq!(log(&app), "open;link;close;");
}

#[test]
fn resting_on_the_row_opens_the_submenu_and_moving_away_closes_it() {
    let mut app = start::<Actions>("Options");
    app.press("Options").unwrap();
    app.wait_for("Share").unwrap();
    app.hover("Share").unwrap();
    app.wait_for("Copy link").unwrap();
    app.hover("Edit").unwrap();
    gone(&mut app, "Copy link");
    assert!(app.shows("Edit"));
}

#[test]
fn a_multiple_menu_stays_open_and_the_search_filters_it() {
    let mut app = start::<Columns>("Columns");
    app.press("Columns").unwrap();
    app.wait_for("Status").unwrap();
    app.press("Name").unwrap();
    assert!(app.shows("Status"), "choosing a checkbox row keeps it open");
    app.type_text("id:zx-menu-search", "stat").unwrap();
    gone(&mut app, "Name");
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.shows("Status"));
    app.press_key("escape").unwrap();
    gone(&mut app, "Status");
    // 重新打开是完整列表
    app.press("Columns").unwrap();
    app.wait_for("Name").unwrap();
    app.wait_for("Status").unwrap();
}

#[test]
fn the_inline_panel_is_one_tab_stop_moved_by_arrows() {
    let mut app = start::<Inline>("List");
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert_eq!(log(&app), "calendar;");
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert_eq!(log(&app), "calendar;list;");
}
