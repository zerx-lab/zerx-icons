use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn InputApp() -> impl IntoElement {
    let log = signal(String::new());
    let note = move |entry: &SharedString| {
        log.update(|log| {
            log.push_str(entry);
            log.push(';');
        })
    };
    view()
        .w(px(320.0))
        .child(input().aria_label("Name").on_value_change(note))
        .child(input().aria_label("Locked").value(Some("abc".into())))
        .child(
            input()
                .aria_label("Off")
                .default_value("off")
                .disabled(true)
                .on_value_change(note),
        )
        .child(
            input()
                .aria_label("Fixed")
                .default_value("fixed")
                .read_only(true)
                .on_value_change(note),
        )
        .child(input().aria_label("Short").max_length(Some(3)))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn NumberApp() -> impl IntoElement {
    view()
        .w(px(320.0))
        .child(input().r#type("number").aria_label("Seats").min(Some(1.0)))
        .child(
            input()
                .r#type("number")
                .aria_label("Ratio")
                .default_value("0.2")
                .step(0.1)
                .max(Some(0.4)),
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
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn value<'a>(app: &'a Headless, label: &str) -> &'a str {
    app.screen()
        .input_text(&format!("label:{label}"))
        .unwrap()
        .unwrap()
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().remove(0)
}

#[test]
fn typing_reports_every_edit() {
    let mut app = start::<InputApp>();
    app.type_text("label:Name", "ad").unwrap();
    assert_eq!(value(&app, "Name"), "ad");
    assert_eq!(log(&app), "a;ad;");
}

#[test]
fn a_controlled_value_the_owner_keeps_stays() {
    let mut app = start::<InputApp>();
    app.type_text("label:Locked", "x").unwrap();
    assert_eq!(value(&app, "Locked"), "abc");
}

#[test]
fn disabled_and_read_only_inputs_keep_their_text() {
    let mut app = start::<InputApp>();
    assert!(app.type_text("label:Off", "x").is_err());
    assert!(app.type_text("label:Fixed", "x").is_err());
    assert_eq!(value(&app, "Off"), "off");
    assert_eq!(value(&app, "Fixed"), "fixed");
    assert_eq!(log(&app), "");
}

#[test]
fn max_length_stops_the_text() {
    let mut app = start::<InputApp>();
    app.type_text("label:Short", "abcdef").unwrap();
    assert_eq!(value(&app, "Short"), "abc");
}

#[test]
fn number_rejects_letters_and_steps_from_the_minimum() {
    let mut app = start::<NumberApp>();
    app.type_text("label:Seats", "x").unwrap();
    assert_eq!(value(&app, "Seats"), "");

    // 两个字段各有一对按钮,取第一个
    app.press("label:Increase >> nth=0").unwrap();
    assert_eq!(value(&app, "Seats"), "1");
    app.press("label:Increase >> nth=0").unwrap();
    assert_eq!(value(&app, "Seats"), "2");
    app.press("label:Decrease >> nth=0").unwrap();
    app.press("label:Decrease >> nth=0").unwrap();
    assert_eq!(value(&app, "Seats"), "1");
}

#[test]
fn arrow_keys_step_a_focused_number_on_its_grid() {
    let mut app = start::<NumberApp>();
    app.type_text("label:Ratio", "").unwrap();
    app.press_key("up").unwrap();
    assert_eq!(value(&app, "Ratio"), "0.3");
    app.press_key("up").unwrap();
    app.press_key("up").unwrap();
    assert_eq!(value(&app, "Ratio"), "0.4");
    app.press_key("down").unwrap();
    assert_eq!(value(&app, "Ratio"), "0.3");
}
