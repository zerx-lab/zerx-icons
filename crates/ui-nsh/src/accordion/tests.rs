use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

fn item(value: &'static str, title: &'static str, body: &'static str, disabled: bool) -> impl IntoElement {
    accordion_item()
        .value(value)
        .disabled(disabled)
        .child(accordion_trigger().child(title))
        .child(accordion_content().child(body))
}

#[component]
fn GroupApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            accordion_group()
                .default_value(AccordionValue::from("one"))
                .on_value_change(move |next: &AccordionValue| {
                    log.update(|log| {
                        for value in next.values() {
                            log.push_str(value);
                        }
                        log.push(';');
                    })
                })
                .child(item("one", "Alpha", "Alpha body", false))
                .child(item("two", "Beta", "Beta body", false))
                .child(item("three", "Gamma", "Gamma body", true))
                .child(item("four", "Delta", "Delta body", false)),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn ModesApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            accordion()
                .collapsible(false)
                .default_value(AccordionValue::from("pinned"))
                .child(item("pinned", "Pinned", "Pinned body", false)),
        )
        .child(
            accordion_group()
                .r#type(AccordionType::Multiple)
                .default_value(AccordionValue::from(vec!["left"]))
                .child(item("left", "Left", "Left body", false))
                .child(item("right", "Right", "Right body", false)),
        )
        .child(
            accordion()
                .value(Some(AccordionValue::from("")))
                .on_value_change(move |next: &AccordionValue| {
                    log.update(|log| {
                        for value in next.values() {
                            log.push_str(value);
                        }
                        log.push(';');
                    })
                })
                .child(item("held", "Held", "Held body", false)),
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

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn single_mode_keeps_one_row_open_and_can_close_it() {
    let mut app = start::<GroupApp>();
    assert!(shows(&app, "Alpha body"));
    press(&mut app, "Beta");
    assert!(shows(&app, "Beta body"));
    assert!(!shows(&app, "Alpha body"));
    press(&mut app, "Beta");
    assert!(!shows(&app, "Beta body"));
    assert_eq!(log(&app), "two;;");
}

#[test]
fn a_disabled_row_ignores_presses() {
    let mut app = start::<GroupApp>();
    assert!(app.press("Gamma").is_err());
    assert!(!shows(&app, "Gamma body"));
    assert!(shows(&app, "Alpha body"));
    assert_eq!(log(&app), "");
}

#[test]
fn arrows_move_between_rows_skipping_disabled_ones_and_enter_toggles() {
    let mut app = start::<GroupApp>();
    key(&mut app, "tab");
    key(&mut app, "down");
    key(&mut app, "down");
    // Gamma 禁用:从 Beta 直接到 Delta
    key(&mut app, "enter");
    assert!(shows(&app, "Delta body"));
    // 到底后回到第一行
    key(&mut app, "down");
    key(&mut app, "space");
    app.wait_for("Alpha body").unwrap();
    key(&mut app, "end");
    key(&mut app, "enter");
    assert!(shows(&app, "Delta body"));
    key(&mut app, "home");
    key(&mut app, "up");
    key(&mut app, "enter");
    assert!(!shows(&app, "Delta body"));
    assert_eq!(log(&app), "four;one;four;;");
}

#[test]
fn not_collapsible_keeps_it_open_multiple_opens_several_and_controlled_only_reports() {
    let mut app = start::<ModesApp>();
    press(&mut app, "Pinned");
    assert!(shows(&app, "Pinned body"));
    press(&mut app, "Right");
    assert!(shows(&app, "Left body"));
    assert!(shows(&app, "Right body"));
    press(&mut app, "Left");
    assert!(!shows(&app, "Left body"));
    assert!(shows(&app, "Right body"));
    press(&mut app, "Held");
    assert!(!shows(&app, "Held body"));
    assert_eq!(log(&app), "held;");
}
