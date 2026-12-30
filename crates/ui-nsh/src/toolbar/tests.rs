use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::button::button;
use crate::dropdown::{dropdown_content, dropdown_menu, dropdown_trigger};
use crate::menu::menu_item;

const SETTLE: Duration = Duration::from_millis(600);

type Log = Signal<String>;

fn record(log: Log, entry: &str) {
    log.update(|log| {
        log.push_str(entry);
        log.push(';');
    });
}

fn action(log: Log, name: &'static str) -> impl IntoElement {
    toolbar_button()
        .on_click(move || record(log, name))
        .child(name)
}

#[component]
fn BarApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            toolbar()
                .label("Formatting")
                .child(action(log, "Undo"))
                .child(toolbar_button().disabled(true).child("Redo"))
                .child(toolbar_separator())
                .child(
                    toolbar_toggle()
                        .on_pressed_change(move |on: &bool| {
                            record(log, if *on { "bold on" } else { "bold off" })
                        })
                        .child("Bold"),
                )
                .child(
                    toolbar_group()
                        .r#type(Some(ToolbarGroupType::Single))
                        .label("Alignment")
                        .default_value(AccordionValue::from("left"))
                        .on_value_change(move |next: &AccordionValue| {
                            record(log, &next.values().join(","))
                        })
                        .child(toolbar_toggle().value("left").child("Left"))
                        .child(toolbar_toggle().value("right").child("Right")),
                )
                .child(action(log, "Link")),
        )
        .child(button().on_click(move || record(log, "outside")).child("Outside"))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn EdgesApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            toolbar()
                .label("Tools")
                .orientation(ToolbarOrientation::Vertical)
                .r#loop(false)
                .child(action(log, "First"))
                .child(
                    dropdown_menu()
                        .child(dropdown_trigger().child(action(log, "Export")))
                        .child(dropdown_content().child(menu_item().value("pdf").label("PDF"))),
                )
                .child(action(log, "Last")),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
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

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn toggles_flip_and_a_single_group_never_empties() {
    let mut app = start::<BarApp>();
    press(&mut app, "Bold");
    press(&mut app, "Bold");
    press(&mut app, "Left");
    press(&mut app, "Right");
    assert!(app.press("Redo").is_err());
    assert_eq!(log(&app), "bold on;bold off;right;");
}

#[test]
fn one_tab_stop_with_arrows_that_skip_disabled_items_and_wrap() {
    let mut app = start::<BarApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    // Redo 禁用:右一步到 Bold
    key(&mut app, "right");
    key(&mut app, "space");
    key(&mut app, "end");
    key(&mut app, "enter");
    key(&mut app, "right");
    key(&mut app, "enter");
    assert_eq!(log(&app), "Undo;bold on;Link;Undo;");
    // 整条只占一个停靠点:下一个 Tab 到工具栏外面,Shift+Tab 回到刚才那一项
    key(&mut app, "tab");
    key(&mut app, "enter");
    key(&mut app, "shift+tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "Undo;bold on;Link;Undo;outside;Undo;");
}

#[test]
fn a_vertical_bar_without_loop_stops_at_its_ends_and_menu_triggers_are_items() {
    let mut app = start::<EdgesApp>();
    key(&mut app, "tab");
    key(&mut app, "up");
    key(&mut app, "enter");
    // 第二项是下拉菜单的触发项
    key(&mut app, "down");
    key(&mut app, "enter");
    assert!(app.screen().shows("PDF"), "{}", log(&app));
    key(&mut app, "escape");
    // 菜单触发项上的 ↑ / ↓ 打开菜单(同 React),越过它用 End
    key(&mut app, "end");
    key(&mut app, "down");
    key(&mut app, "enter");
    assert_eq!(log(&app), "First;Export;Last;");
}
