use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;

fn format(style: NumberStyle) -> Option<NumberFieldFormat> {
    Some(NumberFieldFormat {
        style: Some(style),
        ..NumberFieldFormat::default()
    })
}

#[component]
fn StepApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .w(px(176.0))
        .child(
            number_field()
                .aria_label("Count")
                .default_value(Some(12.0))
                .step(Some(5.0))
                .max(Some(100.0))
                .on_value_change(move |value: &NumberValue| {
                    log.update(|log| {
                        match value {
                            NumberValue::Number(n) => log.push_str(&n.to_string()),
                            _ => log.push_str("empty"),
                        }
                        log.push(';');
                    })
                }),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn KeptApp() -> impl IntoElement {
    view()
        .w(px(176.0))
        .child(number_field().aria_label("Kept").value(3.0))
        .child(
            number_field()
                .aria_label("Off")
                .default_value(Some(4.0))
                .disabled(true),
        )
}

#[component]
fn FormatApp() -> impl IntoElement {
    view()
        .w(px(176.0))
        .child(
            number_field()
                .aria_label("Price")
                .default_value(Some(1234.0))
                .format(format(NumberStyle::Currency)),
        )
        .child(
            number_field()
                .aria_label("Opacity")
                .default_value(Some(0.25))
                .min(Some(0.0))
                .max(Some(1.0))
                .format(format(NumberStyle::Percent)),
        )
        .child(
            number_field()
                .aria_label("Duration")
                .default_value(Some(200.0))
                .format(Some(NumberFieldFormat {
                    style: Some(NumberStyle::Unit),
                    unit: Some("millisecond".into()),
                    ..NumberFieldFormat::default()
                })),
        )
}

#[component]
fn ScrubApp() -> impl IntoElement {
    view().w(px(176.0)).items_start().child(
        number_field()
            .default_value(Some(200.0))
            .step(Some(10.0))
            .child(number_field_scrub_area().children("Duration"))
            .child(number_field_group()),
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
    app.pause_clock().unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app
}

fn value(app: &Headless, label: &str) -> String {
    app.screen()
        .input_text(&format!("label:{label}"))
        .unwrap()
        .unwrap()
        .to_owned()
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().remove(0)
}

fn retype(app: &mut Headless, label: &str, text: &str) {
    app.type_text(&format!("label:{label}"), "").unwrap();
    app.press_key("mod+a").unwrap();
    app.press_key("backspace").unwrap();
    app.type_text(&format!("label:{label}"), text).unwrap();
}

#[test]
fn steps_land_on_the_grid_and_stop_at_the_bound() {
    let mut app = start::<StepApp>();
    app.press("label:Increase").unwrap();
    assert_eq!(value(&app, "Count"), "15");
    app.press("label:Decrease").unwrap();
    app.type_text("label:Count", "").unwrap();
    app.press_key("shift+up").unwrap();
    assert_eq!(value(&app, "Count"), "50");
    app.press_key("end").unwrap();
    assert_eq!(value(&app, "Count"), "100");
    app.press_key("up").unwrap();
    assert_eq!(log(&app), "15;10;50;100;");
}

#[test]
fn typing_is_committed_by_enter_and_escape_discards_it() {
    let mut app = start::<StepApp>();
    retype(&mut app, "Count", "1,2");
    assert_eq!(log(&app), "");
    app.submit("label:Count").unwrap();
    assert_eq!(value(&app, "Count"), "12");

    retype(&mut app, "Count", "77");
    app.press_key("escape").unwrap();
    assert_eq!(value(&app, "Count"), "12");

    retype(&mut app, "Count", "500");
    app.submit("label:Count").unwrap();
    assert_eq!(value(&app, "Count"), "100");

    retype(&mut app, "Count", "..");
    app.submit("label:Count").unwrap();
    assert_eq!(value(&app, "Count"), "100");

    retype(&mut app, "Count", "");
    app.submit("label:Count").unwrap();
    assert_eq!(value(&app, "Count"), "");
    assert_eq!(log(&app), "100;empty;");
}

#[test]
fn holding_a_button_repeats_until_released() {
    let mut app = start::<StepApp>();
    app.drag_and_hold("label:Increase", point(px(0.0), px(0.0)), DragOptions::default())
        .unwrap();
    assert_eq!(value(&app, "Count"), "15");
    app.run_for(Duration::from_millis(530)).unwrap();
    app.drop_held().unwrap();
    let after = value(&app, "Count");
    assert!(after.parse::<u32>().unwrap() >= 30, "{after}");
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(value(&app, "Count"), after);
}

#[test]
fn a_rejected_step_and_a_disabled_field_keep_their_value() {
    let mut app = start::<KeptApp>();
    app.press("label:Increase >> nth=0").unwrap();
    assert_eq!(value(&app, "Kept"), "3");
    assert!(app.press("label:Increase >> nth=1").is_err());
    assert_eq!(value(&app, "Off"), "4");
}

#[test]
fn values_are_written_and_read_back_in_their_format() {
    let mut app = start::<FormatApp>();
    assert_eq!(value(&app, "Price"), "$1,234.00");
    assert_eq!(value(&app, "Opacity"), "25%");
    assert_eq!(value(&app, "Duration"), "200 ms");

    retype(&mut app, "Price", "$-2,500.5");
    app.submit("label:Price").unwrap();
    assert_eq!(value(&app, "Price"), "-$2,500.50");

    retype(&mut app, "Opacity", "50");
    app.submit("label:Opacity").unwrap();
    assert_eq!(value(&app, "Opacity"), "50%");
}

#[test]
fn dragging_the_label_steps_once_every_four_points() {
    let mut app = start::<ScrubApp>();
    app.drag(
        "text:Duration",
        point(px(13.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(value(&app, "Duration"), "230");
    app.drag(
        "text:Duration",
        point(px(-9.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(value(&app, "Duration"), "210");
}
